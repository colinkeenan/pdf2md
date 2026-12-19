//! Scanned books: PDFs whose pages are pictures, with no text to take.
//!
//! Such a book is read by marker (a page-reading model, run on this
//! machine as a separate program; see `scan_read.py`), which gives each
//! page as blocks: paragraphs with their formulas as LaTeX, headings,
//! displayed equations, footnotes, and where the pictures are. Here those
//! blocks become the blocks of this crate, so that chapters, page markers,
//! notes, links and the files are made as for any other book.
//!
//! marker and its models have licences of their own, which bind whoever
//! runs them: see the folder `licenses/marker` and the README.

use crate::layout::{Doc, Figure};
use crate::progress::{self, Step};
use crate::{Blk, Block, Inline, TocEntry};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const SCRIPT: &str = include_str!("scan_read.py");
const MARKS_SCRIPT: &str = include_str!("scan_marks.py");
/// marker's points to pdftohtml's pixels.
const PX: f32 = 1.5;

/// The type size given to ordinary text, in pixels (a guess: sizes only
/// matter against each other here).
const BODY: f32 = 15.0;

fn data_dir() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share/pdf2md/scan"))
}

/// The Python that has marker installed: `PDF2MD_SCAN_PYTHON`, or the
/// environment set up as the README describes.
pub(crate) fn python() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("PDF2MD_SCAN_PYTHON") {
        return Some(PathBuf::from(p));
    }
    let p = data_dir()?.join(".venv/bin/python");
    p.exists().then_some(p)
}

/// Is this PDF a scan? `doc` is what `pdftohtml` gave: next to no text,
/// while nearly every page holds an image.
pub fn looks_scanned(doc: &Doc, path: &Path, pages: Option<(u32, u32)>) -> bool {
    let n = doc.pages.len();
    // PDF2MD_SCAN=1: read the pages as pictures whatever text they hold
    if n > 0 && std::env::var_os("PDF2MD_SCAN").is_some() {
        return true;
    }
    let letters: usize = doc.pages.iter().flat_map(|p| &p.lines).flat_map(|l| &l.spans).map(|s| s.text.chars().filter(|c| c.is_alphabetic()).count()).sum();
    if n == 0 || letters > 100 * n {
        return false;
    }
    let mut cmd = Command::new("pdfimages");
    cmd.arg("-list");
    if let Some((first, last)) = pages {
        cmd.args(["-f", &first.to_string(), "-l", &last.to_string()]);
    }
    let Ok(out) = cmd.arg(path).output() else { return false };
    // (the list: two lines of heading, then a line for each image that
    // starts with its page)
    let with_image: std::collections::HashSet<u32> =
        String::from_utf8_lossy(&out.stdout).lines().skip(2).filter_map(|l| l.split_whitespace().next()?.parse().ok()).collect();
    with_image.len() * 5 >= n * 4
}

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3))
}

/// Where the pages of this PDF are kept once read (by what the file holds,
/// so a renamed or moved book is not read again).
fn cache_dir(path: &Path) -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))?;
    let bytes = std::fs::read(path).ok()?;
    Some(base.join("pdf2md").join("scan").join(format!("{:016x}", fnv(&bytes))))
}

/// What the keys of a scanned PDF's equations are made of, with page and
/// number: the name of the folder its pages are kept in, which is made of
/// what the file holds. (Not the way to that folder: a cache kept
/// elsewhere, another user's or a test's, gave every equation another key,
/// and a correction or a note under one would have lost its place.)
fn book_name(dir: &Path) -> String {
    dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// A block of a page as marker gave it.
#[derive(Debug, Clone, Default)]
struct Raw {
    kind: String,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    /// text lines in it (0: not known)
    lines: usize,
    html: String,
    /// a table's text, line by line
    text: Vec<String>,
    /// how far each of those lines is set in from the block's left edge,
    /// in letters (empty: not known)
    indents: Vec<usize>,
    /// where its lines begin (see `crate::Indent`), in sizes of the text's
    /// type from the page's margin: set by `label_lines`
    at: Option<crate::Indent>,
}

#[derive(Debug, Clone, Default)]
struct PageRead {
    /// the PDF's page number (1 = first sheet)
    number: u32,
    width: f32,
    height: f32,
    blocks: Vec<Raw>,
    /// the page's columns, where the PDF's own text says how they lie
    laid: Option<Laid>,
    /// all of the sheet is a picture: its ground is not the paper the
    /// book is printed on (see [`picture_sheet`])
    ground: bool,
    /// How much of a line's length the last line of the page's last
    /// paragraph leaves empty at its end (0.0: a full line, to the right
    /// margin) — and is the first line of its first paragraph set in?
    /// Seen on the page's picture, where a sentence may go on over the
    /// page with a capital letter (see [`open_ends`]). None: not looked at.
    ends_short: Option<f32>,
    begins_in: Option<bool>,
}

/// The columns of a page set in columns, from the places of the words in
/// the PDF's own text: for each column its lines from the top down, and
/// of each line whether it is set in (it goes on from the line before).
#[derive(Debug, Clone, Default)]
struct Laid {
    /// from where to where down the page the columns reach
    top: f32,
    bottom: f32,
    columns: Vec<Vec<(bool, String)>>,
    /// the entries of an index read from where its lines stand (see
    /// [`lay_index`]), column by column: how deep each is set in under
    /// the entry above it (0: an entry, 1: one under it), and its text.
    /// Empty: `columns` says it all.
    entries: Vec<Vec<(usize, Vec<Inline>)>>,
}

fn parse_page(number: u32, text: &str) -> PageRead {
    let mut page = PageRead { number, ..Default::default() };
    for line in text.lines() {
        let mut f = line.splitn(8, '\t');
        match f.next() {
            Some("page") => {
                let mut size = f.map(|v| v.parse().unwrap_or(0.0));
                (page.width, page.height) = (size.next().unwrap_or(0.0), size.next().unwrap_or(0.0));
            }
            Some("block") => {
                let kind = f.next().unwrap_or("").to_string();
                let mut num = || f.next().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
                let (left, top, right, bottom, lines) = (num(), num(), num(), num(), num() as usize);
                // (marker writes the raised marks of footnotes as text:
                // "&lt;sup&gt;2&lt;/sup&gt;", and at the start of a note
                // "<sup>&amp;</sup>lt;sup&gt;1&lt;/sup&gt;")
                // (… and takes the "&" of a quotation mark behind a
                // note's number into the number: "<sup>63&amp;</sup>quot;")
                let mut html = f.next().unwrap_or("").replace("<sup>&amp;</sup>lt;sup&gt;", "<sup>").replace("&amp;</sup>quot;", "</sup>&quot;");
                for tag in ["sup", "/sup", "sub", "/sub"] {
                    html = html.replace(&format!("&lt;{tag}&gt;"), &format!("<{tag}>"));
                }
                let html = latin_twins(&html);
                page.blocks.push(Raw { kind, left, top, right, bottom, lines, html, text: Vec::new(), indents: Vec::new(), at: None });
            }
            Some("line") => {
                if let Some(b) = page.blocks.last_mut() {
                    // (marker writes some line ends out as "\n": two lines)
                    let text = line.split_once('\t').map_or("", |x| x.1);
                    b.text.extend(text.split("\\n").map(str::trim).filter(|t| !t.is_empty()).map(latin_twins));
                }
            }
            _ => {}
        }
    }
    // A running head that marker took for text ("xii Preface", at the very
    // top of the page, with the page's number): a running head.
    let top = page.blocks.iter().position(|b| b.kind != "PageHeader" && b.kind != "PageFooter");
    if let Some(b) = top.map(|k| &mut page.blocks[k]) {
        let text = crate::plain(&all_inline(&b.html));
        if b.kind == "Text" && b.bottom < 0.05 * page.height && text.split_whitespace().count() <= 12 && number_in(&text).is_some() {
            b.kind = "PageHeader".into();
        }
    }
    captions_in_place(&mut page);
    page
}

/// Does a block begin as the title of a table does: "Table 6.1: …"?
fn titles_table(b: &Raw) -> bool {
    let t = plain(&all_inline(&b.html));
    let number = ["Table ", "TABLE "].iter().find_map(|w| t.trim_start().strip_prefix(w)).and_then(|r| r.split_whitespace().next());
    number.is_some_and(|n| n.starts_with(|c: char| c.is_ascii_alphanumeric()) && n.chars().any(|c| c.is_ascii_digit()))
}

/// A caption stands where the page has it: a table's title over the table,
/// in a book that sets it there. marker hands a table on first and its
/// caption after it, whichever of the two is on top. A caption that stands
/// on the page right above the table or picture read before it, over the
/// same part of the page's width, is read before it.
///
/// Two misreadings of such a title and its table are mended here as well:
///
/// * the title taken for a table of its own, one cell a line ("Table 12.2:
///   The 16 linearly … | products of the γ matrices."), right above the
///   table: the title, a caption, its lines one sentence;
/// * the table under its title taken for text, each of its rows one
///   formula with wide blanks between the columns ("R_{10} = … \qquad
///   \qquad R_{21} = …"): a table, its rows those formulas, its cells
///   what stands between the blanks.
fn captions_in_place(page: &mut PageRead) {
    let table = |b: &Raw| matches!(b.kind.as_str(), "Table" | "Form");
    // (right under: no more than three lines of room between them, and
    // most of the narrower one's width under or over the other)
    let right_under = |above: &Raw, under: &Raw| {
        let shared = above.right.min(under.right) - above.left.max(under.left);
        under.top >= above.bottom - 6.0 && under.top - above.bottom < 40.0 && shared > 0.5 * (above.right - above.left).min(under.right - under.left)
    };
    for i in 0..page.blocks.len().saturating_sub(1) {
        let (b, next) = (&page.blocks[i], &page.blocks[i + 1]);
        if !(table(b) && table(next) && titles_table(b) && right_under(b, next)) {
            continue;
        }
        let rows: Vec<Vec<&str>> = b.html.split("<tr").skip(1).map(|row| row.split("<td").flat_map(|p| p.split("<th")).skip(1).filter_map(|c| c.split_once('>')).map(|c| c.1.split("</td>").next().unwrap_or("").split("</th>").next().unwrap_or("")).collect()).collect();
        if rows.is_empty() || rows.len() > 4 || rows.iter().any(|r| r.len() != 1) {
            continue;
        }
        let (html, lines) = (format!("<p>{}</p>", rows.iter().map(|r| r[0].trim()).collect::<Vec<_>>().join(" ")), rows.len());
        let b = &mut page.blocks[i];
        (b.kind, b.html, b.lines) = ("Caption".into(), html, lines);
        b.text.clear();
    }
    for i in 1..page.blocks.len() {
        let (before, b) = (&page.blocks[i - 1], &page.blocks[i]);
        let titled = matches!(before.kind.as_str(), "Table" | "Form" | "Picture" | "Figure") || (before.kind == "Caption" && !titles_table(before));
        if b.kind == "Caption" && titled && right_under(b, before) {
            page.blocks.swap(i - 1, i);
        }
    }
    for i in 1..page.blocks.len() {
        if !(page.blocks[i].kind == "Caption" && page.blocks[i - 1].kind == "Caption" && titles_table(&page.blocks[i - 1]) && right_under(&page.blocks[i - 1], &page.blocks[i])) {
            continue;
        }
        // (nothing but formulas, each with its wide blanks, and as many
        // columns in every row)
        let ps = parts(&page.blocks[i].html);
        let [Part::Inline(inl)] = ps.as_slice() else { continue };
        if inl.iter().any(|x| !matches!(x, Inline::Math(_)) && !matches!(x, Inline::Text(t) if t.trim().is_empty())) {
            continue;
        }
        let rows: Vec<Vec<String>> = inl.iter().filter_map(|x| if let Inline::Math(t) = x { Some(t) } else { None }).map(|t| t.split("\\qquad").map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect()).collect();
        let columns = rows.first().map_or(0, Vec::len);
        if rows.len() < 2 || columns < 2 || rows.iter().any(|r| r.len() != columns) {
            continue;
        }
        let cell = |c: &String| format!("<td><math>{}</math></td>", c.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"));
        let html = format!("<table><tbody>{}</tbody></table>", rows.iter().map(|r| format!("<tr>{}</tr>", r.iter().map(cell).collect::<String>())).collect::<String>());
        let b = &mut page.blocks[i];
        if b.text.is_empty() {
            b.text = rows.iter().map(|r| r.join(" ")).collect();
        }
        (b.kind, b.html) = ("Table".into(), html);
    }
}

/// What a scanned book was read as: the blocks of [`crate::blocks::build`]
/// and what goes with them.
pub struct Scan {
    /// the displayed equations that are a block of their own: key, page
    /// of the PDF, where on it (in points)
    equations: Vec<(String, u32, Figure)>,
    pub blks: Vec<Blk>,
    pub labels: Vec<Option<String>>,
    /// the running title at the head of every page that has one
    pub heads: Vec<Option<String>>,
    pub pdf_pages: Vec<u32>,
    pub chapter_size: Option<f32>,
    /// how the footnotes of each page that has some are set apart from
    /// its text (by page index; see [`foot_looks`])
    pub foot_looks: HashMap<usize, crate::FootLook>,
}

/// Read the pages `first..=last` of a scanned PDF.
pub fn read(path: &Path, first: u32, last: u32) -> Result<Scan, String> {
    let total = (last + 1).saturating_sub(first) as usize;
    let Some(py) = python() else {
        return Err("this PDF is a scan (pictures of pages, no text), and the page reader for scanned books is not installed. \
                    The README says how to set it up (“Install”)."
            .into());
    };
    let dir = cache_dir(path).ok_or("no folder to keep the pages read in")?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    let script = dir.join("scan_read.py");
    crate::ocr::put_script(&script, SCRIPT).map_err(|e| e.to_string())?;
    progress::skip(Step::Drawings);
    let file = |n: u32| dir.join(format!("p{n:04}.txt"));
    // (a page read before the reader handed on the lines of its blocks,
    // with a block of many lines on it, a column of an index: read again)
    for n in first..=last {
        if std::fs::read_to_string(file(n)).is_ok_and(|t| lacks_lines(&t)) {
            let _ = std::fs::remove_file(file(n));
        }
    }
    let missing = (first..=last).filter(|n| !file(*n).exists()).count();
    if missing > 0 {
        eprintln!("Reading {missing} scanned pages with marker…");
        progress::report(Step::Scan, total - missing, total);
        if !run_reader(Command::new(&py).arg(&script).arg(path).arg(&dir).arg(first.to_string()).arg(last.to_string())) {
            return Err("the page reader for scanned books failed (its messages are on the terminal)".into());
        }
    }
    progress::report(Step::Scan, total, total);
    let mut pages = Vec::new();
    for n in first..=last {
        let text = std::fs::read_to_string(file(n)).map_err(|_| format!("page {n} was not read"))?;
        let mut page = parse_page(n, &text);
        // a heading marker saw but could not read ("Chapter VI.4" in
        // small capitals, "Index"): its words from the PDF itself
        for b in page.blocks.iter_mut().filter(|b| b.kind == "SectionHeader") {
            if !has_words(&all_inline(&b.html)) {
                let words = area_text(path, n, b);
                b.html = words.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
            }
        }
        pages.push(page);
    }
    repeated_foot_lines(&mut pages);
    number_notes(&mut pages);
    no_blank_pictures(path, &mut pages);
    if let Some(sheet) = picture_sheet(path, &pages) {
        pages[0].ground = sheet;
    }
    chapter_labels(&mut pages);
    running_heads(&mut pages);
    open_ends(path, &mut pages);
    // Footnotes whose marks marker did not read as marks: those it read
    // as something else; then looked for on the pictures of their pages.
    marks_in_text(&mut pages);
    find_marks(path, &dir, &py, &mut pages);
    // A line of which marker read too little for the room it takes
    // ("cm." in a box four times as wide: the page says "p.   cm."): the
    // PDF's own words, if they are marker's and more.
    for page in pages.iter_mut() {
        let number = page.number;
        for b in page.blocks.iter_mut().filter(|b| b.kind == "Text" && b.lines <= 1 && b.bottom - b.top <= 24.0) {
            let inl = all_inline(&b.html);
            let read = plain(&inl);
            let letters = read.chars().count();
            if letters == 0 || letters > 12 || !inl.iter().all(|i| matches!(i, Inline::Text(_))) || b.right - b.left < 12.0 * letters as f32 {
                continue;
            }
            // (looked for a little to the left and right of marker's box, too)
            let wider = Raw { left: b.left - 16.0, right: b.right + 6.0, top: b.top - 3.0, bottom: b.bottom + 5.0, ..b.clone() };
            let there = area_text(path, number, &wider);
            let more = there.split_whitespace().count() > read.split_whitespace().count() && there.chars().count() <= 4 * letters + 8;
            if more && there.to_lowercase().ends_with(&read.to_lowercase()) {
                b.html = there.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
            }
        }
    }
    // A page in columns (an index): how its columns lie, by the words
    // of the PDF's own text.
    // The index: from the page headed "Index" on, while the pages are
    // columns of entries with page numbers and no other heading comes.
    let mut in_index = false;
    for page in pages.iter_mut() {
        let heads: Vec<String> = page.blocks.iter().filter(|b| b.kind == "SectionHeader").map(|b| plain(&all_inline(&b.html)).trim().to_lowercase()).collect();
        let opens = heads.iter().any(|h| h == "index");
        if opens {
            in_index = true;
        } else if heads.iter().any(|h| h.chars().count() > 2) {
            in_index = false;
        }
        if in_index {
            page.laid = lay_index(page, &index_lines(path, &dir, page.number));
            in_index = page.laid.is_some() || opens;
        }
    }
    for page in pages.iter_mut().filter(|p| p.laid.is_none()) {
        let many_lines = page.blocks.iter().any(|b| b.lines >= 20 && b.right - b.left > 0.6 * page.width);
        if columns(page).is_some() || many_lines {
            page.laid = lay_columns(page, &page_words(path, page.number));
        }
    }
    // Where the lines of a block end (pages read before the reader said
    // so, and blocks it read as one line): asked of the PDF itself, for
    // blocks of several lines and for pages set centered, where every
    // line ends as the author ended it.
    let mut pages = imprints(&pages);
    for page in pages.iter_mut() {
        let all = centered_page(page);
        let number = page.number;
        for b in page.blocks.iter_mut().filter(|b| is_text(b) && b.text.is_empty()) {
            // (and for a heading of several lines: the title of a part)
            if b.lines >= 2 || (all && b.bottom - b.top > 20.0) || (b.kind == "SectionHeader" && b.bottom - b.top > 30.0) {
                // (a heading's last line may reach a little under marker's box)
                let roomy = if b.kind == "SectionHeader" { Raw { left: b.left - 3.0, right: b.right + 3.0, top: b.top - 2.0, bottom: b.bottom + 6.0, ..b.clone() } } else { b.clone() };
                b.text = area_lines(path, number, &roomy);
            }
        }
    }
    label_lines(path, &mut pages);
    let mut scan = build(&pages, &book_name(&dir));
    scan.foot_looks = foot_looks(path, &pages);
    check_equations(path, &mut scan);
    Ok(scan)
}

/// The word "CHAPTER" (or "APPENDIX", "PART") alone at the head of a page,
/// with a number or letter as a piece of its own and the chapter's title
/// as a heading after them, is the chapter's label: "Chapter 2" over
/// "Manifolds". marker takes the word for a running head (it stands in
/// the corner of the page, as one does) and the number for a line of
/// text, and the page then opened no chapter: a page that begins with a
/// heading and has no running head does. They are one heading, "Chapter
/// 2", which the title under it joins.
///
/// A square set between a section's number and its title as an ornament
/// ("1.1 ■ PRELUDE") is no part of the title.
fn chapter_labels(pages: &mut [PageRead]) {
    let text = |b: &Raw| plain(&all_inline(&b.html)).trim().to_string();
    // (the word as it stands, or read with a letter or two wrong: "CHAPTFR")
    let kind = |t: &str| -> Option<&'static str> {
        let letters = t.chars().all(|c| c.is_ascii_uppercase()) && t.len() >= 4;
        let off = |name: &str| t.len().abs_diff(name.len()) + t.chars().zip(name.chars()).filter(|(a, b)| a != b).count();
        match () {
            _ if !letters => None,
            _ if off("CHAPTER") <= 2 => Some("Chapter"),
            _ if off("APPENDIX") <= 2 => Some("Appendix"),
            _ if t == "PART" => Some("Part"),
            _ => None,
        }
    };
    // (the last number of each kind, to count on from where one was not read)
    let (mut chapter, mut appendix) = (0u32, None::<char>);
    for k in 0..pages.len() {
        for b in pages[k].blocks.iter_mut().filter(|b| b.kind == "SectionHeader" && b.html.contains('■')) {
            b.html = b.html.replace(" ■ ", " ").replace('■', "");
        }
        let page = &pages[k];
        let Some(word) = page.blocks.first().filter(|b| b.kind == "PageHeader").map(text).and_then(|t| kind(&t)) else { continue };
        // the number: a piece of its own, read or (a large letter) taken for
        // a small picture, or not seen at all; then the title
        let second = page.blocks.get(1);
        let read = second.map(text).filter(|t| !t.is_empty() && t.chars().count() <= 4 && t.chars().all(char::is_alphanumeric));
        let pictured = second.is_some_and(|b| matches!(b.kind.as_str(), "Picture" | "Figure") && b.right - b.left < 0.15 * page.width && b.bottom - b.top < 0.15 * page.height);
        let title_at = if read.is_some() || pictured { 2 } else { 1 };
        let Some(title) = page.blocks.get(title_at).filter(|b| b.kind == "SectionHeader").map(text) else { continue };
        let number = match (read, word) {
            (Some(n), _) => n,
            (None, "Chapter") => (chapter + 1).to_string(),
            (None, "Appendix") => {
                // (by the heads of the pages that follow, "Appendix I The
                // Parallel Propagator": the letter next in order if one of
                // them has it, else the one most of them have)
                let next = appendix.map_or('A', |c| (c as u8 + 1) as char);
                let letters = |t: &str| -> String { t.chars().filter(|c| c.is_alphabetic()).flat_map(char::to_lowercase).collect() };
                let seen: Vec<char> = pages[k + 1..(k + 9).min(pages.len())]
                    .iter()
                    .flat_map(|p| p.blocks.iter().filter(|b| b.kind == "PageHeader").map(text))
                    .filter(|h| letters(h).contains(&letters(&title)))
                    .filter_map(|h| {
                        let words: Vec<&str> = h.split_whitespace().collect();
                        words.iter().position(|w| w.eq_ignore_ascii_case("appendix")).and_then(|at| words.get(at + 1)).filter(|w| w.len() == 1).and_then(|w| w.chars().next()).filter(char::is_ascii_uppercase)
                    })
                    .collect();
                let most = seen.iter().copied().max_by_key(|c| seen.iter().filter(|o| *o == c).count());
                if seen.contains(&next) { next } else { most.unwrap_or(next) }.to_string()
            }
            (None, _) => continue,
        };
        match word {
            "Chapter" => chapter = number.parse().unwrap_or(chapter + 1),
            "Appendix" => appendix = number.chars().next().filter(char::is_ascii_uppercase).or(appendix),
            _ => {}
        }
        let page = &mut pages[k];
        let label = &mut page.blocks[0];
        label.kind = "SectionHeader".into();
        label.html = format!("<h1>{word} {number}</h1>");
        if title_at == 2 {
            page.blocks.remove(1);
        }
    }
}

/// A running head that marker took for a line of text or for a heading:
/// the first thing on its page, no lower than the running heads of the
/// book's other pages stand, a line of a few words with the page's number
/// at one end ("F.3. CANONICAL QUANTIZATION … 991") or like the head of a
/// page near it, or with no words read at all. It is a running head.
/// (Left a heading, it opened a "chapter" in the middle of a section: a
/// page that begins with a heading and has no running head.)
fn running_heads(pages: &mut [PageRead]) {
    let mut bottoms: Vec<f32> = pages.iter().flat_map(|p| p.blocks.iter().filter(|b| b.kind == "PageHeader").map(|b| b.bottom)).collect();
    if bottoms.len() < 10 {
        return;
    }
    bottoms.sort_by(f32::total_cmp);
    // (where the heads end on most pages; a scan's pages lie a little
    // higher or lower, so a line that begins above that and ends no more
    // than a line's height under it stands with them)
    let line = bottoms[bottoms.len() / 2];
    let letters = |t: &str| -> String { t.chars().filter(|c| c.is_alphabetic()).flat_map(char::to_lowercase).collect() };
    let mut heads: Vec<Vec<String>> = pages.iter().map(|p| p.blocks.iter().filter(|b| b.kind == "PageHeader").map(|b| letters(&plain(&all_inline(&b.html)))).filter(|t| t.len() >= 6).collect()).collect();
    for k in 0..pages.len() {
        // (the head's words and the page's number may be two such pieces)
        let mut found_here = false;
        let mut row: Option<f32> = None;
        for _ in 0..3 {
            let Some(at) = pages[k].blocks.iter().position(|b| b.kind != "PageHeader" && b.kind != "PageFooter") else { break };
            let b = &pages[k].blocks[at];
            // (… or a speck of a "table" there: the page's number read as one)
            let speck = matches!(b.kind.as_str(), "Table" | "TableOfContents" | "Form") && b.bottom - b.top < 16.0 && b.right - b.left < 0.1 * pages[k].width;
            // (the sheets of a scan do not all lie alike: a line that ends in
            // the top tenth of its page is high enough, too)
            // (a second piece stands in the first one's line: under it comes
            // the page's text, which may open with a section's title)
            if row.is_some_and(|top| (b.top - top).abs() >= 8.0) {
                break;
            }
            let in_band = b.top <= line - 2.0 && b.bottom <= line + 0.02 * pages[k].height;
            if !(b.kind == "Text" || b.kind == "SectionHeader" || speck) || !(in_band || b.bottom <= 0.1 * pages[k].height) || b.lines > 2 {
                break;
            }
            let text = plain(&all_inline(&b.html));
            let mine = letters(&text);
            let near = heads[k.saturating_sub(4)..(k + 5).min(heads.len())].iter().flatten().any(|h| *h == mine || (mine.len() >= 8 && (h.contains(&mine) || mine.contains(h.as_str()))));
            // (words like a head's are a head only with the page's number
            // beside them, a piece of its own in the same line, or after
            // another piece of the head on this page: a section's title at
            // the top of a page that has its running head is like the
            // heads of the pages after it, and is no head)
            // (… the number after it, or before it and known for the head's:
            // "361", and in its line "5.9. EXERCISES" read as a heading)
            let numbered_beside = pages[k].blocks.get(at + 1).is_some_and(|n| (n.top - b.top).abs() < 8.0 && number_in(&plain(&all_inline(&n.html))).is_some())
                || pages[k].blocks[..at].iter().any(|n| n.kind == "PageHeader" && (n.top - b.top).abs() < 8.0 && number_in(&plain(&all_inline(&n.html))).is_some());
            let has_head = pages[k].blocks.iter().any(|o| o.kind == "PageHeader");
            let near = near && (numbered_beside || found_here || !has_head && number_in(&text).is_some());
            // (not "Chapter 2" over its title: that number is the chapter's)
            if text.split_whitespace().count() > 14 || !(speck || text.trim().is_empty() || number_in(&text).is_some() || near) || (names_chapter(&text) && text.split_whitespace().count() <= 2) {
                break;
            }
            row.get_or_insert(b.top);
            pages[k].blocks[at].kind = "PageHeader".into();
            found_here = true;
            // (a head found so is a head for the pages after it: "xii
            // Contents", and "Contents" alone two pages on)
            if mine.len() >= 6 {
                heads[k].push(mine);
            }
        }
    }
}

/// Is this a page file of the first kind (no lines of blocks in it) with
/// a block of text of many lines?
fn lacks_lines(text: &str) -> bool {
    let mut lines = text.lines().peekable();
    if lines.peek().is_some_and(|l| l.split('\t').count() >= 4) {
        return false;
    }
    while let Some(l) = lines.next() {
        let f: Vec<&str> = l.splitn(8, '\t').collect();
        let many = f.len() >= 7 && f[0] == "block" && !matches!(f[1], "Table" | "Form" | "TableOfContents") && f[6].parse::<usize>().is_ok_and(|n| n >= 6);
        if many && !lines.peek().is_some_and(|n| n.starts_with("line\t")) {
            return true;
        }
    }
    false
}

/// A word of the PDF's own text with its place on the page, in points.
#[derive(Debug, Clone)]
struct Word {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    text: String,
}

/// The words the PDF itself has on a page (`pdftotext -bbox`): the text an
/// earlier reading left under the picture of a scanned page.
fn page_words(path: &Path, page: u32) -> Vec<Word> {
    let page = page.to_string();
    let Ok(out) = Command::new("pdftotext").args(["-bbox", "-f", &page, "-l", &page]).arg(path).arg("-").output() else { return Vec::new() };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut words = Vec::new();
    for w in text.split("<word ").skip(1) {
        let Some((tag, rest)) = w.split_once('>') else { continue };
        let num = |name: &str| tag.split(&format!("{name}=\"")).nth(1).and_then(|v| v.split('"').next()).and_then(|v| v.parse::<f32>().ok());
        let (Some(left), Some(top), Some(right), Some(bottom)) = (num("xMin"), num("yMin"), num("xMax"), num("yMax")) else { continue };
        let text = unescape(rest.split("</word>").next().unwrap_or(""));
        if !text.trim().is_empty() {
            words.push(Word { left, top, right, bottom, text: text.trim().to_string() });
        }
    }
    words
}

/// How alike two lines of text are, 0 to 1: the share of the pairs of
/// letters they have in common (letters and digits only, small).
fn alike(a: &str, b: &str) -> f32 {
    let pairs = |t: &str| -> Vec<(char, char)> {
        let c: Vec<char> = t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect();
        c.windows(2).map(|w| (w[0], w[1])).collect()
    };
    let (pa, mut pb) = (pairs(a), pairs(b));
    if pa.is_empty() || pb.is_empty() {
        return 0.0;
    }
    let total = (pa.len() + pb.len()) as f32;
    let mut common = 0;
    for p in pa {
        if let Some(k) = pb.iter().position(|q| *q == p) {
            pb.swap_remove(k);
            common += 1;
        }
    }
    2.0 * common as f32 / total
}

/// The words marker read on a page, to mend a line that is only known from
/// the PDF's own text (the scanner's reading, which is poorer): see
/// [`Known::mend`].
struct Known {
    words: std::collections::HashSet<String>,
    /// For each word's strokes (see [`strokes`]), the words that have them.
    by_strokes: std::collections::HashMap<String, Vec<String>>,
    /// marker's text, word by word, block after block.
    texts: Vec<Vec<String>>,
}

/// A word with its letters of short upright strokes counted, not named:
/// "rn" and "m", "nn" and "rm", "in" and "m", "mi" and "nn" are three or
/// four such strokes each, and a scanner's reading takes one for the other
/// ("renonnalization", "Feynrnan", "Riemami").
fn strokes(word: &str) -> String {
    let mut out = String::new();
    for c in word.chars().flat_map(char::to_lowercase) {
        match c {
            'i' | 'l' | 'r' => out.push('|'),
            'n' | 'u' => out.push_str("||"),
            'm' => out.push_str("|||"),
            c => out.push(c),
        }
    }
    out
}

impl Known {
    fn of(texts: &[String]) -> Known {
        let mut known = Known { words: Default::default(), by_strokes: Default::default(), texts: Vec::new() };
        for t in texts {
            for w in t.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()) {
                let w = w.to_lowercase();
                if known.words.insert(w.clone()) {
                    known.by_strokes.entry(strokes(&w)).or_default().push(w);
                }
            }
            known.texts.push(t.split_whitespace().map(str::to_string).collect());
        }
        known
    }

    /// A line of the PDF's own text, mended by what marker read on the page:
    ///
    /// * a word marker does not have, of the same strokes as exactly one
    ///   word it has, is that word ("fennions" -> "fermions");
    /// * a piece that is no word and no page number, where marker has a
    ///   formula at the same place of the same line, is that formula
    ///   ("0.4 theory" -> "$\\phi^4$ theory");
    /// * page numbers run together get their space ("302,303" -> "302, 303").
    fn mend(&self, line: &str) -> String {
        // the words
        let mut out = String::new();
        let mut rest = line;
        while !rest.is_empty() {
            let end = rest.find(|c: char| !c.is_alphabetic()).unwrap_or(rest.len());
            if end == 0 {
                let c = rest.chars().next().unwrap();
                out.push(c);
                rest = &rest[c.len_utf8()..];
                continue;
            }
            let word = &rest[..end];
            rest = &rest[end..];
            let small = word.to_lowercase();
            let other = match self.by_strokes.get(&strokes(word)).map(Vec::as_slice) {
                Some([one]) if word.chars().count() >= 5 && !self.words.contains(&small) => Some(one),
                _ => None,
            };
            match other {
                Some(w) if word.chars().all(char::is_uppercase) => out.push_str(&w.to_uppercase()),
                Some(w) if word.starts_with(char::is_uppercase) => {
                    let mut c = w.chars();
                    out.extend(c.next().into_iter().flat_map(char::to_uppercase).chain(c));
                }
                Some(w) => out.push_str(w),
                None => out.push_str(word),
            }
        }
        // the page numbers
        let c: Vec<char> = out.chars().collect();
        let mut spaced = String::new();
        for (k, ch) in c.iter().enumerate() {
            spaced.push(*ch);
            if matches!(ch, ',' | ';') && k > 0 && c[k - 1].is_ascii_digit() && c.get(k + 1).is_some_and(|n| n.is_ascii_digit()) {
                spaced.push(' ');
            }
        }
        // the formulas
        let mut words: Vec<String> = spaced.split_whitespace().map(str::to_string).collect();
        let number = |w: &str| w.trim_matches(|c: char| ",;.".contains(c)).chars().all(|c| c.is_ascii_digit() || "-–f".contains(c));
        let garbled = |w: &str| w.chars().filter(|c| c.is_alphabetic()).count() < 3 && w.chars().any(|c| c.is_ascii_digit()) && !number(w);
        if words.iter().any(|w| garbled(w)) {
            // (the same run of words in marker's text: the most alike)
            let own = words.join(" ");
            let runs = self.texts.iter().flat_map(|t| t.windows(words.len()));
            if let Some((score, run)) = runs.map(|r| (alike(&r.join(" "), &own), r)).max_by(|a, b| a.0.total_cmp(&b.0)) {
                for (w, theirs) in words.iter_mut().zip(run) {
                    if score >= 0.8 && garbled(w) && (theirs.contains('\\') || theirs.contains('$')) {
                        *w = theirs.clone();
                    }
                }
            }
        }
        words.join(" ")
    }
}

/// The columns of a page whose text stands in two columns, by the words
/// of the PDF's own text (None: it has none there, or they do not stand
/// in two columns). `words`: those words. The lines take marker's reading
/// of them where one of its lines is plainly the same line: marker reads
/// better, but gives a column's lines without saying which are set in,
/// and at times deals the lines of two columns into one.
fn lay_columns(page: &PageRead, words: &[Word]) -> Option<Laid> {
    let side_by_side = columns(page);
    let column_block = |i: usize, b: &Raw| -> bool {
        let texty = matches!(b.kind.as_str(), "Text" | "TextInlineMath" | "ListItem" | "Code");
        // (a block of a column, or one that marker laid over both)
        let over_both = b.right - b.left > 0.6 * page.width && b.lines >= 20;
        texty && b.bottom > 0.06 * page.height && (over_both || side_by_side.as_ref().is_some_and(|(l, r)| l.contains(&i) || r.contains(&i)))
    };
    let blocks: Vec<&Raw> = page.blocks.iter().enumerate().filter(|(i, b)| column_block(*i, b)).map(|(_, b)| b).collect();
    if blocks.is_empty() {
        return None;
    }
    let (top, bottom) = (blocks.iter().map(|b| b.top).fold(f32::MAX, f32::min) - 3.0, blocks.iter().map(|b| b.bottom).fold(0.0, f32::max) + 5.0);
    let (left, right) = (blocks.iter().map(|b| b.left).fold(f32::MAX, f32::min) - 4.0, blocks.iter().map(|b| b.right).fold(0.0, f32::max) + 4.0);
    let middle = |w: &Word| ((w.left + w.right) / 2.0, (w.top + w.bottom) / 2.0);
    let words: Vec<&Word> = words.iter().filter(|w| (left..right).contains(&middle(w).0) && (top..bottom).contains(&middle(w).1)).collect();
    if words.len() < 20 {
        return None;
    }
    // the gutter: where, about the middle, the fewest words lie across
    let across = |x: f32| words.iter().filter(|w| w.left < x && w.right > x).count();
    let (from, to) = (left + 0.3 * (right - left), left + 0.7 * (right - left));
    let centre = (left + right) / 2.0;
    let gutter = (0..=((to - from) / 2.0) as usize).map(|k| from + 2.0 * k as f32).min_by(|a, b| across(*a).cmp(&across(*b)).then((a - centre).abs().total_cmp(&(b - centre).abs())))?;
    let (l, r): (Vec<&Word>, Vec<&Word>) = words.iter().partition(|w| middle(w).0 < gutter);
    if across(gutter) * 50 > words.len() || l.len() * 5 < words.len() || r.len() * 5 < words.len() {
        return None;
    }
    // marker's lines of these blocks, each to be used once
    let mut read: Vec<String> = blocks.iter().flat_map(|b| if b.text.len() >= 2 { b.text.clone() } else { vec![plain(&all_inline(&b.html))] }).collect();
    // (marker's words, to mend the PDF's own where a line has only those)
    let known = Known::of(&read);
    let mut column = |mut words: Vec<&Word>| -> Vec<(bool, String)> {
        // the lines: words at one height, from the left
        words.sort_by(|a, b| middle(a).1.total_cmp(&middle(b).1));
        let mut lines: Vec<Vec<&Word>> = Vec::new();
        for w in words {
            match lines.last_mut() {
                Some(line) if middle(w).1 - middle(line[0]).1 < 0.6 * (line[0].bottom - line[0].top).max(4.0) => line.push(w),
                _ => lines.push(vec![w]),
            }
        }
        for line in lines.iter_mut() {
            line.sort_by(|a, b| a.left.total_cmp(&b.left));
        }
        // where the column's lines start: the leftmost place where a
        // good many of them do (lines set in can be more than the others;
        // a stray word left of the column is no line start)
        let mut starts: Vec<f32> = lines.iter().map(|l| l[0].left).collect();
        starts.sort_by(f32::total_cmp);
        let many = (starts.len() / 10).max(2).min(starts.len());
        let edge = starts.iter().copied().find(|s| starts.iter().filter(|o| (*o - s).abs() <= 2.0).count() >= many).unwrap_or(starts[0]);
        lines
            .iter()
            .map(|line| {
                let own = line.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
                let best = read.iter().enumerate().map(|(k, t)| (alike(t, &own), k)).max_by(|a, b| a.0.total_cmp(&b.0));
                let text = match best {
                    Some((score, k)) if score >= 0.72 => read.swap_remove(k),
                    _ => known.mend(&own),
                };
                (line[0].left > edge + 4.0, text)
            })
            .collect()
    };
    let columns = vec![column(l), column(r)];
    Some(Laid { top, bottom, columns, entries: Vec::new() })
}

/// The words Tesseract sees on a page, in its own lines, each from the
/// left, in points. Kept in the cache beside the pages (`ixNNNN.tsv`):
/// they are asked for where a page's columns must be known and the PDF
/// has no text of its own to say how the words stand.
fn seen_lines(path: &Path, dir: &Path, page: u32) -> Vec<Vec<Word>> {
    let file = dir.join(format!("ix{page:04}.tsv"));
    let tsv = match std::fs::read_to_string(&file) {
        Ok(t) => t,
        Err(_) => {
            let n = page.to_string();
            let Ok(cut) = Command::new("pdftoppm").args(["-f", &n, "-l", &n, "-r", "300", "-gray", "-png"]).arg(path).output() else { return Vec::new() };
            let read = Command::new("tesseract").args(["-", "-", "--psm", "6", "tsv"]).env("OMP_THREAD_LIMIT", "1").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn();
            let Ok(mut read) = read else { return Vec::new() };
            if let Some(mut pipe) = read.stdin.take() {
                use std::io::Write;
                let _ = pipe.write_all(&cut.stdout);
            }
            let Ok(out) = read.wait_with_output() else { return Vec::new() };
            let t = String::from_utf8_lossy(&out.stdout).into_owned();
            if !t.trim().is_empty() {
                let _ = std::fs::write(&file, &t);
            }
            t
        }
    };
    seen_words(&tsv)
}

/// Tesseract's table of what it read (`tsv`: level, page, block,
/// paragraph, line, word, left, top, width, height, confidence, text, in
/// the pixels of a picture at 300 dots per inch): the words, line by line.
fn seen_words(tsv: &str) -> Vec<Vec<Word>> {
    let k = 72.0 / 300.0;
    let mut lines: Vec<((u32, u32, u32), Vec<Word>)> = Vec::new();
    for row in tsv.lines().skip(1) {
        let f: Vec<&str> = row.split('\t').collect();
        if f.len() < 12 || f[0] != "5" || f[11].trim().is_empty() {
            continue;
        }
        let num = |i: usize| f[i].parse::<f32>().unwrap_or(0.0);
        let key = (f[2].parse().unwrap_or(0), f[3].parse().unwrap_or(0), f[4].parse().unwrap_or(0));
        let w = Word { left: num(6) * k, top: num(7) * k, right: (num(6) + num(8)) * k, bottom: (num(7) + num(9)) * k, text: f[11].trim().to_string() };
        match lines.last_mut() {
            Some((at, line)) if *at == key => line.push(w),
            _ => lines.push((key, vec![w])),
        }
    }
    lines.into_iter().map(|(_, l)| l).collect()
}

/// The words of a page line by line, for reading the columns of an index:
/// the PDF's own where it has text (words at one height are a line), else
/// what Tesseract sees.
fn index_lines(path: &Path, dir: &Path, page: u32) -> Vec<Vec<Word>> {
    let mut own = page_words(path, page);
    if own.len() < 20 {
        return seen_lines(path, dir, page);
    }
    let middle = |w: &Word| (w.top + w.bottom) / 2.0;
    own.sort_by(|a, b| middle(a).total_cmp(&middle(b)));
    let mut lines: Vec<Vec<Word>> = Vec::new();
    for w in own {
        match lines.last_mut() {
            Some(line) if middle(&w) - middle(&line[0]) < 0.6 * (line[0].bottom - line[0].top).max(4.0) => line.push(w),
            _ => lines.push(vec![w]),
        }
    }
    for line in lines.iter_mut() {
        line.sort_by(|a, b| a.left.total_cmp(&b.left));
    }
    lines
}

/// For each of `own` (lines as one reader has them, in order) the line of
/// `read` (another reader's, in the same order, some missing on either
/// side) that is the same line: the pairing, in order, in which the
/// paired lines are most alike.
fn pair_lines(own: &[String], read: &[String]) -> Vec<Option<usize>> {
    let (n, m) = (own.len(), read.len());
    let score: Vec<Vec<f32>> = own.iter().map(|a| read.iter().map(|b| alike(a, b) - 0.4).collect()).collect();
    let mut best = vec![vec![0.0f32; m + 1]; n + 1];
    for i in 1..=n {
        for j in 1..=m {
            best[i][j] = best[i - 1][j].max(best[i][j - 1]).max(best[i - 1][j - 1] + score[i - 1][j - 1]);
        }
    }
    let mut out = vec![None; n];
    let (mut i, mut j) = (n, m);
    while i > 0 && j > 0 {
        if best[i][j] == best[i - 1][j] {
            i -= 1;
        } else if best[i][j] == best[i][j - 1] {
            j -= 1;
        } else {
            out[i - 1] = Some(j - 1);
            i -= 1;
            j -= 1;
        }
    }
    out
}

/// A page of an index, read from where its lines stand: marker gives
/// such a page as a table, row by row across its columns, and an entry
/// that is set in under another, or goes on in a second line, looks like
/// any other. `lines`: the page's words in lines (see [`index_lines`]).
///
/// A line is cut where a wide gap parts its words: the pieces are the
/// lines of the columns. The places where many pieces begin show the
/// columns (those far apart) and, within a column, how deep a line is
/// set in. The deepest step, if it is much deeper than the first, is that
/// of a line that goes on from the one before; where there is but one
/// step, such a line follows a comma or a hyphen, or begins with a page
/// number, and any other line set in is an entry under the one above.
/// The text of a line is marker's where it has the line (it reads
/// better): the cells of its table column by column, in order, paired
/// with the lines found here; else the words as they were seen, mended
/// by marker's.
fn lay_index(page: &PageRead, lines: &[Vec<Word>]) -> Option<Laid> {
    let table = |b: &Raw| matches!(b.kind.as_str(), "Table" | "TableOfContents" | "Form");
    let mut body: Vec<&Raw> = page.blocks.iter().filter(|b| !matches!(b.kind.as_str(), "PageHeader" | "PageFooter" | "SectionHeader" | "Picture" | "Figure") && b.bottom > 0.06 * page.height).collect();
    // (a table down half the page and more is the index: a line of text
    // under it, the publisher's at the foot of the page, is not)
    if body.iter().filter(|b| table(b)).map(|b| b.bottom - b.top).sum::<f32>() >= 0.5 * page.height {
        body.retain(|b| table(b));
    }
    if body.is_empty() {
        return None;
    }
    let (top, bottom) = (body.iter().map(|b| b.top).fold(f32::MAX, f32::min) - 3.0, body.iter().map(|b| b.bottom).fold(0.0, f32::max) + 5.0);
    // the pieces: (where it begins, how high it stands, its words, how
    // wide a letter of it is)
    let mut pieces: Vec<(f32, f32, String, f32)> = Vec::new();
    for line in lines {
        let mut run: Vec<&Word> = Vec::new();
        let mut flush = |run: &mut Vec<&Word>| {
            if let Some(first) = run.first() {
                let text = run.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
                let letter = (run[run.len() - 1].right - first.left) / text.chars().count().max(1) as f32;
                pieces.push((first.left, (first.top + first.bottom) / 2.0, text, letter));
            }
            run.clear();
        };
        for w in line.iter().filter(|w| (top..=bottom).contains(&((w.top + w.bottom) / 2.0)) && w.text.chars().any(char::is_alphanumeric)) {
            if run.last().is_some_and(|p| w.left - p.right > 14.0) {
                flush(&mut run);
            }
            run.push(w);
        }
        flush(&mut run);
    }
    if pieces.len() < 12 {
        return None;
    }
    // where pieces begin: places three of them or more share
    let mut starts: Vec<f32> = pieces.iter().map(|p| p.0).collect();
    starts.sort_by(f32::total_cmp);
    let mut groups: Vec<Vec<f32>> = Vec::new();
    for s in starts {
        match groups.last_mut() {
            Some(g) if s - g[g.len() - 1] <= 3.5 => g.push(s),
            _ => groups.push(vec![s]),
        }
    }
    let places: Vec<(f32, usize)> = groups.iter().filter(|g| g.len() >= 3).map(|g| (g.iter().sum::<f32>() / g.len() as f32, g.len())).collect();
    // the columns: a place far to the right of the one before begins one
    let mut cols: Vec<Vec<(f32, usize)>> = Vec::new();
    for p in places {
        match cols.last_mut() {
            Some(c) if p.0 - c[c.len() - 1].0 <= 60.0 => c.push(p),
            _ => cols.push(vec![p]),
        }
    }
    cols.retain(|c| c.iter().map(|p| p.1).sum::<usize>() >= 6);
    if cols.len() < 2 {
        return None;
    }
    // (a column with one entry or two, all else set in under them: the
    // column begins where those begin. And the columns of a page stand
    // evenly apart: a middle one that would begin a step late, with no
    // entry at all, begins where the others say.)
    for k in 0..cols.len() {
        let (first, after) = (cols[k][0].0, if k > 0 { cols[k - 1][cols[k - 1].len() - 1].0 + 40.0 } else { f32::MIN });
        let lone: Vec<f32> = pieces.iter().map(|p| p.0).filter(|x| *x < first - 5.0 && *x > first - 30.0 && *x > after).collect();
        if !lone.is_empty() {
            cols[k].insert(0, (lone.iter().sum::<f32>() / lone.len() as f32, lone.len()));
        }
    }
    for k in 1..cols.len().saturating_sub(1) {
        let even = cols[0][0].0 + (cols[cols.len() - 1][0].0 - cols[0][0].0) * k as f32 / (cols.len() - 1) as f32;
        if cols[k][0].0 - even > 4.0 && cols[k][0].0 - even < 30.0 {
            cols[k].insert(0, (even, 0));
        }
    }
    // how deep lines are set in, on this page: the steps (a place few
    // lines share is none: a smudge at the edge of a scan moves a line)
    let mut offsets: Vec<f32> = cols.iter().flat_map(|c| c.iter().skip(1).filter(|p| p.1 >= 4).map(|p| p.0 - c[0].0)).filter(|o| *o > 4.0).collect();
    offsets.sort_by(f32::total_cmp);
    let mut steps: Vec<Vec<f32>> = Vec::new();
    for o in offsets {
        match steps.last_mut() {
            Some(g) if o - g[0] <= 6.5 => g.push(o),
            _ => steps.push(vec![o]),
        }
    }
    let steps: Vec<f32> = steps.iter().map(|g| g.iter().sum::<f32>() / g.len() as f32).collect();
    let goes_on_at = (steps.len() >= 2 && steps[steps.len() - 1] >= 2.5 * steps[0]).then_some(steps.len());
    if std::env::var_os("PDF2MD_SCANDEBUG").is_some() {
        eprintln!("INDEX page {} columns {:?} steps {steps:?} goes on at {goes_on_at:?}", page.number, cols);
    }
    // marker's reading: the cells of its table, column by column
    let tables: Vec<&&Raw> = body.iter().filter(|b| matches!(b.kind.as_str(), "Table" | "TableOfContents" | "Form")).collect();
    let mut read: Vec<Vec<String>> = vec![Vec::new(); cols.len()];
    let mut pool: Vec<String> = Vec::new();
    for b in &tables {
        let rows: Vec<Vec<String>> = b
            .html
            .split("<tr")
            .skip(1)
            .map(|row| {
                let row = row.split("</tr>").next().unwrap_or("");
                row.split("<td").flat_map(|p| p.split("<th")).skip(1).filter_map(|cell| cell.split_once('>')).map(|(_, rest)| plain(&all_inline(rest.split("</td>").next().unwrap_or("").split("</th>").next().unwrap_or(""))).trim().to_string()).collect()
            })
            .collect();
        let even = rows.iter().filter(|r| r.len() == cols.len()).count() * 10 >= rows.len() * 9;
        for row in rows {
            for (c, cell) in row.into_iter().enumerate().filter(|(_, cell)| !cell.is_empty()) {
                if even && tables.len() == 1 && c < cols.len() {
                    read[c].push(cell);
                } else {
                    pool.push(cell);
                }
            }
        }
    }
    for b in body.iter().filter(|b| !matches!(b.kind.as_str(), "Table" | "TableOfContents" | "Form")) {
        pool.extend(if b.text.len() >= 2 { b.text.clone() } else { vec![plain(&all_inline(&b.html))] });
    }
    let known = Known::of(&read.iter().flatten().chain(&pool).cloned().collect::<Vec<_>>());
    let mut entries: Vec<Vec<(usize, Vec<Inline>)>> = Vec::new();
    for (ci, c) in cols.iter().enumerate() {
        let (edge, right) = (c[0].0, cols.get(ci + 1).map_or(f32::MAX, |n| n[0].0 - 6.0));
        let mut mine: Vec<&(f32, f32, String, f32)> = pieces.iter().filter(|p| p.0 >= edge - 6.0 && p.0 < right).collect();
        mine.sort_by(|a, b| a.1.total_cmp(&b.1));
        let own: Vec<String> = mine.iter().map(|p| p.2.clone()).collect();
        let paired = pair_lines(&own, &read[ci]);
        // (level, the lines of the entry: the first, and those that go on)
        let mut column: Vec<(usize, Vec<(bool, String)>)> = Vec::new();
        // (the end of a cell of marker's that is the next line too, which
        // marker read into the cell of the line above: that line's text)
        let mut carried: Option<String> = None;
        for (k, p) in mine.iter().enumerate() {
            // (a line is read once: what was seen at the height of a line
            // that marker has, beside it, is a piece of that line torn off
            // by a blot; and a letter or two alone are none)
            let torn = paired[k].is_none() && (0..mine.len()).any(|o| paired[o].is_some() && (mine[o].1 - p.1).abs() < 4.5);
            if torn || (paired[k].is_none() && p.2.chars().filter(|c| c.is_alphanumeric()).count() < 3) {
                continue;
            }
            let mut begins = p.0;
            let text = match (carried.take(), paired[k]) {
                (Some(rest), None) => rest,
                (_, Some(j)) => {
                    let cell = &read[ci][j];
                    // (seen without its first letters, lost in the shadow
                    // of the binding: it begins that much further left)
                    let head: String = p.2.chars().filter(|c| c.is_alphanumeric()).take(6).flat_map(char::to_lowercase).collect();
                    let flat: String = cell.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect();
                    if let Some(lost) = flat.find(&head).filter(|at| head.chars().count() >= 4 && *at > 0 && *at <= 4) {
                        begins -= lost as f32 * p.3;
                    }
                    // (two lines in one cell: the words at its end that
                    // are the next line, which has no cell of its own)
                    let next = mine.get(k + 1).filter(|_| paired.get(k + 1) == Some(&None)).map(|n| n.2.as_str());
                    let cut = next.and_then(|next| {
                        cell.char_indices().filter(|(_, c)| *c == ' ').map(|(at, _)| (alike(&cell[at..], next), at)).filter(|(score, at)| *score >= 0.7 && cell[..*at].chars().count() >= 4).max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, at)| at)
                    });
                    match cut {
                        Some(at) => {
                            carried = Some(cell[at..].trim().to_string());
                            cell[..at].trim().to_string()
                        }
                        // (marker's cell, unless it holds far more than this line)
                        None if cell.chars().count() <= 3 * p.2.chars().count() / 2 + 6 => cell.clone(),
                        None => known.mend(&p.2),
                    }
                }
                (None, None) => match pool.iter().enumerate().map(|(j, t)| (alike(t, &p.2), j)).max_by(|a, b| a.0.total_cmp(&b.0)) {
                    Some((score, j)) if score >= 0.72 => pool.swap_remove(j),
                    _ => known.mend(&p.2),
                },
            };
            let set_in = begins - edge;
            let level = if set_in <= steps.first().map_or(4.0, |s| (0.35 * s).max(4.0)) { 0 } else { 1 + (0..steps.len()).min_by(|a, b| (steps[*a] - set_in).abs().total_cmp(&(steps[*b] - set_in).abs())).unwrap_or(0) };
            let goes_on = level > 0
                && column.last().is_some_and(|(_, lines)| {
                    let before = lines[lines.len() - 1].1.trim_end();
                    goes_on_at == Some(level) || before.ends_with([',', '-', '–']) || text.starts_with(|ch: char| ch.is_ascii_digit())
                });
            match column.last_mut() {
                Some((_, lines)) if goes_on => lines.push((true, text)),
                _ => column.push((level.min(goes_on_at.map_or(usize::MAX, |g| g - 1)), vec![(false, text)])),
            }
        }
        entries.push(column.into_iter().flat_map(|(level, lines)| join_lines(&lines).into_iter().map(move |t| (level, t))).filter(|(_, t)| has_words(t)).collect());
    }
    // (an index: its entries have page numbers)
    let all = entries.iter().flatten().count();
    let numbered = entries.iter().flatten().filter(|(_, t)| plain(t).chars().any(|c| c.is_ascii_digit())).count();
    (all >= 10 && numbered * 5 >= all * 2).then_some(Laid { top, bottom, columns: vec![Vec::new(); entries.len()], entries })
}

/// The displayed equations read a second time, by the math recognizer
/// from a picture of each (cut from its page at 150 dots per inch), so
/// that the ones the two readers read differently are listed to check.
fn check_equations(path: &Path, scan: &mut Scan) {
    second_readings(path, scan);
    // Where the two readers differ in a symbol and the vote of three
    // readings goes against the page reader's, the symbol it goes for
    // (see `ocr::vote`). An equation corrected by hand stands as corrected.
    for b in scan.blks.iter_mut() {
        if let Block::Equation { latex, source: Some(k), .. } = &mut b.block {
            if crate::ocr::read_correction(k).is_none() {
                if let Some(voted) = crate::ocr::voted_reading(k) {
                    *latex = voted;
                }
                // (… and where a third reader, of another family, and an
                // earlier reading of the equation's picture show one
                // formula against the one written, that reading)
                if let Some(taken) = crate::ocr::taken_reading(k, latex) {
                    *latex = taken;
                }
                // (… set as the book sets its signs: see `ocr::house_style`)
                *latex = crate::ocr::house_style(latex);
            }
        }
    }
    // A formula marker did not finish (a matrix cut off in its third
    // row, a table of numbers without end), or wrote words into: the
    // second reading of it, if that one is whole.
    for b in scan.blks.iter_mut() {
        if let Block::Equation { latex, tag, source: Some(k), .. } = &mut b.block {
            if !whole(latex) && crate::ocr::read_correction(k).is_none() {
                if let Some(second) = crate::ocr::second_reading(k).filter(|s| whole(s)) {
                    // (the number the first reading wrote into a row stays
                    // the equation's, where the second has none)
                    let numbers = crate::equation_numbers(latex, None);
                    *latex = tame(&second);
                    if let ([n], None, true) = (&numbers[..], &tag, crate::equation_numbers(latex, None).is_empty()) {
                        *tag = Some(n.clone());
                    }
                }
            }
        }
    }
}

/// Is this LaTeX a whole formula: what it opens it closes, and there is
/// no "$" in it (a sentence the model ran on into)?
fn whole(latex: &str) -> bool {
    let plain = latex.replace("\\{", "").replace("\\}", "").replace("\\$", "");
    let count = |t: &str| plain.matches(t).count();
    count("{") == count("}") && count("\\begin{") == count("\\end{") && count("\\left") == count("\\right") && !plain.contains('$') && !plain.trim().is_empty()
}

/// In a formula set in rows, a bracket that grows with what it holds
/// (\left( … \right)) must close in the cell it opens in, or the formula
/// does not render: where one does not, the brackets of that cell are
/// plain ones.
fn tame(latex: &str) -> String {
    if !latex.contains("\\\\") && !latex.contains('&') {
        return latex.to_string();
    }
    let mut out = String::with_capacity(latex.len());
    let mut rest = latex;
    // (cell after cell: up to the next "&" or "\\")
    loop {
        let end = [rest.find('&'), rest.find("\\\\")].into_iter().flatten().min();
        let cell = &rest[..end.unwrap_or(rest.len())];
        if cell.matches("\\left").count() != cell.matches("\\right").count() {
            // ("\left." and "\right." are nothing at all)
            out.push_str(&cell.replace("\\left.", "").replace("\\right.", "").replace("\\left", "").replace("\\right", ""));
        } else {
            out.push_str(cell);
        }
        let Some(end) = end else { break };
        let mark = if rest[end..].starts_with('&') { 1 } else { 2 };
        out.push_str(&rest[end..end + mark]);
        rest = &rest[end + mark..];
    }
    out
}

/// The displayed equations read a second time (see [`check_equations`]).
fn second_readings(path: &Path, scan: &Scan) {
    // (key -> the LaTeX the book gets)
    let latex: std::collections::HashMap<&str, &str> =
        scan.blks.iter().filter_map(|b| if let Block::Equation { latex, source: Some(k), .. } = &b.block { Some((k.as_str(), latex.as_str())) } else { None }).collect();
    let cut = |page: u32, area: &Figure| -> Option<Vec<u8>> {
        let k = 150.0 / 72.0;
        let arg = |v: f32| ((v * k).round() as i64).max(0).to_string();
        let page = page.to_string();
        // (a little room around it: marker's boxes are tight)
        let out = Command::new("pdftoppm")
            .args(["-f", &page, "-l", &page, "-r", "150", "-png", "-x", &arg(area.left - 4.0), "-y", &arg(area.top - 3.0), "-W", &arg(area.right - area.left + 8.0), "-H", &arg(area.bottom - area.top + 6.0)])
            .arg(path)
            .output()
            .ok()?;
        (out.status.success() && !out.stdout.is_empty()).then_some(out.stdout)
    };
    let todo: Vec<&(String, u32, Figure)> = scan.equations.iter().filter(|e| latex.contains_key(e.0.as_str())).collect();
    // cut out on all processors
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done: std::sync::Mutex<Vec<(String, String, Vec<u8>)>> = Default::default();
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()).min(todo.len().max(1)) {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((key, page, area)) = todo.get(i) else { break };
                if let Some(png) = cut(*page, area) {
                    done.lock().unwrap_or_else(|e| e.into_inner()).push((key.clone(), latex[key.as_str()].to_string(), png));
                }
            });
        }
    });
    let mut equations = done.into_inner().unwrap_or_default();
    equations.sort_by(|a, b| a.0.cmp(&b.0));
    crate::ocr::second_readings(&equations);
}

/// The footnotes of each page whose mark is not in the page's text: their
/// labels ("1", "3").
fn unmarked(page: &PageRead) -> Vec<String> {
    let mut raised: Vec<String> = Vec::new();
    for b in page.blocks.iter().filter(|b| b.kind != "Footnote" && b.kind != "PageHeader" && b.kind != "PageFooter") {
        raised.extend(all_inline(&b.html).into_iter().filter_map(|i| if let Inline::Sup(t) = i { Some(t) } else { None }));
    }
    let mut out = Vec::new();
    for b in page.blocks.iter().filter(|b| b.kind == "Footnote") {
        if let Some((label, _)) = footnote(&b.html) {
            if label.chars().all(|c| c.is_ascii_digit()) && !raised.contains(&label) && !out.contains(&label) {
                out.push(label);
            }
        }
    }
    out
}

/// A footnote's mark that marker read, but not as a raised number: the
/// number of a note of this page (or of the page before or after) that
/// has no mark,
///
/// * as a formula that is nothing but an exponent, `^{20}`;
/// * as the exponent of words read as a formula, `Pauli\ equation^{67}`
///   (the words are the text's, in italics);
/// * as a plain number of two figures right behind a word, "by Becquerel
///   14 in 1896", if the page has that number so only once.
///
/// It is made the raised number it is.
fn marks_in_text(pages: &mut [PageRead]) {
    let missing: Vec<Vec<String>> = pages.iter().map(unmarked).collect();
    let body = |b: &Raw| !matches!(b.kind.as_str(), "Footnote" | "PageHeader" | "PageFooter" | "Equation" | "Table" | "TableOfContents" | "Form" | "Picture" | "Figure" | "Code");
    const OPEN: &str = "<math display=\"inline\">";
    for (i, labels) in missing.iter().enumerate() {
        'label: for label in labels {
            let around = [Some(i), i.checked_sub(1), (i + 1 < pages.len()).then_some(i + 1)];
            // a formula that is the mark, or ends in it behind words
            for p in around.iter().flatten() {
                for b in pages[*p].blocks.iter_mut().filter(|b| body(b)) {
                    for end in [format!("^{{{label}}}</math>"), format!("^{label}</math>")] {
                        let Some(at) = b.html.find(&end) else { continue };
                        let Some(from) = b.html[..at].rfind(OPEN) else { continue };
                        let base = b.html[from + OPEN.len()..at].trim().trim_end_matches("{}").trim().to_string();
                        let words = !base.is_empty() && base.chars().all(|c| c.is_alphabetic() || c == '\\' || c == ' ') && base.chars().filter(|c| c.is_alphabetic()).count() >= 4 && !base.contains("\\\\");
                        if !(base.is_empty() || words) {
                            continue;
                        }
                        let text = base.replace("\\ ", " ").replace('\\', " ");
                        let written = if base.is_empty() { format!("<sup>{label}</sup>") } else { format!("<i>{}</i><sup>{label}</sup>", text.split_whitespace().collect::<Vec<_>>().join(" ")) };
                        b.html.replace_range(from..at + end.len(), &written);
                        continue 'label;
                    }
                }
            }
            // a plain number behind a word, once on the page
            if label.len() != 2 {
                continue;
            }
            for p in around.iter().flatten() {
                let mut places: Vec<(usize, usize)> = Vec::new();
                let mut elsewhere = 0;
                for (k, b) in pages[*p].blocks.iter().enumerate().filter(|(_, b)| body(b)) {
                    let h = &b.html;
                    for (at, _) in h.match_indices(label.as_str()) {
                        let before = &h[..at];
                        let after = &h[at + label.len()..];
                        if before.ends_with(|c: char| c.is_ascii_digit() || c == '.' || c == ',') || after.starts_with(|c: char| c.is_ascii_digit()) {
                            continue;
                        }
                        // (not in a formula or a tag)
                        if before.rfind("<math").is_some_and(|m| !before[m..].contains("</math>")) || before.rfind('<').is_some_and(|m| !before[m..].contains('>')) {
                            continue;
                        }
                        let word: String = before.trim_end_matches(' ').chars().rev().skip_while(|c| ".,;:)”\"'".contains(*c)).take_while(|c| c.is_alphabetic()).collect();
                        let spaced = before.len() - before.trim_end_matches(' ').len() <= 1;
                        let ends = after.is_empty() || after.starts_with([' ', '.', ',', ';', ':', ')', '<']);
                        let word: String = word.chars().rev().collect::<String>().to_lowercase();
                        // (not what a number follows in a sentence: "Chapter 12", "about 15")
                        let counted = ["page", "pages", "chapter", "chapters", "section", "sections", "figure", "figures", "table", "tables", "problem", "problems", "example", "examples", "equation", "equations", "appendix", "least", "most", "about", "than", "over", "under", "nearly", "only", "with", "from", "into", "between", "volume", "number", "order", "step", "case", "rule", "level", "state", "when", "that", "this", "these", "those", "have", "some", "were", "been", "each", "there", "their", "what", "which", "where", "while", "after", "before", "until", "around", "almost", "roughly", "exactly", "another", "other", "first", "last", "next", "took", "takes", "needs", "need", "gives", "contains", "has", "had", "are", "was", "the", "and", "for", "all"].contains(&word.as_str());
                        if spaced && ends && word.chars().count() >= 4 && !counted {
                            places.push((k, at));
                        } else {
                            elsewhere += 1;
                        }
                    }
                }
                if let ([(k, at)], 0) = (places.as_slice(), elsewhere) {
                    let h = &mut pages[*p].blocks[*k].html;
                    let from = h[..*at].trim_end_matches(' ').len();
                    h.replace_range(from..*at + label.len(), &format!("<sup>{label}</sup>"));
                    continue 'label;
                }
            }
        }
    }
}

/// The small raised number that points to a footnote is often not read
/// by marker. Where a page has a footnote without its mark in the text,
/// the mark is looked for on the picture of the page, and of the page
/// before and the page after (`scan_marks.py`: a small piece of ink set
/// high, right behind a word, that reads as the note's number), and put
/// into the text behind the word it follows there.
fn find_marks(path: &Path, dir: &Path, py: &Path, pages: &mut [PageRead]) {
    let missing: Vec<Vec<String>> = pages.iter().map(unmarked).collect();
    if missing.iter().all(Vec::is_empty) {
        return;
    }
    // where a page's footnotes begin: no mark is looked for below
    let limit = |p: &PageRead| p.blocks.iter().filter(|b| b.kind == "Footnote").map(|b| b.top).fold(0.0f32, |a, t| if a == 0.0 { t } else { a.min(t) });
    // what to look for on which page: its own unmarked notes, and those of
    // the pages beside it
    let mut wanted: Vec<Vec<String>> = vec![Vec::new(); pages.len()];
    for (i, labels) in missing.iter().enumerate() {
        let (from, to) = (i.saturating_sub(1), (i + 2).min(pages.len()));
        for of_page in &mut wanted[from..to] {
            for l in labels {
                if !of_page.contains(l) {
                    of_page.push(l.clone());
                }
            }
        }
    }
    let file = |n: u32| dir.join(format!("m{n:04}.txt"));
    let head = |i: usize| {
        let mut labels = wanted[i].clone();
        labels.sort();
        // ("want3": looked at by the third way of looking, see `scan_marks.py`)
        format!("want3\t{}\t{:.0}", labels.join(","), limit(&pages[i]))
    };
    // (looked at before, for the same marks: kept)
    let todo: Vec<usize> = (0..pages.len()).filter(|i| !wanted[*i].is_empty() && std::fs::read_to_string(file(pages[*i].number)).ok().and_then(|t| t.lines().next().map(str::to_string)) != Some(head(*i))).collect();
    if !todo.is_empty() {
        let script = dir.join("scan_marks.py");
        if crate::ocr::put_script(&script, MARKS_SCRIPT).is_err() {
            return;
        }
        eprintln!("Looking for the marks of footnotes on {} pages…", todo.len());
        progress::report(Step::Marks, 0, todo.len());
        let requests: String = todo.iter().map(|i| format!("{}\n", head(*i).replacen("want3", &pages[*i].number.to_string(), 1))).collect();
        let child = Command::new(py).arg(&script).arg(path).arg(dir).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::piped()).spawn();
        let Ok(mut child) = child else { return };
        if let Some(mut pipe) = child.stdin.take() {
            use std::io::Write;
            let _ = pipe.write_all(requests.as_bytes());
        }
        if let Some(pipe) = child.stderr.take() {
            use std::io::BufRead;
            for line in std::io::BufReader::new(pipe).lines().map_while(Result::ok) {
                if let Some((done, total)) = line.trim().strip_prefix("marks ").and_then(|c| c.split_once('/')).and_then(|(d, t)| Some((d.parse::<usize>().ok()?, t.parse::<usize>().ok()?))) {
                    progress::report(Step::Marks, done.min(total.saturating_sub(1)), total);
                }
            }
        }
        let _ = child.wait();
        progress::report(Step::Marks, todo.len(), todo.len());
    }
    // the marks found on each page: label, and the words up to the one it follows
    let found: Vec<Vec<(String, Vec<String>)>> = (0..pages.len())
        .map(|i| {
            let text = std::fs::read_to_string(file(pages[i].number)).unwrap_or_default();
            text.lines()
                .filter_map(|l| {
                    let mut f = l.split('\t');
                    (f.next() == Some("mark")).then(|| Some((f.next()?.to_string(), f.next()?.split_whitespace().map(str::to_string).collect())))?
                })
                .collect()
        })
        .collect();
    let mut placed = 0;
    for (i, labels) in missing.iter().enumerate() {
        for label in labels {
            // on the note's own page first, then the page before, the page after
            // (not a page that has a note of that number itself: its mark is that note's)
            let own = |j: usize| pages[j].blocks.iter().any(|b| b.kind == "Footnote" && footnote(&b.html).is_some_and(|(l, _)| &l == label));
            let mut tries = vec![i];
            if i > 0 && !own(i - 1) {
                tries.push(i - 1);
            }
            if i + 1 < pages.len() && !own(i + 1) {
                tries.push(i + 1);
            }
            let before = placed;
            'pages: for j in tries {
                for (l, words) in &found[j] {
                    if l == label && place_mark(&mut pages[j], words, label) {
                        placed += 1;
                        break 'pages;
                    }
                }
            }
            if placed == before && std::env::var_os("PDF2MD_MARKDEBUG").is_some() {
                eprintln!("MARK p{} {label} not placed", pages[i].number);
            }
        }
    }
    let unmarked: usize = missing.iter().map(Vec::len).sum();
    eprintln!("  {placed} of {unmarked} footnote marks that the page reader missed were found on the pages' pictures");
}

/// The words of a block's html that stand outside tags and formulas, each
/// with the place right behind it and the punctuation that follows it.
fn text_words(html: &str) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    let b = html.as_bytes();
    let mut i = 0;
    let mut word = String::new();
    while i < html.len() {
        if b[i] == b'<' {
            if !word.is_empty() {
                out.push((std::mem::take(&mut word), i));
            }
            // (a formula: skipped whole)
            let end = if html[i..].starts_with("<math") { html[i..].find("</math>").map(|e| i + e + 7) } else { html[i..].find('>').map(|e| i + e + 1) };
            i = end.unwrap_or(html.len());
            continue;
        }
        let c = html[i..].chars().next().unwrap();
        // (a character written by its name, "&quot;": no word)
        let named = if c == '&' { html[i..].find(';').filter(|e| *e <= 8 && html[i + 1..i + e].chars().all(|c| c.is_ascii_alphanumeric() || c == '#')) } else { None };
        if c.is_alphanumeric() {
            word.extend(c.to_lowercase());
        } else if !word.is_empty() {
            out.push((std::mem::take(&mut word), i));
        }
        i += named.map_or(c.len_utf8(), |e| e + 1);
    }
    if !word.is_empty() {
        out.push((word, html.len()));
    }
    // behind the punctuation that closes the word (a mark stands behind the full stop)
    for (_, at) in out.iter_mut() {
        while html[*at..].starts_with(['.', ',', ';', ':', '!', '?', ')', '"', '”', '’', '\'']) {
            *at += html[*at..].chars().next().map_or(1, char::len_utf8);
        }
    }
    out
}

/// Put the mark of footnote `label` into the text of the page behind the
/// word it follows: the last of `words` (what Tesseract read there; the
/// words before it tell which one, where the word comes more than once:
/// as many of them as it takes, and as the text has there, Tesseract
/// misreading the odd one). Only if that place is the only one; says
/// whether it did.
fn place_mark(page: &mut PageRead, words: &[String], label: &str) -> bool {
    let norm = |w: &str| w.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    // the words as `text_words` cuts them ("I.10.4)" is three); a word cut
    // in two at the end of a line ("veni-", "son") is one in the text
    let mut joined: Vec<String> = Vec::new();
    for w in words {
        match joined.last_mut() {
            Some(last) if last.ends_with('-') && last.len() > 1 => {
                last.pop();
                last.push_str(w);
            }
            _ => joined.push(w.clone()),
        }
    }
    let cut = |ws: &[String]| -> Vec<String> { ws.iter().flat_map(|w| w.split(|c: char| !c.is_alphanumeric()).map(norm).collect::<Vec<_>>()).filter(|w| !w.is_empty()).collect() };
    let texty = |b: &Raw| is_text(b) || b.kind == "Equation";
    // (block, place) of each place where the last `depth` of `wanted` stand
    let fits = |wanted: &[String], depth: usize| -> Vec<(usize, usize)> {
        let tail = &wanted[wanted.len() - depth..];
        let mut out = Vec::new();
        for (k, b) in page.blocks.iter().enumerate().filter(|(_, b)| texty(b)) {
            let ws = text_words(&b.html);
            for n in (depth - 1)..ws.len() {
                if ws[n + 1 - depth..=n].iter().map(|w| &w.0).eq(tail.iter()) {
                    out.push((k, ws[n].1));
                }
            }
        }
        out
    };
    // with all the words before it, then with fewer, down to the word
    // alone (and if the words with the cut one joined stand nowhere, as
    // they are: the word may be written with its hyphen)
    let mut places = Vec::new();
    for wanted in [cut(&joined), cut(words)] {
        places = (1..=wanted.len()).rev().map(|d| fits(&wanted, d)).find(|p| !p.is_empty()).unwrap_or_default();
        if std::env::var_os("PDF2MD_MARKDEBUG").is_some() {
            eprintln!("MARK p{} {label} {} places for {wanted:?}", page.number, places.len());
        }
        if !places.is_empty() {
            break;
        }
    }
    let [(k, at)] = places[..] else { return false };
    // The marks of a page rise from one to the next: a mark that would
    // stand before a lower one, or behind a higher one, is no mark (an
    // exponent that reads as the number looked for).
    if let Ok(mine) = label.parse::<u32>() {
        for (j, b) in page.blocks.iter().enumerate().filter(|(_, b)| texty(b) && b.kind != "Footnote") {
            let mut from = 0;
            while let Some(open) = b.html[from..].find("<sup>").map(|o| from + o) {
                from = open + 5;
                let Some(other) = b.html[from..].split("</sup>").next().and_then(|n| n.parse::<u32>().ok()) else { continue };
                let behind_me = (j, open) >= (k, at);
                if (behind_me && other < mine) || (!behind_me && other > mine) {
                    return false;
                }
            }
        }
    }
    page.blocks[k].html.insert_str(at, &format!("<sup>{label}</sup>"));
    true
}

/// A page, or a piece of one (left, top, right, bottom in points), as the
/// shades of its dots from 0 (black) to 255 (white), at `dpi` dots per
/// inch.
fn shades(path: &Path, page: u32, area: Option<(f32, f32, f32, f32)>, dpi: u32) -> Option<Vec<u8>> {
    let page = page.to_string();
    let mut cmd = Command::new("pdftoppm");
    cmd.args(["-f", &page, "-l", &page, "-r", &dpi.to_string(), "-gray"]);
    if let Some((left, top, right, bottom)) = area {
        let k = dpi as f32 / 72.0;
        let arg = |v: f32| ((v * k).round() as i64).max(0).to_string();
        cmd.args(["-x", &arg(left), "-y", &arg(top), "-W", &arg(right - left), "-H", &arg(bottom - top)]);
    }
    let out = cmd.arg(path).output().ok()?;
    pgm(&out.stdout).map(<[u8]>::to_vec)
}

/// The dots of a picture as `pdftoppm -gray` writes it ("P5", how wide,
/// how high, "255", then a byte for each dot).
fn pgm(data: &[u8]) -> Option<&[u8]> {
    let mut at = 0;
    let mut field = || -> Option<&str> {
        let start = at + data.get(at..)?.iter().position(|c| !c.is_ascii_whitespace())?;
        let end = start + data[start..].iter().position(u8::is_ascii_whitespace)?;
        at = end;
        std::str::from_utf8(&data[start..end]).ok()
    };
    if field()? != "P5" {
        return None;
    }
    let (wide, high): (usize, usize) = (field()?.parse().ok()?, field()?.parse().ok()?);
    if field()? != "255" {
        return None;
    }
    data.get(at + 1..at + 1 + wide * high).filter(|dots| !dots.is_empty())
}

/// A whole page as [`shades`] gives it, with how many dots wide and high.
fn page_dots(path: &Path, page: u32, dpi: u32) -> Option<(usize, usize, Vec<u8>)> {
    let page = page.to_string();
    let out = Command::new("pdftoppm").args(["-f", &page, "-l", &page, "-r", &dpi.to_string(), "-gray"]).arg(path).output().ok()?;
    let dots = pgm(&out.stdout)?;
    let mut fields = out.stdout.split(u8::is_ascii_whitespace).filter(|f| !f.is_empty()).skip(1);
    let mut number = || std::str::from_utf8(fields.next()?).ok()?.parse::<usize>().ok();
    let (wide, high) = (number()?, number()?);
    (wide * high == dots.len()).then(|| (wide, high, dots.to_vec()))
}

/// The dark dots of a page: its ink.
struct Ink {
    wide: usize,
    high: usize,
    dark: Vec<bool>,
}

impl Ink {
    fn of(wide: usize, high: usize, dots: &[u8]) -> Ink {
        let limit = 0.65 * f32::from(paper(dots));
        Ink { wide, high, dark: dots.iter().map(|d| f32::from(*d) < limit).collect() }
    }

    fn at(&self, x: usize, y: i64) -> bool {
        y >= 0 && (y as usize) < self.high && x < self.wide && self.dark[y as usize * self.wide + x]
    }

    /// A thin line drawn from left to right in the rows `top..bottom`,
    /// beginning between `from` and `start`: the dots from where to where
    /// it reaches, the longest such. Thin: there is ink along it within
    /// two rows (a scan's pages lie a little askew), and next to none
    /// `clear` rows above it and under it — a line of letters has ink
    /// there, and the gaps between its words besides.
    fn rule(&self, top: usize, bottom: usize, from: usize, start: usize, to: usize, clear: i64) -> Option<(usize, usize)> {
        let mut best: Option<(usize, usize)> = None;
        for y in top..bottom.min(self.high) {
            let y = y as i64;
            let on = |x: usize| (-2..=2).any(|d| self.at(x, y + d));
            let mut x = from;
            while x < start.min(to) {
                if !on(x) {
                    x += 1;
                    continue;
                }
                // (a gap of a dot or two is a flaw of the scan)
                let mut end = x;
                while end + 1 < to && (on(end + 1) || on(end + 2) || on(end + 3)) {
                    end += 1;
                }
                let beside = (x..=end).filter(|c| self.at(*c, y - clear) || self.at(*c, y - clear - 1) || self.at(*c, y + clear) || self.at(*c, y + clear + 1)).count();
                if 8 * beside <= end - x && best.is_none_or(|(a, b)| end - x > b - a) {
                    best = Some((x, end));
                }
                x = end + 1;
            }
        }
        best
    }

    /// Where the lines of a block of text begin, in points: its first
    /// line, its second (if it has one), and the first word after the
    /// label at the head of the first — the ink after the first gap of
    /// three points in it.
    fn label_lines(&self, b: &Raw, dpi: u32) -> Option<(f32, Option<f32>, Option<f32>)> {
        let k = dpi as f32 / 72.0;
        let dot = |v: f32| (v * k).round().max(0.0) as usize;
        let pt = |d: usize| d as f32 / k;
        let (left, right, top, bottom) = (dot(b.left - 3.0), dot(b.right + 3.0).min(self.wide), dot(b.top - 1.0), dot(b.bottom + 2.0).min(self.high));
        if right <= left || bottom <= top {
            return None;
        }
        let count = |y: usize| (left..right).filter(|x| self.dark[y * self.wide + x]).count();
        let edge = (top..bottom).find(|y| count(*y) >= 3)?;
        let deep = dot(11.0);
        let to = (edge + deep + 1).min(bottom);
        let most = (edge..to).map(count).max()?;
        let body: Vec<usize> = (edge..to).filter(|y| 10 * count(*y) >= 4 * most).collect();
        let (start, _) = self.reach(left, right, &body)?;
        // (the words after the label: past a gap as wide as the room after
        // a label, three points at least — wider than between its letters)
        let gap = dot(3.0).max(2);
        let dark = |x: usize| body.iter().any(|y| self.dark[*y * self.wide + x]);
        let mut x = start;
        let mut empty = 0;
        let mut words = None;
        while x < right {
            if dark(x) {
                if empty >= gap {
                    words = Some(pt(x));
                    break;
                }
                empty = 0;
            } else {
                empty += 1;
            }
            x += 1;
        }
        // (the second line: the next rows with ink under the first)
        // (past the tails of the first line's letters: a row with next to
        // no ink)
        let clear = (to.saturating_sub(deep / 3)..bottom).find(|y| 10 * count(*y) <= most);
        let below = clear.and_then(|c| (c..bottom).find(|y| count(*y) >= 3));
        let second = below.and_then(|e| {
            let to = (e + deep + 1).min(bottom);
            let most = (e..to).map(count).max()?;
            let rows: Vec<usize> = (e..to).filter(|y| 10 * count(*y) >= 4 * most).collect();
            self.reach(left, right, &rows).map(|r| pt(r.0))
        });
        Some((pt(start), second, words))
    }

    /// From where to where the ink reaches in these rows of a piece of the
    /// page, in dots (a speck is no ink).
    fn reach(&self, left: usize, right: usize, rows: &[usize]) -> Option<(usize, usize)> {
        let right = right.min(self.wide);
        let dark = |x: usize| rows.iter().filter(|y| self.dark[**y * self.wide + x]).count();
        let solid = |x: &usize| dark(*x) > 0 && (x.saturating_sub(2).max(left)..(x + 3).min(right)).map(dark).sum::<usize>() >= 3;
        Some(((left..right).find(solid)?, (left..right).rev().find(solid)?))
    }

    /// The last line of text in this piece of the page (or the first):
    /// from where to where it reaches, and the rows of the piece that lie
    /// beyond it, where its other lines are. The line is looked for
    /// `deep` rows from the lowest row with ink (the highest): its rows
    /// are those with most of the ink there, the bodies of its letters —
    /// the tails of the line above it and the indices of a formula have
    /// little.
    fn line(&self, left: usize, top: usize, right: usize, bottom: usize, last: bool, deep: usize) -> Option<((usize, usize), Vec<usize>)> {
        let (right, bottom) = (right.min(self.wide), bottom.min(self.high));
        if right <= left || bottom <= top {
            return None;
        }
        let count = |y: usize| (left..right).filter(|x| self.dark[y * self.wide + x]).count();
        let edge = if last { (top..bottom).rev().find(|y| count(*y) >= 3)? } else { (top..bottom).find(|y| count(*y) >= 3)? };
        let (from, to) = if last { (edge.saturating_sub(deep).max(top), edge + 1) } else { (edge, (edge + deep + 1).min(bottom)) };
        let most = (from..to).map(count).max()?;
        let body: Vec<usize> = (from..to).filter(|y| 10 * count(*y) >= 4 * most).collect();
        let others: Vec<usize> = if last { (top..from).collect() } else { (to..bottom).collect() };
        Some((self.reach(left, right, &body)?, others))
    }

    /// How far the lines of the text in this piece of the page are from
    /// one another, in dots: the distance by which the rows of the piece
    /// are most like the rows that far below them (between `least` and
    /// `most`). None: not two lines, or nothing regular.
    fn pitch(&self, left: usize, top: usize, right: usize, bottom: usize, least: usize, most: usize) -> Option<f32> {
        let (right, bottom) = (right.min(self.wide), bottom.min(self.high));
        if right <= left || bottom <= top {
            return None;
        }
        let rows: Vec<f32> = (top..bottom).map(|y| (left..right).filter(|x| self.dark[y * self.wide + x]).count() as f32).collect();
        let mean = rows.iter().sum::<f32>() / rows.len() as f32;
        let rows: Vec<f32> = rows.iter().map(|r| r - mean).collect();
        let like = |lag: usize| rows.iter().zip(&rows[lag..]).map(|(a, b)| a * b).sum::<f32>() / (rows.len() - lag) as f32;
        let own = like(0);
        // (two lines at least: the piece is half as high again as the distance)
        let lags: Vec<(usize, f32)> = (least..=most).filter(|lag| 2 * rows.len() >= 3 * lag).map(|lag| (lag, like(lag))).collect();
        let best = lags.iter().map(|l| l.1).fold(f32::MIN, f32::max);
        if own <= 0.0 || best < 0.3 * own {
            return None;
        }
        // (the first such distance: twice as far the rows are alike again)
        let (lag, _) = lags.iter().copied().find(|l| l.1 >= 0.9 * best)?;
        // (between the dots: where the hill of likeness has its top)
        let (before, at, after) = (like(lag - 1), like(lag), like(lag + 1).min(like(lag)));
        let bend = before - 2.0 * at + after;
        let shift = if bend < 0.0 && lag + 1 < rows.len() { (0.5 * (before - after) / bend).clamp(-0.5, 0.5) } else { 0.0 };
        Some(lag as f32 + shift)
    }
}

/// The paragraph a page's text ends with, if it ends with one: its last
/// block but for footnotes and the lines of its head and foot.
fn closing_text(page: &PageRead) -> Option<&Raw> {
    page.blocks.iter().rev().find(|b| !matches!(b.kind.as_str(), "Footnote" | "FootLine" | "PageHeader" | "PageFooter")).filter(|b| matches!(b.kind.as_str(), "Text" | "TextInlineMath"))
}

/// The paragraph a page's text begins with, if it begins with one: its
/// first block but for the running head and for tables and pictures with
/// their captions, which a book sets at the head of a page.
fn opening_text(page: &PageRead) -> Option<&Raw> {
    page.blocks.iter().find(|b| !matches!(b.kind.as_str(), "PageHeader" | "PageFooter" | "Table" | "Form" | "Picture" | "Figure" | "Caption")).filter(|b| matches!(b.kind.as_str(), "Text" | "TextInlineMath"))
}

/// The first words of a page may go on with the sentence of the page
/// before though they begin with a capital letter (a name, a formula) —
/// or begin a paragraph, the sentence before them having lost its full
/// stop to the reader. The printed page tells the two apart: a sentence
/// that goes on fills its last line to the right margin, and the line it
/// goes on in begins at the left margin, not set in as a paragraph's
/// first. Both are looked at on the pictures of the two pages, for each
/// pair of pages where the text stops short (see [`stops_short`]) and
/// begins with a capital letter or a formula.
fn open_ends(path: &Path, pages: &mut [PageRead]) {
    const DPI: u32 = 100;
    let pairs: Vec<usize> = (1..pages.len())
        .filter(|k| match (closing_text(&pages[k - 1]), opening_text(&pages[*k])) {
            (Some(a), Some(b)) => stops_short(&all_inline(&a.html)) && begins_capital(&all_inline(&b.html)),
            _ => false,
        })
        .collect();
    let mut todo: Vec<usize> = pairs.iter().flat_map(|k| [k - 1, *k]).collect();
    todo.dedup();
    let next = std::sync::atomic::AtomicUsize::new(0);
    // (of each page: how short its last line is, whether its first is set in)
    type Ends = (Option<f32>, Option<bool>);
    let seen: std::sync::Mutex<Vec<(usize, Ends)>> = Default::default();
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()).min(todo.len().max(1)) {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(pi) = todo.get(i) else { break };
                let found = page_dots(path, pages[*pi].number, DPI).map(|(wide, high, dots)| line_ends(&pages[*pi], &Ink::of(wide, high, &dots), DPI)).unwrap_or_default();
                seen.lock().unwrap_or_else(|e| e.into_inner()).push((*pi, found));
            });
        }
    });
    let seen: HashMap<usize, Ends> = seen.into_inner().unwrap_or_default().into_iter().collect();
    for k in pairs {
        pages[k - 1].ends_short = seen.get(&(k - 1)).and_then(|s| s.0);
        pages[k].begins_in = seen.get(&k).and_then(|s| s.1);
        if std::env::var_os("PDF2MD_JOINDEBUG").is_some() {
            let words = |b: Option<&Raw>| b.map(|b| plain(&all_inline(&b.html))).unwrap_or_default();
            let (before, after) = (words(closing_text(&pages[k - 1])), words(opening_text(&pages[k])));
            let tail: String = before.chars().rev().take(40).collect::<Vec<_>>().into_iter().rev().collect();
            eprintln!("PAIR {}|{} short {:?} set in {:?}: …{tail} | {}", pages[k - 1].number, pages[k].number, pages[k - 1].ends_short, pages[k].begins_in, after.chars().take(40).collect::<String>());
        }
    }
}

/// Where the lines of the text blocks of the pages begin, as the printed
/// page shows it (see `crate::Indent`, `structure::hanging_items`): of a
/// block headed by a label ("6.", "(a)", "b."), its first line, its second
/// and the first word after the label, seen in the ink of the page's
/// picture; of any other, its left edge. In sizes of the text's type (the
/// distance between lines of text over 1.2) from the margin of its page:
/// where the blocks as wide as the text begin, else where they began on
/// the last such page on the same side of the book.
fn label_lines(path: &Path, pages: &mut [PageRead]) {
    const DPI: u32 = 100;
    let texty = |b: &Raw| matches!(b.kind.as_str(), "Text" | "TextInlineMath" | "ListItem");
    let labelled = |b: &Raw| {
        let words = plain(&all_inline(&b.html));
        words.split_whitespace().next().is_some_and(|w| crate::is_label(w) || (w.len() == 1 && w.bytes().all(|c| c.is_ascii_lowercase())))
    };
    // (the distance between lines, all through the book)
    let mut pitches: Vec<f32> = pages
        .iter()
        .flat_map(|p| &p.blocks)
        .filter(|b| texty(b))
        .filter_map(|b| {
            let n = if b.lines > 0 { b.lines } else { b.text.len() };
            (n >= 3).then(|| (b.bottom - b.top) / n as f32)
        })
        .collect();
    if pitches.is_empty() {
        return;
    }
    pitches.sort_by(f32::total_cmp);
    let body = pitches[pitches.len() / 2] / 1.2;
    // (the measure: the width of most blocks of several lines)
    let mut widths: Vec<f32> = pages.iter().flat_map(|p| &p.blocks).filter(|b| texty(b) && (b.lines >= 3 || b.text.len() >= 3)).map(|b| b.right - b.left).collect();
    widths.sort_by(f32::total_cmp);
    let widest = widths.get(widths.len() / 2).copied().unwrap_or(0.0);
    let mut sides: [Option<f32>; 2] = [None, None];
    let margins: Vec<f32> = pages
        .iter()
        .map(|p| {
            let wide = p.blocks.iter().filter(|b| texty(b) && b.right - b.left >= 0.95 * widest).map(|b| b.left).fold(f32::MAX, f32::min);
            let side = (p.number % 2) as usize;
            if wide < f32::MAX {
                sides[side] = Some(wide);
            }
            sides[side].unwrap_or_else(|| p.blocks.iter().filter(|b| texty(b)).map(|b| b.left).fold(f32::MAX, f32::min))
        })
        .collect();
    let todo: Vec<usize> = (0..pages.len()).filter(|&k| pages[k].blocks.iter().any(|b| texty(b) && labelled(b))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    // (of each block of a page headed by a label: its first line, second,
    // words after the label, in points)
    type Seen = Vec<(usize, f32, Option<f32>, Option<f32>)>;
    let seen: std::sync::Mutex<Vec<(usize, Seen)>> = Default::default();
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()).min(todo.len().max(1)) {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(&pi) = todo.get(i) else { break };
                let page = &pages[pi];
                let Some((wide, high, dots)) = page_dots(path, page.number, DPI) else { continue };
                let ink = Ink::of(wide, high, &dots);
                // (a block one line high has no second line: what is seen
                // under its first is the raised scripts of a formula, or the
                // block below)
                let found: Seen = page
                    .blocks
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| texty(b) && labelled(b))
                    .filter_map(|(bi, b)| ink.label_lines(b, DPI).map(|(a, r, w)| (bi, a, r.filter(|_| b.bottom - b.top >= 1.6 * 1.2 * body), w)))
                    .collect();
                seen.lock().unwrap_or_else(|e| e.into_inner()).push((pi, found));
            });
        }
    });
    let seen: HashMap<usize, Seen> = seen.into_inner().unwrap_or_default().into_iter().collect();
    for (pi, page) in pages.iter_mut().enumerate() {
        let at = |x: f32| (x - margins[pi]) / body;
        for (bi, b) in page.blocks.iter_mut().enumerate() {
            if !texty(b) {
                continue;
            }
            let measured = seen.get(&pi).and_then(|s| s.iter().find(|m| m.0 == bi));
            b.at = Some(match measured {
                Some(&(_, first, rest, words)) => {
                    // (the leftmost ink of the block stands where its box begins)
                    let lo = first.min(rest.unwrap_or(first));
                    let on = |x: f32| at(b.left + x - lo);
                    crate::Indent { first: on(first), rest: rest.map(on), words: words.map(on), opens: 0, hang: 0.0, right: false, closes: 0 }
                }
                None => crate::Indent { first: at(b.left), rest: Some(at(b.left)), words: None, opens: 0, hang: 0.0, right: false, closes: 0 },
            });
        }
    }
}

/// Whether the last line of a page's last paragraph is a full one, and
/// whether the first line of its first paragraph is set in, by the ink of
/// the page (see [`open_ends`]). A line is measured against the other
/// lines of its own paragraph, which stand right over or under it (a
/// scanned page lies a little askew: its margins are not where they are
/// at the other end of the page); a paragraph of one line against the
/// nearest paragraph of several. How short the last line is: the room
/// from its end to where the lines end, as a share of their length. Set
/// in: the first line begins seven points or more to the right of where
/// the lines begin.
fn line_ends(page: &PageRead, ink: &Ink, dpi: u32) -> (Option<f32>, Option<bool>) {
    let k = dpi as f32 / 72.0;
    let dot = |v: f32| (v * k).round().max(0.0) as usize;
    let text = |b: &Raw| matches!(b.kind.as_str(), "Text" | "TextInlineMath");
    let several = |b: &Raw| text(b) && b.bottom - b.top > 18.0 && b.right - b.left >= 0.5 * page.width;
    let rows = |b: &Raw| (dot(b.top - 1.0)..dot(b.bottom + 2.0).min(ink.high)).collect::<Vec<usize>>();
    // (twelve points from one line to the next: the line is looked for
    // in eleven)
    let seen = |b: &Raw, last: bool| {
        let ((start, end), others) = ink.line(dot(b.left - 3.0), dot(b.top - 1.0), dot(b.right + 3.0), dot(b.bottom + 2.0), last, dot(11.0))?;
        // where the lines of the paragraph begin and end: its own other
        // lines, or those of the nearest paragraph that has several
        let own = several(b).then_some(others).and_then(|rows| ink.reach(dot(b.left - 3.0), dot(b.right + 3.0), &rows));
        let near = || {
            let by = page.blocks.iter().filter(|o| several(o) && !std::ptr::eq(*o, b)).min_by(|x, y| (x.top - b.top).abs().total_cmp(&(y.top - b.top).abs()))?;
            ink.reach(dot(by.left - 3.0), dot(by.right + 3.0), &rows(by))
        };
        let (left, right) = own.or_else(near)?;
        Some((start, end, left, right))
    };
    let pt = |d: usize| d as f32 / k;
    let last = closing_text(page).and_then(|b| seen(b, true));
    let first = opening_text(page).and_then(|b| seen(b, false));
    let short = last.filter(|l| l.3 > l.2).map(|(_, end, left, right)| ((pt(right) - pt(end)) / (pt(right) - pt(left))).max(0.0));
    let set_in = first.map(|(start, _, left, _)| pt(start) - pt(left) >= 7.0);
    if std::env::var_os("PDF2MD_JOINDEBUG").is_some() {
        let show = |l: Option<(usize, usize, usize, usize)>| l.map(|l| format!("{:.0}..{:.0} among lines {:.0}..{:.0}", pt(l.0), pt(l.1), pt(l.2), pt(l.3)));
        eprintln!("ENDS page {} last line {:?} short {short:?}; first line {:?} set in {set_in:?}", page.number, show(last), show(first));
    }
    (short, set_in)
}

/// What a page shows of how its footnotes are set: the rule over them as
/// a share of the text's width, the distance between the lines of the
/// notes and between the lines of the text (in dots).
#[derive(Debug, Clone, Default)]
struct FootSeen {
    rule: Option<f32>,
    note_pitch: Vec<f32>,
    text_pitch: Option<f32>,
}

fn foot_seen(page: &PageRead, wide: usize, high: usize, dots: &[u8], dpi: u32) -> FootSeen {
    let ink = Ink::of(wide, high, dots);
    let k = dpi as f32 / 72.0;
    let dot = |v: f32| (v * k).round().max(0.0) as usize;
    let notes: Vec<&Raw> = page.blocks.iter().filter(|b| b.kind == "Footnote").collect();
    let texts: Vec<&Raw> = page.blocks.iter().filter(|b| b.kind == "Text" && b.right - b.left >= 0.4 * page.width).collect();
    let Some(top) = notes.iter().map(|b| b.top).min_by(f32::total_cmp) else { return FootSeen::default() };
    // the text's width: of its widest paragraphs, else of the notes
    let across = if texts.is_empty() { &notes } else { &texts };
    let left = across.iter().map(|b| b.left).fold(f32::MAX, f32::min);
    let right = across.iter().map(|b| b.right).fold(0.0f32, f32::max);
    let width = (right - left).max(1.0);
    // the rule: in the room over the first note, beginning at the left
    // margin, a line of a twelfth of the text's width at least and no
    // more than six tenths of it
    let rule = ink
        .rule(dot(top - 18.0), dot(top + 3.0), dot(left - 0.03 * width), dot(left + 0.05 * width), dot(right), dot(3.0) as i64)
        .map(|(a, b)| (b - a) as f32 / (k * width))
        .filter(|share| (0.08..=0.6).contains(share));
    let pitch = |b: &Raw| ink.pitch(dot(b.left), dot(b.top), dot(b.right), dot(b.bottom), dot(6.0), dot(20.0));
    let tallest = texts.iter().copied().max_by(|a, b| (a.bottom - a.top).total_cmp(&(b.bottom - b.top)));
    FootSeen { rule, note_pitch: notes.iter().filter_map(|b| pitch(b)).collect(), text_pitch: tallest.filter(|b| b.bottom - b.top >= 36.0).and_then(pitch) }
}

/// How the book sets its footnotes apart from its text, read from the
/// pictures of the pages that have footnotes. A book sets them all one
/// way, and a scan shows it now better, now worse — so the pages are
/// put together: the size of the notes' type is the distance between
/// their lines against that of the text's lines, the middle one of all
/// pages (a note of one line tells nothing), in twentieths; the rule is
/// as wide as the middle one of those seen, and stands on every such
/// page if half of them show it (a faint one is missed), on none if
/// fewer than one in ten do (a stroke of a drawing was taken for it),
/// else where it was seen.
fn foot_looks(path: &Path, pages: &[PageRead]) -> HashMap<usize, crate::FootLook> {
    const DPI: u32 = 150;
    let todo: Vec<usize> = (0..pages.len()).filter(|i| pages[*i].blocks.iter().any(|b| b.kind == "Footnote")).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let seen: std::sync::Mutex<Vec<(usize, FootSeen)>> = Default::default();
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()).min(todo.len().max(1)) {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(pi) = todo.get(i) else { break };
                let found = page_dots(path, pages[*pi].number, DPI).map(|(wide, high, dots)| foot_seen(&pages[*pi], wide, high, &dots, DPI)).unwrap_or_default();
                seen.lock().unwrap_or_else(|e| e.into_inner()).push((*pi, found));
            });
        }
    });
    let seen = seen.into_inner().unwrap_or_default();
    let mut looks = foot_looks_of(&seen);
    // (a foot that holds only the publisher's line: in the type of the
    // book's notes, and no rule over it — none is drawn there)
    let size = looks.values().next().map_or(0.8, |l| l.size);
    for (pi, _) in pages.iter().enumerate().filter(|(_, p)| p.blocks.iter().any(|b| b.kind == "FootLine")) {
        looks.entry(pi).or_insert(crate::FootLook { size, rule: 0.0 });
    }
    looks
}

fn foot_looks_of(seen: &[(usize, FootSeen)]) -> HashMap<usize, crate::FootLook> {
    let middle = |mut v: Vec<f32>| {
        v.sort_by(f32::total_cmp);
        v.get(v.len() / 2).copied()
    };
    let notes = middle(seen.iter().flat_map(|s| s.1.note_pitch.iter().copied()).collect());
    let text = middle(seen.iter().filter_map(|s| s.1.text_pitch).collect());
    // (nothing to measure by: the usual size of footnotes)
    let size = match (notes, text) {
        (Some(n), Some(t)) if t > 0.0 => ((n / t * 20.0).round() / 20.0).clamp(0.7, 1.0),
        _ => 0.8,
    };
    let ruled = seen.iter().filter(|s| s.1.rule.is_some()).count();
    let rule = middle(seen.iter().filter_map(|s| s.1.rule).collect()).filter(|_| 10 * ruled >= seen.len() && ruled >= 2).unwrap_or(0.0);
    let all = 2 * ruled >= seen.len();
    if std::env::var_os("PDF2MD_NOTEDEBUG").is_some() {
        eprintln!("FOOT pages {} ruled {ruled} rule {rule:.3} note pitch {notes:?} text pitch {text:?} size {size}", seen.len());
    }
    seen.iter().map(|(pi, s)| (*pi, crate::FootLook { size, rule: if all || s.rule.is_some() { rule } else { 0.0 } })).collect()
}

/// The shade of the paper among these dots: the shade in the middle of
/// them all, from the darkest to the lightest.
fn paper(dots: &[u8]) -> u8 {
    let mut count = [0usize; 256];
    for d in dots {
        count[usize::from(*d)] += 1;
    }
    let mut below = 0;
    (0..=255u8)
        .find(|shade| {
            below += count[usize::from(*shade)];
            2 * below >= dots.len()
        })
        .unwrap_or(255)
}

/// The share of these dots that is darker than a shade.
fn darker(dots: &[u8], than: f32) -> f32 {
    dots.iter().filter(|d| f32::from(**d) < than).count() as f32 / dots.len().max(1) as f32
}

/// Is there nothing in these dots but light paper: not one in a thousand
/// is darker than it by a tenth? (A drawing of a few thin lines has thirty
/// in a thousand.)
fn bare(dots: &[u8]) -> bool {
    let paper = paper(dots);
    paper >= 200 && darker(dots, 0.9 * f32::from(paper)) < 0.001
}

/// A picture with nothing in it is no picture. marker reads an empty page
/// of a scan (the back of the cover, the last leaf) as one picture of all
/// the page: the page is empty. What lies within a twenty-fifth of the
/// sheet from its edges is not looked at: the shadow of the fold, the
/// edge of the leaf.
fn no_blank_pictures(path: &Path, pages: &mut [PageRead]) {
    // (page and block in these lists, the PDF's page, the piece of it)
    type Piece = (usize, usize, u32, (f32, f32, f32, f32));
    let todo: Vec<Piece> = pages
        .iter()
        .enumerate()
        .flat_map(|(pi, page)| {
            let (x, y) = (0.04 * page.width, 0.04 * page.height);
            page.blocks.iter().enumerate().filter(|(_, b)| matches!(b.kind.as_str(), "Picture" | "Figure")).filter_map(move |(bi, b)| {
                let area = (b.left.max(x), b.top.max(y), b.right.min(page.width - x), b.bottom.min(page.height - y));
                (area.2 - area.0 >= 8.0 && area.3 - area.1 >= 8.0).then_some((pi, bi, page.number, area))
            })
        })
        .collect();
    // looked at on all processors
    let next = std::sync::atomic::AtomicUsize::new(0);
    let blank: std::sync::Mutex<Vec<(usize, usize)>> = Default::default();
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()).min(todo.len().max(1)) {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((pi, bi, number, area)) = todo.get(i) else { break };
                if shades(path, *number, Some(*area), 100).is_some_and(|dots| bare(&dots)) {
                    blank.lock().unwrap_or_else(|e| e.into_inner()).push((*pi, *bi));
                }
            });
        }
    });
    let mut blank = blank.into_inner().unwrap_or_default();
    // (from the last to the first: the places before one taken out stay)
    blank.sort();
    for (pi, bi) in blank.into_iter().rev() {
        pages[pi].blocks.remove(bi);
    }
}

/// Is the first sheet of the PDF a picture from edge to edge — a cover,
/// with the title lettered on a photograph or a ground of colour? More
/// than half of it is darker by a fifth than the paper of the pages after
/// it (of the five next, the one in the middle by its paper). A page of
/// text is ink over a fifth of it at most. None: these pages do not begin
/// with the first sheet, or it could not be looked at.
fn picture_sheet(path: &Path, pages: &[PageRead]) -> Option<bool> {
    let first = pages.first().filter(|p| p.number == 1)?;
    let cover = shades(path, first.number, None, 25)?;
    let mut after: Vec<u8> = pages.iter().skip(1).take(5).filter_map(|p| shades(path, p.number, None, 25)).map(|dots| paper(&dots)).collect();
    after.sort_unstable();
    let white = after.get(after.len() / 2).copied().unwrap_or(255);
    Some(darker(&cover, 0.8 * f32::from(white)) > 0.5)
}

/// The words in a block's area of a page (see [`area_lines`]).
fn area_text(path: &Path, page: u32, b: &Raw) -> String {
    area_lines(path, page, b).join(" ")
}

/// The text in a block's area of a page, line by line: the text the PDF
/// carries there under the picture, else what Tesseract reads in it.
/// Empty if neither knows.
fn area_lines(path: &Path, page: u32, b: &Raw) -> Vec<String> {
    let (x, y, w, h) = (b.left.floor().max(0.0), b.top.floor().max(0.0), (b.right - b.left).ceil().max(1.0), (b.bottom - b.top).ceil().max(1.0));
    let page = page.to_string();
    let arg = |v: f32| (v as i64).to_string();
    let lines = |t: &str| -> Vec<String> { t.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect() };
    let hidden = Command::new("pdftotext")
        .args(["-layout", "-f", &page, "-l", &page, "-x", &arg(x), "-y", &arg(y), "-W", &arg(w), "-H", &arg(h)])
        .arg(path)
        .arg("-")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    if hidden.chars().any(char::is_alphanumeric) {
        return lines(&hidden);
    }
    // (cut out at 300 dots per inch, which pdftoppm counts its pixels in)
    let k = 300.0 / 72.0;
    let cut = Command::new("pdftoppm")
        .args(["-f", &page, "-l", &page, "-r", "300", "-gray", "-png", "-x", &arg(x * k), "-y", &arg(y * k), "-W", &arg(w * k), "-H", &arg(h * k)])
        .arg(path)
        .output();
    let Ok(cut) = cut else { return Vec::new() };
    let read = Command::new("tesseract").args(["-", "-", "--psm", "6"]).env("OMP_THREAD_LIMIT", "1").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn();
    let Ok(mut read) = read else { return Vec::new() };
    if let Some(mut pipe) = read.stdin.take() {
        use std::io::Write;
        let _ = pipe.write_all(&cut.stdout);
    }
    read.wait_with_output().map(|o| lines(&String::from_utf8_lossy(&o.stdout))).unwrap_or_default()
}

/// Run the reader, passing on what it says and reporting how far it is.
fn run_reader(cmd: &mut Command) -> bool {
    use std::io::BufRead;
    let Ok(mut child) = cmd.stderr(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).spawn() else { return false };
    if let Some(pipe) = child.stderr.take() {
        for line in std::io::BufReader::new(pipe).lines().map_while(Result::ok) {
            let count = line.trim().strip_prefix("scan ").and_then(|c| c.split_once('/')).and_then(|(d, t)| Some((d.parse().ok()?, t.parse().ok()?)));
            match count {
                Some((done, total)) => {
                    eprintln!("{line}");
                    // (the step is over when the pages are taken in)
                    let total: usize = total;
                    progress::report(Step::Scan, usize::min(done, total.saturating_sub(1)), total);
                }
                // (the libraries under marker are talkative: only its own lines)
                None if line.starts_with("  ") && !line.starts_with("   ") => eprintln!("{line}"),
                None => {}
            }
        }
    }
    child.wait().is_ok_and(|s| s.success())
}

// ---- marker's html ------------------------------------------------------

fn unescape(t: &str) -> String {
    let mut t = t.to_string();
    for (a, b) in [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&#39;", "'"), ("&#x27;", "'"), ("&apos;", "'"), ("&nbsp;", " "), ("&amp;", "&")] {
        if t.contains(a) {
            t = t.replace(a, b);
        }
    }
    t
}

/// A piece of html: a tag (its name in lowercase, closing or not, and its
/// inside) or text.
enum Piece<'a> {
    Tag(String, bool, &'a str),
    Text(&'a str),
}

fn pieces(html: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut rest = html;
    while !rest.is_empty() {
        let tag = rest.strip_prefix('<').and_then(|r| r.split_once('>')).filter(|(t, _)| t.starts_with(|c: char| c.is_ascii_alphabetic() || c == '/'));
        match tag {
            Some((tag, after)) => {
                let name = tag.trim_start_matches('/').split([' ', '/']).next().unwrap_or("").to_lowercase();
                out.push(Piece::Tag(name, tag.starts_with('/'), tag));
                rest = after;
            }
            None => {
                let first = rest.chars().next().map_or(1, char::len_utf8);
                let end = rest[first..].find('<').map_or(rest.len(), |i| i + first);
                out.push(Piece::Text(&rest[..end]));
                rest = &rest[end..];
            }
        }
    }
    out
}

/// What a block's html holds, in order: running text, and formulas set
/// on lines of their own.
enum Part {
    Inline(Vec<Inline>),
    Display(String),
}

fn push_text(out: &mut Vec<Inline>, i: Inline) {
    match (out.last_mut(), &i) {
        (Some(Inline::Text(a)), Inline::Text(b)) => a.push_str(b),
        _ => out.push(i),
    }
}

fn parts(html: &str) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::new();
    let mut run: Vec<Inline> = Vec::new();
    let (mut italic, mut bold, mut sup, mut sub) = (0i32, 0i32, 0i32, 0i32);
    let ps = pieces(html);
    let mut k = 0;
    while k < ps.len() {
        match &ps[k] {
            Piece::Tag(name, false, tag) if name == "math" => {
                // (its LaTeX is all up to the closing tag)
                let mut tex = String::new();
                k += 1;
                while k < ps.len() && !matches!(&ps[k], Piece::Tag(n, true, _) if n == "math") {
                    match &ps[k] {
                        Piece::Text(t) => tex.push_str(t),
                        Piece::Tag(_, _, t) => tex.push_str(&format!("<{t}>")),
                    }
                    k += 1;
                }
                let tex = unescape(&tex).trim().to_string();
                if tag.contains("display=\"block\"") {
                    if !run.is_empty() {
                        out.push(Part::Inline(std::mem::take(&mut run)));
                    }
                    out.push(Part::Display(tex));
                } else if !tex.is_empty() {
                    run.push(Inline::Math(tex));
                }
            }
            Piece::Tag(name, closing, _) => {
                let d = if *closing { -1 } else { 1 };
                match name.as_str() {
                    "i" | "em" => italic = (italic + d).max(0),
                    "b" | "strong" => bold = (bold + d).max(0),
                    "sup" => sup = (sup + d).max(0),
                    "sub" => sub = (sub + d).max(0),
                    "br" => run.push(Inline::Break),
                    // (written by `paragraphs_of_lines` for a line set in)
                    "emsp" if !*closing => match run.last_mut() {
                        Some(Inline::Indent(n)) => *n += 1,
                        _ => run.push(Inline::Indent(1)),
                    },
                    _ => {}
                }
            }
            Piece::Text(t) => {
                let t = unescape(t);
                let inner = t.trim();
                if inner.is_empty() {
                    if !t.is_empty() {
                        push_text(&mut run, Inline::Text(" ".into()));
                    }
                } else if sup > 0 {
                    run.push(Inline::Sup(inner.to_string()));
                } else if sub > 0 {
                    run.push(Inline::Math(format!("_{{{inner}}}")));
                } else if bold > 0 || italic > 0 {
                    // (the spaces around the words stay outside the marks)
                    if t.starts_with(char::is_whitespace) {
                        push_text(&mut run, Inline::Text(" ".into()));
                    }
                    run.push(if bold > 0 { Inline::Strong(inner.to_string()) } else { Inline::Emph(inner.to_string()) });
                    if t.ends_with(char::is_whitespace) {
                        push_text(&mut run, Inline::Text(" ".into()));
                    }
                } else {
                    push_text(&mut run, Inline::Text(t));
                }
            }
        }
        k += 1;
    }
    if !run.is_empty() {
        out.push(Part::Inline(run));
    }
    out
}

/// A lowered piece and the letter it hangs on are one formula: marker
/// writes the plainest symbols as text with a lowered part ("n<sub>2</sub>"),
/// which came out as an upright "n" before a formula that was only the
/// lowered "2". Only a letter by itself is taken: not the end of a word,
/// not an atom of a chemical formula (a letter goes on behind: "H₂O"),
/// not the upright letter of a term symbol with a raised number before it
/// ("²S₁/₂" stays as it is).
fn lowered(mut inl: Vec<Inline>) -> Vec<Inline> {
    for k in 1..inl.len() {
        let hangs = matches!(&inl[k], Inline::Math(m) if m.starts_with("_{"));
        let goes_on = matches!(inl.get(k + 1), Some(Inline::Text(t)) if t.starts_with(char::is_alphanumeric));
        let Inline::Text(t) = &inl[k - 1] else { continue };
        let mut back = t.chars().rev();
        let (Some(letter), before) = (back.next(), back.next()) else { continue };
        let alone = letter.is_ascii_alphabetic() && !before.is_some_and(|c| c.is_alphanumeric() || c == '\'' || c == '’');
        let term = before.is_none() && k >= 2 && matches!(inl[k - 2], Inline::Sup(_));
        if hangs && alone && !goes_on && !term {
            let rest = t[..t.len() - 1].to_string();
            inl[k - 1] = Inline::Text(rest);
            if let Inline::Math(m) = &mut inl[k] {
                m.insert(0, letter);
            }
        }
    }
    inl
}

/// Running text without spaces at its ends, and with single spaces in it.
fn tidy(inl: Vec<Inline>) -> Vec<Inline> {
    let inl = lowered(inl);
    // A formula that goes on in the next line of the book comes as two
    // ("$a =$" and "$b$"): one formula. (Written one right behind the
    // other they would even read as "$$", the mark of a displayed one.)
    let mut joined: Vec<Inline> = Vec::new();
    for i in inl {
        let n = joined.len();
        let goes_on = |m: &str| m.trim_end().ends_with(['=', '+', '-', ',', '(']) || m.trim_end().ends_with("\\cdot") || m.trim_end().ends_with("\\times");
        match (&i, n) {
            (Inline::Math(b), n) if n >= 1 && matches!(&joined[n - 1], Inline::Math(_)) => {
                let Inline::Math(a) = &mut joined[n - 1] else { unreachable!() };
                a.push(' ');
                a.push_str(b);
            }
            (Inline::Math(b), n) if n >= 2 && matches!((&joined[n - 2], &joined[n - 1]), (Inline::Math(a), Inline::Text(t)) if t.trim().is_empty() && goes_on(a)) => {
                joined.pop();
                let Some(Inline::Math(a)) = joined.last_mut() else { unreachable!() };
                a.push(' ');
                a.push_str(b);
            }
            _ => joined.push(i),
        }
    }
    let mut inl = joined;
    for i in inl.iter_mut() {
        if let Inline::Text(t) = i {
            let mut s = String::with_capacity(t.len());
            for c in t.chars() {
                if !(c.is_whitespace() && s.ends_with(' ')) {
                    s.push(if c.is_whitespace() { ' ' } else { c });
                }
            }
            *t = s;
        }
    }
    if let Some(Inline::Text(t)) = inl.first_mut() {
        *t = t.trim_start().to_string();
    }
    if let Some(Inline::Text(t)) = inl.last_mut() {
        *t = t.trim_end().to_string();
    }
    inl.retain(|i| !matches!(i, Inline::Text(t) if t.is_empty()));
    inl
}

fn all_inline(html: &str) -> Vec<Inline> {
    let mut out = Vec::new();
    for p in parts(html) {
        match p {
            Part::Inline(i) => {
                for x in i {
                    match x {
                        Inline::Math(tex) if tex.contains("\\tag{") || tex.contains("\\eqno") => {
                            let (tex, number) = untagged(&tex);
                            out.push(Inline::Math(tex));
                            if let Some(n) = number {
                                out.push(Inline::Text(format!(" ({n})")));
                            }
                        }
                        other => out.push(other),
                    }
                }
            }
            // (a formula set apart inside an item of a list or a note is
            // written in the line: its number, which the model wrote
            // into it as only a formula on its own can have it, stands
            // behind it in words)
            Part::Display(tex) => {
                let (tex, number) = untagged(&tex);
                out.push(Inline::Math(tex));
                if let Some(n) = number {
                    out.push(Inline::Text(format!(" ({n})")));
                }
            }
        }
    }
    tidy(out)
}

/// A formula without the number written into it ("\tag{2.4}",
/// "\eqno(2.4)"), and that number.
fn untagged(tex: &str) -> (String, Option<String>) {
    for (open, close) in [("\\tag{", '}'), ("\\eqno{(", ')'), ("\\eqno(", ')')] {
        if let Some((before, after)) = tex.split_once(open) {
            if let Some((inside, rest)) = after.split_once(close) {
                let rest = rest.trim_start_matches('}');
                if !inside.trim().is_empty() && inside.len() <= 12 {
                    return (format!("{}{}", before.trim_end(), rest).trim().to_string(), Some(inside.trim().to_string()));
                }
            }
        }
    }
    (tex.to_string(), None)
}

/// "(12)", "(I.2.15)", "(3a)" at the end of what stands beside a formula.
fn tag_of(text: &str) -> Option<String> {
    let t = text.trim().strip_suffix(')')?;
    let (_, n) = t.rsplit_once('(')?;
    (!n.is_empty() && n.len() <= 10 && n.chars().all(|c| c.is_alphanumeric() || ".'′*-".contains(c)) && n.chars().any(|c| c.is_ascii_digit())).then(|| n.to_string())
}

/// Several formulas of one block: the rows of one, lined up.
fn rows(maths: &[String]) -> String {
    match maths {
        [one] => one.clone(),
        _ => crate::ocr::align_rows(&format!("\\begin{{aligned}}\n{}\n\\end{{aligned}}", maths.iter().map(|m| format!("& {m}")).collect::<Vec<_>>().join(" \\\\\n"))),
    }
}

/// A displayed equation with its number, from its LaTeX and what stood
/// beside it.
fn equation(maths: &[String], beside: &str, key: String) -> Block {
    let mut latex = tame(&rows(maths));
    let mut tag = tag_of(beside);
    // (a number the model wrote into the formula: once is enough)
    if let Some((before, after)) = latex.split_once("\\tag{") {
        if let (true, Some((inside, rest))) = (maths.len() == 1, after.split_once('}')) {
            tag.get_or_insert(inside.trim().to_string());
            latex = format!("{}{}", before.trim_end(), rest).trim().to_string();
        }
    }
    // (… or in plain TeX's way, "\eqno(2.4)")
    if maths.len() == 1 && latex.contains("\\eqno") {
        if let (bare, Some(number)) = untagged(&latex) {
            tag.get_or_insert(number);
            latex = bare;
        }
    }
    // (a name for the equation, which only LaTeX itself can use)
    while let Some((before, after)) = latex.split_once("\\label{") {
        latex = format!("{}{}", before, after.split_once('}').map_or("", |x| x.1).trim_start());
    }
    // the reader's own correction of it comes first (a correction is kept
    // without its number: the number the reading wrote into the formula
    // stays the equation's)
    let written = tag.is_none().then(|| number_written_in(&latex).map(|x| x.1)).flatten();
    if let Some(fixed) = crate::ocr::read_correction(&key) {
        latex = fixed;
        // (… unless it carries that number itself, at the end of a row:
        // "\qquad (7.440) \\ … \qquad (7.441)")
        let carried = written.as_ref().is_some_and(|n| latex.contains(&format!("({n})")));
        if number_written_in(&latex).is_none() && !carried {
            tag = tag.or(written);
        }
        // (… but one that writes a number of its own into the formula
        // gives the equation that number: the reader saw it on the page,
        // where the reading may have taken a neighbour's, Zettili's (A.15))
        if let Some((bare, number)) = number_written_in(&latex) {
            (latex, tag) = (bare, Some(number));
        }
    }
    // (… or written into it as it stands beside it on the page: "RR^T =
    // I, (7.18)". Its number, as the equation's: it has its anchor then,
    // and what speaks of it is a link to it.)
    if tag.is_none() {
        if let Some((bare, number)) = number_written_in(&latex) {
            (latex, tag) = (bare, Some(number));
        }
    }
    Block::Equation { latex, tag, source: Some(key), place: None }
}

/// The number of an equation that the reader of a scan took for a line of
/// text: formulas, with nothing between them but signs and "and", "or",
/// and the number at the end ("$A-B = \\frac{k_2}{k_1}(C-D),$ (4.40)").
fn own_number(inl: &[Inline]) -> Option<String> {
    let (n, open) = end_number(inl)?;
    let Some((Inline::Text(last), before)) = inl.split_last() else { return None };
    let between = |t: &str| t.split_whitespace().all(|w| ["and", "or", "⟹", "⇒", "→"].contains(&w) || w.chars().all(|c| !c.is_alphanumeric()));
    let formulas = before.iter().filter(|i| matches!(i, Inline::Math(_))).count();
    (formulas >= 1 && between(&last[..open]) && before.iter().all(|i| match i {
        Inline::Math(_) | Inline::Anchor(_) => true,
        Inline::Text(t) => between(t),
        _ => false,
    }))
    .then_some(n)
}

/// The number "(4.109)" at the end of a line of text, as a number of an
/// equation ("4.109", "A.12"), and where it begins in the last text.
fn end_number(inl: &[Inline]) -> Option<(String, usize)> {
    let Some(Inline::Text(last)) = inl.last() else { return None };
    let t = last.trim_end();
    let open = t.strip_suffix(')')?.rfind('(')?;
    let n = &t[open + 1..t.len() - 1];
    (crate::blocks::equation_ref(n) == Some(n) && n.contains('.')).then(|| (n.to_string(), open))
}

/// A line that holds nothing but text, formulas and invisible anchors —
/// no index term, note or citation, which a formula could not hold.
fn bare_line(inl: &[Inline]) -> bool {
    // (… and no LaTeX the reader wrote into the text, "\\times 10^{-19}")
    inl.iter().all(|i| match i {
        Inline::Text(t) | Inline::Emph(t) => !t.contains(['\\', '{', '}', '^', '_']),
        Inline::Math(_) | Inline::Sup(_) | Inline::Anchor(_) | Inline::Break => true,
        _ => false,
    })
}

/// The words of a line outside its formulas.
fn words_of(inl: &[Inline]) -> usize {
    inl.iter().map(|i| match i {
        Inline::Text(t) | Inline::Emph(t) => t.split_whitespace().filter(|w| w.chars().any(char::is_alphabetic)).count(),
        _ => 0,
    }).sum()
}

/// A line of formulas that the reader began with its equation number
/// ("(3.119)$\\hat{\\mathcal{P}}\\psi(\\vec r) = \\psi(-\\vec r).$"): the number
/// at its end, where it stands on the page.
fn number_last(inl: &mut Vec<Inline>) {
    let Some(Inline::Text(first)) = inl.first() else { return };
    let t = first.trim_start();
    let Some(rest) = t.strip_prefix('(') else { return };
    let Some((n, after)) = rest.split_once(')') else { return };
    if crate::blocks::equation_ref(n) != Some(n) || !n.contains('.') || !inl[1..].iter().any(|x| matches!(x, Inline::Math(_))) || end_number(inl).is_some() {
        return;
    }
    let (n, after) = (n.to_string(), after.to_string());
    if after.trim().is_empty() {
        inl.remove(0);
    } else {
        inl[0] = Inline::Text(after);
    }
    inl.push(Inline::Text(format!(" ({n})")));
}

/// Chapter and count of an equation number: "4.109" → ("4", 109).
fn number_parts(n: &str) -> Option<(&str, u32)> {
    let (chapter, count) = n.split_once('.')?;
    Some((chapter, count.trim_end_matches(|c: char| c.is_ascii_lowercase()).parse().ok()?))
}

/// Whether the number is the next of its chapter: a few counts after the
/// last number of that chapter the equations before it have, and not one
/// they have already — a line that ends in a reference to an equation
/// before it is no equation of its own.
fn next_number(blks: &[Blk], n: &str) -> bool {
    let Some((chapter, count)) = number_parts(n) else { return false };
    let last = blks.iter().rev().find_map(|o| match &o.block {
        Block::Equation { latex, tag, .. } => crate::equation_numbers(latex, tag.as_deref()).iter().filter_map(|t| number_parts(t)).filter(|(c, _)| *c == chapter).map(|(_, k)| k).max(),
        _ => None,
    });
    match last {
        Some(k) => k < count && count <= k + 3,
        None => count <= 3,
    }
}

/// The star of a complex conjugate, raised behind its letter or bracket,
/// that the reader of a scan took for a bullet: "(\\phi,\\psi)^{\\bullet}"
/// is "(\\phi,\\psi)^{*}".
/// Bullets set over a letter are the dots of a time derivative:
/// "\\overset{\\bullet}{q}" is q̇, two of them q̈, "\\overset{\\bullet^2}{q_j}"
/// is q̇ squared.
fn starred(latex: &str) -> String {
    let mut t = latex.replace("^{\\bullet}", "^{*}").replace("^\\bullet", "^{*}");
    for (over, accent) in [("\\overset{\\bullet \\bullet}{", "\\ddot{"), ("\\stackrel{\\bullet \\bullet}{", "\\ddot{"), ("\\overset{\\bullet\\bullet}{", "\\ddot{"), ("\\stackrel{\\bullet\\bullet}{", "\\ddot{"), ("\\overset{\\bullet}{", "\\dot{"), ("\\stackrel{\\bullet}{", "\\dot{")] {
        t = t.replace(over, accent);
    }
    // (a square over the dot: behind the dotted letter)
    while let Some(at) = t.find("\\overset{\\bullet^2}{") {
        let open = at + "\\overset{\\bullet^2}{".len();
        let mut depth = 1;
        let close = t[open..].char_indices().find(|&(_, c)| {
            depth += match c {
                '{' => 1,
                '}' => -1,
                _ => 0,
            };
            depth == 0
        });
        let Some((end, _)) = close else { break };
        let inner = t[open..open + end].to_string();
        t = format!("{}\\dot{{{inner}}}^{{2}}{}", &t[..at], &t[open + end + 1..]);
    }
    t
}

/// Two equations the page sets on one line, each with its number at its
/// end, that the reader read as one formula, the first number inside it:
/// "… \quad (4.114) \cot \alpha_n …". Rows, each with its number at its
/// end as on the page (an anchor each); the last number stays the
/// equation's.
fn numbers_inside(latex: &str) -> Option<String> {
    if latex.contains("\\\\") {
        return None;
    }
    let shape = |n: &str| {
        n.split_once('.').is_some_and(|(c, k)| {
            let k = k.strip_suffix(|c: char| c.is_ascii_lowercase()).unwrap_or(k);
            (!c.is_empty() && c.len() <= 2 && c.bytes().all(|b| b.is_ascii_digit()) || c.len() == 1 && c.bytes().all(|b| b.is_ascii_uppercase())) && !k.is_empty() && k.len() <= 4 && k.bytes().all(|b| b.is_ascii_digit())
        })
    };
    let mut rows = Vec::new();
    let mut rest = latex;
    'find: loop {
        for (i, _) in rest.match_indices('(') {
            let before = rest[..i].trim_end();
            let (before, texted) = match before.strip_suffix("\\text{") {
                Some(b) => (b.trim_end(), true),
                None => (before, false),
            };
            let Some(row) = before.strip_suffix("\\qquad").or_else(|| before.strip_suffix("\\quad")) else { continue };
            let Some((n, after)) = rest[i + 1..].split_once(')') else { continue };
            let after = if texted { after.trim_start().strip_prefix('}') } else { Some(after) };
            let Some(after) = after.map(str::trim_start) else { continue };
            if shape(n) && !after.is_empty() && !row.trim().is_empty() {
                rows.push(format!("{} \\qquad ({n})", row.trim_end()));
                rest = after;
                continue 'find;
            }
        }
        break;
    }
    if rows.is_empty() {
        return None;
    }
    rows.push(rest.trim().to_string());
    Some(format!("\\begin{{aligned}}\n{}\n\\end{{aligned}}", rows.iter().map(|r| format!("& {r}")).collect::<Vec<_>>().join(" \\\\\n")))
}

/// The numbers of a book's equations, in order: where one is missing between
/// two that were read, and the page shows what it stood beside, it is
/// that one's again. The reader of a scan lost a number now and then — or
/// its last figure ("(12.96)" for (12.961)), or it took a formula of two
/// numbered equations for one with one number.
/// - a number that is no next one, the start of the one missing there: that one;
/// - one or two numbers missing, and as many equations without a number
///   (or lines of nothing but formulas) between their neighbours: theirs, in order;
/// - nothing between, and the equation before or after the gap is a
///   formula of equations (rows that begin with their own left side) one
///   more than the numbers missing, with one number: each equation its
///   number, at the end of its last row, as on the page.
fn number_gaps(blks: &mut [Blk]) {
    let numbers_of = |b: &Block| match b {
        Block::Equation { latex, tag, .. } => crate::equation_numbers(latex, tag.as_deref()),
        _ => Vec::new(),
    };
    let used = |blks: &[Blk]| blks.iter().flat_map(|o| numbers_of(&o.block)).collect::<std::collections::HashSet<String>>();
    // (a block's chapter and its first and last count)
    let span = |b: &Block| {
        let n: Vec<(String, u32)> = numbers_of(b).iter().filter_map(|t| number_parts(t).map(|(c, k)| (c.to_string(), k))).collect();
        let (c, _) = n.first()?.clone();
        n.iter().all(|x| x.0 == c).then(|| (c, n.iter().map(|x| x.1).min().unwrap_or(0), n.iter().map(|x| x.1).max().unwrap_or(0)))
    };
    let numbered = |blks: &[Blk]| blks.iter().enumerate().filter(|(_, o)| !numbers_of(&o.block).is_empty()).map(|(k, _)| k).collect::<Vec<_>>();
    // the number with a figure lost
    let all = used(blks);
    let at = numbered(blks);
    for w in at.windows(3) {
        let (Some((c0, _, a)), Some((c1, k1, _)), Some((c2, b, _))) = (span(&blks[w[0]].block), span(&blks[w[1]].block), span(&blks[w[2]].block)) else { continue };
        if c0 != c1 || c1 != c2 || (a < k1 && k1 < b) || b <= a + 1 {
            continue;
        }
        let Block::Equation { tag: Some(t), .. } = &blks[w[1]].block else { continue };
        let free: Vec<String> = (a + 1..b).map(|k| format!("{c1}.{k}")).filter(|n| !all.contains(n) && n.starts_with(t.as_str())).collect();
        if let ([n], Block::Equation { tag, .. }) = (&free[..], &mut blks[w[1]].block) {
            *tag = Some(n.clone());
        }
    }
    // the gaps
    let all = used(blks);
    let at = numbered(blks);
    for w in at.windows(2) {
        let (Some((ca, _, a)), Some((cb, b, _))) = (span(&blks[w[0]].block), span(&blks[w[1]].block)) else { continue };
        if ca != cb || b <= a + 1 {
            continue;
        }
        let missing: Vec<String> = (a + 1..b).map(|k| format!("{ca}.{k}")).collect();
        if missing.iter().any(|n| all.contains(n)) {
            continue;
        }
        let between: Vec<usize> = (w[0] + 1..w[1])
            .filter(|&k| match &blks[k].block {
                Block::Equation { latex, tag: None, .. } => !latex.trim().is_empty(),
                Block::Para(i) => i.iter().any(|x| matches!(x, Inline::Math(_))) && i.iter().all(|x| match x {
                    Inline::Math(_) => true,
                    Inline::Text(t) => !t.chars().any(char::is_alphanumeric),
                    _ => false,
                }),
                _ => false,
            })
            .collect();
        if !between.is_empty() {
            if between.len() == missing.len() && missing.len() <= 2 {
                for (k, n) in between.into_iter().zip(missing) {
                    let block = &mut blks[k].block;
                    match block {
                        Block::Equation { tag, .. } => *tag = Some(n),
                        Block::Para(i) => *block = Block::Equation { latex: join_line("", &line_latex(i)), tag: Some(n), source: None, place: None },
                        _ => {}
                    }
                }
            }
            continue;
        }
        // (a formula of equations before or after the gap)
        for (k, first) in [(w[0], a), (w[1], a + 1)] {
            let Block::Equation { latex, tag, .. } = &mut blks[k].block else { continue };
            let Some(own) = tag.clone() else { continue };
            if !crate::equation_numbers(latex, None).is_empty() || !(own == format!("{ca}.{a}") && k == w[0] || own == format!("{ca}.{b}") && k == w[1]) {
                continue;
            }
            if let Some(rows) = number_equations(latex, &(first..first + missing.len() as u32 + 1).map(|x| format!("{ca}.{x}")).collect::<Vec<_>>()) {
                *latex = rows;
                *tag = None;
                break;
            }
        }
    }
}

/// The rows of a formula of equations, each equation's last row with its
/// number: where the formula holds as many equations as numbers. A row
/// that begins with its own left side begins an equation; one that begins
/// "&= …", "&+ …" goes on with the one before.
fn number_equations(latex: &str, numbers: &[String]) -> Option<String> {
    let body = latex.trim();
    let (open, inner, close) = ["aligned", "split", "gathered", "array"].iter().find_map(|env| {
        let start = body.find(&format!("\\begin{{{env}}}"))?;
        let close = format!("\\end{{{env}}}");
        let inner_start = body[start..].find('\n').map(|i| start + i + 1)?;
        let end = body.rfind(&close)?;
        (start == 0 && end + close.len() == body.len() && end >= inner_start).then(|| (&body[..inner_start], &body[inner_start..end], &body[end..]))
    })?;
    let rows: Vec<&str> = inner.split("\\\\").map(str::trim).filter(|r| !r.is_empty()).collect();
    let goes_on = |r: &str| {
        let (left, right) = r.split_once('&').unwrap_or(("", r));
        left.trim().is_empty() && ["=", "+", "-", "<", ">", "\\le", "\\ge", "\\approx", "\\simeq", "\\equiv", "\\times", "\\cdot"].iter().any(|s| right.trim_start().starts_with(s))
    };
    let starts: Vec<usize> = (0..rows.len()).filter(|&k| k == 0 || !goes_on(rows[k])).collect();
    if starts.len() != numbers.len() || numbers.len() < 2 {
        return None;
    }
    let ends: Vec<usize> = starts.iter().skip(1).map(|s| s - 1).chain([rows.len() - 1]).collect();
    let rows: Vec<String> = rows.iter().enumerate().map(|(k, r)| match ends.iter().position(|e| *e == k) {
        Some(i) => format!("{r} \\qquad ({})", numbers[i]),
        None => r.to_string(),
    }).collect();
    Some(format!("{}{}\n{}", open, rows.join(" \\\\\n"), close))
}

/// The rows of an equation: its text cut at each "\\\\" that is not inside
/// a matrix or other environment within it (the one around all its rows,
/// "aligned", is no such).
fn own_rows(latex: &str) -> Vec<&str> {
    let mut rows = Vec::new();
    let (mut depth, mut from, mut k) = (0i32, 0usize, 0usize);
    let outer = ["aligned", "array", "split", "gathered", "align", "eqnarray"].iter().any(|e| latex.trim_start().starts_with(&format!("\\begin{{{e}}}")));
    while k < latex.len() {
        let rest = &latex[k..];
        if rest.starts_with("\\begin{") {
            depth += 1;
            k += 7;
        } else if rest.starts_with("\\end{") {
            depth -= 1;
            k += 5;
        } else if rest.starts_with("\\\\") {
            if depth <= i32::from(outer) {
                rows.push(&latex[from..k]);
                from = k + 2;
            }
            k += 2;
        } else {
            k += rest.chars().next().map_or(1, char::len_utf8);
        }
    }
    rows.push(&latex[from..]);
    rows
}

/// A row of an equation of several rows that the reader of a scan read a
/// second time, as an equation of its own, right before or after it on the
/// page: the same number, the same letters. It goes, the rows stay.
fn drop_repeated_rows(blks: &mut Vec<Blk>) {
    // (the letters and figures of a formula, without its frame and room)
    let letters = |t: &str| {
        let mut t = t.to_string();
        for env in ["aligned", "array", "split", "gathered"] {
            t = t.replace(&format!("\\begin{{{env}}}"), "").replace(&format!("\\end{{{env}}}"), "");
        }
        t.replace("\\qquad", "").replace("\\quad", "").chars().filter(|c| c.is_alphanumeric()).collect::<String>()
    };
    let numbers = |b: &Block| match b {
        Block::Equation { latex, tag, .. } => crate::equation_numbers(latex, tag.as_deref()),
        _ => Vec::new(),
    };
    let mut k = 1;
    while k < blks.len() {
        let (a, b) = (&blks[k - 1], &blks[k]);
        let (na, nb) = (numbers(&a.block), numbers(&b.block));
        // (a matrix's rows are no rows of the equation: "\\\\" inside one
        // stays, (7.12) and (7.13) of Zettili hold 3 × 3 matrices)
        let repeat = |one: &Block, rows: &Block, n: &[String], all: &[String]| {
            let (Block::Equation { latex: single, .. }, Block::Equation { latex: table, .. }) = (one, rows) else { return false };
            n.len() == 1 && all.len() >= 2 && all.contains(&n[0]) && own_rows(single).len() == 1 && {
                let mine = letters(&number_written_in(single).map_or(single.clone(), |x| x.0));
                !mine.is_empty() && own_rows(table).iter().any(|row| letters(&number_written_in(row.trim()).map_or(row.to_string(), |x| x.0).replace(&format!("\\tag{{{}}}", n[0]), "").replace(&format!("({})", n[0]), "")) == mine)
            }
        };
        if a.page == b.page && repeat(&b.block, &a.block, &nb, &na) {
            blks.remove(k);
        } else if a.page == b.page && repeat(&a.block, &b.block, &na, &nb) {
            blks.remove(k - 1);
        } else {
            k += 1;
        }
    }
}

/// The formulas and words of such a line, without its number, as one LaTeX
/// line, set as the page sets it: formulas apart by a quad, "and", "or"
/// alone between them as well, a phrase ("with probability", "is an
/// integer with") as text close to its formulas; a sign behind what is
/// before it.
fn line_latex(inl: &[Inline]) -> String {
    #[derive(PartialEq, Clone, Copy)]
    enum Last {
        None,
        Formula,
        Sign,
        Conj,
        Words,
        Figures,
    }
    let escape = |t: &str| t.chars().map(|c| if "%&#_{}$".contains(c) { format!("\\{c}") } else { c.to_string() }).collect::<String>();
    let mut out = String::new();
    let mut last = Last::None;
    let formula = |out: &mut String, last: &mut Last, m: &str| {
        match *last {
            // (the space behind words is in their text; a formula that
            // goes on "= …" goes on)
            Last::None | Last::Words => {}
            Last::Figures => out.push(' '),
            _ if m.starts_with('=') || m.starts_with("\\sim") || m.starts_with("\\approx") => out.push(' '),
            _ => out.push_str(" \\quad "),
        }
        out.push_str(m.trim());
        *last = Last::Formula;
    };
    let end = inl.len().saturating_sub(1);
    for (k, i) in inl.iter().enumerate() {
        let text = match i {
            Inline::Math(m) => {
                formula(&mut out, &mut last, m);
                continue;
            }
            // (one letter in italics is a quantity, more are words)
            Inline::Emph(t) if t.trim().chars().count() == 1 => {
                formula(&mut out, &mut last, t);
                continue;
            }
            Inline::Emph(t) => format!("\\textit{{{}}}", escape(t.trim())),
            // (a raised figure, "10²⁷": on what is before it)
            Inline::Sup(t) => {
                out.push_str(&format!("^{{{}}}", t.trim()));
                continue;
            }
            Inline::Text(t) if k == end => escape(end_number(inl).map_or(t.as_str(), |(_, open)| &t[..open])),
            Inline::Text(t) => escape(t),
            _ => continue,
        };
        // (signs before, the words, signs behind)
        let signs = |c: char| ",;.: ".contains(c);
        let core = text.trim_matches(signs);
        let lead = if core.is_empty() { text.trim() } else { text[..text.find(core).unwrap_or(0)].trim() };
        let tail = if core.is_empty() { "" } else { text[text.find(core).unwrap_or(0) + core.len()..].trim() };
        if !lead.is_empty() {
            out.push_str(lead);
            last = Last::Sign;
        }
        if core.is_empty() {
            continue;
        }
        if !core.chars().any(char::is_alphanumeric) {
            // (an arrow, an "=": what goes on in the formula)
            let sign = match core {
                "⟹" | "⇒" => "\\Longrightarrow",
                "→" => "\\rightarrow",
                _ => core,
            };
            formula(&mut out, &mut last, sign);
            last = if sign.starts_with('\\') { Last::Formula } else { Last::Words };
        } else if ["and", "or"].contains(&core) {
            if last != Last::None {
                out.push_str(" \\quad ");
            }
            out.push_str(&format!("\\text{{{core}}}"));
            last = Last::Conj;
        } else {
            // (words as text; figures and signs among them, "= 9.25 × 10",
            // as the formula they are)
            let tokens: Vec<&str> = core.split_whitespace().collect();
            let mut runs: Vec<(bool, Vec<&str>)> = Vec::new();
            for t in tokens {
                let worded = t.chars().any(char::is_alphabetic);
                match runs.last_mut() {
                    Some((w, run)) if *w == worded => run.push(t),
                    _ => runs.push((worded, vec![t])),
                }
            }
            let count = runs.len();
            for (r, (worded, run)) in runs.into_iter().enumerate() {
                let run = run.join(" ");
                if !worded {
                    let m = run.replace('×', "\\times ").replace('·', "\\cdot ").replace('−', "-").replace('∼', "\\sim ").replace('≈', "\\approx ");
                    formula(&mut out, &mut last, m.trim());
                    last = Last::Figures;
                    continue;
                }
                let before = match last {
                    Last::None => "",
                    Last::Formula | Last::Figures => " ",
                    _ => " \\quad ",
                };
                let space = if matches!(last, Last::Formula | Last::Figures) { " " } else { "" };
                let after = if r + 1 < count || (tail.is_empty() && k < end) { " " } else { "" };
                out.push_str(&format!("{before}\\text{{{space}{run}{after}}}"));
                last = Last::Words;
            }
        }
        if !tail.is_empty() {
            out.push_str(tail);
            last = Last::Sign;
        }
    }
    out.trim().to_string()
}

/// An equation and the rest of its line (`line_latex`): "a = b" and ",
/// \\quad c = d." are "a = b, \\quad c = d.".
fn join_line(equation: &str, rest: &str) -> String {
    let rest = rest.trim();
    let (signs, rest) = rest.split_at(rest.find(|c: char| !",;.".contains(c)).unwrap_or(rest.len()));
    let rest = rest.trim_start().strip_prefix("\\quad").map_or(rest, str::trim_start);
    let equation = equation.trim();
    match (equation.is_empty(), rest.is_empty()) {
        (true, _) => rest.to_string(),
        (false, true) => format!("{equation}{signs}"),
        // (a line that goes on "= …" is the equation's second row, under
        // its "=" on the page)
        (false, false) if signs.is_empty() && rest.starts_with('=') && !equation.contains("\\\\") => {
            let mut depth = 0i32;
            let at = equation.char_indices().find(|&(_, c)| {
                depth += match c {
                    '{' | '(' | '[' => 1,
                    '}' | ')' | ']' => -1,
                    _ => 0,
                };
                c == '=' && depth == 0
            });
            match at {
                Some((i, _)) => format!("\\begin{{aligned}}\n{} &{} \\\\\n&{rest}\n\\end{{aligned}}", equation[..i].trim_end(), &equation[i..]),
                None => format!("\\begin{{aligned}}\n& {equation} \\\\\n& \\quad {rest}\n\\end{{aligned}}"),
            }
        }
        // (an equation of several rows: the rest goes on in its last row)
        (false, false) => match equation.rsplit_once("\n\\end{") {
            Some((rows, end)) => format!("{rows}{signs} \\quad {rest}\n\\end{{{end}"),
            None => format!("{equation}{signs} \\quad {rest}"),
        },
    }
}

/// An equation number that the reader of a scan wrote into the formula, at
/// its end, as it stands at the right margin: "A+B=C+D, (4.39)", "… \qquad
/// (6.124)", "& (9.55)" at the end of the last row of an `aligned`. The
/// formula without it, and the number. Only a number of a chapter or an
/// appendix and a count ("4.39", "J.25", "1.2a"), set apart from what is
/// before it (by a space, a comma, a cell's "&"), and the only such in the
/// formula: a formula with a number in each of its rows keeps them.
fn number_written_in(latex: &str) -> Option<(String, String)> {
    // (… also in braces of its own: "= 0. {(4.218)}")
    let unbraced;
    let latex = match latex.trim_end().strip_suffix(")}").and_then(|b| b.rsplit_once("{(")) {
        Some((before, n)) if !n.contains(['(', ')', '{', '}']) => {
            // (the braces of "\text{(2.141)}" go with their \text)
            // (… and so does the "\ " of room before it)
            let before = match before.strip_suffix("\\text") {
                Some(b) => b.strip_suffix("\\ ").filter(|x| !x.ends_with('\\')).unwrap_or(b),
                None => before,
            };
            unbraced = format!("{before} ({n})");
            unbraced.as_str()
        }
        _ => latex,
    };
    let shape = |n: &str| {
        let Some((chapter, count)) = n.split_once('.') else { return false };
        let count = count.strip_suffix(|c: char| c.is_ascii_lowercase()).unwrap_or(count);
        (chapter.len() <= 2 && chapter.bytes().all(|c| c.is_ascii_digit()) && !chapter.is_empty() || chapter.len() == 1 && chapter.bytes().all(|c| c.is_ascii_uppercase()))
            && !count.is_empty()
            && count.len() <= 4
            && count.bytes().all(|c| c.is_ascii_digit())
    };
    // (how many numbers of that shape the formula holds, set apart)
    let apart = |before: &str| before.is_empty() || before.ends_with(|c: char| c.is_whitespace() || "&~,.;".contains(c)) || before.ends_with("\\quad") || before.ends_with("\\qquad");
    let numbers = latex.match_indices('(').filter(|(i, _)| latex[i + 1..].split_once(')').is_some_and(|(n, _)| shape(n)) && apart(&latex[..*i])).count();
    if numbers != 1 {
        return None;
    }
    // (the end of a table of rows is behind the number)
    let mut body = latex.trim_end();
    let mut end = "";
    for env in ["aligned", "split", "gathered", "array", "align*", "eqnarray*"] {
        let close = format!("\\end{{{env}}}");
        if let Some(b) = body.strip_suffix(close.as_str()) {
            (body, end) = (b.trim_end(), &latex[latex.trim_end().len() - close.len()..latex.trim_end().len()]);
            break;
        }
    }
    let body = body.strip_suffix("\\\\").map_or(body, str::trim_end);
    let inner = body.strip_suffix(')')?;
    let open = inner.rfind('(')?;
    let number = &inner[open + 1..];
    if !shape(number) || !apart(&inner[..open]) {
        return None;
    }
    // (a number in brackets that the formula works with: "0.5 \\cdot (2.718)",
    // "= (1.5)")
    let lead = inner[..open].trim_end();
    if lead.ends_with(['=', '+', '-', '(', '^', '_', '{', '<', '>', '/']) || ["\\cdot", "\\times", "\\approx", "\\simeq", "\\equiv"].iter().any(|op| lead.ends_with(op)) {
        return None;
    }
    // (the room and the empty cell it stood in go with it; a comma or a
    // full stop of the formula's own stays)
    let mut before = inner[..open].trim_end();
    loop {
        let shorter = ["\\qquad", "\\quad", "\\,", "\\;", "~", "&"].iter().find_map(|w| before.strip_suffix(w)).map(str::trim_end);
        match shorter {
            Some(b) => before = b,
            None => break,
        }
    }
    let before = before.strip_suffix("\\\\").map_or(before, str::trim_end);
    if before.is_empty() && end.is_empty() {
        return None;
    }
    let bare = if end.is_empty() { before.to_string() } else { format!("{before}\n{end}") };
    Some((bare, number.to_string()))
}

fn plain(inl: &[Inline]) -> String {
    crate::plain(inl)
}

fn has_words(inl: &[Inline]) -> bool {
    inl.iter().any(|i| match i {
        Inline::Text(t) | Inline::Emph(t) | Inline::Strong(t) | Inline::Sup(t) => t.chars().any(char::is_alphanumeric),
        Inline::Math(_) => true,
        _ => false,
    })
}

/// The Latin letter each Cyrillic letter of the same shape stands for.
const TWINS: [(char, char); 26] = [
    ('А', 'A'), ('В', 'B'), ('С', 'C'), ('Е', 'E'), ('Н', 'H'), ('І', 'I'), ('Ј', 'J'), ('К', 'K'), ('М', 'M'), ('О', 'O'), ('Р', 'P'), ('Ѕ', 'S'), ('Т', 'T'),
    ('Х', 'X'), ('У', 'Y'), ('а', 'a'), ('с', 'c'), ('е', 'e'), ('і', 'i'), ('ј', 'j'), ('о', 'o'), ('р', 'p'), ('ѕ', 's'), ('х', 'x'), ('у', 'y'), ('һ', 'h'),
];

/// Words the page reader wrote in Cyrillic letters that look like Latin
/// ones: Zettili's "Туре", "Н" and "В" in a table of the elements, "Р" for
/// a P term. A word all of whose Cyrillic letters have such a twin is
/// written in Latin; a word with any other Cyrillic letter is Cyrillic
/// and stays as it is.
fn latin_twins(t: &str) -> String {
    let cyrillic = |c: char| ('\u{400}'..='\u{4FF}').contains(&c);
    if !t.chars().any(cyrillic) {
        return t.to_string();
    }
    let twin = |c: char| TWINS.iter().find(|(k, _)| *k == c).map(|(_, l)| *l);
    let mut out = String::with_capacity(t.len());
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if word.chars().filter(|&c| cyrillic(c)).all(|c| twin(c).is_some()) {
            out.extend(word.chars().map(|c| if cyrillic(c) { twin(c).unwrap_or(c) } else { c }));
        } else {
            out.push_str(word);
        }
        word.clear();
    };
    for c in t.chars() {
        if c.is_alphabetic() {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

// ---- tables -------------------------------------------------------------

/// The rows and cells of a table as marker read it (`<table>` … `<td>`).
/// None if they do not hold together as a table: fewer than two rows or
/// two columns, rows of unlike length, or too many cells with nothing in
/// them (marker sees tables in empty pages).
fn read_table(html: &str) -> Option<Vec<Vec<crate::Cell>>> {
    let mut rows: Vec<Vec<crate::Cell>> = Vec::new();
    for row in html.split("<tr").skip(1) {
        let row = row.split("</tr>").next().unwrap_or("");
        let mut cells = Vec::new();
        for (k, piece) in row.split("<td").flat_map(|p| p.split("<th")).enumerate() {
            // (what stands before the first cell is the row's own tag)
            if k == 0 {
                continue;
            }
            let Some((tag, rest)) = piece.split_once('>') else { continue };
            let inside = rest.split("</td>").next().unwrap_or("").split("</th>").next().unwrap_or("");
            let span = tag.split("colspan=\"").nth(1).and_then(|v| v.split('"').next()).and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).max(1);
            cells.push(crate::Cell { text: cell_inlines(inside), span, ..Default::default() });
        }
        if !cells.is_empty() {
            rows.push(cells);
        }
    }
    lost_dots(&mut rows);
    short_rows(&mut rows);
    letters_not_digits(&mut rows);
    orbital_letters(&mut rows);
    atoms_as_text(&mut rows);
    let width = |r: &Vec<crate::Cell>| r.iter().map(|c| c.span).sum::<usize>();
    let columns = rows.iter().map(width).max().unwrap_or(0);
    let cells: usize = rows.iter().map(Vec::len).sum();
    let filled = rows.iter().flatten().filter(|c| has_words(&c.text)).count();
    let even = rows.iter().all(|r| width(r) + 1 >= columns);
    (rows.len() >= 2 && columns >= 2 && even && filled * 5 >= cells * 3).then_some(rows)
}

/// What a cell holds, to tell which column it belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum CellKind {
    Empty,
    Number,
    Word,
    Other,
}

fn cell_kind(c: &crate::Cell) -> CellKind {
    let t = crate::plain(&c.text);
    let t = t.trim();
    if t.is_empty() {
        CellKind::Empty
    } else if c.text.iter().all(|i| matches!(i, Inline::Text(_))) && t.chars().all(|c| c.is_ascii_digit() || ".,−-+ ".contains(c)) && t.chars().any(|c| c.is_ascii_digit()) {
        CellKind::Number
    } else if c.text.iter().all(|i| matches!(i, Inline::Text(_))) && t.chars().all(char::is_alphabetic) {
        CellKind::Word
    } else {
        CellKind::Other
    }
}

/// Rows that marker gave fewer cells than the table has columns: it
/// leaves out empty cells, and the row's cells moved left under the wrong
/// headings (Zettili's Table 8.1: only the first element of a shell has
/// the shell's number, and the others had their Z under "Shell"). The
/// empty cells are put back where the row's cells then match their
/// columns best — what the full rows hold in each: numbers, words, or
/// other things — and at the row's end, as before, where no place fits
/// better.
fn short_rows(rows: &mut [Vec<crate::Cell>]) {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    if columns < 3 || rows.iter().flatten().any(|c| c.span != 1) {
        return;
    }
    let full: Vec<&Vec<crate::Cell>> = rows.iter().filter(|r| r.len() == columns).collect();
    if full.len() < 2 {
        return;
    }
    // (what most of the full rows hold in each column)
    let kinds: Vec<CellKind> = (0..columns)
        .map(|k| {
            let mut count: HashMap<CellKind, usize> = HashMap::new();
            for r in &full {
                *count.entry(cell_kind(&r[k])).or_default() += 1;
            }
            count.into_iter().max_by_key(|(kind, n)| (*n, *kind == CellKind::Empty)).map_or(CellKind::Other, |(kind, _)| kind)
        })
        .collect();
    // (how well a row's cells fit, with its missing cells put in at `at`)
    let fits = |r: &Vec<crate::Cell>, at: usize| -> usize {
        let missing = columns - r.len();
        (0..columns)
            .filter(|&k| {
                let kind = if k < at { cell_kind(&r[k]) } else if k < at + missing { CellKind::Empty } else { cell_kind(&r[k - missing]) };
                kind == kinds[k]
            })
            .count()
    };
    // (the place that fits most of the short rows best: the same cell is
    // left out of each of them, also of a row whose own cells would fit
    // another place as well — a "0" for O fits a column of numbers)
    let mut votes: HashMap<usize, usize> = HashMap::new();
    for r in rows.iter().filter(|r| !r.is_empty() && r.len() < columns) {
        if let Some(at) = (0..r.len()).max_by_key(|&at| (fits(r, at), std::cmp::Reverse(at))).filter(|&at| fits(r, at) > fits(r, r.len())) {
            *votes.entry(at).or_default() += 1;
        }
    }
    let Some(at) = votes.into_iter().max_by_key(|(at, n)| (*n, std::cmp::Reverse(*at))).map(|(at, _)| at) else { return };
    for r in rows.iter_mut().filter(|r| !r.is_empty() && r.len() < columns && at < r.len()) {
        if fits(r, at) > fits(r, r.len()) {
            for _ in 0..columns - r.len() {
                r.insert(at, crate::Cell { span: 1, ..Default::default() });
            }
        }
    }
}

/// A "0" in a column of words (the symbols of the elements): the letter O,
/// which the page reader took for the figure.
fn letters_not_digits(rows: &mut [Vec<crate::Cell>]) {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    for k in 0..columns {
        let filled: Vec<CellKind> = rows.iter().filter_map(|r| r.get(k)).map(cell_kind).filter(|&c| c != CellKind::Empty).collect();
        let words = filled.iter().filter(|&&c| c == CellKind::Word).count();
        if filled.len() < 5 || words + 1 < filled.len() {
            continue;
        }
        for r in rows.iter_mut() {
            if let Some(c) = r.get_mut(k) {
                if matches!(c.text.as_slice(), [Inline::Text(t)] if t.trim() == "0") {
                    c.text = vec![Inline::Text("O".into())];
                }
            }
        }
    }
}

/// A column of the letters of orbitals (s, p, d, f, g, h), most of them
/// small as a book sets them: the page reader made some capitals (S, P,
/// Zettili's table of the hydrogen levels); they are small as well.
fn orbital_letters(rows: &mut [Vec<crate::Cell>]) {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let letter = |c: &crate::Cell| match c.text.as_slice() {
        [Inline::Text(t)] if t.trim().chars().count() == 1 && "spdfghSPDFGH".contains(t.trim()) => t.trim().chars().next(),
        _ => None,
    };
    for k in 0..columns {
        let letters: Vec<char> = rows.iter().filter_map(|r| r.get(k)).filter_map(letter).collect();
        let small = letters.iter().filter(|c| c.is_lowercase()).count();
        if letters.len() < 4 || small * 2 <= letters.len() || small == letters.len() {
            continue;
        }
        for r in rows.iter_mut() {
            if let Some(c) = r.get_mut(k) {
                if let Some(l) = letter(c) {
                    c.text = vec![Inline::Text(l.to_lowercase().to_string())];
                }
            }
        }
    }
}

/// The notation of atoms written as a formula, where the same column has
/// it as text: marker reads some cells of a table of the elements as text
/// with raised figures, "[He](2s)<sup>2</sup>", "<sup>1</sup>S<sub>0</sub>",
/// and the others as formulas, "[He](2s)^2(2p)^1", "^{2}P_{1/2}" — set in
/// italics there, the "He" of a formula is no element. Such a formula is
/// written as the text cells are: symbols of elements (a capital and a
/// small letter), orbitals ("2s"), letters of terms, figures, brackets,
/// raised figures and lowered ones (a small formula, as the text cells
/// have them).
fn atoms_as_text(rows: &mut [Vec<crate::Cell>]) {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    for k in 0..columns {
        let texts = rows.iter().filter_map(|r| r.get(k)).filter(|c| c.text.iter().any(|i| matches!(i, Inline::Sup(_))) && c.text.iter().all(|i| matches!(i, Inline::Text(_) | Inline::Sup(_)) || matches!(i, Inline::Math(m) if m.starts_with("_{")))).count();
        if texts == 0 {
            continue;
        }
        for r in rows.iter_mut() {
            let Some(c) = r.get_mut(k) else { continue };
            if let [Inline::Math(m)] = c.text.as_slice() {
                if let Some(text) = atom_text(m) {
                    c.text = text;
                }
            }
        }
    }
}

/// A formula of the notation of atoms as text with raised figures (see
/// [`atoms_as_text`]); None for any other formula.
fn atom_text(tex: &str) -> Option<Vec<Inline>> {
    let t = tex.trim().trim_start_matches("{}");
    let mut out: Vec<Inline> = Vec::new();
    let push_text = |out: &mut Vec<Inline>, s: &str| match out.last_mut() {
        Some(Inline::Text(t)) => t.push_str(s),
        _ => out.push(Inline::Text(s.to_string())),
    };
    let chars: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '^' || c == '_' {
            // (a raised or lowered group: figures and "/")
            let (inside, next) = if chars.get(i + 1) == Some(&'{') {
                let close = chars[i + 2..].iter().position(|&x| x == '}')? + i + 2;
                (chars[i + 2..close].iter().collect::<String>(), close + 1)
            } else {
                (chars.get(i + 1)?.to_string(), i + 2)
            };
            if inside.is_empty() || !inside.chars().all(|x| x.is_ascii_digit() || x == '/') {
                return None;
            }
            if c == '^' {
                out.push(Inline::Sup(inside));
            } else {
                out.push(Inline::Math(format!("_{{{inside}}}")));
            }
            i = next;
        } else if c.is_ascii_alphabetic() {
            // (a symbol of an element, a term's letter, or an orbital's
            // letter right behind its figure)
            let word: String = chars[i..].iter().take_while(|x| x.is_ascii_alphabetic()).collect();
            let after_figure = i > 0 && chars[i - 1].is_ascii_digit();
            let symbol = word.len() <= 2 && word.starts_with(|x: char| x.is_ascii_uppercase()) && word.chars().skip(1).all(|x| x.is_ascii_lowercase());
            let orbital = after_figure && word.len() == 1 && "spdf".contains(word.as_str());
            if !symbol && !orbital {
                return None;
            }
            push_text(&mut out, &word);
            i += word.len();
        } else if c.is_ascii_digit() || "()[]= ".contains(c) {
            push_text(&mut out, &c.to_string());
            i += 1;
        } else {
            return None;
        }
    }
    (out.iter().any(|x| matches!(x, Inline::Sup(_)))).then_some(out)
}

/// The dots of a series that marker's table reader left out: it writes
/// "2, 3, 4,, ∞" where the page has "2, 3, 4, ⋯, ∞" — two commas with
/// nothing between them, which no book prints. The dots are written as a
/// cell of the same column has them that kept them ("\cdots" at the
/// middle of the line's height, "\ldots" on the line), "\ldots" where
/// there is no such cell; the series is a formula, as it is in the cells
/// read whole.
fn lost_dots(rows: &mut [Vec<crate::Cell>]) {
    const DOTS: [&str; 3] = ["\\cdots", "\\ldots", "\\dots"];
    // the items of a series of numbers and letters with one item missing
    let series = |c: &crate::Cell| -> Option<Vec<String>> {
        let [Inline::Text(t)] = c.text.as_slice() else { return None };
        let items: Vec<String> = t.split(',').map(|i| i.trim().to_string()).collect();
        // (a number, a letter, "n+1", "∞": no word)
        let item = |i: &String| i.chars().count() <= 6 && i.chars().all(|c| c.is_alphanumeric() || "∞+-−±'′".contains(c)) && i.chars().filter(|c| c.is_alphabetic()).count() <= 1;
        let whole = items.len() >= 3 && !items[0].is_empty() && !items[items.len() - 1].is_empty();
        (whole && items.iter().filter(|i| i.is_empty()).count() == 1 && items.iter().all(item)).then_some(items)
    };
    for r in 0..rows.len() {
        for k in 0..rows[r].len() {
            let Some(items) = series(&rows[r][k]) else { continue };
            let kept = |d: &str| rows.iter().filter_map(|row| row.get(k)).any(|c| c.text.iter().any(|i| matches!(i, Inline::Math(m) if m.contains(d))));
            let dots = DOTS.into_iter().find(|d| kept(d)).unwrap_or("\\ldots");
            let tex = |i: &String| -> String {
                if i.is_empty() {
                    return dots.to_string();
                }
                i.chars().map(|c| crate::mathtex::sym(c).map_or(c.to_string(), |s| s.trim().to_string())).collect()
            };
            rows[r][k].text = vec![Inline::Math(items.iter().map(tex).collect::<Vec<_>>().join(", "))];
        }
    }
}

/// The equation number of a table that has one: a ruled table can be
/// numbered like an equation, "(16)" beside it at the right margin, and
/// marker reads the number as one more column, empty but for it. That
/// column is taken away again and the number given: it is written under
/// the table as an equation number, so references to it find the table.
fn table_number(rows: &mut [Vec<crate::Cell>]) -> Option<String> {
    let columns = rows.iter().map(Vec::len).max()?;
    if columns < 3 || rows.iter().any(|r| r.iter().any(|c| c.span != 1)) {
        return None;
    }
    let last: Vec<String> = rows.iter().filter(|r| r.len() == columns).map(|r| crate::plain(&r[columns - 1].text).trim().to_string()).collect();
    let mut filled = last.iter().filter(|t| !t.is_empty());
    let (Some(only), None) = (filled.next(), filled.next()) else { return None };
    let number = crate::mathtex::tag_of(only)?;
    for r in rows.iter_mut().filter(|r| r.len() == columns) {
        r.pop();
    }
    Some(number)
}

/// What a cell of marker's table holds. marker writes a cell's formulas
/// as LaTeX among its words, unmarked ("Maxwell f^2 \\sim a \\partial^2 a"):
/// a run of pieces with "\\", "^", "_" or "=" in them is a formula, and
/// the single letters and numbers beside them belong to it.
fn cell_inlines(html: &str) -> Vec<Inline> {
    let marked = all_inline(html);
    let mut out: Vec<Inline> = Vec::new();
    for i in marked {
        let Inline::Text(t) = &i else {
            out.push(i);
            continue;
        };
        let words: Vec<&str> = t.split_whitespace().collect();
        let sure = |w: &str| w.contains('\\') || w.contains('^') || w.contains('_') || w.contains('=') || w == "~";
        let small = |w: &str| {
            let core = w.trim_matches(|c: char| "()[],.".contains(c));
            core.chars().count() <= 1 || core.chars().all(|c| c.is_ascii_digit()) || ["+", "-", "−", "/"].contains(&w)
        };
        // which words are in a formula: the sure ones, and small ones that
        // touch them
        let mut math: Vec<bool> = words.iter().map(|w| sure(w)).collect();
        for _ in 0..words.len() {
            for k in 0..words.len() {
                let beside = (k > 0 && math[k - 1]) || math.get(k + 1).copied().unwrap_or(false);
                if !math[k] && small(words[k]) && beside {
                    math[k] = true;
                }
            }
        }
        let mut k = 0;
        while k < words.len() {
            let end = (k..words.len()).find(|j| math[*j] != math[k]).unwrap_or(words.len());
            let piece = words[k..end].join(" ");
            // (the space the words had before them, or between two pieces)
            if !out.is_empty() && (k > 0 || t.starts_with(char::is_whitespace)) {
                push_text(&mut out, Inline::Text(" ".into()));
            }
            if math[k] {
                out.push(Inline::Math(piece));
            } else {
                push_text(&mut out, Inline::Text(piece));
            }
            k = end;
        }
        if t.ends_with(char::is_whitespace) && !words.is_empty() {
            push_text(&mut out, Inline::Text(" ".into()));
        }
    }
    tidy(out)
}

// ---- symbols in sentences ----------------------------------------------

/// marker writes most formulas in a sentence as formulas, but leaves the
/// plainest as text: "J(x)", a lone "m", "h = 1". They are found by their
/// shape, with caution (a letter can be an initial, a label, a unit):
///
/// * a letter or two with what they are a function of in brackets right
///   behind: "J(x)", "W(J)", "D(x-y)", "SU(2)";
/// * a single letter other than "a", "A", "I" — not an initial ("S.
///   Coleman"), not a label ("(b)", "b)", "Appendix B", "Part V"), not a
///   unit behind a number;
/// * a short relation written without spaces ("m=0");
/// * and what such a symbol is set equal to, added to, and so on, with
///   spaces: "h = 1", "x + y".
fn symbols(inl: Vec<Inline>) -> Vec<Inline> {
    const BEFORE_LABEL: [&str; 16] =
        ["part", "chapter", "appendix", "appendixes", "section", "volume", "vol", "table", "figure", "fig", "exercise", "problem", "type", "class", "case", "step"];
    const OPERATORS: [&str; 10] = ["=", "+", "-", "−", "<", ">", "≈", "→", "×", "≡"];
    let short_letters = |t: &str| t.split(|c: char| !c.is_alphabetic()).all(|run| run.chars().count() <= 2);
    // (prefix, the word itself, suffix) of a word with its punctuation
    let cut = |w: &str| -> (String, String, String) {
        let open: String = w.chars().take_while(|c| "(\"“‘[".contains(*c)).collect();
        let rest = &w[open.len()..];
        let mut core = rest.trim_end_matches(|c: char| ".,;:!?\"”’]".contains(c)).to_string();
        // (a closing bracket that has no opening one in the word is punctuation)
        while core.ends_with(')') && core.matches(')').count() > core.matches('(').count() {
            core.pop();
            core = core.trim_end_matches(|c: char| ".,;:!?\"”’]".contains(c)).to_string();
        }
        let close = rest[core.len()..].to_string();
        (open, core, close)
    };
    let function = |core: &str| -> bool {
        let Some(at) = core.find('(') else { return false };
        let (head, args) = (&core[..at], &core[at..]);
        let head_ok = (1..=3).contains(&head.chars().count()) && head.chars().all(|c| c.is_ascii_alphabetic()) && (head.chars().count() <= 2 || head.chars().all(|c| c.is_ascii_uppercase()));
        let inside = args.trim_start_matches('(').trim_end_matches(')');
        head_ok
            && args.ends_with(')')
            && args.matches('(').count() == args.matches(')').count()
            && !inside.is_empty()
            && args.chars().count() <= 16
            && args.chars().all(|c| c.is_alphanumeric() || "()+-−*/=^_'′,.".contains(c))
            && short_letters(args)
    };
    let relation = |core: &str| -> bool {
        let n = core.chars().count();
        (3..=12).contains(&n)
            && core.contains('=')
            && !core.starts_with('=')
            && !core.ends_with('=')
            && core.chars().all(|c| c.is_alphanumeric() || "()+-−*/=^_'′".contains(c))
            && short_letters(core)
            && core.chars().any(char::is_alphabetic)
    };
    let tex = |t: &str| t.replace('′', "'").replace('−', "-");
    let mut out: Vec<Inline> = Vec::new();
    for i in inl {
        let Inline::Text(text) = &i else {
            out.push(i);
            continue;
        };
        let words: Vec<&str> = text.split(' ').collect();
        let parts: Vec<(String, String, String)> = words.iter().map(|w| cut(w)).collect();
        let number = |k: usize| parts.get(k).is_some_and(|p| !p.1.is_empty() && p.1.chars().all(|c| c.is_ascii_digit() || c == '.'));
        // which words are symbols by themselves
        let symbol: Vec<bool> = (0..words.len())
            .map(|k| {
                let (open, core, close) = &parts[k];
                if function(core) || relation(core) {
                    return true;
                }
                let mut c = core.chars();
                let (Some(letter), None) = (c.next(), c.next()) else { return false };
                if !letter.is_ascii_alphabetic() || "aAI".contains(letter) {
                    return false;
                }
                let before = k.checked_sub(1).map(|j| parts[j].1.to_lowercase()).unwrap_or_default();
                let next_capital = parts.get(k + 1).is_some_and(|p| p.1.starts_with(char::is_uppercase));
                let initial = letter.is_uppercase() && close.starts_with('.') && (next_capital || k == 0);
                let label = (open.contains('(') || close.starts_with(')')) || BEFORE_LABEL.contains(&before.as_str());
                // (the series of a journal in a work cited: "Phys. Rev. B 83",
                // "Nuclear Physics B, 33")
                let series = letter.is_uppercase() && ["rev", "lett", "phys", "physics"].contains(&before.as_str()) && (close.starts_with([',', '.']) || number(k + 1));
                let label = label || series;
                let unit = k > 0 && number(k - 1) && parts[k - 1].2.is_empty();
                // ("Figure IV.7.1a and b")
                let sublabel = k >= 2 && before == "and" && parts[k - 2].1.chars().rev().nth(1).is_some_and(|c| c.is_ascii_digit());
                !(initial || label || unit || sublabel)
            })
            .collect();
        // "a" is a symbol where it stands with one: "a and b", "a, b"
        let mut symbol = symbol;
        for k in 0..words.len() {
            let list = |j: usize| words.get(j).is_some_and(|w| matches!(*w, "and" | "or" | "to"));
            let single = |j: usize| symbol.get(j).copied().unwrap_or(false) && parts[j].1.chars().count() == 1;
            if parts[k].1 == "a" && parts[k].0.is_empty() {
                let ahead = (list(k + 1) && single(k + 2) && parts[k].2.is_empty()) || (parts[k].2 == "," && single(k + 1));
                let behind = k >= 2 && list(k - 1) && single(k - 2);
                symbol[k] = ahead || behind;
            }
        }
        let mut piece = String::new();
        let flush = |piece: &mut String, out: &mut Vec<Inline>| {
            if !piece.is_empty() {
                push_text(out, Inline::Text(std::mem::take(piece)));
            }
        };
        let mut k = 0;
        while k < words.len() {
            if !symbol[k] {
                piece.push_str(words[k]);
                if k + 1 < words.len() {
                    piece.push(' ');
                }
                k += 1;
                continue;
            }
            // the symbol, and what it is set equal to, added to …
            let (open, core, mut close) = parts[k].clone();
            let mut formula = tex(&core);
            let mut end = k;
            while close.is_empty() && end + 2 < words.len() && OPERATORS.contains(&words[end + 1]) && (symbol[end + 2] || number(end + 2)) && parts[end + 2].0.is_empty() {
                formula.push_str(&format!(" {} {}", tex(words[end + 1]), tex(&parts[end + 2].1)));
                close = parts[end + 2].2.clone();
                end += 2;
            }
            piece.push_str(&open);
            flush(&mut piece, &mut out);
            out.push(Inline::Math(formula));
            piece.push_str(&close);
            if end + 1 < words.len() {
                piece.push(' ');
            }
            k = end + 1;
        }
        flush(&mut piece, &mut out);
    }
    out
}

// ---- page numbers -------------------------------------------------------

fn roman(t: &str) -> Option<i32> {
    let v = |c| match c {
        'i' => 1,
        'v' => 5,
        'x' => 10,
        'l' => 50,
        'c' => 100,
        _ => 0,
    };
    let d: Vec<i32> = t.chars().map(v).collect();
    if d.is_empty() || d.contains(&0) {
        return None;
    }
    Some((0..d.len()).map(|i| if d.get(i + 1).is_some_and(|n| *n > d[i]) { -d[i] } else { d[i] }).sum())
}

fn to_roman(mut n: i32) -> String {
    let mut s = String::new();
    for (v, r) in [(100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")] {
        while n >= v {
            s.push_str(r);
            n -= v;
        }
    }
    s
}

/// The printed page number in a running head or foot: the head or foot is
/// the number, or starts or ends with it. (true: in roman numerals.)
fn number_in(text: &str) -> Option<(bool, i32)> {
    // (roman numerals are sometimes read in Cyrillic letters that look the same)
    let text: String = text.chars().map(|c| match c { 'х' => 'x', 'і' => 'i', 'Х' => 'X', 'І' => 'I', 'с' => 'c', c => c }).collect();
    let words: Vec<&str> = text.split_whitespace().collect();
    let read = |w: &&str| -> Option<(bool, i32)> {
        if crate::pages::is_arabic(w) {
            return Some((false, w.parse().ok()?));
        }
        // (alone, also in capitals; beside the words of a head only in
        // small letters and of two letters or more: "xii Preface", but
        // not "MIX", "Part I")
        let alone = words.len() == 1 && crate::pages::is_roman(&w.to_lowercase());
        // ("x Contents": one letter beside a word or two)
        (alone || (crate::pages::is_roman(w) && (w.len() >= 2 || words.len() <= 3))).then(|| roman(&w.to_lowercase())).flatten().map(|n| (true, n))
    };
    let found = [words.first(), words.last()].into_iter().flatten().find_map(read);
    found
}

/// The printed number of each page. A page that shows none (the first of
/// a chapter), or one read wrong, goes by its neighbours: printed numbers
/// run with the pages.
fn labels(pages: &[PageRead]) -> Vec<Option<String>> {
    let seen: Vec<Option<(bool, i32)>> = pages
        .iter()
        .map(|p| p.blocks.iter().filter(|b| b.kind == "PageHeader" || b.kind == "PageFooter").find_map(|b| number_in(&plain(&all_inline(&b.html)))))
        .collect();
    // (kind of numerals, number less the page's place) of each page
    let offset = |i: usize| seen[i].map(|(r, n)| (r, n - i as i32));
    let labels = (0..pages.len())
        .map(|i| {
            let mut votes: std::collections::HashMap<(bool, i32), (usize, usize)> = Default::default();
            for j in i.saturating_sub(6)..(i + 7).min(pages.len()) {
                if let Some(o) = offset(j) {
                    let v = votes.entry(o).or_insert((0, usize::MAX));
                    v.0 += 1;
                    v.1 = v.1.min(i.abs_diff(j));
                }
            }
            // what most pages around say; the nearest, if they are even
            let best = votes.into_iter().filter(|(_, (n, _))| *n >= 2).max_by_key(|(_, (n, near))| (*n, std::cmp::Reverse(*near))).map(|(o, _)| o);
            let (is_roman, n) = match (best, seen[i]) {
                (Some((r, o)), _) => (r, o + i as i32),
                (None, Some(own)) => own,
                (None, None) => return None,
            };
            (n > 0).then(|| if is_roman { to_roman(n) } else { n.to_string() })
        })
        .collect();
    // pages without numbers after the last numbered one (an index) count on
    let mut labels: Vec<Option<String>> = labels;
    for i in 1..labels.len() {
        if let (None, Some(Ok(n))) = (&labels[i], labels[i - 1].as_ref().map(|l| l.parse::<u32>())) {
            if seen[i].is_none() {
                labels[i] = Some((n + 1).to_string());
            }
        }
    }
    labels
}

// ---- headings -----------------------------------------------------------

/// "Chapter 3", "Part II", "Appendix A": a title that says what it heads.
fn names_chapter(t: &str) -> bool {
    let mut w = t.split_whitespace();
    matches!(w.next().map(str::to_lowercase).as_deref(), Some("chapter" | "part" | "appendix")) && w.next().is_some_and(|n| n.len() <= 6)
}

/// The type sizes of the book's headings: of each heading (by its place
/// in `heights`) the size of its kind. A heading's height says its size
/// only roughly, so sizes close together are one kind. `heights`: the
/// height of the heading's block and its number of lines.
fn sizes(heights: &[(f32, usize)]) -> Vec<f32> {
    // the kinds: from the headings of one line
    let mut single: Vec<f32> = heights.iter().filter(|h| h.1 <= 1).map(|h| h.0).collect();
    single.sort_by(f32::total_cmp);
    let mut kinds: Vec<Vec<f32>> = Vec::new();
    for h in single {
        match kinds.last_mut() {
            // (within an eighth of the kind's first: the same type)
            Some(k) if h <= k[0] * 1.125 => k.push(h),
            _ => kinds.push(vec![h]),
        }
    }
    let kinds: Vec<f32> = kinds.iter().map(|k| k[k.len() / 2]).collect();
    let nearest = |h: f32| kinds.iter().copied().min_by(|a, b| (a / h).ln().abs().total_cmp(&(b / h).ln().abs()));
    heights
        .iter()
        .map(|&(h, lines)| {
            let size = if lines <= 1 {
                nearest(h)
            } else {
                // several lines: between the height shared out evenly and
                // the height of lines set far apart
                let (low, high) = (h / (1.0 + 1.6 * (lines - 1) as f32), h / lines as f32);
                kinds.iter().copied().filter(|k| *k >= low * 0.95 && *k <= high * 1.05).max_by(f32::total_cmp).or_else(|| nearest((low * high).sqrt()))
            };
            (size.unwrap_or(h) * PX * 10.0).round() / 10.0
        })
        .collect()
}

/// The type sizes given to chapter titles and to the headings inside a
/// chapter, where they are told apart by their place (see [`openers`]).
const CHAPTER: f32 = 30.0;
const SECTION: f32 = 19.5;

/// The heading a page opens with.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Opener {
    /// which block of the page it is
    at: usize,
    /// the block of its title, if it only says "Chapter 3"
    title: Option<usize>,
    /// it is the title of a chapter (not one of the title pages, the
    /// preface, the contents, which come before the first chapter)
    chapter: bool,
}

/// The chapter openings of a book with running heads: a page that starts
/// with a heading and has no running head starts a chapter (the height of
/// a heading's box says too little about its type size to tell a chapter
/// title from a section's: it depends on the letters in it). In a book
/// whose chapters say so ("Chapter 3", "Part II"), what opens a page
/// before the first of them is front matter. None for a book without
/// running heads: there the headings go by their sizes.
fn openers(pages: &[PageRead]) -> Option<Vec<Option<Opener>>> {
    let has_head = |p: &PageRead| p.blocks.iter().any(|b| b.kind == "PageHeader");
    if pages.len() < 4 || pages.iter().filter(|p| has_head(p)).count() * 2 < pages.len() {
        return None;
    }
    let text = |b: &Raw| plain(&all_inline(&b.html));
    let mut out: Vec<Option<Opener>> = pages
        .iter()
        .map(|p| {
            let at = p.blocks.iter().position(|b| b.kind != "PageHeader" && b.kind != "PageFooter")?;
            if has_head(p) || p.blocks[at].kind != "SectionHeader" {
                return None;
            }
            // "Chapter I.5" alone, its title in the heading under it
            let t = text(&p.blocks[at]);
            // (or a heading nobody could read)
            let alone = (names_chapter(&t) && t.split_whitespace().count() <= 2) || !t.chars().any(char::is_alphanumeric);
            let title = (at + 1 < p.blocks.len() && alone && p.blocks[at + 1].kind == "SectionHeader").then_some(at + 1);
            Some(Opener { at, title, chapter: names_chapter(&t) })
        })
        .collect();
    let named = out.iter().position(|o| o.is_some_and(|o| o.chapter));
    for (i, o) in out.iter_mut().enumerate() {
        if let Some(o) = o {
            o.chapter = named.is_none_or(|first| i >= first);
        }
    }
    Some(out)
}

// ---- tables of contents -------------------------------------------------

/// A contents entry as these functions make it.
fn entry(title: String, page: String, left: f32, part: bool) -> TocEntry {
    TocEntry { title: vec![Inline::Text(title)], page, left, size: if part { BODY + 3.0 } else { BODY }, columns: false, number: String::new(), label: Vec::new(), part }
}

/// Is this what stands in the first column of a table of contents: the
/// number of a chapter ("I.5", "12", "A", "VIII.2")?
fn chapter_mark(t: &str) -> bool {
    let n = t.chars().count();
    (1..=8).contains(&n)
        && !t.contains(' ')
        && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '.')
        && (t.chars().any(|c| c.is_ascii_digit()) || (n <= 4 && t.chars().all(|c| c.is_ascii_uppercase() || c == '.')))
}

/// The entries of a table of contents given line by line, laid out as on
/// the page ("I.1     Who Needs It? . . .     3"); None if the lines are no
/// such table. A number that stands apart in front of a title is the
/// entry's number (the first column of contents set in columns).
fn contents(lines: &[String]) -> Option<Vec<TocEntry>> {
    let mut entries: Vec<TocEntry> = Vec::new();
    let mut with_page = 0;
    for line in lines {
        let indent = line.chars().take_while(|c| *c == ' ').count() as f32;
        // what stands apart on the line (two spaces or more between)
        let leaders = |w: &&str| !w.chars().all(|c| c == '.' || c == '·' || c == '…' || c == ' ');
        let mut fields: Vec<String> =
            line.split("  ").map(str::trim).filter(|f| !f.is_empty()).map(|f| f.split_whitespace().filter(leaders).collect::<Vec<_>>().join(" ")).filter(|f| !f.is_empty()).collect();
        // the page: the last of them, or the last word
        let mut page = None;
        if fields.len() > 1 && fields.last().is_some_and(|f| crate::pages::is_page_number(f)) {
            page = fields.pop();
        } else if let Some((rest, last)) = fields.last().and_then(|f| f.rsplit_once(' ')).map(|(a, b)| (a.to_string(), b.to_string())) {
            if crate::pages::is_page_number(&last) {
                *fields.last_mut().unwrap() = rest;
                page = Some(last);
            }
        }
        let number = if fields.len() >= 2 && indent < 4.0 && chapter_mark(&fields[0]) { fields.remove(0) } else { String::new() };
        let title = fields.join(" ").trim_end_matches(['.', ' ']).to_string();
        if !title.chars().any(char::is_alphabetic) {
            continue;
        }
        with_page += page.is_some() as usize;
        // (a line in capitals without a page: the name of a part, which
        // goes on under "PART I")
        let part = page.is_none() && number.is_empty() && !title.chars().any(char::is_lowercase);
        if let (true, Some(before)) = (part, entries.last_mut().filter(|e| e.part && names_chapter(&crate::plain(&e.title)))) {
            let first = crate::plain(&before.title);
            before.label = vec![Inline::Text(format!("{first} ")), Inline::Break, Inline::Text(title.clone())];
            before.title = vec![Inline::Text(format!("{first} {title}"))];
            continue;
        }
        // (a title too long for its line goes on in the next, where its page is)
        if let Some(before) = entries.last_mut().filter(|e| e.page.is_empty() && !e.part && !part && number.is_empty()) {
            before.title = vec![Inline::Text(format!("{} {}", crate::plain(&before.title), title))];
            before.page = page.unwrap_or_default();
            continue;
        }
        let mut e = entry(title, page.unwrap_or_default(), if part { 0.0 } else { (indent / 4.0).round() * 12.0 }, part);
        e.number = number;
        entries.push(e);
    }
    (entries.len() >= 3 && with_page * 2 >= entries.len()).then_some(entries)
}

/// "Chapter I.5: Coulomb and Newton" as the contents set it in columns:
/// the number, and the title without it.
fn numbered(title: &str) -> Option<(String, String)> {
    let (head, rest) = title.split_once(": ")?;
    let mut words = head.split_whitespace();
    let (kind, number) = (words.next()?.to_lowercase(), words.next()?);
    (words.next().is_none() && matches!(kind.as_str(), "chapter" | "appendix") && chapter_mark(number)).then(|| (number.to_string(), rest.trim().to_string()))
}

/// The contents know the book's titles less well than the book does: they
/// are read from the PDF's own text, which has "It9" for "It?" and loses a
/// letter here and there. `opened`: the titles that open a page, in the
/// book's order, with the page's printed number. An entry whose page
/// opens with a title is that title (in contents set in columns: its
/// number in the first column, the rest in the second); a part's name is
/// the title that opens the part, before the chapter that follows it.
fn name_entries(blks: &mut [Blk], opened: &[(Option<String>, Vec<Inline>)]) {
    let columns = blks.iter().any(|b| matches!(&b.block, Block::Toc(e) if e.iter().filter(|e| !e.number.is_empty()).count() >= 3));
    let at_page = |page: &str| opened.iter().position(|(label, _)| !page.is_empty() && label.as_deref() == Some(page));
    let mut all: Vec<&mut TocEntry> = blks.iter_mut().filter_map(|b| if let Block::Toc(e) = &mut b.block { Some(e.iter_mut()) } else { None }).flatten().collect();
    for k in 0..all.len() {
        all[k].columns = columns;
        if all[k].part {
            // the part that the next entry's chapter comes right after
            let next = all[k + 1..].iter().find(|e| !e.part).and_then(|e| at_page(&e.page));
            if let Some((_, title)) = next.and_then(|j| j.checked_sub(1)).map(|j| &opened[j]).filter(|(_, t)| names_chapter(&plain(t))) {
                // (the words as the part's own page has them, in the
                // lines the contents set them in: "PART IV", and under it
                // the part's name)
                let words = plain(title);
                let first = match all[k].label.first() {
                    Some(Inline::Text(t)) if all[k].label.contains(&Inline::Break) => t.split_whitespace().count(),
                    _ => 2,
                };
                let mut w = words.split_whitespace();
                let head: Vec<&str> = w.by_ref().take(first).collect();
                let rest: Vec<&str> = w.collect();
                all[k].label = if rest.is_empty() { vec![Inline::Text(words.clone())] } else { vec![Inline::Text(format!("{} ", head.join(" "))), Inline::Break, Inline::Text(rest.join(" "))] };
                all[k].title = vec![Inline::Text(words)];
            }
        } else if let Some((_, title)) = at_page(&all[k].page).map(|j| &opened[j]) {
            let words = plain(title);
            match numbered(&words).filter(|_| columns) {
                Some((number, rest)) => {
                    // (the title without "Chapter I.5: ", its formulas kept)
                    let mut label = title.clone();
                    let cut = words.len() - rest.len();
                    match label.first_mut() {
                        Some(Inline::Text(t)) if t.len() >= cut && t.is_char_boundary(cut) => *t = t[cut..].to_string(),
                        _ => label = vec![Inline::Text(rest)],
                    }
                    (all[k].number, all[k].label) = (number, label);
                }
                // (a number the contents have and the title has not stays)
                None if !all[k].number.is_empty() && !words.starts_with(&all[k].number) => all[k].label = title.clone(),
                None => all[k].number.clear(),
            }
            all[k].title = title.clone();
        } else if !all[k].number.is_empty() && !columns {
            // (contents in a list: the number is part of the title)
            let whole = format!("{} {}", all[k].number, plain(&all[k].title));
            all[k].title = vec![Inline::Text(whole)];
            all[k].number.clear();
        }
    }
}

// ---- the blocks ---------------------------------------------------------

/// A footnote: its mark and its text.
fn footnote(html: &str) -> Option<(String, Vec<Inline>)> {
    let mut inl = all_inline(html);
    let label = match inl.first() {
        Some(Inline::Sup(l)) => {
            let l = l.clone();
            inl.remove(0);
            l
        }
        Some(Inline::Text(t)) => {
            // "1 When I took …", "* See …"
            let mark: String = t.chars().take_while(|c| c.is_ascii_digit() || "*†‡§".contains(*c)).collect();
            if mark.is_empty() || mark.len() > 3 {
                return None;
            }
            let rest = t[mark.len()..].trim_start().to_string();
            inl[0] = Inline::Text(rest);
            mark
        }
        // (the number read as a formula that is nothing but an exponent:
        // "^{42}", "<sup>^3</sup>")
        Some(Inline::Math(m)) => {
            let mark = m.replace("<sup>", "").replace("</sup>", "");
            let mark = mark.trim().strip_prefix('^')?.trim_matches(|c| c == '{' || c == '}').to_string();
            if mark.is_empty() || mark.len() > 3 || !mark.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            inl.remove(0);
            mark
        }
        _ => return None,
    };
    Some((label, tidy(inl)))
}

/// The footnotes that marker handed on without a number, and one whose
/// number it misread, by the numbers of the notes around them — the notes
/// of the book in their order, which a chapter counts from 1. Without it
/// such a note is a paragraph of the page's text, standing after the
/// page's last line and in the way of a sentence that goes on over the
/// page. Only where the numbers leave no doubt:
///
/// * A number out of its order between two that leave room for exactly
///   one ("57", "56", and "59" opens the next page): the number between.
/// * Notes without a number where exactly as many numbers are missing
///   (after 5 and before 8: 6 and 7; before the 2 that follows a higher
///   number or none, at a chapter's beginning: 1). Each is given its
///   number as marker writes one, raised, at its start.
/// * Notes without a number right under a numbered note of their page,
///   where no number is missing (the next note is the next number): more
///   lines of that note — a second work cited, set on a line of its own.
///   They are joined to it, each on its line.
fn number_notes(pages: &mut [PageRead]) {
    // (page, block, the note's number, whether it has a mark of any kind)
    let mut notes: Vec<(usize, usize, Option<u32>, bool)> = Vec::new();
    for (pi, page) in pages.iter().enumerate() {
        for (bi, b) in page.blocks.iter().enumerate().filter(|(_, b)| b.kind == "Footnote") {
            let label = footnote(&b.html).map(|n| n.0);
            notes.push((pi, bi, label.as_ref().and_then(|l| l.parse().ok()), label.is_some()));
        }
    }
    let before = |notes: &[(usize, usize, Option<u32>, bool)], k: usize| notes[..k].iter().rev().find_map(|x| x.2.map(|n| (n, x.0)));
    let after = |notes: &[(usize, usize, Option<u32>, bool)], k: usize| notes[k..].iter().find_map(|x| x.2.map(|n| (n, x.0)));
    for k in 0..notes.len() {
        let (pi, bi, Some(n), _) = notes[k] else { continue };
        let (Some((a, pa)), Some((c, pc))) = (before(&notes, k), after(&notes, k + 1)) else { continue };
        if c != a + 2 || (a < n && n < c) || pi - pa > 1 || pc - pi > 1 {
            continue;
        }
        let fixed = pages[pi].blocks[bi].html.replacen(&n.to_string(), &(a + 1).to_string(), 1);
        if footnote(&fixed).is_some_and(|(label, _)| label == (a + 1).to_string()) {
            pages[pi].blocks[bi].html = fixed;
            notes[k].2 = Some(a + 1);
        }
    }
    let mut joined: Vec<(usize, usize)> = Vec::new();
    let mut k = 0;
    while k < notes.len() {
        let end = (k..notes.len()).find(|j| notes[*j].3).unwrap_or(notes.len());
        if end == k {
            k += 1;
            continue;
        }
        // (the notes k..end have no mark of any kind)
        let (a, b) = (before(&notes, k).map(|x| x.0), after(&notes, end).map(|x| x.0));
        let number = |pages: &mut [PageRead], first: u32| {
            for (n, j) in (first..).zip(k..end) {
                let html = &mut pages[notes[j].0].blocks[notes[j].1].html;
                let at = if html.starts_with("<p") { html.find('>').map_or(0, |i| i + 1) } else { 0 };
                html.insert_str(at, &format!("<sup>{n}</sup>"));
            }
        };
        // (the numbered note right above them, on their page)
        let above = k.checked_sub(1).map(|j| notes[j]).filter(|x| x.2.is_some() && x.2 == a && notes[k..end].iter().all(|y| y.0 == x.0));
        match (a, b) {
            (Some(a), Some(b)) if b > a && (b - a - 1) as usize == end - k => number(pages, a + 1),
            (a, Some(b)) if a.is_none_or(|a| b <= a) && b >= 2 && (b - 1) as usize == end - k => number(pages, 1),
            (Some(a), Some(b)) if b == a + 1 && above.is_some() => {
                let (pi, note, ..) = above.unwrap();
                for &(_, bi, ..) in &notes[k..end] {
                    let line = pages[pi].blocks[bi].clone();
                    let inner = line.html.strip_prefix("<p").and_then(|h| h.split_once('>')).map_or(line.html.as_str(), |h| h.1);
                    let inner = inner.strip_suffix("</p>").unwrap_or(inner).trim();
                    let to = &mut pages[pi].blocks[note];
                    let whole = to.html.strip_suffix("</p>").map(str::to_string);
                    to.html = match whole {
                        Some(open) => format!("{open}<br>{inner}</p>"),
                        None => format!("{}<br>{inner}", to.html),
                    };
                    (to.bottom, to.lines) = (to.bottom.max(line.bottom), to.lines + line.lines.max(1));
                    (to.left, to.right) = (to.left.min(line.left), to.right.max(line.right));
                    joined.push((pi, bi));
                }
            }
            _ => {}
        }
        k = end;
    }
    joined.sort();
    for (pi, bi) in joined.into_iter().rev() {
        pages[pi].blocks.remove(bi);
    }
}

/// The line a publisher sets at the foot of every chapter's first page
/// ("Quantum Mechanics: Concepts and Applications, Third Edition. … © 2022
/// John Wiley & Sons Ltd. Published 2022 by …") is no paragraph of the
/// text, which may go on over the page behind it, and no numbered note:
/// it is a line at the page's foot, written with the page's footnotes,
/// under them, without a number ("FootLine"; see [`build`]). It is the
/// lowest thing on its page, in the page's lower quarter, a few lines of
/// text (or what marker calls a footnote, without a number), and the foot
/// of two other pages says the same, word for word.
fn repeated_foot_lines(pages: &mut [PageRead]) {
    let said = |b: &Raw| plain(&all_inline(&b.html)).split_whitespace().collect::<Vec<_>>().join(" ");
    let body = |b: &Raw| b.kind != "PageHeader" && b.kind != "PageFooter";
    // (the block at the foot of each page, if it may be such a line)
    let foot = |page: &PageRead| {
        let at = (0..page.blocks.len()).filter(|i| body(&page.blocks[*i])).max_by(|a, b| page.blocks[*a].top.total_cmp(&page.blocks[*b].top))?;
        let b = &page.blocks[at];
        let lowest = page.blocks.iter().enumerate().all(|(i, o)| i == at || !body(o) || o.bottom <= b.top + 3.0);
        let line = (b.kind == "Text" || (b.kind == "Footnote" && footnote(&b.html).is_none())) && b.lines <= 3 && b.bottom - b.top <= 40.0;
        (lowest && line && b.top >= 0.75 * page.height).then(|| (at, said(b))).filter(|(_, t)| t.split_whitespace().count() >= 6)
    };
    let feet: Vec<Option<(usize, String)>> = pages.iter().map(foot).collect();
    let mut count: HashMap<&str, usize> = HashMap::new();
    for (_, line) in feet.iter().flatten() {
        *count.entry(line.as_str()).or_default() += 1;
    }
    for (pi, (at, line)) in feet.iter().enumerate().filter_map(|(pi, f)| f.as_ref().map(|f| (pi, f))) {
        if count[line.as_str()] >= 3 {
            pages[pi].blocks[*at].kind = "FootLine".into();
        }
    }
}

/// Program code, by what only code is full of: braces, semicolons,
/// assignments, calls, arrows, the words of a language.
fn looks_like_code(t: &str) -> bool {
    let words = t.split_whitespace().count().max(1);
    let signs = t.matches(['{', '}', ';']).count() + t.matches(" = ").count() + t.matches("()").count() + t.matches("->").count() + t.matches("==").count();
    let keywords = t.split(|c: char| !c.is_alphanumeric() && c != '#').filter(|w| ["def", "return", "import", "#include", "void", "int", "function", "printf", "print", "elif", "endif", "var", "const", "fn", "let"].contains(w)).count();
    (signs + 2 * keywords) * 5 >= words && signs + keywords >= 3
}

/// A page set in two columns (an index): the blocks of its left and of
/// its right column, each from the top down. The blocks of text stand
/// either left or right of the middle, a good part of the page's height
/// on both sides; what spans the page (a title, a line under it) is in
/// neither.
fn columns(page: &PageRead) -> Option<(Vec<usize>, Vec<usize>)> {
    let (mut left, mut right): (Vec<usize>, Vec<usize>) = Default::default();
    for (i, b) in page.blocks.iter().enumerate().filter(|(_, b)| matches!(b.kind.as_str(), "Text" | "TextInlineMath" | "ListItem") && has_words(&all_inline(&b.html))) {
        if b.right <= 0.54 * page.width {
            left.push(i);
        } else if b.left >= 0.46 * page.width {
            right.push(i);
        } else if b.bottom > 0.3 * page.height {
            // (text across the page, not at its top: no columns)
            return None;
        }
    }
    let height = |c: &[usize]| c.iter().map(|i| page.blocks[*i].bottom - page.blocks[*i].top).sum::<f32>();
    if height(&left) < 0.25 * page.height || height(&right) < 0.25 * page.height {
        return None;
    }
    // (a short left block at the very top beside nothing is a running head)
    let top = |i: &usize| page.blocks[*i].top;
    left.sort_by(|a, b| top(a).total_cmp(&top(b)));
    right.sort_by(|a, b| top(a).total_cmp(&top(b)));
    Some((left, right))
}

/// The entries of a column of an index, from a block of it: a line set
/// in from the others goes on from the line before; a block whose lines
/// are not known is one entry.
fn entries(b: &Raw) -> Vec<Vec<Inline>> {
    if b.text.len() < 2 {
        return vec![all_inline(&b.html)];
    }
    let least = b.indents.iter().copied().min().unwrap_or(0);
    let lines: Vec<(bool, String)> = b.text.iter().enumerate().map(|(k, line)| (b.indents.get(k).is_some_and(|i| *i > least + 1), line.clone())).collect();
    join_lines(&lines)
}

/// The entries of lines of which some go on from the line before.
fn join_lines(lines: &[(bool, String)]) -> Vec<Vec<Inline>> {
    // words written with a hyphen somewhere in these lines ("meson-meson")
    let hyphened: std::collections::HashSet<String> = lines
        .iter()
        .flat_map(|(_, l)| l.split_whitespace())
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
        .filter(|w| w.contains('-'))
        .collect();
    let mut out: Vec<String> = Vec::new();
    for (goes_on, line) in lines {
        let line = line.trim();
        match out.last_mut() {
            Some(entry) if *goes_on => {
                let last = entry.split_whitespace().last().unwrap_or("").trim_start_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
                let next = line.split_whitespace().next().unwrap_or("").trim_end_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
                // A line that ends in a hyphen: pages "248-" and "52" are
                // one range, and a word written with a hyphen elsewhere
                // keeps it; else the word was cut at the line's end.
                let range = last.trim_end_matches('-').ends_with(|c: char| c.is_ascii_digit()) && next.starts_with(|c: char| c.is_ascii_digit());
                if entry.ends_with('-') && (range || hyphened.contains(&format!("{last}{next}"))) {
                } else if entry.ends_with('-') && line.starts_with(char::is_lowercase) {
                    entry.pop();
                } else {
                    entry.push(' ');
                }
                entry.push_str(line);
            }
            _ => out.push(line.to_string()),
        }
    }
    out.iter().map(|t| line_inlines(t)).collect()
}

/// A line as marker hands it on with a block's lines: plain text, with
/// its formulas as LaTeX but unmarked ("\\sigma model, 318"). What is
/// written with a backslash is a formula.
fn line_inlines(line: &str) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::new();
    for word in unescape(line).split_whitespace() {
        // (the comma after a formula is not part of it)
        let body = word.trim_end_matches([',', ';', '.', ':']);
        let math = body.contains('\\') && body.chars().any(char::is_alphabetic);
        if !out.is_empty() {
            push_text(&mut out, Inline::Text(" ".into()));
        }
        if math {
            out.push(Inline::Math(body.to_string()));
            push_text(&mut out, Inline::Text(word[body.len()..].to_string()));
        } else {
            push_text(&mut out, Inline::Text(word.to_string()));
        }
    }
    out.retain(|i| !matches!(i, Inline::Text(t) if t.is_empty()));
    out
}

/// Blocks of running text and headings.
fn is_text(b: &Raw) -> bool {
    matches!(b.kind.as_str(), "Text" | "TextInlineMath" | "SectionHeader" | "Caption" | "ListItem")
}

/// The publisher's name at the foot of the title page is no running
/// foot: a foot of several words without a page number, on a page with no
/// other head or foot, that the pages around do not repeat, is text.
fn imprints(pages: &[PageRead]) -> Vec<PageRead> {
    let text = |b: &Raw| crate::key(&plain(&all_inline(&b.html)));
    let heads = |p: &PageRead| -> Vec<String> { p.blocks.iter().filter(|b| b.kind == "PageHeader" || b.kind == "PageFooter").map(text).collect() };
    let mut out = pages.to_vec();
    for (i, page) in out.iter_mut().enumerate() {
        let around: Vec<String> = (i.saturating_sub(4)..(i + 5).min(pages.len())).filter(|j| *j != i).flat_map(|j| heads(&pages[j])).collect();
        let alone = page.blocks.iter().filter(|b| b.kind == "PageHeader" || b.kind == "PageFooter").count() == 1;
        for b in page.blocks.iter_mut().filter(|b| b.kind == "PageFooter") {
            let words = plain(&all_inline(&b.html));
            if alone && words.split_whitespace().count() >= 2 && number_in(&words).is_none() && !around.contains(&text(b)) {
                b.kind = "Text".into();
            }
        }
    }
    out
}

/// How wide the text is set: the usual width of a full paragraph.
fn measure(pages: &[PageRead]) -> Option<f32> {
    let middle = |mut widths: Vec<f32>| {
        widths.sort_by(f32::total_cmp);
        widths.get(widths.len() / 2).copied()
    };
    let wider = |share: f32, high: f32| pages.iter().flat_map(|p| p.blocks.iter().filter(move |b| b.kind == "Text" && b.right - b.left > share * p.width && b.bottom - b.top >= high).map(|b| b.right - b.left)).collect::<Vec<f32>>();
    // (A book that sets its text beside a wide margin has no block seven
    // tenths of the page wide: its measure is that of its paragraphs of
    // several lines, which are all as wide as it.)
    middle(wider(0.7, 0.0)).or_else(|| middle(wider(0.4, 30.0)))
}

/// Where the text starts on a page, and where its lines end at the latest.
fn margins(page: &PageRead, measure: Option<f32>) -> (f32, f32) {
    let left = page.blocks.iter().filter(|b| is_text(b)).map(|b| b.left).fold(f32::MAX, f32::min);
    (left, left + measure.unwrap_or(0.9 * page.width))
}

/// marker gives each line of an address (or of a verse, or of the lines
/// about a book on its copyright page) as a paragraph of its own. Lines
/// of text that follow each other without space between them, each ended
/// before the right margin, are one paragraph with its line ends kept;
/// pieces side by side are one line. A line set in from the paragraph's
/// first line starts with as much space (an em space for each line's
/// height it is set in by: the lines of a catalogue entry on a copyright
/// page are set in by one step and by two). Not on a page of ordinary paragraphs,
/// and not on a page in columns (an index): there every entry is its own.
fn paragraphs_of_lines(mut pages: Vec<PageRead>, measure: Option<f32>) -> Vec<PageRead> {
    for page in pages.iter_mut() {
        let (_, right) = margins(page, measure);
        let line = |b: &Raw| b.kind == "Text" && b.text.len() < 2 && b.bottom - b.top <= 24.0 && has_words(&all_inline(&b.html));
        // Only on a page made of such lines (a copyright page, a poem). On
        // a page of ordinary paragraphs, a short line after another is
        // the end of one paragraph and the start of the next.
        // (nor on a page of equations with a few words between them)
        let paragraphs = page.blocks.iter().any(|b| b.kind == "Equation" || (b.kind == "Text" && b.bottom - b.top > 40.0 && b.right - b.left > 0.7 * page.width));
        if paragraphs || page.blocks.iter().filter(|b| is_text(b) && b.left > 0.45 * page.width).count() >= 3 {
            continue;
        }
        let mut out: Vec<Raw> = Vec::new();
        // (the last line of the paragraph being gathered)
        let mut last: Option<Raw> = None;
        // (where the first line of that paragraph starts)
        let mut first_left = 0.0;
        for b in std::mem::take(&mut page.blocks) {
            let joins = match &last {
                Some(l) if line(&b) => {
                    let beside = (b.top - l.top).abs() <= 4.0 && b.left >= l.right - 2.0;
                    let under = b.top > l.top + 4.0 && b.top - l.bottom <= 6.0 && right - l.right >= 0.06 * page.width;
                    Some(beside).filter(|beside| *beside || under)
                }
                _ => None,
            };
            match (joins, out.last_mut()) {
                (Some(beside), Some(para)) => {
                    let set_in = if beside { 0 } else { ((b.left - first_left) / (b.bottom - b.top).max(8.0)).round().clamp(0.0, 8.0) as usize };
                    para.html = format!("{}{}{}{}", para.html, if beside { " " } else { " <br>" }, "<emsp>".repeat(set_in), b.html);
                    (para.left, para.right, para.bottom) = (para.left.min(b.left), para.right.max(b.right), para.bottom.max(b.bottom));
                    para.lines = 0;
                    // (a piece beside the line: the line still ends where it did)
                    if !beside {
                        last = Some(b);
                    }
                }
                _ => {
                    last = line(&b).then(|| b.clone());
                    first_left = b.left;
                    out.push(b);
                }
            }
        }
        page.blocks = out;
    }
    pages
}

/// Is everything on this page set centered (a title page, a dedication)?
/// Every block of text lies about the middle of the page and is clearly
/// narrower than the page.
fn centered_page(page: &PageRead) -> bool {
    let middle = page.width / 2.0;
    let centered = |b: &Raw| ((b.left + b.right) / 2.0 - middle).abs() <= 0.045 * page.width && b.right - b.left < 0.8 * page.width;
    let mut text = page.blocks.iter().filter(|b| is_text(b) && has_words(&all_inline(&b.html))).peekable();
    // (a table, a table of contents or an equation has a shape of its own)
    let shaped = page.blocks.iter().any(|b| matches!(b.kind.as_str(), "Equation" | "Table" | "Form" | "TableOfContents") && (b.kind == "Equation" || !b.text.is_empty()));
    page.width > 0.0 && text.peek().is_some() && text.all(centered) && !shaped
}

/// Running text with its lines ended where `lines` end them, for the
/// line ends that `keep` says are meant (by their place among the lines).
/// The text as it was if it is not the words of `lines`, or holds more
/// than words (a formula).
fn with_breaks(inl: Vec<Inline>, lines: &[String], keep: &dyn Fn(usize) -> bool) -> Vec<Inline> {
    let counts: Vec<usize> = lines.iter().map(|l| l.split_whitespace().count()).collect();
    let words = |i: &Inline| match i {
        Inline::Text(t) | Inline::Emph(t) | Inline::Strong(t) => Some(t.split_whitespace().count()),
        _ => None,
    };
    let total: Option<usize> = inl.iter().map(words).sum();
    if lines.len() < 2 || total != Some(counts.iter().sum()) {
        return inl;
    }
    // the place of each line's last word
    let mut ends: Vec<usize> = Vec::new();
    for c in &counts[..counts.len() - 1] {
        ends.push(ends.last().copied().unwrap_or(0) + c);
    }
    let mut out: Vec<Inline> = Vec::new();
    let (mut n, mut fresh) = (0, true);
    for i in &inl {
        let (Inline::Text(t) | Inline::Emph(t) | Inline::Strong(t)) = i else { continue };
        for w in t.split_whitespace() {
            match (out.last_mut(), i) {
                (Some(Inline::Text(last)), Inline::Text(_)) | (Some(Inline::Emph(last)), Inline::Emph(_)) | (Some(Inline::Strong(last)), Inline::Strong(_)) if !fresh => {
                    last.push(' ');
                    last.push_str(w);
                }
                _ => {
                    if !fresh {
                        push_text(&mut out, Inline::Text(" ".into()));
                    }
                    let piece = match i {
                        Inline::Emph(_) => Inline::Emph(w.into()),
                        Inline::Strong(_) => Inline::Strong(w.into()),
                        _ => Inline::Text(w.into()),
                    };
                    push_text(&mut out, piece);
                }
            }
            n += 1;
            fresh = false;
            if let Some(k) = ends.iter().position(|e| *e == n) {
                if keep(k) {
                    // (a space, so that the words stay apart where the
                    // break is not written: in an anchor's name)
                    push_text(&mut out, Inline::Text(" ".into()));
                    out.push(Inline::Break);
                    fresh = true;
                }
            }
        }
    }
    out
}

/// Does line `k` of a block's `lines` end where the author ended it (a
/// hard return), not where the measure did? It does if the first word of
/// the next line would have fitted after it: the line is clearly shorter
/// than the block's longest line, or even that line stops short of the
/// right margin (`room`: the space from the block's right edge to the
/// margin, in letters).
fn hard_return(lines: &[String], k: usize, room: f32) -> bool {
    let len = |l: &String| l.chars().count() as f32;
    let longest = lines.iter().map(len).fold(1.0, f32::max);
    let Some(next) = lines.get(k + 1).and_then(|l| l.split_whitespace().next()) else { return false };
    let needed = next.chars().count() as f32 + 1.0;
    len(&lines[k]) + needed <= longest + room.max(0.0)
}

/// Put entries of the table of contents on page `pi`: with the ones of
/// that page that are there already, else as a block after the page's
/// anchor.
fn toc(blks: &mut Vec<Blk>, pi: usize, entries: Vec<TocEntry>, anchor: &mut Option<String>) {
    if let Some(Blk { block: Block::Toc(there), page, .. }) = blks.last_mut() {
        if *page == pi {
            there.extend(entries);
            return;
        }
    }
    if let Some(a) = anchor.take() {
        blks.push(Blk { block: Block::Anchor(a), page: pi, centered: false, goes_on: false, hangs: false, indent: None });
    }
    blks.push(Blk { block: Block::Toc(entries), page: pi, centered: false, goes_on: false, hangs: false, indent: None });
}

/// The contents of a scanned book whose own pages of contents could not
/// be read: lines of leader dots between a title and its page are hard on
/// a reader of pictures, and where the PDF has no text of its own under
/// the pictures there is nothing to set them right by ("121
/// BlackbodyRadiation......13", "21 INHOBUCHOW + o woxiv"). The headings
/// in the book itself are read well, and such a book numbers them: where
/// fewer than three in five of its numbered headings are found among the
/// entries read, the contents are made of the headings instead — every
/// chapter and every numbered section, in the book's order, with the
/// page it stands on — and what was read on the pages of the contents is
/// left out. Each of those pages keeps its own entries, though: what was
/// read of a page is enough to tell where in the list it begins (see
/// `pages_of_contents`).
fn contents_from_headings(blks: &mut Vec<Blk>, labels: &[Option<String>], pages: &[PageRead]) {
    let letters = |t: &str| -> String { t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() };
    let read: std::collections::HashSet<String> = blks
        .iter()
        .filter_map(|b| if let Block::Toc(entries) = &b.block { Some(entries) } else { None })
        .flatten()
        .map(|e| letters(&format!("{}{}", e.number, plain(&e.title))))
        .collect();
    // (the chapters and the numbered sections: the page, how deep, the words)
    let collect = |blks: &[Blk]| -> Vec<(usize, usize, Vec<Inline>)> {
        blks.iter()
            .filter_map(|b| match &b.block {
                Block::Heading { size, text, .. } if *size == CHAPTER => Some((b.page, 0, text.clone())),
                Block::Heading { text, .. } => crate::structure::section_depth(&plain(text)).map(|depth| (b.page, depth, text.clone())),
                _ => None,
            })
            .collect()
    };
    let headings = collect(blks);
    let numbered = headings.iter().filter(|h| h.1 > 0).count();
    let found = headings.iter().filter(|h| h.1 > 0 && read.contains(&letters(&plain(&h.2)))).count();
    let Some(first) = blks.iter().position(|b| matches!(b.block, Block::Toc(_))) else { return };
    // (… or where most of the entries read have lost their page)
    let entries_read: Vec<&TocEntry> = blks.iter().filter_map(|b| if let Block::Toc(entries) = &b.block { Some(entries) } else { None }).flatten().collect();
    let paged = entries_read.iter().filter(|e| !e.page.trim().is_empty()).count();
    if std::env::var_os("PDF2MD_TOCDEBUG").is_some() {
        eprintln!("TOC headings {} numbered {numbered} found among {} entries read: {found}; with a page {paged} of {}", headings.len(), read.len(), entries_read.len());
    }
    if numbered < 20 || (found * 5 >= numbered * 3 && paged * 2 >= entries_read.len()) {
        return;
    }
    // (the pages of the contents: from the first on, page after page, as
    // long as each has entries; what looks like entries further on, a
    // list of section numbers in the preface, stays what it was read as)
    let with_entries: std::collections::HashSet<usize> = blks.iter().filter(|b| matches!(b.block, Block::Toc(_))).map(|b| b.page).collect();
    let from = blks[first].page;
    let mut to = from;
    while with_entries.contains(&(to + 1)) {
        to += 1;
    }
    // (what was read of each of those pages, line by line as far as that
    // is known — a line is an entry, also one that was read as part of
    // the entry before it; and what is known of each heading)
    let mut read: Vec<(usize, String, String)> = Vec::new();
    for pi in from..=to {
        let lines: Vec<&String> = pages.get(pi).into_iter().flat_map(|p| &p.blocks).filter(|b| matches!(b.kind.as_str(), "Table" | "Form" | "TableOfContents")).flat_map(|b| &b.text).collect();
        if lines.len() >= 3 {
            for line in lines {
                // (the page at the line's end, also right behind the dots: "……13")
                let t = line.trim_end();
                let digits = t.chars().rev().take_while(char::is_ascii_digit).count();
                let (words, page) = t.split_at(t.len() - digits);
                let apart = !words.ends_with(|c: char| c.is_alphanumeric());
                let (words, page) = if apart { (words, page) } else { (t, "") };
                // (not the page's running head, "CONTENTS vii")
                let w = letters(words);
                if !w.is_empty() && !(w.chars().count() < 16 && w.contains("contents")) {
                    read.push((pi, w, page.to_string()));
                }
            }
        } else {
            let entries = blks[first..].iter().filter(|b| b.page == pi).filter_map(|b| if let Block::Toc(entries) = &b.block { Some(entries) } else { None }).flatten();
            read.extend(entries.map(|e| (pi, letters(&format!("{}{}", e.number, plain(&e.title))), e.page.trim().to_string())));
        }
    }
    // (a heading that lost its number has it again from its line there)
    restore_numbers(blks, &read.iter().map(|r| r.1.as_str()).collect::<Vec<_>>());
    let headings = collect(blks);
    let entries: Vec<TocEntry> = headings
        .iter()
        .map(|(page, depth, text)| TocEntry {
            title: vec![Inline::Text(plain(text).trim().to_string())],
            page: labels.get(*page).cloned().flatten().unwrap_or_default(),
            left: 12.0 * depth.saturating_sub(1) as f32,
            size: if *depth == 0 { BODY + 3.0 } else { BODY },
            columns: false,
            number: String::new(),
            label: Vec::new(),
            part: false,
        })
        .collect();
    let made: Vec<(Vec<String>, String, usize)> = headings
        .iter()
        .zip(&entries)
        .map(|((_, depth, text), e)| {
            let words = plain(text);
            // ("Chapter 2: Mathematical Tools" is "2 Mathematical Tools" there)
            let short = self::numbered(words.trim()).map(|(number, rest)| letters(&format!("{number}{rest}")));
            (std::iter::once(letters(&words)).chain(short).collect(), e.page.clone(), *depth)
        })
        .collect();
    let starts = pages_of_contents(&read, &made, from, to);
    let mut kept: Vec<Blk> = Vec::with_capacity(blks.len());
    let mut placed = from;
    for (k, b) in std::mem::take(blks).into_iter().enumerate() {
        // (of those pages, the entries and what else was read between
        // them: nothing there is text of the book)
        let on_contents = b.page >= from && b.page <= to && k >= first;
        if !on_contents || matches!(b.block, Block::Anchor(_)) {
            kept.push(b);
        } else if b.page >= placed {
            placed = b.page + 1;
            let (a, z) = (starts[b.page - from], starts[b.page - from + 1]);
            if a < z {
                kept.push(Blk { block: Block::Toc(entries[a..z].to_vec()), page: b.page, centered: false, goes_on: false, hangs: false, indent: None });
            }
        }
    }
    *blks = kept;
}

/// A numbered heading whose number the reader of the page left out
/// ("Eigenfunctions of the Orbital Angular Momentum" between "5.6.4 …"
/// and "5.7.1 …") has it again from the contents: there is a line that
/// is this title (`lines`: their letters and figures), after a number
/// that can follow the numbered heading above ("57eigenfunctions…": 5.7,
/// after 5.6.4) and that no other heading has.
fn restore_numbers(blks: &mut [Blk], lines: &[&str]) {
    let letters = |t: &str| -> String { t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() };
    let number = |t: &str| t.split_whitespace().next().unwrap_or_default().trim_end_matches('.').to_string();
    let mut taken: std::collections::HashSet<String> =
        blks.iter().filter_map(|b| if let Block::Heading { text, .. } = &b.block { Some(plain(text)) } else { None }).filter(|t| crate::structure::section_depth(t).is_some()).map(|t| number(&t)).collect();
    let mut above: Option<String> = None;
    for b in blks.iter_mut() {
        let Block::Heading { size, text, .. } = &mut b.block else { continue };
        let words = plain(text);
        if *size == CHAPTER {
            above = numbered(words.trim()).map(|(n, _)| n);
            continue;
        }
        if crate::structure::section_depth(&words).is_some() {
            above = Some(number(&words));
            continue;
        }
        let Some(a) = &above else { continue };
        let title = letters(&words);
        if title.chars().count() < 6 {
            continue;
        }
        // what can follow "5.6.4": 5.6.4.1, 5.6.5, 5.7
        let parts: Vec<&str> = a.split('.').collect();
        let mut next = vec![format!("{a}.1")];
        for k in (1..parts.len()).rev() {
            if let Ok(n) = parts[k].parse::<u32>() {
                next.push(format!("{}.{}", parts[..k].join("."), n + 1));
            }
        }
        let found = next.into_iter().filter(|n| !taken.contains(n)).find(|n| {
            let line = format!("{}{title}", letters(n));
            lines.iter().any(|l| l.starts_with(&line))
        });
        if let Some(n) = found {
            text.insert(0, Inline::Text(format!("{n} ")));
            taken.insert(n.clone());
            above = Some(n);
        }
    }
}

/// Where each page of the printed contents begins in the list made of the
/// book's headings: the first entry of every page `from..=to`, and the
/// list's length at the end.
///
/// `read`: the entries read on those pages, in order — the page of the
/// contents, the letters of the entry, the page it gives. `made`: the
/// list — the letters of each heading (in the ways the contents may write
/// it), its page, how deep its number is. Many of the entries read are
/// right, or right enough: the same letters, or the same page with letters
/// much alike, or only one of the two. The two lists are laid along each
/// other in order, so that as much as possible agrees; a page of the
/// contents then begins with the heading its first entry is. Where that
/// entry is none of the headings, the headings between the nearest ones
/// that are known go to the two pages as the entries read there do; a
/// heading deeper than any the contents list (they stop at "1.3.2", the
/// book has "1.3.2.1") stays with the one it stands under.
fn pages_of_contents(read: &[(usize, String, String)], made: &[(Vec<String>, String, usize)], from: usize, to: usize) -> Vec<usize> {
    let pairs = |t: &str| -> Vec<(char, char)> {
        let c: Vec<char> = t.chars().collect();
        c.windows(2).map(|w| (w[0], w[1])).collect()
    };
    // how alike two rows of letters are, 0 to 1 (the pairs of neighbours they share)
    let alike = |a: &[(char, char)], b: &[(char, char)]| -> f32 {
        if a.is_empty() || b.is_empty() {
            return 0.0;
        }
        let mut rest = b.to_vec();
        let mut shared = 0;
        for p in a {
            if let Some(k) = rest.iter().position(|q| q == p) {
                rest.swap_remove(k);
                shared += 1;
            }
        }
        2.0 * shared as f32 / (a.len() + b.len()) as f32
    };
    let read_pairs: Vec<Vec<(char, char)>> = read.iter().map(|r| pairs(&r.1)).collect();
    let made_pairs: Vec<Vec<Vec<(char, char)>>> = made.iter().map(|m| m.0.iter().map(|t| pairs(t)).collect()).collect();
    let worth = |i: usize, j: usize| -> u32 {
        let (r, m) = (&read[i], &made[j]);
        let same_page = !r.2.is_empty() && r.2 == m.1;
        if m.0.contains(&r.1) {
            return if same_page { 5 } else { 4 };
        }
        // (as far as the heading goes: what follows a title on its line,
        // the dots that lead to the page, is read as letters too)
        let likeness = made_pairs[j].iter().map(|p| alike(&read_pairs[i][..read_pairs[i].len().min(p.len() + 1)], p)).fold(0.0, f32::max);
        match (same_page, likeness) {
            (true, l) if l >= 0.5 => 3,
            (false, l) if l >= 0.7 => 2,
            (true, _) => 1,
            _ => 0,
        }
    };
    // the best way to lay the lists along each other
    let (n, m) = (read.len(), made.len());
    let mut best = vec![vec![0u32; m + 1]; n + 1];
    let mut gain = vec![vec![0u32; m]; n];
    for i in 0..n {
        for j in 0..m {
            gain[i][j] = worth(i, j);
            let with = if gain[i][j] > 0 { best[i][j] + gain[i][j] } else { 0 };
            best[i + 1][j + 1] = with.max(best[i][j + 1]).max(best[i + 1][j]);
        }
    }
    let mut is: Vec<Option<usize>> = vec![None; n];
    let (mut i, mut j) = (n, m);
    while i > 0 && j > 0 {
        if gain[i - 1][j - 1] > 0 && best[i][j] == best[i - 1][j - 1] + gain[i - 1][j - 1] {
            is[i - 1] = Some(j - 1);
            i -= 1;
            j -= 1;
        } else if best[i][j] == best[i - 1][j] {
            i -= 1;
        } else {
            j -= 1;
        }
    }
    // (how deep the contents go)
    let deepest = is.iter().flatten().map(|&j| made[j].2).max().unwrap_or(usize::MAX);
    let mut starts = vec![0];
    for page in from + 1..=to {
        let at = read.iter().position(|r| r.0 >= page).unwrap_or(n);
        let before = is[..at].iter().rposition(Option::is_some);
        let after = is[at..].iter().position(Option::is_some).map(|k| at + k);
        // the headings between the two known ones that the contents list,
        // and how many of the entries read between them are of the page before
        let (lo, hi) = (before.and_then(|i| is[i]).map_or(0, |j| j + 1), after.and_then(|i| is[i]).unwrap_or(m));
        let listed: Vec<usize> = (lo..hi).filter(|&j| made[j].2 <= deepest).collect();
        let (left, right) = (at - before.map_or(0, |i| i + 1), after.unwrap_or(n) - at);
        let take = (listed.len() * left + (left + right) / 2).checked_div(left + right).unwrap_or(listed.len());
        let start = listed.get(take).copied().unwrap_or(hi);
        starts.push(start.max(*starts.last().unwrap()));
    }
    starts.push(m);
    if std::env::var_os("PDF2MD_TOCDEBUG").is_some() {
        eprintln!("TOC pages begin at {starts:?} of {m}; {} of {n} entries read are headings", is.iter().flatten().count());
    }
    starts
}

/// How much of block `a` lies inside block `b`, 0 to 1.
fn inside(a: &Raw, b: &Raw) -> f32 {
    let w = (a.right.min(b.right) - a.left.max(b.left)).max(0.0);
    let h = (a.bottom.min(b.bottom) - a.top.max(b.top)).max(0.0);
    let area = (a.right - a.left) * (a.bottom - a.top);
    if area > 0.0 {
        w * h / area
    } else {
        0.0
    }
}

/// Is this page the book's cover? The first sheet of the PDF, a picture
/// over a third of it or more, and only a few words (the title, the
/// author) besides. Or all of the sheet is a picture, whatever marker
/// took for the picture on it (the drawing in the middle of a photograph,
/// with the title above it as headings).
fn is_cover(page: &PageRead) -> bool {
    let sheet = page.width * page.height;
    let picture = page.blocks.iter().filter(|b| b.kind == "Picture" || b.kind == "Figure").map(|b| (b.right - b.left) * (b.bottom - b.top)).fold(0.0, f32::max);
    let words: usize = page.blocks.iter().filter(|b| b.kind != "Picture" && b.kind != "Figure").map(|b| plain(&all_inline(&b.html)).split_whitespace().count()).sum();
    page.number == 1 && sheet > 0.0 && (picture >= sheet / 3.0 || page.ground) && words <= 30
}

fn ends_sentence(t: &str) -> bool {
    t.trim_end().ends_with(['.', '!', '?', ':', ';', '”', '"', ')'])
}

/// Where a picture of a scanned page is cut out. A picture is cut with
/// some room around it (see [`crate::emit::FIGURE_ROOM`]), and a scan's
/// caption stands close under its picture: the room held the tops of the
/// caption's letters, or the feet of the line over the picture. The area
/// is drawn in at the top and at the foot by as much as the room would
/// reach into what stands right over and under the picture — the cut
/// then ends where that begins, and nothing of the picture is lost.
fn clear_of_lines(page: &PageRead, b: &Raw) -> Figure {
    let beside = |o: &&Raw| !std::ptr::eq(*o, b) && !o.html.is_empty() && o.right.min(b.right) - o.left.max(b.left) > 0.0;
    let over = page.blocks.iter().filter(beside).filter(|o| o.bottom <= b.top + 2.0).map(|o| o.bottom).fold(f32::MIN, f32::max);
    let under = page.blocks.iter().filter(beside).filter(|o| o.top >= b.bottom - 2.0).map(|o| o.top).fold(f32::MAX, f32::min);
    let room = crate::emit::FIGURE_ROOM;
    let (top, bottom) = ((b.top * PX).max(over * PX + room), (b.bottom * PX).min(under * PX - room));
    // (a picture lower than the room is wide is left as it is)
    let (top, bottom) = if bottom - top >= 2.0 * room { (top, bottom) } else { (b.top * PX, b.bottom * PX) };
    Figure { left: b.left * PX, right: b.right * PX, top, bottom }
}

/// Does a paragraph stop in the middle of its sentence? Its last words do
/// not end one (the mark of a footnote behind them set aside); a formula
/// ends the sentence if the full stop is written into it.
fn stops_short(inl: &[Inline]) -> bool {
    let last = inl.iter().rev().find(|i| !matches!(i, Inline::Sup(_) | Inline::Anchor(_)) && !matches!(i, Inline::Text(t) if t.trim().is_empty()));
    match last {
        Some(Inline::Text(t) | Inline::Emph(t) | Inline::Strong(t)) => !ends_sentence(t),
        Some(Inline::Math(m)) => !m.trim_end_matches(|c: char| c.is_whitespace() || c == '}').ends_with(['.', '!', '?', ':', ';']),
        _ => false,
    }
}

/// Does a paragraph begin with a capital letter or a formula, in ordinary
/// type (bold words there lead something new: "Remark", "Example 2")?
fn begins_capital(inl: &[Inline]) -> bool {
    match inl.iter().find(|i| !matches!(i, Inline::Anchor(_))) {
        Some(Inline::Text(t) | Inline::Emph(t)) => t.trim_start().starts_with(char::is_uppercase) && !crate::links::starts_like_caption(t),
        Some(Inline::Math(_)) => true,
        _ => false,
    }
}

/// Is `before`, the last paragraph of the page before page `pi`, a
/// sentence left open there, which the first words of the page go on
/// with? If they begin with a small letter (`small`), it is enough that
/// the paragraph does not end with a full stop or the like. If they begin
/// with a capital letter they may as well begin something new: then the
/// paragraph must be text in its lines (not centered, no caption) and
/// stop short without doubt (see [`stops_short`]; what the printed pages
/// show besides is asked where this is, see [`open_ends`]).
fn sentence_open(before: &Blk, pi: usize, small: bool) -> bool {
    let Blk { block: Block::Para(inl), page, centered, .. } = before else { return false };
    if *page + 1 != pi {
        return false;
    }
    if small {
        return !ends_sentence(&plain(inl));
    }
    !*centered && stops_short(inl) && crate::links::caption(inl).is_none()
}

/// A word cut in two where its sentence stops in front of a table or a
/// picture ("the spec-" … "trum of"): whole again, in the part that goes on.
fn carry_cut_word(before: &mut Vec<Inline>, after: &mut [Inline]) {
    let (Some(Inline::Text(a)), Some(Inline::Text(b))) = (before.last_mut(), after.first_mut()) else { return };
    let Some(stem) = a.strip_suffix('-').filter(|s| !s.ends_with('-')) else { return };
    let half: String = stem.chars().rev().take_while(|c| c.is_alphabetic()).collect::<Vec<_>>().into_iter().rev().collect();
    if half.is_empty() || !b.starts_with(char::is_lowercase) {
        return;
    }
    b.insert_str(0, &half);
    let kept = a[..a.len() - 1 - half.len()].trim_end().len();
    a.truncate(kept);
    if a.is_empty() {
        before.pop();
    }
}

/// The blocks of a scanned book from its pages. `book`: what tells this
/// book from others (for the keys of its equations).
fn build(pages: &[PageRead], book: &str) -> Scan {
    let measure = measure(pages);
    let pages = &paragraphs_of_lines(imprints(pages), measure);
    let labels = labels(pages);
    // the sizes of the headings, in the order they come
    let heads: Vec<(f32, usize)> = pages.iter().flat_map(|p| &p.blocks).filter(|b| b.kind == "SectionHeader").map(|b| (b.bottom - b.top, b.lines)).collect();
    let head_sizes = sizes(&heads);
    let mut head = 0;
    let openers = openers(pages);
    // (the title under a "Chapter 3" was joined to it: not a heading again)
    let mut joined = None;
    let mut blks: Vec<Blk> = Vec::new();
    let mut checked: Vec<(String, u32, Figure)> = Vec::new();
    // (size, text) of the headings, to find the size of the chapter titles
    let mut titles: Vec<(f32, String)> = Vec::new();
    for (pi, page) in pages.iter().enumerate() {
        // a page set centered keeps its look: centered, every line as it ends
        let all_centered = centered_page(page);
        let push = |blks: &mut Vec<Blk>, block: Block| {
            let centered = all_centered && !matches!(block, Block::Anchor(_));
            blks.push(Blk { block, page: pi, centered, goes_on: false, hangs: false, indent: None })
        };
        // where the lines of this page end at the latest
        let (_, right) = margins(page, measure);
        // (the title page of a part, also when the part's first words
        // stand under the title: centered, in its lines)
        let part_page = openers.as_ref().is_some_and(|o| o[pi].is_some_and(|o| plain(&all_inline(&page.blocks[o.at].html)).to_lowercase().starts_with("part ")));
        let breaks = |b: &Raw, inl: Vec<Inline>| -> Vec<Inline> {
            if b.kind == "SectionHeader" && part_page && b.text.len() >= 2 {
                return with_breaks(inl, &b.text, &|_| true);
            }
            // (a heading's lines are its own only on a page set centered:
            // a chapter title in two lines is one title)
            if b.text.len() < 2 || !is_text(b) || (b.kind == "SectionHeader" && !all_centered) {
                return inl;
            }
            // A block as wide as the text is set is a paragraph: its
            // lines end where the measure ends them. (Its lines may come
            // from the PDF's own text, which knows no other kind.)
            if !all_centered && right - b.right < 0.06 * page.width {
                return inl;
            }
            // (the room to the margin in letters, by the width of this block's letters)
            let longest = b.text.iter().map(|l| l.chars().count()).max().unwrap_or(1).max(1) as f32;
            let room = (right - b.right) / ((b.right - b.left).max(1.0) / longest);
            with_breaks(inl, &b.text, &|k| all_centered || hard_return(&b.text, k, room))
        };
        let mut anchor = labels[pi].as_ref().map(|l| format!("p{l}"));
        let (mut figures, mut equations) = (0, 0);
        let mut first_text = true;
        // The cover: a picture with the title and the author lettered on
        // it. All of the page is the picture; its words are not text.
        if is_cover(page) {
            push(&mut blks, Block::Figure {
                page: page.number,
                n: 1,
                area: Figure { left: 0.0, right: page.width * PX, top: 0.0, bottom: page.height * PX },
                label: labels[pi].clone(),
            });
            continue;
        }
        // A page in columns keeps them: what spans the page above them,
        // then the left column, then the right, side by side.
        // (laid by the PDF's own words: the entries are known already)
        // (… or read from where its lines stand, tables and all: an index)
        let in_laid = |b: &Raw| page.laid.as_ref().is_some_and(|l| (matches!(b.kind.as_str(), "Text" | "TextInlineMath" | "ListItem" | "Code") || (!l.entries.is_empty() && matches!(b.kind.as_str(), "Table" | "TableOfContents" | "Form"))) && b.top >= l.top - 1.0 && b.bottom <= l.bottom + 1.0);
        let cols = if page.laid.is_some() { None } else { columns(page) };
        let order: Vec<(Option<usize>, Option<Block>)> = match (&page.laid, &cols) {
            (Some(laid), _) => {
                // (entries with page numbers: an index, a list; else paragraphs)
                let lines = laid.columns.iter().flatten().count().max(1);
                let numbered = !laid.entries.is_empty() || laid.columns.iter().flatten().filter(|(_, t)| t.chars().any(|c| c.is_ascii_digit())).count() * 5 >= lines * 2;
                let entry = |text: Vec<Inline>| (None, Some(if numbered { Block::Item { level: 0, text } } else { Block::Para(text) }));
                let mark = |b: Block| (None, Some(b));
                let outside = |above: bool| (0..page.blocks.len()).filter(move |i| !in_laid(&page.blocks[*i]) && (page.blocks[*i].top < laid.top) == above).map(|i| (Some(i), None));
                let mut order: Vec<(Option<usize>, Option<Block>)> = outside(true).collect();
                order.push(mark(Block::Columns(laid.columns.len())));
                for (k, column) in laid.columns.iter().enumerate() {
                    if k > 0 {
                        order.push(mark(Block::ColumnBreak));
                    }
                    match laid.entries.get(k) {
                        Some(found) => order.extend(found.iter().map(|(level, text)| mark(Block::Item { level: *level, text: text.clone() }))),
                        None => order.extend(join_lines(column).into_iter().filter(|t| has_words(t)).map(entry)),
                    }
                }
                order.push(mark(Block::ColumnsEnd));
                order.extend(outside(false));
                order
            }
            (None, Some((left, right))) => {
                let first = left.iter().chain(right).map(|i| page.blocks[*i].top).fold(f32::MAX, f32::min);
                let in_columns = |i: usize| left.contains(&i) || right.contains(&i);
                let above = (0..page.blocks.len()).filter(|i| !in_columns(*i) && page.blocks[*i].top < first);
                let below = (0..page.blocks.len()).filter(|i| !in_columns(*i) && page.blocks[*i].top >= first);
                let at = |i: usize| (Some(i), None);
                let mark = |b: Block| (None, Some(b));
                above
                    .map(at)
                    .chain([mark(Block::Columns(2))])
                    .chain(left.iter().copied().map(at))
                    .chain([mark(Block::ColumnBreak)])
                    .chain(right.iter().copied().map(at))
                    .chain([mark(Block::ColumnsEnd)])
                    .chain(below.map(at))
                    .collect()
            }
            (None, None) => (0..page.blocks.len()).map(|i| (Some(i), None)).collect(),
        };
        // (a column of entries with page numbers: an index, a list)
        let listed = cols.as_ref().is_some_and(|(l, r)| {
            let lines: Vec<&String> = l.iter().chain(r).flat_map(|i| &page.blocks[*i].text).collect();
            !lines.is_empty() && lines.iter().filter(|t| t.chars().any(|c| c.is_ascii_digit())).count() * 5 >= lines.len() * 2
        });
        let pictures: Vec<&Raw> = page.blocks.iter().filter(|b| b.kind == "Picture" || b.kind == "Figure").collect();
        // (the contents stand before the first chapter: lines of names
        // and page numbers behind it are an index, a list of symbols)
        let before_chapters = openers.as_ref().is_none_or(|o| o.iter().position(|x| x.is_some_and(|x| x.chapter)).is_none_or(|first| pi < first));
        let contents_page = before_chapters && page.blocks.iter().any(|b| matches!(b.kind.as_str(), "Table" | "Form" | "TableOfContents") && contents(&b.text).is_some());
        for (at, mark) in order {
            let Some(bi) = at else {
                if let Some(a) = anchor.take() {
                    push(&mut blks, Block::Anchor(a));
                }
                blks.extend(mark.map(|block| Blk { block, page: pi, centered: false, goes_on: false, hangs: false, indent: None }));
                first_text = false;
                continue;
            };
            let b = &page.blocks[bi];
            let area = Figure { left: b.left * PX, right: b.right * PX, top: b.top * PX, bottom: b.bottom * PX };
            let mut made: Vec<Block> = Vec::new();
            // an entry of an index in columns, or a column of them
            if listed && cols.as_ref().is_some_and(|(l, r)| l.contains(&bi) || r.contains(&bi)) {
                if let Some(a) = anchor.take() {
                    push(&mut blks, Block::Anchor(a));
                }
                for text in entries(b) {
                    if has_words(&text) {
                        blks.push(Blk { block: Block::Item { level: 0, text }, page: pi, centered: false, goes_on: false, hangs: false, indent: None });
                    }
                }
                first_text = false;
                continue;
            }
            // words lettered on a picture are in the picture
            if !matches!(b.kind.as_str(), "Picture" | "Figure") && pictures.iter().any(|p| inside(b, p) >= 0.6) {
                continue;
            }
            match b.kind.as_str() {
                "PageHeader" | "PageFooter" => continue,
                "SectionHeader" => {
                    let mut size = head_sizes.get(head).copied().unwrap_or(BODY);
                    head += 1;
                    if joined == Some((pi, bi)) {
                        continue;
                    }
                    // a heading on a page of the contents, other than
                    // their title: the name of a part, which marker took
                    // out of the table
                    let words = plain(&all_inline(&b.html));
                    if contents_page && !crate::blocks::is_contents_title(&words) && has_words(&all_inline(&b.html)) {
                        toc(&mut blks, pi, vec![entry(words, String::new(), 0.0, true)], &mut anchor);
                        continue;
                    }
                    let mut text = breaks(b, crate::no_emph(all_inline(&b.html)));
                    if let Some(openers) = &openers {
                        // by where the headings stand, not by their heights
                        size = SECTION;
                        if let Some(o) = openers[pi].filter(|o| o.at == bi) {
                            size = if o.chapter { CHAPTER } else { SECTION + 3.0 };
                            if let Some(title) = o.title {
                                // (on a page set centered the title is
                                // the next of its lines)
                                let under = &page.blocks[title];
                                if has_words(&text) {
                                    if all_centered || part_page {
                                        text.extend([Inline::Text(" ".into()), Inline::Break]);
                                    } else {
                                        text.push(Inline::Text(": ".into()));
                                    }
                                }
                                text.extend(breaks(under, crate::no_emph(all_inline(&under.html))));
                                text = crate::no_emph(text);
                                joined = Some((pi, title));
                            }
                        }
                    }
                    if has_words(&text) {
                        titles.push((size, plain(&text)));
                        // (what opens a page of the front matter is a
                        // part of it: a heading of the first level there)
                        let level = usize::from(openers.as_ref().is_some_and(|o| o[pi].is_some_and(|o| o.at == bi && !o.chapter)));
                        made.push(Block::Heading { level, size, id: String::new(), text });
                    }
                }
                "Footnote" => match footnote(&b.html) {
                    Some((label, text)) => made.push(Block::PageNote { label, text: symbols(text) }),
                    None => made.push(Block::Para(all_inline(&b.html))),
                },
                // (the publisher's line at the page's foot: with the
                // page's notes, without a number)
                "FootLine" => made.push(Block::PageNote { label: String::new(), text: all_inline(&b.html) }),
                "Picture" | "Figure" => {
                    figures += 1;
                    made.push(Block::Figure { page: page.number, n: figures, area: clear_of_lines(page, b), label: labels[pi].clone() });
                }
                "Table" | "Form" | "TableOfContents" => {
                    // (nothing written in it: marker saw a table in an
                    // empty page, or in a speck on one)
                    if b.text.iter().flat_map(|t| t.chars()).filter(|c| c.is_alphanumeric()).count() < 4 {
                        continue;
                    }
                    match contents(&b.text).filter(|_| before_chapters) {
                        Some(entries) => toc(&mut blks, pi, entries, &mut anchor),
                        // a table marker read into rows and cells that hold
                        // together: a table, with the picture of it right
                        // under it (a cell can be misread)
                        None => match read_table(&b.html) {
                            Some(mut rows) => {
                                let number = table_number(&mut rows);
                                made.push(Block::Table { key: crate::table_key(page.number, &rows), rows, widths: Vec::new(), title: Vec::new(), note: Vec::new() });
                                if number.is_some() {
                                    made.push(Block::Equation { latex: String::new(), tag: number, source: None, place: None });
                                }
                                made.push(Block::Picture { page: page.number, area, alt: crate::TABLE_READ.into() });
                            }
                            None => {
                                figures += 1;
                                made.push(Block::Figure { page: page.number, n: figures, area, label: labels[pi].clone() });
                            }
                        },
                    }
                }
                "Code" => {
                    let text: String = pieces(&b.html).iter().filter_map(|p| if let Piece::Text(t) = p { Some(unescape(t)) } else { None }).collect();
                    // (marker calls lists of names and numbers code, too)
                    if looks_like_code(&text) {
                        made.push(Block::Code { text: text.trim().to_string(), key: None });
                    } else {
                        let words = all_inline(&b.html);
                        if has_words(&words) {
                            made.push(Block::Para(words));
                        }
                    }
                }
                _ => {
                    // text, with the formulas set on lines of their own
                    // taken out of it; an equation's number stands beside it
                    let is_equation = b.kind == "Equation";
                    let ps = parts(&b.html);
                    let beside: String = ps.iter().filter_map(|p| if let Part::Inline(i) = p { Some(plain(i)) } else { None }).collect::<Vec<_>>().join(" ");
                    let maths: Vec<String> = ps.iter().filter_map(|p| if let Part::Display(t) = p { Some(t.clone()) } else { None }).collect();
                    let mut key = || {
                        equations += 1;
                        format!("{:016x}", fnv(format!("{book} {} {equations}", page.number).as_bytes()))
                    };
                    if is_equation && !maths.is_empty() && (beside.trim().is_empty() || tag_of(&beside).is_some_and(|t| beside.trim().len() <= t.len() + 2)) {
                        let k = key();
                        // (where it is on the page, in points, for its picture)
                        checked.push((k.clone(), page.number, Figure { left: b.left, right: b.right, top: b.top, bottom: b.bottom }));
                        made.push(equation(&maths, &beside, k));
                    } else {
                        for p in ps {
                            match p {
                                // (a block that is one formula with its number
                                // written into it, and nothing else: an
                                // equation set apart, which marker took for
                                // a line of text. Its key is made of what
                                // it says, so the keys of the equations
                                // counted through the book stay as they are.)
                                Part::Inline(i) if matches!(tidy(i.clone()).as_slice(), [Inline::Math(t)] if untagged(t).1.is_some()) => {
                                    let one = tidy(i);
                                    let [Inline::Math(tex)] = one.as_slice() else { unreachable!() };
                                    let k = format!("{:016x}", fnv(format!("{book} {} numbered {tex}", page.number).as_bytes()));
                                    checked.push((k.clone(), page.number, Figure { left: b.left, right: b.right, top: b.top, bottom: b.bottom }));
                                    let (tex, number) = untagged(tex);
                                    made.push(equation(&[tex], &number.map(|n| format!("({n})")).unwrap_or_default(), k));
                                }
                                Part::Inline(i) => {
                                    let i = symbols(breaks(b, tidy(i)));
                                    if has_words(&i) {
                                        made.push(Block::Para(i));
                                    }
                                }
                                Part::Display(tex) => made.push(equation(&[tex], "", key())),
                            }
                        }
                    }
                }
            }
            let mut first_para = true;
            for block in made {
                // A table's equation number set under it, which marker read
                // as a paragraph of its own: the number of the table, written
                // right under it as in `table_number`.
                let number = match &block {
                    Block::Para(t) => crate::mathtex::tag_of(&plain(t)),
                    _ => None,
                };
                let under_table = matches!(blks.as_slice(), [.., Blk { block: Block::Table { .. }, .. }, Blk { block: Block::Picture { .. }, page, .. }] if *page == pi);
                if number.is_some() && under_table {
                    let picture = blks.pop();
                    push(&mut blks, Block::Equation { latex: String::new(), tag: number, source: None, place: None });
                    blks.extend(picture);
                    continue;
                }
                // a paragraph that goes on from the page before: one
                // paragraph, with the page's mark where the page turns
                // (the footnotes of the page before stand after its text)
                let last = blks.iter().rposition(|o| !matches!(o.block, Block::PageNote { .. }));
                // It begins with a small letter — or with a capital one
                // (a name, a noun the author writes so, a formula), where
                // there is no full stop before it and the printed pages
                // show a sentence going on: the last line of the page
                // before is a full one, and this line is not set in as a
                // paragraph's first (see `open_ends`). What goes on is a
                // line of a paragraph, the end of the sentence or a few
                // words at least — no lone word, a running head misread.
                let small = matches!(&block, Block::Para(i) if plain(i).starts_with(char::is_lowercase));
                let capital = !small
                    && opening_text(page).is_some_and(|first| std::ptr::eq(first, b))
                    && matches!(&block, Block::Para(i) if begins_capital(i) && (b.right - b.left >= 0.5 * page.width || ends_sentence(&plain(i)) || plain(i).split_whitespace().count() >= 4))
                    && page.begins_in == Some(false)
                    && pi > 0
                    // (a full line: within a thirtieth of the lines'
                    // length — or a seventh, where what goes on is a
                    // formula, which no line is broken in)
                    && pages[pi - 1].ends_short.is_some_and(|short| short <= if matches!(&block, Block::Para(i) if matches!(i.first(), Some(Inline::Math(_)))) { 0.15 } else { 0.035 });
                let goes_on = first_text
                    && (small || capital)
                    && page.blocks[..bi].iter().all(|o| o.kind == "PageHeader" || o.kind == "PageFooter")
                    && last.is_some_and(|k| sentence_open(&blks[k], pi, small));
                first_text = false;
                if goes_on {
                    let (Some(Blk { block: Block::Para(before), .. }), Block::Para(after)) = (last.map(|k| &mut blks[k]), block) else { unreachable!() };
                    // (a word cut in two at the end of the page is one again)
                    let hyphen = matches!(before.last(), Some(Inline::Text(t)) if t.ends_with('-') && t.len() > 1);
                    // (… but a hyphen before a capital letter is a
                    // word's own: "Euler-" "Lagrange")
                    let own = hyphen && matches!(after.first(), Some(Inline::Text(t)) if t.starts_with(char::is_uppercase));
                    match before.last_mut() {
                        Some(Inline::Text(_)) if own => {}
                        Some(Inline::Text(t)) if hyphen => {
                            t.pop();
                        }
                        _ => before.push(Inline::Text(" ".into())),
                    }
                    before.extend(anchor.take().map(Inline::Anchor));
                    before.extend(after);
                    continue;
                }
                // … or goes on behind what stands at the head of this page,
                // a table or a picture with its caption, which the book
                // set into the sentence: the sentence's second part. As in
                // a PDF with a text of its own, the two parts are written
                // in one block around what stands between them (see
                // `crate::before_floats`). A word cut in two there is one
                // again, in the part that goes on.
                let mut block = block;
                let behind = (small || capital)
                    .then(|| crate::before_floats(&blks, blks.len()))
                    .flatten()
                    .filter(|k| sentence_open(&blks[*k], pi, small))
                    .filter(|k| blks[*k + 1..].iter().any(|o| o.page == pi && !matches!(o.block, Block::Anchor(_) | Block::PageNote { .. })));
                if let (Some(k), Block::Para(after)) = (behind, &mut block) {
                    if let Block::Para(before) = &mut blks[k].block {
                        carry_cut_word(before, after);
                    }
                }
                if let Some(a) = anchor.take() {
                    push(&mut blks, Block::Anchor(a));
                }
                // (an equation the reader took for a line of text, its
                // number at its end: the place the number names)
                // It is a displayed equation with that number. Where the
                // equation right above it, on this page, has no number,
                // the two are one line of the page that the reader cut in
                // two at a gap ("Â = Â†   or   ⟨ψ|Â|φ⟩ = …   (2.81)"): the
                // line goes on in that equation. (One the reader has
                // corrected by hand is the whole line already.)
                // The same with words in the line, or nothing but the
                // number (". (1.133)", ", with probability P₀ = 1/5,
                // (5.317)"): a short line right under an equation without
                // a number, with the next number of the chapter.
                let under = |blks: &[Blk]| blks.last().filter(|o| o.page == pi && matches!(&o.block, Block::Equation { tag: None, latex, .. } if !latex.is_empty())).is_some();
                // Lines of formulas under one another, one of them with the
                // number ("H₁(y) = 2y," / "H₂(y) = …, (4.129)" / "H₄(y) =
                // …"): rows of the equation above them, the number on its
                // row as on the page.
                if let (Block::Para(i), true) = (&block, under(&blks)) {
                    let lines: Vec<&[Inline]> = i.split(|x| matches!(x, Inline::Break)).filter(|l| !plain(l).trim().is_empty()).collect();
                    let numbered: Vec<String> = lines.iter().filter_map(|l| end_number(l).map(|x| x.0)).collect();
                    let fit = (lines.len() >= 2 || i.iter().any(|x| matches!(x, Inline::Break)))
                        && bare_line(i)
                        && numbered.len() == 1
                        && next_number(&blks, &numbered[0])
                        && lines.iter().all(|l| l.iter().any(|x| matches!(x, Inline::Math(_))) && words_of(l) <= 6);
                    if let (true, Some(Blk { block: Block::Equation { latex, source, .. }, .. })) = (fit, blks.last_mut()) {
                        if !latex.contains("\\\\") && !source.as_deref().is_some_and(|k| crate::ocr::read_correction(k).is_some()) {
                            let mut rows = vec![latex.trim().to_string()];
                            for l in &lines {
                                let tex = join_line("", &line_latex(l));
                                rows.push(match end_number(l) {
                                    Some((n, _)) => format!("{tex} \\qquad ({n})"),
                                    None => tex,
                                });
                            }
                            *latex = format!("\\begin{{aligned}}\n{}\n\\end{{aligned}}", rows.iter().map(|r| format!("& {r}")).collect::<Vec<_>>().join(" \\\\\n"));
                            continue;
                        }
                    }
                }
                let worded = |i: &[Inline]| end_number(i).map(|(n, _)| n).filter(|n| under(&blks) && bare_line(i) && words_of(i) <= 12 && !plain(i).starts_with(char::is_uppercase) && next_number(&blks, n));
                // (… or standing alone, a displayed line of formulas and a
                // word or two, "If ∂A/∂t = 0 ⟹ dA/dt = {A, H}. (F.42)", its
                // number also before it: "(3.119) P̂ψ(r) = ψ(−r).")
                let alone = |i: &[Inline]| end_number(i).map(|(n, _)| n).filter(|n| bare_line(i) && words_of(i) <= 2 && i.iter().any(|x| matches!(x, Inline::Math(_))) && next_number(&blks, n));
                if let Block::Para(i) = &block {
                    let mut moved = i.clone();
                    number_last(&mut moved);
                    if moved != *i && (own_number(&moved).is_some() || alone(&moved).is_some()) {
                        block = Block::Para(moved);
                    }
                }
                if let Some((n, tex)) = if let Block::Para(i) = &block { own_number(i).or_else(|| worded(i)).or_else(|| alone(i)).map(|n| (n, line_latex(i))) } else { None } {
                    let above = blks.last_mut().filter(|o| o.page == pi && matches!(&o.block, Block::Equation { tag: None, latex, .. } if !latex.is_empty()));
                    if let Some(Blk { block: Block::Equation { latex, tag, source, .. }, .. }) = above {
                        if !source.as_deref().is_some_and(|k| crate::ocr::read_correction(k).is_some()) {
                            *latex = join_line(latex, &tex);
                        }
                        *tag = Some(n);
                        continue;
                    }
                    block = Block::Equation { latex: join_line("", &tex), tag: Some(n), source: None, place: None };
                }
                let title = part_page && openers.as_ref().is_some_and(|o| o[pi].is_some_and(|o| o.at == bi)) && matches!(block, Block::Heading { .. });
                let para = matches!(block, Block::Para(_));
                push(&mut blks, block);
                // (where its lines begin: the block's first paragraph as
                // measured, those after a display in it at the block's edge)
                if let (true, Some(at), Some(last)) = (para, b.at, blks.last_mut()) {
                    last.indent = Some(if first_para { at } else { crate::Indent { first: at.first.min(at.rest.unwrap_or(at.first)), rest: None, words: None, ..at } });
                    first_para = false;
                }
                if let (true, Some(last)) = (title, blks.last_mut()) {
                    last.centered = true;
                }
                if let (Some(_), Some(last)) = (behind, blks.last_mut()) {
                    last.goes_on = true;
                }
            }
        }
        // an empty page still has its mark
        if let Some(a) = anchor.take() {
            push(&mut blks, Block::Anchor(a));
        }
    }
    // The chapter titles: the size of the headings that say "Chapter 3"
    // (the largest such size), else the most common size that is larger
    // than most headings.
    let count = |size: f32, named: bool| titles.iter().filter(|(s, t)| *s == size && (!named || names_chapter(t))).count();
    let mut all: Vec<f32> = titles.iter().map(|t| t.0).collect();
    all.sort_by(f32::total_cmp);
    all.dedup();
    let chapter_size = if openers.is_some() {
        all.contains(&CHAPTER).then_some(CHAPTER)
    } else {
        all.iter().rev().copied().find(|s| count(*s, true) >= 2).or_else(|| {
            let smallest = all.first().copied()?;
            all.iter().copied().filter(|s| *s > smallest && count(*s, false) >= 3).max_by_key(|s| count(*s, false))
        })
    };
    for o in blks.iter_mut() {
        match &mut o.block {
            Block::Equation { latex, .. } => {
                if let Some(rows) = numbers_inside(latex) {
                    *latex = rows;
                }
                *latex = starred(latex);
            }
            Block::Para(inl) | Block::Item { text: inl, .. } => {
                for i in inl.iter_mut() {
                    if let Inline::Math(m) = i {
                        *m = starred(m);
                    }
                }
            }
            _ => {}
        }
    }
    number_gaps(&mut blks);
    drop_repeated_rows(&mut blks);
    if openers.is_none() {
        join_titles(&mut blks, chapter_size);
    }
    // the titles that open a page, in order, for the contents
    let opening = |size: f32| if openers.is_some() { size == CHAPTER || size == SECTION + 3.0 } else { Some(size) == chapter_size };
    let opened: Vec<(Option<String>, Vec<Inline>)> =
        blks.iter().filter_map(|b| if let Block::Heading { size, text, .. } = &b.block { opening(*size).then(|| (labels[b.page].clone(), text.clone())) } else { None }).collect();
    name_entries(&mut blks, &opened);
    if openers.is_some() {
        contents_from_headings(&mut blks, &labels, pages);
    }
    let heads = running_titles(pages, &labels);
    Scan { equations: checked, blks, labels, heads, pdf_pages: pages.iter().map(|p| p.number).collect(), chapter_size, foot_looks: HashMap::new() }
}

/// The running title at the head of each page: what the page's head says
/// beside the page's number ("5.9. EXERCISES", "CHAPTER 5. ANGULAR
/// MOMENTUM"). It is no text of the book, and stands in no sentence; the
/// book shows it small behind the page's mark, as for a PDF with a text
/// of its own. Not the word "CHAPTER" in the corner of a chapter's first
/// page, which is part of the chapter's title, nor a formula read out of
/// a speck.
fn running_titles(pages: &[PageRead], labels: &[Option<String>]) -> Vec<Option<String>> {
    pages
        .iter()
        .enumerate()
        .map(|(pi, page)| {
            let mut pieces: Vec<(f32, String)> = Vec::new();
            for b in page.blocks.iter().filter(|b| b.kind == "PageHeader") {
                let text = plain(&all_inline(&b.html));
                let label = labels.get(pi).and_then(|l| l.as_deref());
                let is_number = |w: &str| label.is_some_and(|l| l.eq_ignore_ascii_case(w)) || crate::pages::is_arabic(w);
                let mut words: Vec<&str> = text.split_whitespace().collect();
                // (the page's number, alone or at an end of the title)
                if words.last().is_some_and(|w| is_number(w)) {
                    words.pop();
                }
                if words.len() > 1 && is_number(words[0]) {
                    words.remove(0);
                }
                let title = words.join(" ");
                let worded = title.split(|c: char| !c.is_alphabetic()).any(|w| w.chars().count() >= 3);
                // ("CHAPTER 6", or the word alone: its number is no page's)
                let corner = (names_chapter(&text) && text.split_whitespace().count() <= 2) || ["chapter", "appendix", "part"].contains(&title.to_lowercase().as_str());
                if !worded || title.contains('\\') || words.len() > 15 || corner {
                    continue;
                }
                pieces.push((b.left, title));
            }
            pieces.sort_by(|a, b| a.0.total_cmp(&b.0));
            let title = pieces.into_iter().map(|p| p.1).collect::<Vec<_>>().join(" ");
            (!title.is_empty()).then_some(title)
        })
        .collect()
}

/// "Chapter I.5" and, under it, "Coulomb and Newton": one title.
fn join_titles(blks: &mut Vec<Blk>, chapter_size: Option<f32>) {
    let Some(c) = chapter_size else { return };
    let mut k = 0;
    while k + 1 < blks.len() {
        let same_page = blks[k].page == blks[k + 1].page;
        let (a, b) = blks.split_at_mut(k + 1);
        if let (Block::Heading { size: s1, text: t1, .. }, Block::Heading { size: s2, text: t2, .. }) = (&mut a[k].block, &b[0].block) {
            if same_page && *s1 == c && *s2 >= c && names_chapter(&plain(t1)) && !names_chapter(&plain(t2)) {
                t1.push(Inline::Text(": ".into()));
                t1.extend(t2.iter().cloned());
                *t1 = crate::no_emph(std::mem::take(t1));
                blks.remove(k + 1);
                continue;
            }
        }
        k += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_of_the_elements_is_read_as_the_page_has_it() {
        // Zettili's Table 8.1 as marker read it: no empty cell for the shell
        // in the rows after a shell's first, Cyrillic Н and В, "0" for O,
        // some cells formulas and some text
        let row = |cells: &[&str]| format!("<tr>{}</tr>", cells.iter().map(|c| format!("<td>{c}</td>")).collect::<String>());
        let html = format!(
            "<table><tbody>{}{}{}{}{}{}{}</tbody></table>",
            row(&["Shell", "Z", "Element", "configuration", "description", "energy (eV)"]),
            row(&["1", "1", "Н", "(1s)<sup>1</sup>", "<sup>2</sup>S<sub>1/2</sub>", "13.60"]),
            row(&["2", "He", "<math>(1s)^2</math>", "<math>^{1}S_{0}</math>", "24.58"]),
            row(&["2", "3", "Li", "<math>[He](2s)^1 = (1s)^2(2s)^1</math>", "<sup>2</sup>S<sub>1/2</sub>", "5.39"]),
            row(&["5", "В", "<math>[He](2s)^2(2p)^1</math>", "<math>^{2}P_{1/2}</math>", "8.30"]),
            row(&["8", "0", "<math>[He](2s)^2(2p)^4</math>", "<math>{}^{3}P_{2}</math>", "13.61"]),
            row(&["3", "11", "Na", "[Ne](3s)<sup>1</sup>", "<sup>2</sup>S<sub>1/2</sub>", "5.14"]),
        );
        let rows = read_table(&latin_twins(&html)).unwrap();
        assert!(rows.iter().all(|r| r.len() == 6));
        let cell = |r: usize, k: usize| crate::plain(&rows[r][k].text);
        assert_eq!((cell(2, 0), cell(2, 1), cell(2, 2), cell(2, 5)), ("".into(), "2".into(), "He".into(), "24.58".into()));
        assert_eq!((cell(1, 2), cell(4, 2), cell(5, 2)), ("H".into(), "B".into(), "O".into()));
        assert_eq!(rows[4][3].text, vec![Inline::Text("[He](2s)".into()), Inline::Sup("2".into()), Inline::Text("(2p)".into()), Inline::Sup("1".into())]);
        assert_eq!(rows[4][4].text, vec![Inline::Sup("2".into()), Inline::Text("P".into()), Inline::Math("_{1/2}".into())]);
        // (a formula of another kind stays one, and so does a real Cyrillic word)
        assert_eq!(atom_text("x^2 + y^2"), None);
        assert_eq!(latin_twins("Туре and Дирак"), "Type and Дирак");
    }

    #[test]
    fn the_letters_of_orbitals_are_small_where_most_of_them_are() {
        let row = |cells: &[&str]| format!("<tr>{}</tr>", cells.iter().map(|c| format!("<td>{c}</td>")).collect::<String>());
        let html = format!(
            "<table><tbody>{}</tbody></table>",
            [["n", "Orbitals"], ["1", "s"], ["2", "S"], ["", "p"], ["3", "s"], ["", "P"], ["", "d"]].iter().map(|r| row(r)).collect::<String>()
        );
        let rows = read_table(&html).unwrap();
        assert_eq!(rows.iter().map(|r| crate::plain(&r[1].text)).collect::<Vec<_>>(), ["Orbitals", "s", "s", "p", "s", "p", "d"]);
    }

    #[test]
    fn a_short_row_keeps_its_cells_where_no_place_fits_better() {
        let row = |cells: &[&str]| format!("<tr>{}</tr>", cells.iter().map(|c| format!("<td>{c}</td>")).collect::<String>());
        let html = format!("<table><tbody>{}{}{}</tbody></table>", row(&["a", "b", "c"]), row(&["x", "y", "z"]), row(&["p", "q"]));
        let rows = read_table(&html).unwrap();
        assert_eq!(rows[2].len(), 2);
    }

    #[test]
    fn the_rule_over_footnotes_and_the_size_of_their_type_are_read_from_the_page() {
        // a page of 300 by 400 dots: lines of text 14 dots apart, a thin
        // rule a little askew, lines of notes 10 dots apart
        let (wide, high) = (300usize, 400usize);
        let mut dots = vec![255u8; wide * high];
        let mut line = |y: usize, from: usize, to: usize, thick: usize| {
            for row in y..y + thick {
                // (words: seven dots of ink, three of paper)
                for x in (from..to).filter(|x| thick == 1 || x % 10 < 7) {
                    dots[row * wide + x] = 0;
                }
            }
        };
        for k in 0..10 {
            line(40 + 14 * k, 30, 270, 7);
        }
        line(200, 30, 100, 1);
        line(201, 100, 126, 1);
        for k in 0..3 {
            line(212 + 10 * k, 30, 270, 5);
        }
        let ink = Ink::of(wide, high, &dots);
        assert_eq!(ink.rule(185, 212, 22, 42, 270, 4), Some((30, 125)));
        // (the lines of the text are no rule: ink above and under, and gaps)
        assert_eq!(ink.rule(40, 180, 22, 42, 270, 4).map(|(a, b)| b - a).filter(|len| *len > 10), None);
        let text = ink.pitch(30, 38, 270, 180, 6, 30).unwrap();
        let notes = ink.pitch(30, 210, 270, 240, 6, 30).unwrap();
        assert!((text - 14.0).abs() < 0.6 && (notes - 10.0).abs() < 0.6, "{text} {notes}");
        // (one line: nothing to measure by)
        assert_eq!(ink.pitch(30, 210, 270, 219, 6, 30), None);
    }

    #[test]
    fn a_scan_sets_all_its_footnotes_one_way() {
        let seen = |rule: Option<f32>, note: &[f32], text: Option<f32>| FootSeen { rule, note_pitch: note.to_vec(), text_pitch: text };
        // the rule seen on most pages stands on all, as wide as the middle
        // one; the type by the middle distances of the lines
        let pages = vec![(3, seen(Some(0.38), &[23.0], Some(28.5))), (5, seen(Some(0.40), &[], Some(28.0))), (9, seen(None, &[23.5, 23.2], Some(29.0))), (12, seen(Some(0.39), &[], None))];
        let looks = foot_looks_of(&pages);
        assert_eq!(looks.len(), 4);
        assert!(looks.values().all(|l| (l.size - 0.8).abs() < 0.001 && (l.rule - 0.39).abs() < 0.001), "{looks:?}");
        // a stroke taken for a rule on one page of twenty: no rule; no
        // note of two lines: the usual size
        let mut pages: Vec<(usize, FootSeen)> = (0..20).map(|k| (k, seen(None, &[], Some(25.0)))).collect();
        pages[4].1.rule = Some(0.2);
        assert!(foot_looks_of(&pages).values().all(|l| l.rule == 0.0 && l.size == 0.8));
    }

    #[test]
    fn an_index_read_as_a_table_is_a_list_in_its_columns() {
        // marker gives a page of an index as a table, row by row across
        // its columns; where the lines stand says which column a line is
        // of, what is an entry under another (set in by one step) and what
        // goes on from the line before (set in by three)
        let rows = [("Acceleration", "Axions, 359"), ("inflation, 368", "Basis vectors, 16–17,"), ("Newton's theory, 1, 151", "74, 483"), ("Achronal set, 79", "Bell, Jocelyn, 235")];
        let html: String = rows.iter().map(|(a, b)| format!("<tr><td>{a}</td><td>{b}</td></tr>")).collect();
        let page = parse_page(9, &format!("page\t487.0\t842.0\nblock\tSectionHeader\t200.0\t40.0\t280.0\t60.0\t1\t<h1>Index</h1>\nblock\tTable\t20.0\t100.0\t470.0\t700.0\t4\t<table><tbody>{html}</tbody></table>"));
        // (as another reader saw them: a letter wrong here and there)
        let seen = [(27.0, "Acceleration"), (36.0, "inflation, 368"), (36.0, "Newton’s theory, l, 151"), (27.0, "Achronal set, 79"), (247.0, "Axions, 359"), (247.0, "Basis vectors, 16-17,"), (274.0, "74, 483"), (247.0, "Bell, Jocelyn, 235")];
        let mut lines: Vec<Vec<Word>> = Vec::new();
        for round in 0..4 {
            for (k, (left, text)) in seen.iter().enumerate() {
                let top = 110.0 + 12.0 * (k % 4) as f32 + 60.0 * round as f32;
                let mut x = *left;
                lines.push(text.split(' ').map(|w| {
                    let word = Word { left: x, top, right: x + 5.0 * w.chars().count() as f32, bottom: top + 9.0, text: w.to_string() };
                    x = word.right + 3.0;
                    word
                }).collect());
            }
        }
        let laid = lay_index(&page, &lines).expect("columns");
        let shown: Vec<Vec<String>> = laid.entries.iter().map(|c| c.iter().take(3).map(|(level, t)| format!("{level} {}", plain(t))).collect()).collect();
        assert_eq!(shown, [["0 Acceleration", "1 inflation, 368", "1 Newton's theory, 1, 151"], ["0 Axions, 359", "0 Basis vectors, 16–17, 74, 483", "0 Bell, Jocelyn, 235"]]);
    }

    #[test]
    fn a_mark_read_as_a_formula_or_a_plain_number_is_a_mark() {
        let note = |n: u32| format!("block\tFootnote\t60.0\t{}.0\t500.0\t{}.0\t1\t<p><sup>{n}</sup>A note.</p>\n", 700 + n, 710 + n);
        let text = "block\tText\t60.0\t100.0\t500.0\t300.0\t6\t<p>found by Rutherford <math display=\"inline\">^{20}</math> in 1911, the <math display=\"inline\">Pauli\\ equation^{67}</math> and by Becquerel 14 in 1896, about 15 of them and <math display=\"inline\">x^{15}</math> were known.</p>\n";
        let mut pages = vec![parse_page(3, &format!("page\t560.0\t800.0\n{text}{}{}{}{}", note(14), note(15), note(20), note(67)))];
        marks_in_text(&mut pages);
        assert_eq!(
            pages[0].blocks[0].html,
            "<p>found by Rutherford <sup>20</sup> in 1911, the <i>Pauli equation</i><sup>67</sup> and by Becquerel<sup>14</sup> in 1896, about 15 of them and <math display=\"inline\">x^{15}</math> were known.</p>"
        );
    }

    #[test]
    fn made_contents_keep_their_pages() {
        // a list of headings, and what a poor reading of three pages of
        // contents gives: titles followed by letters read out of the
        // leader dots, a page misread, a line that is nothing at all
        let made: Vec<(Vec<String>, String, usize)> = [
            ("chapter1waves", "1", 0),
            ("11introduction", "1", 1),
            ("12planewaves", "4", 1),
            ("121phase", "5", 2),
            ("1211asidenote", "5", 3),
            ("122groupvelocity", "9", 2),
            ("13exercises", "12", 1),
            ("chapter2particles", "15", 0),
            ("21introduction", "15", 1),
            ("22collisions", "18", 1),
        ]
        .iter()
        .map(|(t, p, d)| (vec![t.to_string(), t.trim_start_matches("chapter").to_string()], p.to_string(), *d))
        .collect();
        let read: Vec<(usize, String, String)> = [
            (7, "1waves", "1"),
            (7, "11introductionvvsvv", "1"),
            (7, "12planewavesvvo", "4"),
            (7, "121phasesvvw", "6"),
            (8, "contents", ""),
            (8, "i22qroupvelocitu", "9"),
            (8, "13exercisesvv", "12"),
            (9, "xqzzy", ""),
            (9, "21introductionvso", "15"),
            (9, "22collisionsv", "18"),
        ]
        .iter()
        .map(|(page, t, p)| (*page, t.to_string(), p.to_string()))
        .collect();
        // (the heading the contents do not list stays under "1.2.1"; the
        // chapter whose line was not read begins the third page)
        assert_eq!(pages_of_contents(&read, &made, 7, 9), vec![0, 5, 7, 10]);
    }

    #[test]
    fn a_heading_has_its_number_from_the_contents() {
        let heading = |t: &str, size: f32| Blk { block: Block::Heading { level: 2, size, id: String::new(), text: vec![Inline::Text(t.into())] }, page: 0, centered: false, goes_on: false, hangs: false, indent: None };
        let mut blks = vec![
            heading("Chapter 5: Angular Momentum", CHAPTER),
            heading("5.6 Spin", SECTION),
            heading("5.6.4 Equation with Spin", SECTION),
            heading("Remark", SECTION),
            heading("Eigenfunctions of the Momentum", SECTION),
            heading("5.7.1 Eigenvalues", SECTION),
        ];
        restore_numbers(&mut blks, &["56spinvvvv120", "564equationwithspinvv", "57eigenfunctionsofthemomentumvsvs", "571eigenvaluesvv"]);
        let titles: Vec<String> = blks.iter().map(|b| if let Block::Heading { text, .. } = &b.block { plain(text) } else { String::new() }).collect();
        assert_eq!(titles[3], "Remark");
        assert_eq!(titles[4], "5.7 Eigenfunctions of the Momentum");
    }

    #[test]
    fn an_index_in_two_columns_keeps_them() {
        let column = |left: f32, top: f32, html: &str, lines: &[&str]| {
            let lines: String = lines.iter().map(|l| format!("line\t{l}\n")).collect();
            format!("block\tText\t{left}\t{top}\t{}\t780.0\t{}\t{html}\n{lines}", left + 210.0, lines.matches('\n').count())
        };
        let mut page = parse_page(
            9,
            &format!(
                "page\t487.0\t842.0\nblock\tSectionHeader\t200.0\t40.0\t280.0\t60.0\t1\t<h1>Index</h1>\n{}{}",
                column(20.0, 100.0, "<p>x</p>", &["bosons: bad behavior of, 166;", "pairing into, 270", "Bose statistics, 117"]),
                column(250.0, 100.0, "<p>y</p>", &["closed forms, 219", "coherence length, 271"]),
            ),
        );
        // (the second line of the left column is set in: it goes on)
        page.blocks[1].indents = vec![0, 6, 0];
        let scan = build(&[page], "book");
        let shown: Vec<String> = scan
            .blks
            .iter()
            .map(|b| match &b.block {
                Block::Heading { text, .. } => format!("# {}", plain(text)),
                Block::Item { text, .. } => format!("- {}", plain(text)),
                Block::Columns(n) => format!("columns {n}"),
                Block::ColumnBreak => "next column".into(),
                Block::ColumnsEnd => "end".into(),
                other => format!("{other:?}"),
            })
            .collect();
        assert_eq!(
            shown,
            ["# Index", "columns 2", "- bosons: bad behavior of, 166; pairing into, 270", "- Bose statistics, 117", "next column", "- closed forms, 219", "- coherence length, 271", "end"]
        );
        // By the PDF's own words: marker laid one block over both columns
        // and dealt their lines into one another; the words say which
        // line is in which column and which is set in, and marker's
        // lines, which read better, are put in their places.
        let mut both = parse_page(
            10,
            "page\t487.0\t842.0\nblock\tCode\t20.0\t100.0\t470.0\t700.0\t40\t<pre>x</pre>\nline\tclosed forms, 219\nline\tbosons: bad behavior of, 166;\nline\tpairing into, 270\nline\tBose statistics, 117\nline\tcoherence length, 271",
        );
        let word = |left: f32, top: f32, text: &str| Word { left, top, right: left + 5.0 * text.len() as f32, bottom: top + 10.0, text: text.to_string() };
        let mut words = Vec::new();
        for row in 0..12 {
            // (lines enough for two columns; the first rows are the ones read)
            let y = 100.0 + 14.0 * row as f32;
            let (l, r): (&[&str], &[&str]) = match row {
                0 => (&["bosons:", "bad", "behavi0r", "of,", "166;"], &["closed", "f0rms,", "219"]),
                1 => (&["pairing", "into,", "270"], &["coherence", "length,", "271"]),
                2 => (&["Bose", "statistics,", "117"], &["other", "entry,", "5"]),
                _ => (&["more", "words,", "12"], &["and", "more,", "34"]),
            };
            let indent = if row == 1 { 12.0 } else { 0.0 };
            let mut x = 20.0 + indent;
            for w in l {
                words.push(word(x, y, w));
                x += 5.0 * w.len() as f32 + 4.0;
            }
            let mut x = 260.0;
            for w in r {
                words.push(word(x, y, w));
                x += 5.0 * w.len() as f32 + 4.0;
            }
        }
        both.laid = lay_columns(&both, &words);
        let laid = both.laid.as_ref().unwrap();
        assert_eq!(laid.columns[0][..3], [(false, "bosons: bad behavior of, 166;".to_string()), (true, "pairing into, 270".to_string()), (false, "Bose statistics, 117".to_string())]);
        assert_eq!(laid.columns[1][..2], [(false, "closed forms, 219".to_string()), (false, "coherence length, 271".to_string())]);
        let scan = build(&[both], "book");
        let items: Vec<String> = scan.blks.iter().filter_map(|b| if let Block::Item { text, .. } = &b.block { Some(plain(text)) } else { None }).collect();
        assert_eq!(items[..2], ["bosons: bad behavior of, 166; pairing into, 270", "Bose statistics, 117"]);
        // lines put together: a range of pages, a word with its hyphen, a word cut in two
        let lines = |l: &[&str]| -> Vec<(bool, String)> { l.iter().enumerate().map(|(k, t)| (k > 0, t.to_string())).collect() };
        let one = |l: &[&str]| plain(&join_lines(&lines(l))[0]);
        assert_eq!(one(&["anomaly, 243; consequences of, 248-", "52; meson-meson scattering, see meson-", "meson amplitude; renormal-", "ization, 150"]), "anomaly, 243; consequences of, 248-52; meson-meson scattering, see meson-meson amplitude; renormalization, 150");
        assert_eq!(line_inlines("\\sigma model, 318; &apos;t Hooft"), [Inline::Math("\\sigma".into()), Inline::Text(" model, 318; 't Hooft".into())]);
        assert!(lacks_lines("page\t487.0\t842.0\nblock\tText\t1\t1\t9\t9\t51\t<p>x</p>\n"));
        assert!(!lacks_lines("page\t487.0\t842.0\t2\nblock\tText\t1\t1\t9\t9\t51\t<p>x</p>\n"));
        assert!(!lacks_lines("page\t487.0\t842.0\nblock\tText\t1\t1\t9\t9\t2\t<p>x</p>\n"));
    }

    fn page(number: u32, blocks: &[(&str, f32, f32, usize, &str)]) -> PageRead {
        let text: String =
            blocks.iter().map(|(kind, top, bottom, lines, html)| format!("block\t{kind}\t30.0\t{top}\t470.0\t{bottom}\t{lines}\t{html}\n")).collect();
        parse_page(number, &format!("page\t487.0\t842.0\n{text}"))
    }

    #[test]
    fn html_becomes_running_text() {
        let inl = all_inline("<p block-type=\"Text\">So <i>energy</i> is <math display=\"inline\">\\hbar\\omega &lt; 1</math>.<sup>2</sup> A &amp; B</p>");
        assert_eq!(
            inl,
            vec![
                Inline::Text("So ".into()),
                Inline::Emph("energy".into()),
                Inline::Text(" is ".into()),
                Inline::Math("\\hbar\\omega < 1".into()),
                Inline::Text(".".into()),
                Inline::Sup("2".into()),
                Inline::Text(" A & B".into()),
            ]
        );
        assert_eq!(tag_of(" (I.2.15)"), Some("I.2.15".into()));
        // a formula in two pieces is one; two formulas with a word between are two
        let two = "<p>and <math display=\"inline\">\\delta M =</math><math display=\"inline\">e^{x}</math> or <math display=\"inline\">a +</math> <math display=\"inline\">b</math>, <math display=\"inline\">c</math> and <math display=\"inline\">d</math></p>";
        let maths: Vec<String> = all_inline(two).into_iter().filter_map(|i| if let Inline::Math(m) = i { Some(m) } else { None }).collect();
        assert_eq!(maths, ["\\delta M = e^{x}", "a + b", "c", "d"]);
        assert_eq!(tag_of("(see below)"), None);
        let note = parse_page(1, "block\tFootnote\t0\t0\t9\t9\t1\t<p><sup>&amp;</sup>lt;sup&gt;1&lt;/sup&gt;When I was young</p>");
        // a mark found on the page's picture goes behind its word
        let mut marked = parse_page(1, "page\t487\t842\nblock\tText\t0\t0\t9\t9\t1\t<p>If it is <i>OK</i> we go on; else <math>x^2</math> is not OK. Then more.</p>\nblock\tFootnote\t0\t800\t9\t820\t1\t<p><sup>1</sup>A note.</p>");
        assert_eq!(unmarked(&marked), ["1"]);
        assert!(!place_mark(&mut marked, &["this".into(), "OK".into()], "1"), "two places: not placed");
        assert!(place_mark(&mut marked, &["is".into(), "not".into(), "OK".into()], "1"));
        assert!(marked.blocks[0].html.contains("is not OK.<sup>1</sup> Then more."));
        assert!(unmarked(&marked).is_empty());
        let (label, text) = footnote(&note.blocks[0].html).unwrap();
        assert_eq!((label.as_str(), plain(&text).as_str()), ("1", "When I was young"));
        let marked = parse_page(1, "block\tText\t0\t0\t9\t9\t1\t<p>the equation.&lt;sup&gt;2&lt;/sup&gt; Being</p>");
        assert_eq!(all_inline(&marked.blocks[0].html)[1], Inline::Sup("2".into()));
    }

    #[test]
    fn pages_become_blocks() {
        let pages = vec![
            page(
                10,
                &[
                    ("PageHeader", 15.0, 28.0, 1, "<p>16</p>"),
                    ("PageHeader", 15.0, 28.0, 1, "<p>I. Motivation</p>"),
                    ("SectionHeader", 100.0, 120.0, 1, "<h1>Chapter I.4</h1>"),
                    ("SectionHeader", 140.0, 191.0, 2, "<h1>From Field to Particle</h1>"),
                    ("SectionHeader", 250.0, 264.0, 1, "<h4>The vacuum</h4>"),
                    ("Text", 280.0, 300.0, 1, "<p>We write</p>"),
                    ("Equation", 310.0, 340.0, 1, "<p block-type=\"Equation\"><math display=\"block\">a = b</math><math display=\"block\">= c</math> (12)</p>"),
                    ("Text", 350.0, 400.0, 1, "<p>and the story goes on to the neigh-</p>"),
                    ("Footnote", 780.0, 800.0, 1, "<p><sup>1</sup>A note.</p>"),
                ],
            ),
            page(
                11,
                &[
                    ("Text", 50.0, 80.0, 1, "<p>bors of the lattice.</p>"),
                    ("Picture", 100.0, 300.0, 0, ""),
                    ("Form", 0.0, 842.0, 0, "<table><tbody><tr><th></th></tr></tbody></table>"),
                    ("SectionHeader", 400.0, 414.0, 1, "<h2>The classical limit</h2>"),
                ],
            ),
            page(12, &[("PageHeader", 15.0, 28.0, 1, "<p>18</p>"), ("SectionHeader", 100.0, 120.0, 1, "<h1>Chapter I.5</h1>")]),
        ];
        let scan = build(&pages, "book");
        // the page between two numbered ones has its number too
        assert_eq!(scan.labels, [Some("16".to_string()), Some("17".to_string()), Some("18".to_string())]);
        let kinds: Vec<String> = scan
            .blks
            .iter()
            .map(|b| match &b.block {
                Block::Anchor(a) => format!("anchor {a}"),
                Block::Heading { text, .. } => format!("# {}", plain(text)),
                Block::Para(i) => format!("para {}", plain(i)),
                Block::Equation { latex, tag, .. } => format!("eq {tag:?} {}", latex.contains("aligned")),
                Block::PageNote { label, .. } => format!("note {label}"),
                Block::Figure { page, .. } => format!("figure {page}"),
                other => format!("{other:?}"),
            })
            .collect();
        assert_eq!(
            kinds,
            [
                "anchor p16",
                "# Chapter I.4: From Field to Particle",
                "# The vacuum",
                "para We write",
                "eq Some(\"12\") true",
                "para and the story goes on to the neighbors of the lattice.",
                "note 1",
                "figure 11",
                "# The classical limit",
                "anchor p18",
                "# Chapter I.5",
            ]
        );
        // the mark of page 17 is inside the paragraph that crosses to it
        let crossing = scan.blks.iter().find_map(|b| if let Block::Para(i) = &b.block { i.iter().any(|x| matches!(x, Inline::Anchor(a) if a == "p17")).then_some(()) } else { None });
        assert!(crossing.is_some());
        // chapter titles are of one size, larger than the sections'
        let size = |t: &str| scan.blks.iter().find_map(|b| if let Block::Heading { size, text, .. } = &b.block { (plain(text).starts_with(t)).then_some(*size) } else { None }).unwrap();
        assert_eq!(Some(size("Chapter I.4")), scan.chapter_size);
        assert_eq!(size("Chapter I.4"), size("Chapter I.5"));
        assert!(size("The vacuum") < size("Chapter I.4") && size("The vacuum") == size("The classical limit"));
    }

    #[test]
    fn a_running_head_is_kept_for_the_pages_mark() {
        let text = ("Text", 50.0, 80.0, 1, "<p>Words of the book.</p>");
        let pages = vec![
            page(1, &[("PageHeader", 15.0, 28.0, 1, "<p>5.9. EXERCISES</p>"), ("PageHeader", 15.0, 28.0, 1, "<p>361</p>"), text]),
            page(2, &[("PageHeader", 15.0, 28.0, 1, "<p>362 CHAPTER 5. ANGULAR MOMENTUM</p>"), text]),
            // (the word in the corner of a chapter's first page is no running title)
            page(3, &[("PageHeader", 15.0, 28.0, 1, "<p>CHAPTER 6</p>"), text]),
            page(4, &[text]),
        ];
        let labels = vec![Some("361".to_string()), Some("362".to_string()), None, None];
        assert_eq!(running_titles(&pages, &labels), vec![Some("5.9. EXERCISES".to_string()), Some("CHAPTER 5. ANGULAR MOMENTUM".to_string()), None, None]);
    }

    #[test]
    fn a_page_that_opens_with_a_heading_and_has_no_running_head_opens_a_chapter() {
        let head = ("PageHeader", 15.0, 28.0, 1, "<p>Some running head</p>");
        let text = ("Text", 50.0, 80.0, 1, "<p>Words of the book.</p>");
        let pages = vec![
            page(1, &[("SectionHeader", 100.0, 128.0, 1, "<h2>Preface</h2>"), text]),
            page(2, &[head, text]),
            page(3, &[("SectionHeader", 100.0, 120.0, 1, "<h1>Chapter I.1</h1>"), ("SectionHeader", 140.0, 158.0, 1, "<h3>Who Needs It?</h3>"), ("SectionHeader", 250.0, 265.0, 1, "<h4>A tall heading by</h4>"), text]),
            page(4, &[head, ("SectionHeader", 50.0, 60.0, 1, "<h4>The vacuum</h4>"), text]),
            page(5, &[head, text]),
            page(6, &[("SectionHeader", 100.0, 120.0, 1, "<h1>Further Reading</h1>"), text]),
        ];
        let scan = build(&pages, "book");
        let heads: Vec<(String, f32)> =
            scan.blks.iter().filter_map(|b| if let Block::Heading { size, text, .. } = &b.block { Some((plain(text), *size)) } else { None }).collect();
        assert_eq!(
            heads,
            [
                ("Preface".to_string(), SECTION + 3.0),
                ("Chapter I.1: Who Needs It?".to_string(), CHAPTER),
                ("A tall heading by".to_string(), SECTION),
                ("The vacuum".to_string(), SECTION),
                ("Further Reading".to_string(), CHAPTER),
            ]
        );
        assert_eq!(scan.chapter_size, Some(CHAPTER));
    }

    #[test]
    fn plain_symbols_in_a_sentence_are_formulas() {
        let shown = |t: &str| -> String {
            symbols(vec![Inline::Text(t.into())])
                .iter()
                .map(|i| match i {
                    Inline::Text(t) => t.clone(),
                    Inline::Math(m) => format!("${m}$"),
                    other => format!("{other:?}"),
                })
                .collect()
        };
        assert_eq!(shown("for J(x) real, W(J) and D(x-y), as in SU(2)."), "for $J(x)$ real, $W(J)$ and $D(x-y)$, as in $SU(2)$.");
        assert_eq!(shown("the mass m of a particle, with h = 1 and x + y, or m=0."), "the mass $m$ of a particle, with $h = 1$ and $x + y$, or $m=0$.");
        // not symbols: the article, initials, labels, units, words in brackets
        assert_eq!(shown("I gave A. Zee and S. Coleman a copy."), "I gave A. Zee and S. Coleman a copy.");
        assert_eq!(shown("see Part V, Appendix B and case (b), or b) below; 5 m high"), "see Part V, Appendix B and case (b), or b) below; 5 m high");
        assert_eq!(shown("a function (see above) is(not) one"), "a function (see above) is(not) one");
        assert_eq!(shown("in the limit T → ∞ we find Z"), "in the limit $T$ → ∞ we find $Z$");
        assert_eq!(shown("that a and b annihilate; constants a, b, as a rule; Figure 4.1a and b show a and the"), "that $a$ and $b$ annihilate; constants $a$, $b$, as a rule; Figure 4.1a and b show a and the");
    }

    #[test]
    fn formulas_that_would_not_render_are_mended() {
        // a growing bracket that closes in another row: plain brackets there
        let rows = "\\begin{aligned} a &= \\left( b \\\\ &\\quad + c \\right) + \\left( d \\right) \\end{aligned}";
        // (all of them in the cells where one does not close)
        assert_eq!(tame(rows), "\\begin{aligned} a &= ( b \\\\ &\\quad + c ) + ( d ) \\end{aligned}");
        assert_eq!(tame("\\left( x \\right)"), "\\left( x \\right)");
        assert!(whole("J = \\begin{pmatrix} 0 & 1 \\\\ 1 & 0 \\end{pmatrix}"));
        assert!(!whole("J = \\begin{pmatrix} 0 & 1 \\\\ 1 &"));
        assert!(!whole("a = b, where $c$ is"));
        assert!(!whole("\\begin{array}{ccccc"));
    }

    #[test]
    fn the_dots_of_a_series_left_out_of_a_tables_cell_are_written_as_the_column_has_them() {
        let row = |a: &str, b: &str| format!("<tr><td>{a}</td><td>{b}</td></tr>");
        let table = |rows: &[String]| format!("<table><tbody>{}</tbody></table>", rows.concat());
        let cell = |rows: &[Vec<crate::Cell>], r: usize| rows[r][1].text.clone();
        // as a cell of the column kept them
        let rows = read_table(&table(&[row("1", "2, 3, 4,, ∞"), row("2", "<math>4, 5, 6, \\cdots, \\infty</math>"), row("3", "5, 6, 7, , n")])).unwrap();
        assert_eq!(cell(&rows, 0), [Inline::Math("2, 3, 4, \\cdots, \\infty".into())]);
        assert_eq!(cell(&rows, 1), [Inline::Math("4, 5, 6, \\cdots, \\infty".into())]);
        assert_eq!(cell(&rows, 2), [Inline::Math("5, 6, 7, \\cdots, n".into())]);
        // on the line where no cell tells
        let rows = read_table(&table(&[row("1", "1, 2,, 9"), row("2", "none")])).unwrap();
        assert_eq!(cell(&rows, 0), [Inline::Math("1, 2, \\ldots, 9".into())]);
        // no series: words, a comma that ends the cell, a list with nothing missing
        let rows = read_table(&table(&[row("Bohr,, Planck", "1, 2,,"), row("x", "1, 2, 3")])).unwrap();
        assert_eq!(plain(&rows[0][0].text), "Bohr,, Planck");
        assert_eq!(plain(&cell(&rows, 0)), "1, 2,,");
        assert_eq!(plain(&cell(&rows, 1)), "1, 2, 3");
    }

    #[test]
    fn a_lowered_piece_and_its_letter_are_one_formula() {
        let math = |html: &str| -> Vec<String> { all_inline(html).into_iter().filter_map(|i| if let Inline::Math(m) = i { Some(m) } else { None }).collect() };
        assert_eq!(all_inline("n<sub>2</sub>"), [Inline::Math("n_{2}".into())]);
        assert_eq!(math("<p>Case V<sub>1</sub> &lt; E and |u<sub>3</sub>| too</p>"), ["V_{1}", "u_{3}"]);
        // a word, an atom, a term symbol
        assert_eq!(math("<p>the max<sub>1</sub> of H<sub>2</sub>O in <sup>2</sup>S<sub>1/2</sub></p>"), ["_{1}", "_{2}", "_{1/2}"]);
    }

    #[test]
    fn a_table_marker_read_is_a_table() {
        let html = "<table><tbody><tr><th>Dynamics of a</th><th>K</th><th>Effective Lagrangian \\mathcal{L}(A) \\sim A</th></tr><tr><td>Meissner a2</td><td>1</td><td>A(\\varepsilon \\partial) A \\sim A \\partial^2 A</td></tr><tr><td>Maxwell f^2 \\sim a \\partial^2 a</td><td>\\partial^2</td><td>A A</td></tr></tbody></table>";
        let rows = read_table(html).unwrap();
        let shown: Vec<Vec<String>> = rows
            .iter()
            .map(|r| {
                r.iter()
                    .map(|c| {
                        c.text
                            .iter()
                            .map(|i| match i {
                                Inline::Text(t) => t.clone(),
                                Inline::Math(m) => format!("${m}$"),
                                other => format!("{other:?}"),
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();
        assert_eq!(
            shown,
            [
                vec!["Dynamics of a", "K", "Effective Lagrangian $\\mathcal{L}(A) \\sim A$"],
                vec!["Meissner a2", "1", "$A(\\varepsilon \\partial) A \\sim A \\partial^2 A$"],
                vec!["Maxwell $f^2 \\sim a \\partial^2 a$", "$\\partial^2$", "A A"]
            ]
        );
        // (formulas marker marked itself keep the space before them)
        let marked = cell_inlines("Effective Lagrangian <math>\\mathcal{L}(A)</math>");
        assert_eq!(marked, [Inline::Text("Effective Lagrangian ".into()), Inline::Math("\\mathcal{L}(A)".into())]);
        // an empty page read as a table of empty cells is none
        assert!(read_table("<table><tbody><tr><th></th><th></th></tr><tr><td></td><td>x</td></tr><tr><td></td><td></td></tr></tbody></table>").is_none());
    }

    #[test]
    fn bare_paper_is_no_picture() {
        // (as pdftoppm writes it)
        let file = |dots: &[u8]| [b"P5\n40 25\n255\n".as_slice(), dots].concat();
        let mut dots = vec![254u8; 1000];
        assert_eq!(pgm(&file(&dots)), Some(dots.as_slice()));
        assert_eq!(pgm(b"P6\n40 25\n255\n"), None);
        assert_eq!(pgm(&file(&dots)[..500]), None);
        // paper with the grain of a scan, and a crease in it
        dots[17] = 239;
        assert!(bare(&dots));
        // a thin line drawn across it
        dots[400..440].fill(90);
        assert_eq!(paper(&dots), 254);
        assert!(!bare(&dots));
        // a photograph in the dark is not paper
        assert!(!bare(&[12u8; 1000]));
        assert!(darker(&[12u8; 1000], 0.8 * 254.0) > 0.5);
    }

    #[test]
    fn the_cover_is_one_picture() {
        let cover = parse_page(
            1,
            "page\t265.0\t400.0\nblock\tPicture\t0.0\t0.0\t264.0\t251.6\t0\t\nblock\tText\t14.0\t220.3\t259.0\t265.2\t1\t<p>uantum Field Theory</p>\nblock\tText\t159.4\t280.1\t230.6\t302.9\t1\t<p>A. Zee</p>",
        );
        // (the same blocks on a later page: a picture and the text that
        // is not lettered on it)
        let mut later = cover.clone();
        later.number = 7;
        let scan = build(&[cover, later], "book");
        let kinds: Vec<String> = scan
            .blks
            .iter()
            .map(|b| match &b.block {
                Block::Figure { area, .. } => format!("figure {:.0}x{:.0}", area.right - area.left, area.bottom - area.top),
                Block::Para(i) => format!("para {}", plain(i)),
                other => format!("{other:?}"),
            })
            .collect();
        assert_eq!(kinds, ["figure 398x600", "figure 396x377", "para A. Zee"]);
        // The title read as headings over a small picture, on a sheet that
        // is all a picture: the cover. On a sheet of paper: a title page.
        let read = "page\t595.3\t841.9\nblock\tText\t225.6\t98.2\t359.1\t125.9\t1\t<p>THIRD EDITION</p>\nblock\tSectionHeader\t81.7\t168.1\t505.8\t335.1\t2\t<h1>UANTUM MECHANICS</h1>\nblock\tFigure\t103.5\t497.2\t487.1\t673.6\t3\t\nblock\tText\t479.0\t766.7\t581.8\t792.1\t1\t<p>WILEY</p>";
        let mut photograph = parse_page(1, read);
        photograph.ground = true;
        let scan = build(&[photograph], "book");
        assert!(matches!(scan.blks.as_slice(), [Blk { block: Block::Figure { area, .. }, .. }] if area.right - area.left > 890.0 && area.bottom - area.top > 1260.0));
        let scan = build(&[parse_page(1, read)], "book");
        assert!(scan.blks.iter().any(|b| matches!(b.block, Block::Heading { .. })));
        // words that lie on a picture are part of it
        let lettered = parse_page(3, "page\t400.0\t600.0\nblock\tPicture\t50.0\t50.0\t350.0\t300.0\t0\t\nblock\tText\t100.0\t100.0\t200.0\t120.0\t1\t<p>x axis</p>\nblock\tText\t50.0\t320.0\t350.0\t340.0\t1\t<p>Below it.</p>");
        let scan = build(&[lettered], "book");
        assert_eq!(scan.blks.iter().filter(|b| matches!(b.block, Block::Para(_))).count(), 1);
    }

    #[test]
    fn a_centered_page_stays_centered_with_its_lines() {
        let block = |kind: &str, left: f32, top: f32, right: f32, bottom: f32, html: &str, lines: &[&str]| {
            let lines: String = lines.iter().map(|l| format!("line\t{l}\n")).collect();
            format!("block\t{kind}\t{left}\t{top}\t{right}\t{bottom}\t{}\t{html}\n{lines}", lines.matches('\n').count())
        };
        let title = parse_page(
            3,
            &format!(
                "page\t487.0\t842.0\n{}{}{}",
                block("SectionHeader", 59.0, 92.0, 432.0, 155.0, "<h2>QUANTUM FIELD THEORY IN A NUTSHELL</h2>", &["QUANTUM FIELD THEORY", "IN A NUTSHELL"]),
                block("Text", 109.0, 309.0, 380.0, 350.0, "<p>Kavli Institute for <i>Theoretical Physics</i> University of California</p>", &["Kavli Institute for Theoretical Physics", "University of California"]),
                block("PageFooter", 145.0, 768.0, 342.0, 802.0, "<p>PRINCETON UNIVERSITY PRESS</p>", &[]),
            ),
        );
        // a page of ordinary text: an address keeps its lines, a sentence
        // that the measure broke does not
        let text = parse_page(
            4,
            &format!(
                "page\t487.0\t842.0\n{}{}{}",
                block("Text", 16.0, 100.0, 458.0, 160.0, "<p>A paragraph as wide as the page is, of some lines, to show how wide the text is set on it.</p>", &[]),
                block("Text", 16.0, 200.0, 200.0, 230.0, "<p>41 William Street, Princeton, New Jersey 08540</p>", &["41 William Street, Princeton,", "New Jersey 08540"]),
                block("Text", 16.0, 300.0, 440.0, 330.0, "<p>This book was composed in Times Roman by Princeton Editorial Associates, Inc., Scottsdale</p>", &["This book was composed in Times Roman by Princeton Editorial", "Associates, Inc., Scottsdale"]),
            ),
        );
        let scan = build(&[title, text], "book");
        let shown: Vec<(bool, String)> = scan
            .blks
            .iter()
            .filter_map(|b| match &b.block {
                Block::Heading { text, .. } | Block::Para(text) => Some((b.centered, emit_plain(text))),
                _ => None,
            })
            .collect();
        assert_eq!(
            shown,
            [
                (true, "QUANTUM FIELD THEORY /IN A NUTSHELL".to_string()),
                (true, "Kavli Institute for _Theoretical Physics_ /University of California".to_string()),
                // (the publisher at the foot of the title page is text)
                (true, "PRINCETON UNIVERSITY PRESS".to_string()),
                (false, "A paragraph as wide as the page is, of some lines, to show how wide the text is set on it.".to_string()),
                (false, "41 William Street, Princeton, /New Jersey 08540".to_string()),
                (false, "This book was composed in Times Roman by Princeton Editorial Associates, Inc., Scottsdale".to_string()),
            ]
        );
        // lines that marker gave one by one: a paragraph, a number beside
        // its last line in that line, a line set in (">") starting with
        // space; what follows a gap, or a line that went to the margin, is
        // a new paragraph
        let wide = block("Text", 16.0, 60.0, 458.0, 120.0, "<p>A paragraph as wide as the page is, of some lines, to show how wide the text is set on it.</p>", &[]);
        let lines = [
            block("Text", 16.0, 140.0, 381.0, 161.0, "<p>Published by the Press, 41 William Street, Princeton,</p>", &[]),
            block("Text", 16.0, 155.0, 114.0, 170.0, "<p>New Jersey 08540</p>", &[]),
            block("Text", 30.0, 171.0, 114.0, 184.0, "<p>530.14 dc21</p>", &[]),
            block("Text", 220.0, 171.0, 288.0, 184.0, "<p>2002031743</p>", &[]),
            block("Text", 16.0, 205.0, 300.0, 218.0, "<p>British Library data is available</p>", &[]),
            block("Text", 16.0, 230.0, 455.0, 243.0, "<p>A line that runs all the way to the right margin of the page it is on</p>", &[]),
            block("Text", 16.0, 244.0, 200.0, 257.0, "<p>and one after it.</p>", &[]),
        ];
        let page = parse_page(5, &format!("page\t487.0\t842.0\n{}", lines.concat()));
        // (on a page of ordinary paragraphs the same lines stay apart)
        let other = parse_page(6, &format!("page\t487.0\t842.0\n{wide}{}", lines[..2].concat()));
        let scan = build(&[page, other], "book");
        let paras: Vec<String> = scan.blks.iter().filter_map(|b| if let Block::Para(t) = &b.block { Some(emit_plain(t)) } else { None }).collect();
        assert_eq!(
            paras,
            [
                "Published by the Press, 41 William Street, Princeton, /New Jersey 08540 />530.14 dc21 2002031743",
                "British Library data is available",
                "A line that runs all the way to the right margin of the page it is on",
                "and one after it.",
                "A paragraph as wide as the page is, of some lines, to show how wide the text is set on it.",
                "Published by the Press, 41 William Street, Princeton,",
                "New Jersey 08540",
            ]
        );
    }

    /// Text with "/" where a line ends and italics marked.
    fn emit_plain(inl: &[Inline]) -> String {
        inl.iter()
            .map(|i| match i {
                Inline::Text(t) => t.clone(),
                Inline::Emph(t) => format!("_{t}_"),
                Inline::Break => "/".into(),
                Inline::Indent(n) => ">".repeat(*n),
                other => format!("{other:?}"),
            })
            .collect()
    }

    #[test]
    fn a_line_of_the_pdfs_own_text_is_mended_by_markers_words() {
        let known = Known::of(&["Feynman diagrams, 41; fermions, 107; renormalization of, 150".to_string(), "$\\varphi^4$ theory, renormalizability of, 158".to_string(), "Grassmann variables, 124".to_string()]);
        // letters of the same strokes: marker's word
        assert_eq!(known.mend("Feynrnan diagrams, 41; fennions, 107;"), "Feynman diagrams, 41; fermions, 107;");
        assert_eq!(known.mend("RENONNALIZATION of, 150"), "RENORMALIZATION of, 150");
        // (another word, not another reading of the same strokes: left alone)
        assert_eq!(known.mend("Grossmann, Marcel, 419"), "Grossmann, Marcel, 419");
        // a formula the scanner made nothing of, and page numbers run together
        assert_eq!(known.mend("0.4 theory, renonnalizability of, 158"), "$\\varphi^4$ theory, renormalizability of, 158");
        assert_eq!(known.mend("vortices, 302,303;307"), "vortices, 302, 303; 307");
    }

    #[test]
    fn a_table_of_contents_is_read_line_by_line() {
        let lines: Vec<String> = ["Preface                 xi", "             PART I", "       MOTIVATION AND FOUNDATION", "I.1     Who Needs It? . . . . .   3", "I.2     Path Integrals         7"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let entries = contents(&lines).unwrap();
        let got: Vec<(&str, String, &str, bool)> = entries.iter().map(|e| (e.number.as_str(), plain(&e.title), e.page.as_str(), e.part)).collect();
        assert_eq!(
            got,
            [
                ("", "Preface".to_string(), "xi", false),
                ("", "PART I MOTIVATION AND FOUNDATION".to_string(), "", true),
                ("I.1", "Who Needs It?".to_string(), "3", false),
                ("I.2", "Path Integrals".to_string(), "7", false)
            ]
        );
        // (the part's name keeps its two lines)
        assert!(entries[1].label.contains(&Inline::Break));
        assert_eq!(numbered("Chapter I.5: Coulomb and Newton: Repulsion"), Some(("I.5".to_string(), "Coulomb and Newton: Repulsion".to_string())));
        assert_eq!(numbered("Appendix B: A Brief Review"), Some(("B".to_string(), "A Brief Review".to_string())));
        assert_eq!(numbered("Closing Words"), None);
        assert!(contents(&["Energy in MeV".to_string(), "up 2.2".to_string(), "down 4.7".to_string()]).is_none());
    }

    #[test]
    fn page_numbers_are_read_from_the_heads() {
        assert_eq!(number_in("I.3. From Mattress to Field 17"), Some((false, 17)));
        assert_eq!(number_in("vii"), Some((true, 7)));
        assert_eq!(number_in("Motivation and Foundation"), None);
        assert_eq!(number_in("хi"), Some((true, 11)));
        // a running head read as text is a running head
        let p = parse_page(1, "page\t487.0\t842.0\nblock\tText\t18.0\t17.0\t120.0\t30.0\t1\t<p>xii Preface</p>\nblock\tText\t18.0\t50.0\t460.0\t90.0\t1\t<p>12 apples</p>");
        assert_eq!((p.blocks[0].kind.as_str(), p.blocks[1].kind.as_str()), ("PageHeader", "Text"));
        assert!(looks_like_code("for (i = 0; i < n; i++) { sum = sum + a[i]; } return sum;"));
        assert!(!looks_like_code("Abrahams, Elihu, 347 anyon(s), 293; interacting, 294; statistics Adler, Stephen, 251 between, 2"));
        assert_eq!(to_roman(14), "xiv");
    }
    #[test]
    fn an_equations_key_does_not_depend_on_where_the_cache_is() {
        let at = |cache: &str| book_name(&Path::new(cache).join("pdf2md").join("scan").join("0129917ddb0b8e41"));
        assert_eq!(at("/home/ann/.cache"), "0129917ddb0b8e41");
        assert_eq!(at("/home/ann/.cache"), at("/tmp/test/cache"));
    }

    #[test]
    fn a_note_without_its_number_has_it_from_the_notes_around_it() {
        let note = |top: f32, t: &str| format!("block\tFootnote\t75.0\t{top}\t440.0\t{}\t1\t<p>{t}</p>\n", top + 12.0);
        let labels = |p: &PageRead| p.blocks.iter().filter(|b| b.kind == "Footnote").map(|b| footnote(&b.html).map(|n| n.0)).collect::<Vec<_>>();
        let some = |l: &[&str]| l.iter().map(|x| Some(x.to_string())).collect::<Vec<_>>();
        let page = |n: u32, notes: &str| parse_page(n, &format!("page\t595.0\t842.0\nblock\tText\t60.0\t100.0\t545.0\t600.0\t30\t<p>Rydberg has modified the formula for</p>\n{notes}"));
        let book = |pages: &[&str]| {
            let mut pages: Vec<PageRead> = pages.iter().enumerate().map(|(k, notes)| page(22 + k as u32, notes)).collect();
            number_notes(&mut pages);
            pages
        };
        // between the notes 5 and 8, two without a number: 6 and 7
        let p = book(&[&format!("{}{}{}{}", note(672.0, "<sup>5</sup>Ludwig Boltzmann, Annalen."), note(686.0, "Wilhelm Wien, Annalen der Physik."), note(696.0, "Lord Rayleigh, Philosophical Magazine."), note(709.0, "<sup>8</sup>J. J. Balmer, Annalen."))]);
        assert_eq!(labels(&p[0]), some(&["5", "6", "7", "8"]));
        assert_eq!(footnote(&p[0].blocks[2].html).map(|n| plain(&n.1)), Some("Wilhelm Wien, Annalen der Physik.".to_string()));
        // (… and the 8 may open a later page)
        let p = book(&[&format!("{}{}{}", note(672.0, "<sup>6</sup>W. Pauli, Rev. Mod. Phys."), note(686.0, "C. N. Yang and R. L. Mills, Phys. Rev."), note(696.0, "G. 't Hooft, Nuclear Physics B.")), "", &note(700.0, "<sup>9</sup>A later note.")]);
        assert_eq!(labels(&p[0]), some(&["6", "7", "8"]));
        // (one too few or too many for the gap, or none numbered after them: as read)
        let p = book(&[&format!("{}{}{}", note(672.0, "<sup>5</sup>Ludwig Boltzmann, Annalen."), note(686.0, "Wilhelm Wien, Annalen der Physik."), note(709.0, "<sup>8</sup>J. J. Balmer, Annalen."))]);
        assert_eq!(labels(&p[0]), [Some("5".to_string()), None, Some("8".to_string())]);
        let p = book(&[&format!("{}{}", note(672.0, "<sup>5</sup>Ludwig Boltzmann, Annalen."), note(686.0, "Wilhelm Wien, Annalen der Physik."))]);
        assert_eq!(labels(&p[0]), [Some("5".to_string()), None]);
        // the first note of a chapter: before a 2 that follows a higher number, or none
        let p = book(&[&note(700.0, "<sup>5</sup>The last note of a chapter."), &note(700.0, "Since the eigenvectors form a basis."), &note(700.0, "<sup>2</sup>The second note.")]);
        assert_eq!((labels(&p[1]), labels(&p[2])), (some(&["1"]), some(&["2"])));
        let p = book(&[&note(700.0, "Since the eigenvectors form a basis."), &note(700.0, "<sup>2</sup>The second note.")]);
        assert_eq!(labels(&p[0]), some(&["1"]));
        // (… not before a 3: one number is too few)
        let p = book(&[&note(700.0, "Since the eigenvectors form a basis."), &note(700.0, "<sup>3</sup>The third note.")]);
        assert_eq!(labels(&p[0]), [None]);
        // a number read as a formula that is nothing but an exponent is the number
        let p = book(&[&format!("{}{}", note(672.0, "<math display=\"inline\"><sup>^{42}</sup></math>When the walls are heated."), note(686.0, "<math display=\"inline\">^3</math>The act of measuring."))]);
        assert_eq!(labels(&p[0]), some(&["42", "3"]));
        assert_eq!(footnote("<p><math display=\"inline\">x^2</math> is the square.</p>").map(|n| n.0), None);
        // (the series of a journal is no symbol; a field is)
        let said = |t: &str| symbols(vec![Inline::Text(t.into())]);
        assert_eq!(said("G. 't Hooft, Nuclear Physics B, 33, 173 (1971); Phys. Rev. B 83, 205101."), vec![Inline::Text("G. 't Hooft, Nuclear Physics B, 33, 173 (1971); Phys. Rev. B 83, 205101.".into())]);
        assert!(said("In physics B is the field.").contains(&Inline::Math("B".into())));
        // (… and the "&" of a quotation mark is no part of it)
        let p = book(&[&note(700.0, "<sup>63&amp;</sup>quot;Chirality&quot; is Greek.")]);
        assert_eq!(footnote(&p[0].blocks[1].html).map(|n| (n.0, plain(&n.1))), Some(("63".to_string(), "\"Chirality\" is Greek.".to_string())));
    }

    #[test]
    fn more_lines_of_a_note_and_a_number_misread() {
        let note = |top: f32, t: &str| format!("block\tFootnote\t75.0\t{top}\t440.0\t{}\t1\t<p>{t}</p>\n", top + 12.0);
        let page = |n: u32, notes: &str| parse_page(n, &format!("page\t595.0\t842.0\nblock\tText\t60.0\t100.0\t545.0\t600.0\t30\t<p>Neutrinos were thought to be massless for</p>\n{notes}"));
        let read = |p: &PageRead| p.blocks.iter().filter(|b| b.kind == "Footnote").map(|b| footnote(&b.html).map(|n| (n.0, plain(&n.1)))).collect::<Vec<_>>();
        let noted = |n: &str, t: &str| Some((n.to_string(), t.to_string()));
        // the next note is the next number: the line between them is the
        // second line of the note above it
        let mut pages = vec![page(809, &format!("{}{}{}{}", note(636.0, "<sup>60</sup>D. Ciudad, Nature Mater."), note(646.0, "Hamish Johnston, Physics World."), note(656.0, "<sup>61</sup>X. Wan, Phys. Rev. B."), note(679.0, "A. A. Burkov and L. Balents, Phys. Rev. Lett."))), page(810, &note(700.0, "<sup>62</sup>Hsin-Hua Lai."))];
        number_notes(&mut pages);
        assert_eq!(read(&pages[0]), [noted("60", "D. Ciudad, Nature Mater.Hamish Johnston, Physics World."), noted("61", "X. Wan, Phys. Rev. B.A. A. Burkov and L. Balents, Phys. Rev. Lett.")]);
        // (each on its line, and the note reaches down to its last line)
        let first = pages[0].blocks.iter().find(|b| b.kind == "Footnote").unwrap();
        assert!(footnote(&first.html).unwrap().1.contains(&Inline::Break) && first.bottom == 658.0 && first.lines == 2);
        // a number out of its order where one number is free: that number;
        // the line above it is then a line of the note 57
        let mut pages = vec![page(808, &format!("{}{}{}{}", note(675.0, "<sup>56</sup>While Weyl died in 1955."), note(694.0, "<sup>57 </sup>C. L. Cowan, Science."), note(721.0, "Frederick Reines and Clyde L. Cowan, Nature."), note(732.0, "<sup>56</sup>M. Goldhaber, Phys. Rev."))), page(809, &note(602.0, "<sup>59</sup>Y. Fukuda et al."))];
        number_notes(&mut pages);
        assert_eq!(read(&pages[0]), [noted("56", "While Weyl died in 1955."), noted("57", "C. L. Cowan, Science.Frederick Reines and Clyde L. Cowan, Nature."), noted("58", "M. Goldhaber, Phys. Rev.")]);
        // (a chapter that begins again at 1 has no number out of order)
        let mut pages = vec![page(1, &note(700.0, "<sup>57</sup>The last note.")), page(2, &format!("{}{}", note(690.0, "<sup>1</sup>The first."), note(702.0, "<sup>2</sup>The second.")))];
        number_notes(&mut pages);
        assert_eq!(read(&pages[1]), [noted("1", "The first."), noted("2", "The second.")]);
        // the publisher's line at the foot of each chapter's first page is
        // no footnote, and no line of the note above it
        let line = "Quantum Mechanics: Concepts and Applications, Third Edition. Published 2022 by John Wiley.";
        let text = format!("block\tText\t69.0\t719.0\t395.0\t743.0\t2\t<p block-type=\"Text\">{line}</p>\n");
        let mut pages = vec![page(21, &format!("{}{}", note(689.0, "<sup>1</sup>Maxwell's theory."), note(716.0, line))), page(22, &note(700.0, "<sup>2</sup>G. Kirchhoff.")), page(111, &text), page(207, &text)];
        repeated_foot_lines(&mut pages);
        number_notes(&mut pages);
        assert_eq!(read(&pages[0]), [noted("1", "Maxwell's theory.")]);
        assert_eq!(pages.iter().map(|p| p.blocks.last().map_or("", |b| b.kind.as_str())).collect::<Vec<_>>(), ["FootLine", "Footnote", "FootLine", "FootLine"]);
        // it is written with the notes of its page, without a number, and
        // the sentence goes on over the page behind it
        let mut pages = vec![
            parse_page(207, &format!("page\t595.0\t842.0\nblock\tText\t60.0\t100.0\t545.0\t600.0\t30\t<p>The postulates specify how to calculate, and</p>\n{text}")),
            parse_page(208, "page\t595.0\t842.0\nblock\tText\t60.0\t100.0\t545.0\t600.0\t30\t<p>knowing the state at a time, how to find it later.</p>\n"),
            page(111, &text),
            page(21, &text),
        ];
        repeated_foot_lines(&mut pages);
        let scan = build(&pages[..2], "book");
        let blocks: Vec<&Block> = scan.blks.iter().map(|b| &b.block).filter(|b| !matches!(b, Block::Anchor(_))).collect();
        assert!(matches!(blocks.as_slice(), [Block::Para(sentence), Block::PageNote { label, text }] if label.is_empty() && plain(text) == line && plain(sentence).contains("calculate, and knowing the state")), "{blocks:?}");
        // (said at the foot of one page only, or higher on the page: text)
        let mut pages = vec![page(21, &text), page(22, &format!("block\tText\t69.0\t300.0\t395.0\t324.0\t2\t<p>{line}</p>\n")), page(23, &format!("block\tText\t69.0\t300.0\t395.0\t324.0\t2\t<p>{line}</p>\n"))];
        repeated_foot_lines(&mut pages);
        assert!(pages.iter().all(|p| p.blocks.iter().all(|b| b.kind != "FootLine")));
    }

    #[test]
    fn the_rows_of_an_equation_are_not_those_of_its_matrices() {
        let m = "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}";
        assert_eq!(own_rows(&format!("X = {m};")).len(), 1);
        assert_eq!(own_rows(&format!("{m} = X")).len(), 1);
        let both = format!("\\begin{{aligned}} X &= {m}, \\\\ Y &= {m}; \\end{{aligned}}");
        let rows = own_rows(&both);
        assert_eq!(rows.len(), 2);
        assert!(rows[1].trim_start().starts_with("Y &="));
        // (a row of it read once more, on its own: it goes)
        let eq = |latex: String, tag: Option<&str>| Blk { block: Block::Equation { latex, tag: tag.map(str::to_string), source: None, place: None }, page: 3, centered: false, goes_on: false, hangs: false, indent: None };
        let mut blks = vec![eq(format!("\\begin{{aligned}} X &= {m}, \\tag{{7.12}} \\\\ Y &= {m}; \\tag{{7.13}} \\end{{aligned}}"), None), eq(format!("Y = {m};"), Some("7.13"))];
        drop_repeated_rows(&mut blks);
        assert_eq!(blks.len(), 1);
    }

    #[test]
    fn an_equation_number_written_into_the_formula_is_its_number() {
        let read = |t: &str| number_written_in(t);
        let some = |t: &str, n: &str| Some((t.to_string(), n.to_string()));
        assert_eq!(read("A+B=C+D, (4.39)"), some("A+B=C+D,", "4.39"));
        assert_eq!(read("RR^T = R^T R = I, \\qquad (7.18)"), some("RR^T = R^T R = I,", "7.18"));
        assert_eq!(read("\\omega_{\\mu} X_{\\nu}, \\quad (J.25)"), some("\\omega_{\\mu} X_{\\nu},", "J.25"));
        assert_eq!(read("\\begin{aligned}\na &= b \\\\\n&= c, \\qquad (7.90)\n\\end{aligned}"), some("\\begin{aligned}\na &= b \\\\\n&= c,\n\\end{aligned}", "7.90"));
        assert_eq!(read("\\begin{aligned}\nx &= y \\\\\n& (9.55)\n\\end{aligned}"), some("\\begin{aligned}\nx &= y\n\\end{aligned}", "9.55"));
        assert_eq!(read("E = mc^2 (1.2a)"), some("E = mc^2", "1.2a"));
        // (no number: a function's argument, a number in each row, a
        // number of another shape, nothing but the number)
        assert_eq!(read("y = f(1.5)"), None);
        assert_eq!(read("\\begin{aligned}\na &= b, \\qquad (7.1) \\\\\nc &= d. \\qquad (7.2)\n\\end{aligned}"), None);
        assert_eq!(read("x = 0.5 \\cdot (2.718)"), None);
        assert_eq!(read("(4.39)"), None);
        // a line of text that is formulas and the number: the number
        let line = |i: Vec<Inline>| own_number(&i);
        let m = |t: &str| Inline::Math(t.into());
        let w = |t: &str| Inline::Text(t.into());
        assert_eq!(line(vec![m("\\Longrightarrow"), w(" "), m("A-B = C-D,"), w(" (4.40)")]), Some("4.40".into()));
        assert_eq!(line(vec![m("x = 1"), w(" and "), m("y = 2"), w(". (2.3)")]), Some("2.3".into()));
        // (words, a reference, no formula: no)
        assert_eq!(line(vec![w("as shown in "), m("x"), w(" (2.3)")]), None);
        assert_eq!(line(vec![w("see (2.3)")]), None);
        assert_eq!(line(vec![m("x = 1"), w(" (2)")]), None);
        // … and its formulas as one line, joined to the equation above
        let tex = |i: Vec<Inline>| line_latex(&i);
        assert_eq!(tex(vec![w("or "), m("U^\\dagger U = I"), w(", (2.225)")]), "\\text{or} \\quad U^\\dagger U = I,");
        assert_eq!(join_line("\\hat A = \\hat A^\\dagger", &tex(vec![w("or "), m("a = b"), w(". (2.81)")])), "\\hat A = \\hat A^\\dagger \\quad \\text{or} \\quad a = b.");
        assert_eq!(join_line("2a_1 = 0", &tex(vec![w(", "), m("3a_1 + a_2 = 0"), w(", "), m("a_3 = 0"), w(". (2.19)")])), "2a_1 = 0, \\quad 3a_1 + a_2 = 0, \\quad a_3 = 0.");
        assert_eq!(join_line("x = 1", &tex(vec![w(", and "), m("y = 2"), w(". (12.507)")])), "x = 1, \\quad \\text{and} \\quad y = 2.");
        assert_eq!(join_line("\\begin{aligned}\n& a = b\n\\end{aligned}", ", \\quad c = d"), "\\begin{aligned}\n& a = b, \\quad c = d\n\\end{aligned}");
        assert_eq!(join_line("", &tex(vec![m("E = 6.787"), w(" (4.357)")])), "E = 6.787");
        // (words of a phrase as one text, close to their formulas; a lone
        // number behind the equation)
        assert_eq!(join_line("L_z = 0", &tex(vec![w(", with probability "), m("P_0 = \\frac{1}{5}"), w(", (5.317)")])), "L_z = 0, \\quad \\text{with probability }P_0 = \\frac{1}{5},");
        assert_eq!(join_line("x = 1", &tex(vec![w(". (1.133)")])), "x = 1.");
        assert_eq!(tex(vec![w(", "), Inline::Emph("n".into()), w(" is an integer with "), m("n > 2"), w(", (1.1)")]), ", \\quad n \\text{ is an integer with }n > 2,");
        assert_eq!(tex(vec![w("(for even states), (4.109)")]), "\\text{(for even states)},");
        // a row read twice, as an equation of its own: it goes
        let eq = |latex: &str, tag: Option<&str>| Blk { block: Block::Equation { latex: latex.into(), tag: tag.map(Into::into), source: None, place: None }, page: 3, centered: false, goes_on: false, hangs: false, indent: None };
        let table = "\\begin{aligned}\na &= b, \\qquad (2.378) \\\\\nc &= d. \\qquad (2.379)\n\\end{aligned}";
        for mut blks in [vec![eq(table, None), eq("c = d.", Some("2.379"))], vec![eq("c = d.", Some("2.379")), eq(table, None)]] {
            drop_repeated_rows(&mut blks);
            assert!(matches!(&blks[..], [Blk { block: Block::Equation { latex, .. }, .. }] if latex == table));
        }
        // (… but another equation with the next number stays)
        let mut blks = vec![eq(table, None), eq("e = f.", Some("2.380"))];
        drop_repeated_rows(&mut blks);
        assert_eq!(blks.len(), 2);
        // (a line that goes on "= …": the second row, under the "=")
        assert_eq!(join_line("S = S_{\\mu\\nu} dx^2", &tex(vec![w("= "), m("(dx)^2 + x^2 (dy)^2"), w(", (2.32)")])), "\\begin{aligned}\nS &= S_{\\mu\\nu} dx^2 \\\\\n&=(dx)^2 + x^2 (dy)^2,\n\\end{aligned}");
        // two equations of one line, the first number inside: rows
        assert_eq!(numbers_inside("a = b, \\quad (4.114) c = d."), Some("\\begin{aligned}\n& a = b, \\qquad (4.114) \\\\\n& c = d.\n\\end{aligned}".into()));
        assert_eq!(numbers_inside("a = b, \\quad \\text{(E.44) }c = d"), Some("\\begin{aligned}\n& a = b, \\qquad (E.44) \\\\\n& c = d\n\\end{aligned}".into()));
        assert_eq!(numbers_inside("a = f(4.1) + 2, \\quad (n = 1)"), None);
        // a lost number found again by its neighbours
        let mut blks = vec![eq("a", Some("9.275")), eq("b", None), eq("c", Some("9.277"))];
        number_gaps(&mut blks);
        assert!(matches!(&blks[1].block, Block::Equation { tag: Some(t), .. } if t == "9.276"));
        // (… a last figure lost)
        let mut blks = vec![eq("a", Some("12.960")), eq("b", Some("12.96")), eq("c", Some("12.962"))];
        number_gaps(&mut blks);
        assert!(matches!(&blks[1].block, Block::Equation { tag: Some(t), .. } if t == "12.961"));
        // (… a formula of two equations with one number)
        let mut blks = vec![eq("\\begin{aligned}\nA &= B \\\\\n&= C \\\\\nD &= E \\\\\n&= F\n\\end{aligned}", Some("12.620")), eq("x", Some("12.621"))];
        blks.insert(0, eq("y", Some("12.618")));
        number_gaps(&mut blks);
        assert!(matches!(&blks[1].block, Block::Equation { latex, tag: None, .. } if latex.contains("&= C \\qquad (12.619)") && latex.contains("&= F \\qquad (12.620)")));
        // (… but two unnumbered for one number: no)
        let mut blks = vec![eq("a", Some("9.268")), eq("b", None), eq("b2", None), eq("c", Some("9.270"))];
        number_gaps(&mut blks);
        assert!(matches!(&blks[1].block, Block::Equation { tag: None, .. }));
        // a number before its formula goes behind it
        let mut i = vec![w("(3.119)"), m("P\\psi = \\psi")];
        number_last(&mut i);
        assert_eq!(i, vec![m("P\\psi = \\psi"), w(" (3.119)")]);
        // a raised bullet is a conjugate's star
        assert_eq!(starred("(\\phi,\\psi)^{\\bullet} = Y_{00}^\\bullet"), "(\\phi,\\psi)^{*} = Y_{00}^{*}");
        assert_eq!(starred("m \\stackrel{\\bullet \\bullet}{q}_{j} + \\overset{\\bullet}{q} + \\overset{\\bullet^2}{q_j}"), "m \\ddot{q}_{j} + \\dot{q} + \\dot{q_j}^{2}");
        // (in braces of its own)
        assert_eq!(number_written_in("x = 0. {(4.218)}"), Some(("x = 0.".into(), "4.218".into())));
        // a number at the end of each row of a table of rows: each is an anchor
        assert_eq!(crate::equation_numbers("\\begin{aligned}\na &= b, \\qquad (7.229) \\\\\nc &= d. \\qquad (7.230)\n\\end{aligned}", None), vec!["7.229", "7.230"]);
        assert_eq!(crate::equation_numbers("\\begin{aligned}\na &= f(1.5) \\\\\nc &= d\n\\end{aligned}", None), Vec::<String>::new());
        assert_eq!(crate::equation_numbers("\\begin{aligned}\na &= b \\qquad \\text{(4.99)} \\\\\nc &= d \\qquad \\text{(4.100)}\n\\end{aligned}", None), vec!["4.99", "4.100"]);
        assert_eq!(crate::equation_numbers("\\begin{aligned}\n& a = \\begin{pmatrix} 1 \\\\ 2 \\end{pmatrix} x, \\qquad (12.1001) \\\\\n& b = c \\qquad (12.1002)\n\\end{aligned}", None), vec!["12.1001", "12.1002"]);
        // the equation of a scan has it as its number
        let Block::Equation { latex, tag, .. } = equation(&["A+B=C+D, (4.39)".into()], "", "k".into()) else { unreachable!() };
        assert_eq!((latex.as_str(), tag.as_deref()), ("A+B=C+D,", Some("4.39")));
    }

    #[test]
    fn a_picture_is_cut_clear_of_the_lines_over_and_under_it() {
        // a caption 1.7 points under the picture, a line of text 20 points over it
        let page = parse_page(28, "page\t513.0\t635.0\nblock\tText\t150.0\t9.0\t474.0\t20.0\t1\t<p>A line of text.</p>\nblock\tFigure\t190.4\t39.9\t426.8\t199.5\t0\t\nblock\tCaption\t148.3\t201.2\t474.0\t221.2\t0\t<p>FIGURE 1.7 A Lorentz transformation.</p>\nblock\tText\t20.0\t190.0\t120.0\t230.0\t3\t<p>A note in the margin.</p>");
        let area = clear_of_lines(&page, &page.blocks[1]);
        // (the cut, with its room, ends where the caption begins; the top
        // has all its room; what stands beside the picture does not count)
        assert_eq!((area.top, area.bottom + crate::emit::FIGURE_ROOM), (39.9 * PX, 201.2 * PX));
        assert_eq!((area.left, area.right), (190.4 * PX, 426.8 * PX));
    }

    #[test]
    fn the_measure_of_a_book_set_beside_a_wide_margin() {
        let text = |left: f32, right: f32, top: f32, bottom: f32| format!("block\tText\t{left}\t{top}\t{right}\t{bottom}\t0\t<p>Words of a paragraph.</p>\n");
        let page = |blocks: &str| parse_page(1, &format!("page\t514.0\t700.0\n{blocks}"));
        // paragraphs of several lines, 325 wide in a page of 514; a line
        // and a narrow note beside them tell nothing
        let beside = page(&format!("{}{}{}{}", text(148.0, 473.0, 40.0, 100.0), text(148.0, 472.0, 110.0, 180.0), text(148.0, 300.0, 190.0, 201.0), text(20.0, 130.0, 300.0, 380.0)));
        assert_eq!(measure(std::slice::from_ref(&beside)), Some(325.0));
        // (blocks seven tenths of the page wide: theirs, as before)
        let across = page(&format!("{}{}", text(60.0, 480.0, 40.0, 52.0), text(148.0, 473.0, 110.0, 180.0)));
        assert_eq!(measure(&[across]), Some(420.0));
    }

    #[test]
    fn the_last_line_of_a_page_and_the_first_are_seen_on_its_picture() {
        // a page of 400 by 600 dots at 72 to the inch: three lines of a
        // paragraph, 12 dots apart, their letters 6 dots high; the lines
        // begin at 50 and end at 350 where nothing else is said
        let block = |top: f32, bottom: f32, right: f32| format!("block\tText\t50.0\t{top}\t{right}\t{bottom}\t3\t<p>Some words of text.</p>\n");
        let page = |blocks: &str| parse_page(1, &format!("page\t400.0\t600.0\n{blocks}"));
        let lines = |ends: &[(usize, usize, usize)]| {
            let mut dots = vec![255u8; 400 * 600];
            for (y, from, to) in ends {
                for row in *y..y + 6 {
                    for x in (*from..*to).filter(|x| x % 10 < 7) {
                        dots[row * 400 + x] = 0;
                    }
                }
                // (the tail of a letter under the line, near its end)
                for row in y + 6..y + 9 {
                    dots[row * 400 + to - 14] = 0;
                }
            }
            // (a speck of dust beside the last line)
            dots[130 * 400 + 349] = 0;
            Ink::of(400, 600, &dots)
        };
        let one = page(&block(99.0, 134.0, 350.0));
        // full lines to the margin, the first at the margin
        let ends = |page: &PageRead, ink: &Ink| {
            let (short, set_in) = line_ends(page, ink, 72);
            (short.map(|s| (100.0 * s).round() as i32), set_in)
        };
        assert_eq!(ends(&one, &lines(&[(100, 50, 350), (112, 50, 350), (124, 50, 340)])), (Some(3), Some(false)));
        // the last line ends in the middle (the tail of the line above it
        // is none of it); the first is set in
        let short = lines(&[(100, 65, 350), (112, 50, 350), (124, 50, 180)]);
        assert_eq!(ends(&one, &short), (Some(57), Some(true)));
        assert_eq!(short.line(47, 98, 353, 136, true, 11).map(|l| l.0), Some((50, 176)));
        // a paragraph of one line: by the paragraph next to it
        let two = page(&format!("{}{}", block(99.0, 110.0, 350.0), block(140.0, 175.0, 350.0)));
        let under = [(141, 50, 350), (153, 50, 350), (165, 50, 350)];
        assert_eq!(line_ends(&two, &lines(&[&[(100, 50, 350)], &under[..]].concat()), 72).1, Some(false));
        assert_eq!(line_ends(&two, &lines(&[&[(100, 66, 350)], &under[..]].concat()), 72).1, Some(true));
        // (… and with none on the page: not known)
        assert_eq!(ends(&page(&block(99.0, 110.0, 350.0)), &lines(&[(100, 50, 350)])), (None, None));
    }

    #[test]
    fn a_sentence_goes_on_behind_the_table_at_the_head_of_the_next_page() {
        let table = "<table><tbody><tr><th>n</th><th>Series</th></tr><tr><td>1</td><td>Lyman series</td></tr><tr><td>2</td><td>Balmer series</td></tr></tbody></table>";
        let floats = format!("block\tTable\t131.0\t123.0\t468.0\t234.0\t0\t{table}\nline\tn Series\nline\t1 Lyman series\nline\t2 Balmer series\nblock\tCaption\t94.0\t106.0\t510.0\t121.0\t0\t<p>Table 1.1: Series of hydrogen.</p>\n");
        let page = |n: u32, body: &str| parse_page(n, &format!("page\t595.0\t842.0\nblock\tPageHeader\t68.0\t72.0\t425.0\t85.0\t1\t<p>{n}</p>\n{body}"));
        let text = |top: f32, t: &str| format!("block\tText\t60.0\t{top}\t545.0\t{}\t2\t<p>{t}</p>\n", top + 30.0);
        let paras = |scan: &Scan| scan.blks.iter().filter_map(|b| if let Block::Para(i) = &b.block { Some((plain(i), b.goes_on)) } else { None }).collect::<Vec<_>>();
        // the sentence stops at the page's end, in the middle of a word;
        // the table and its title head the next page
        let scan = build(&[page(2, &text(700.0, "Balmer found the lines of the spec-")), page(3, &format!("{floats}{}", text(260.0, "trum of the hydrogen atom.")))], "book");
        assert_eq!(paras(&scan), [("Balmer found the lines of the".to_string(), false), ("Table 1.1: Series of hydrogen.".to_string(), false), ("spectrum of the hydrogen atom.".to_string(), true)]);
        // (the first part is found from the second, over the table, its picture and the page's mark)
        let first = crate::before_floats(&scan.blks, scan.blks.len() - 1).map(|k| &scan.blks[k].block);
        assert!(matches!(first, Some(Block::Para(i)) if plain(i) == "Balmer found the lines of the"));
        // a sentence that ended: two paragraphs, whatever the next begins with
        let ended = build(&[page(2, &text(700.0, "Balmer found the lines.")), page(3, &format!("{floats}{}", text(260.0, "the hydrogen atom.")))], "book");
        let begins = build(&[page(2, &text(700.0, "Balmer found all the lines of hydrogen.")), page(3, &format!("{floats}{}", text(260.0, "The hydrogen atom.")))], "book");
        assert!(paras(&ended).iter().chain(&paras(&begins)).all(|p| !p.1));
        // A capital letter goes on with a sentence that has no full stop
        // before it, where the pictures of the pages show it: the last
        // line full, this one not set in. Behind the table …
        let seen = |mut pages: Vec<PageRead>, short: Option<f32>, set_in: Option<bool>| {
            (pages[0].ends_short, pages[1].begins_in) = (short, set_in);
            paras(&build(&pages, "book"))
        };
        let capital = seen(vec![page(2, &text(700.0, "Balmer found the lines of the visible")), page(3, &format!("{floats}{}", text(260.0, "Hydrogen spectrum.")))], Some(0.0), Some(false));
        assert_eq!(capital.last(), Some(&("Hydrogen spectrum.".to_string(), true)));
        // … and where nothing stands between: one paragraph (the mark of a
        // footnote behind the last word is no end, and none of the sentence)
        let joined = |before: &str, after: &str| seen(vec![page(2, &text(700.0, before)), page(3, &text(100.0, after))], Some(0.01), Some(false));
        assert_eq!(joined("The eigenfunctions of a time-independent", "Hamiltonian are known."), [("The eigenfunctions of a time-independent Hamiltonian are known.".to_string(), false)]);
        assert_eq!(joined("It was found by Niels<sup>7</sup>", "Bohr in the year 1913."), [("It was found by Niels7 Bohr in the year 1913.".to_string(), false)]);
        assert_eq!(joined("We apply it to the vector <math display=\"inline\">\\vec{A}</math>", "<math display=\"inline\">N</math> times."), [("We apply it to the vector \\vec{A} N times.".to_string(), false)]);
        // (the hyphen of a name stays)
        assert_eq!(joined("They are given by the Euler-", "Lagrange equations."), [("They are given by the Euler-Lagrange equations.".to_string(), false)]);
        // (a full stop, also behind a footnote's mark or inside the last
        // formula; bold words that lead something new: two paragraphs)
        assert_eq!(joined("The eigenfunctions of the operator are known.<sup>7</sup>", "Hamiltonians are operators.").len(), 2);
        assert_eq!(joined("The energy of the particle is <math display=\"inline\">E = mc^2.</math>", "Hamiltonians are operators.").len(), 2);
        assert_eq!(joined("The eigenfunctions of a time-independent", "<b>Remark</b> Hamiltonians are operators.").len(), 2);
        // (a last line that ends before the margin, a first line set in,
        // or pages not looked at: two paragraphs — the reader lost a full stop)
        for (short, set_in) in [(Some(0.66), Some(false)), (Some(0.0), Some(true)), (None, None)] {
            assert_eq!(seen(vec![page(2, &text(700.0, "The value is <math display=\"inline\">2.0023193 \\cdots</math>")), page(3, &text(100.0, "We may mention the values."))], short, set_in).len(), 2);
        }
        // (a line a formula did not fit into any more is full enough for
        // the formula to go on with; not for words; and no lone word goes on)
        let fits = |after: &str| seen(vec![page(2, &text(700.0, "The probability in the volume element, where")), page(3, &format!("block\tText\t60.0\t100.0\t250.0\t112.0\t1\t<p>{after}</p>\n"))], Some(0.11), Some(false)).len();
        assert_eq!((fits("<math display=\"inline\">d^3r = r^2 dr</math> is the volume."), fits("Dirac found the volume.")), (1, 2));
        assert_eq!(seen(vec![page(2, &text(700.0, "In the unlikely event that this happens")), page(3, "block\tText\t60.0\t40.0\t110.0\t52.0\t1\t<p>Preface</p>\n")], Some(0.0), Some(false)).len(), 2);
        // (a small letter needs no look at the pages)
        assert_eq!(seen(vec![page(2, &text(700.0, "The eigenfunctions of a time-independent")), page(3, &text(100.0, "operator are known."))], None, None).len(), 1);
        // (… and a heading between them is no table)
        let headed = build(&[page(2, &text(700.0, "Balmer found the lines of")), page(3, &format!("block\tSectionHeader\t68.0\t100.0\t200.0\t112.0\t1\t<h4>Remark</h4>\n{floats}{}", text(260.0, "the hydrogen atom.")))], "book");
        assert!(paras(&headed).iter().all(|p| !p.1));
    }

    #[test]
    fn a_tables_title_stands_over_the_table_where_the_page_has_it_there() {
        let kinds = |p: &PageRead| p.blocks.iter().map(|b| b.kind.clone()).collect::<Vec<_>>().join(" ");
        let table = "<table><tbody><tr><th>n</th><th>Series</th></tr><tr><td>1</td><td>Lyman series</td></tr><tr><td>2</td><td>Balmer series</td></tr></tbody></table>";
        let head = "page\t595.0\t842.0\nblock\tPageHeader\t68.0\t72.0\t425.0\t85.0\t1\t<p>1.1. HISTORICAL NOTE</p>\n";
        // read after its table, set above it: before it
        let p = parse_page(23, &format!("{head}block\tTable\t131.0\t123.0\t468.0\t234.0\t0\t{table}\nline\tn Series\nline\t1 Lyman series\nline\t2 Balmer series\nblock\tCaption\t94.0\t106.0\t510.0\t121.0\t0\t<p>Table 1.1: Series of hydrogen.</p>\nblock\tText\t68.0\t260.0\t360.0\t273.0\t1\t<p>the hydrogen atom.</p>"));
        assert_eq!(kinds(&p), "PageHeader Caption Table Text");
        let scan = build(&[p], "book");
        let at = |want: &dyn Fn(&Block) -> bool| scan.blks.iter().position(|b| want(&b.block)).unwrap();
        let title = at(&|b| matches!(b, Block::Para(i) if plain(i).starts_with("Table 1.1")));
        assert!(title < at(&|b| matches!(b, Block::Table { .. })) && title < at(&|b| matches!(b, Block::Picture { .. })));
        // a caption under its picture or table stays under it
        let p = parse_page(24, &format!("{head}block\tFigure\t131.0\t123.0\t468.0\t234.0\t0\t\nblock\tCaption\t94.0\t240.0\t510.0\t255.0\t0\t<p>Figure 1.2: The levels.</p>\nblock\tTable\t131.0\t300.0\t468.0\t400.0\t0\t{table}\nblock\tCaption\t94.0\t405.0\t510.0\t420.0\t0\t<p>Table 1.2: Under it.</p>"));
        assert_eq!(kinds(&p), "PageHeader Figure Caption Table Caption");
        // (… and one above the table of the other column, or far above, is not this table's)
        let p = parse_page(25, &format!("{head}block\tTable\t60.0\t300.0\t280.0\t400.0\t0\t{table}\nblock\tCaption\t310.0\t106.0\t530.0\t121.0\t0\t<p>Table 1.3: In the right column.</p>\nblock\tTable\t131.0\t600.0\t468.0\t700.0\t0\t{table}\nblock\tCaption\t94.0\t500.0\t510.0\t515.0\t0\t<p>Table 1.4: Far above.</p>"));
        assert_eq!(kinds(&p), "PageHeader Table Caption Table Caption");
        // the title read as a table of its own, a cell a line: the title
        let title = "<table><tbody><tr><th>Table 12.2: The 16 independent <math>\\Gamma</math> matrices made of the various</th></tr><tr><td>products of the <math>\\gamma</math> matrices.</td></tr></tbody></table>";
        let p = parse_page(763, &format!("{head}block\tTable\t42.0\t103.0\t533.0\t132.0\t0\t{title}\nblock\tTable\t119.0\t137.0\t458.0\t226.0\t0\t{table}"));
        assert_eq!(kinds(&p), "PageHeader Caption Table");
        assert_eq!(plain(&all_inline(&p.blocks[1].html)), "Table 12.2: The 16 independent \\Gamma matrices made of the various products of the \\gamma matrices.");
        // (a table whose first cell says "Table 2.1" is a table)
        let p = parse_page(764, &format!("{head}block\tTable\t42.0\t103.0\t533.0\t132.0\t0\t{}\nblock\tTable\t119.0\t137.0\t458.0\t226.0\t0\t{table}", table.replace("<th>n</th>", "<th>Table 2.1</th>")));
        assert_eq!(kinds(&p), "PageHeader Table Table");
        // the table read as a caption, its rows formulas with wide blanks:
        // a table under its title
        let rows = "<p><math display=\"inline\">R_{10}(r) = 2a_0^{-3/2} \\qquad \\qquad R_{21}(r) = \\frac{r}{2a_0}</math> <math display=\"inline\">R_{20}(r) = 1 - \\frac{r}{2a_0} \\qquad \\qquad R_{31}(r) = \\frac{8}{9}</math></p>";
        let p = parse_page(414, &format!("{head}block\tCaption\t118.0\t134.0\t539.0\t237.0\t1\t{rows}\nblock\tCaption\t138.0\t119.0\t499.0\t132.0\t1\t<p>Table 6.6: The first few radial wave functions.</p>"));
        assert_eq!(kinds(&p), "PageHeader Caption Table");
        let read = read_table(&p.blocks[2].html).unwrap();
        assert_eq!((read.len(), read[0].len()), (2, 2));
        assert_eq!(read[1][1].text, vec![Inline::Math("R_{31}(r) = \\frac{8}{9}".into())]);
        let scan = build(&[p], "book");
        assert!(matches!(scan.blks.iter().map(|b| &b.block).collect::<Vec<_>>().as_slice(), [.., Block::Para(_), Block::Table { .. }, Block::Picture { .. }]));
    }
}

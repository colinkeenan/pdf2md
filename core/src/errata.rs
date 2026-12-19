//! A list of errata for the book, put into the book.
//!
//! An errata sheet is a PDF that lies in the book's folder with "errata"
//! in its name. Each of its entries begins with the place it speaks of —
//! "Page 200.", "Pages 213 and 214.", "Chapter 1." — and says in words
//! what is wrong there. pdf2md does not carry the changes out (what an
//! entry asks for is said in words, and the book as printed stays what
//! the conversion gives); it brings each entry to its place, as a note:
//!
//! > \[!IMPORTANT\]
//! > **Erratum** (errata.pdf, a link to the sheet's page) — **Page 200.**
//! > Equation (3.297) is missing …
//!
//! The place is the first thing the entry names that the book has: an
//! equation by its number, a figure, a table, a problem, a section; all of
//! them where the entry names a list ("Figures 3.9 and 3.10"). Else the
//! paragraph on the entry's page that holds words the entry quotes; else
//! the head of that page; else the head of the chapter. What an entry
//! names is a link to it.
//!
//! The notes are the reader's from then on (see [`crate::userdata`]): kept
//! when the book is converted again, changed or deleted like any note.
//! Which entries were put in is recorded in the folder (`.pdf2md-errata`),
//! so an entry comes once, and a note that was deleted stays away.

use crate::emit::escape_text;
use crate::userdata::Note;
use crate::{Blk, Block, Book, Inline};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// The record of the entries put into the book: a print of each, a line.
const RECORD: &str = ".pdf2md-errata";

/// One entry of an errata sheet.
#[derive(Debug, Clone)]
pub struct Entry {
    /// the sheet it is from (its file's name)
    pub file: String,
    /// the page of the sheet it begins on
    pub sheet_page: usize,
    /// the printed pages it names, and the chapter
    pub pages: Vec<String>,
    pub chapter: Option<String>,
    /// what it says: its paragraphs and formulas
    pub blocks: Vec<Block>,
}

/// The errata of a book: the entries of the sheets in its folder, and the
/// prints of those that were put in before.
#[derive(Debug, Clone, Default)]
pub struct Errata {
    pub entries: Vec<Entry>,
    pub placed: HashSet<String>,
}

/// The errata sheets in a book's folder: PDFs with "errata" or "erratum"
/// in their names.
pub fn sheets(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && is_sheet(p))
        .collect();
    out.sort();
    out
}

/// What stays in a book's folder when its old conversion is moved away:
/// the errata sheets (the reader put them there) and the record of the
/// entries put in.
pub fn stays(p: &Path) -> bool {
    (p.is_file() && is_sheet(p)) || p.file_name().is_some_and(|n| n == RECORD)
}

/// Is this file an errata sheet, by its name?
pub fn is_sheet(p: &Path) -> bool {
    let name = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    name != crate::emit::PDF_NAME && name.ends_with(".pdf") && (name.contains("errata") || name.contains("erratum"))
}

/// The errata in a book's folder, read; None if it has no sheet. (Read
/// before the folder's old files are moved away.)
pub fn gather(dir: &Path) -> Option<Errata> {
    let sheets = sheets(dir);
    if sheets.is_empty() {
        return None;
    }
    let mut errata = Errata::default();
    for p in &sheets {
        match read(p) {
            Ok(entries) => errata.entries.extend(entries),
            Err(e) => eprintln!("errata: {} could not be read: {e}", p.display()),
        }
    }
    errata.placed = std::fs::read_to_string(dir.join(RECORD)).unwrap_or_default().lines().map(str::to_string).collect();
    Some(errata)
}

/// The entries of an errata sheet.
pub fn read(path: &Path) -> Result<Vec<Entry>, String> {
    let mut doc = crate::layout::read_text(path, None)?;
    crate::layout::read_drawings(&mut doc, path, None);
    let pages = crate::pages::prepare(&doc);
    let stats = crate::blocks::stats(&doc, &pages);
    let blks = crate::blocks::build(&doc, &pages, &stats);
    let file = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(entries(blks, &file))
}

/// The place an entry begins with: "Page 200.", "Pages 213 and 214.",
/// "Pages 359 & 360.", "pp. 12–14:", "Chapter 1." — its pages and its
/// chapter.
fn head(t: &str) -> Option<(Vec<String>, Option<String>)> {
    let t = t.trim_start();
    let (word, rest) = t.split_once([' ', '\u{a0}'])?;
    let chapter = match word {
        "Page" | "Pages" | "page" | "pages" | "p." | "pp." | "P." => false,
        "Chapter" | "Appendix" => true,
        _ => return None,
    };
    let mut numbers = Vec::new();
    let mut rest = rest.trim_start();
    loop {
        let n: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
        if n.is_empty() || !(n.chars().any(|c| c.is_ascii_digit()) || (chapter && n.len() == 1)) {
            return None;
        }
        rest = &rest[n.len()..];
        numbers.push(n);
        let joint = [" and ", " & ", ", and ", ", ", "–", "-", " – "].iter().find(|j| rest.starts_with(**j));
        match joint {
            Some(j) => rest = &rest[j.len()..],
            None => break,
        }
    }
    if !rest.starts_with(['.', ':']) {
        return None;
    }
    Some(if chapter { (Vec::new(), numbers.into_iter().next()) } else { (numbers, None) })
}

/// A sheet's blocks cut into its entries: each begins with a paragraph
/// that names its place (see [`head`]); what stands before the first one
/// (the sheet's title) belongs to none.
fn entries(blks: Vec<Blk>, file: &str) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for b in blks {
        let block = match b.block {
            // (the marks of the sheet's own pages, and anchors in its text)
            Block::Anchor(_) | Block::PageNote { .. } => continue,
            Block::Para(inl) => Block::Para(inl.into_iter().filter(|x| !matches!(x, Inline::Anchor(_) | Inline::PageLink(_) | Inline::Label(_))).collect()),
            other => other,
        };
        if let Block::Para(inl) = &block {
            if let Some((pages, chapter)) = head(&crate::plain(inl)) {
                out.push(Entry { file: file.to_string(), sheet_page: b.page + 1, pages, chapter, blocks: Vec::new() });
            }
        }
        if let Some(e) = out.last_mut() {
            if matches!(block, Block::Para(_) | Block::Equation { .. } | Block::Item { .. } | Block::Table { .. }) {
                e.blocks.push(block);
            }
        }
    }
    out
}

/// What an entry names in the book.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Equation,
    Figure,
    Table,
    Problem,
    Section,
}

#[derive(Debug, Clone, PartialEq)]
struct Mention {
    start: usize,
    end: usize,
    kind: Kind,
    number: String,
    /// the next of a list: "Figures 3.9 and 3.10"
    listed: bool,
}

/// A number as books give them to equations, figures and sections:
/// "3.297", "B.2", "3.2.3", "12" — how long it is in `t`.
fn number(t: &str) -> Option<&str> {
    let n: String = t.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '.').collect();
    let n = n.trim_end_matches('.');
    (!n.is_empty() && n.len() <= 12 && n.chars().any(|c| c.is_ascii_digit()) && n.starts_with(|c: char| c.is_ascii_digit() || c.is_ascii_uppercase()) && !n.contains("..")).then(|| &t[..n.len()])
}

/// What a text names: "(3.297)", "Equation 6.101", "Figures 3.9 and
/// 3.10", "Problem 2.23", "Section 3.2.3".
fn mentions(t: &str) -> Vec<Mention> {
    const WORDS: [(&str, Kind); 14] = [
        ("Equations", Kind::Equation),
        ("Equation", Kind::Equation),
        ("Eqs.", Kind::Equation),
        ("Eq.", Kind::Equation),
        ("Figures", Kind::Figure),
        ("Figure", Kind::Figure),
        ("Figs.", Kind::Figure),
        ("Fig.", Kind::Figure),
        ("Tables", Kind::Table),
        ("Table", Kind::Table),
        ("Problems", Kind::Problem),
        ("Problem", Kind::Problem),
        ("Sections", Kind::Section),
        ("Section", Kind::Section),
    ];
    // a number at `at`, in brackets or not: (start, end, the number)
    let numbered = |at: usize| -> Option<(usize, usize, String)> {
        match t[at..].strip_prefix('(') {
            Some(inner) => number(inner).filter(|n| inner[n.len()..].starts_with(')')).map(|n| (at, at + n.len() + 2, n.to_string())),
            None => number(&t[at..]).map(|n| (at, at + n.len(), n.to_string())),
        }
    };
    let mut out: Vec<Mention> = Vec::new();
    let mut at = 0;
    while at < t.len() {
        let rest = &t[at..];
        let boundary = at == 0 || !t[..at].ends_with(|c: char| c.is_alphanumeric());
        let found = if let Some((word, kind)) = WORDS.iter().find(|(w, _)| boundary && rest.starts_with(w)) {
            let gap = rest[word.len()..].len() - rest[word.len()..].trim_start_matches([' ', '\u{a0}']).len();
            (gap > 0).then(|| numbered(at + word.len() + gap)).flatten().map(|(_, end, n)| (at, end, *kind, n))
        } else if rest.starts_with('(') {
            // (an equation's number alone: one with a dot in it)
            numbered(at).filter(|(_, _, n)| n.contains('.')).map(|(s, e, n)| (s, e, Kind::Equation, n))
        } else {
            None
        };
        let Some((start, mut end, kind, n)) = found else {
            at += rest.chars().next().map_or(1, char::len_utf8);
            continue;
        };
        out.push(Mention { start, end, kind, number: n, listed: false });
        // the further members of a list
        while let Some((s, e, n)) = [", and ", " and ", " & ", ", "].iter().find_map(|j| t[end..].starts_with(j).then(|| numbered(end + j.len())).flatten()) {
            // ("… and 2 more" is no member: an equation's number has its dot)
            if kind == Kind::Equation && !n.contains('.') {
                break;
            }
            out.push(Mention { start: s, end: e, kind, number: n, listed: true });
            end = e;
        }
        at = end;
    }
    out
}

/// What the book's files hold: where each anchor is.
struct Places<'a> {
    /// each chapter's file name (without .md) and its text
    files: &'a [(&'a str, &'a str)],
    /// each chapter's number in the book, if it has one
    numbers: Vec<Option<String>>,
}

impl Places<'_> {
    /// The chapter that has this anchor: the one given first, if it has it.
    fn chapter_of(&self, id: &str, first: Option<usize>) -> Option<usize> {
        let needle = format!("id=\"{id}\"");
        first.filter(|c| self.files[*c].1.contains(&needle)).or_else(|| self.files.iter().position(|(_, t)| t.contains(&needle)))
    }

    /// The chapter a printed page is in, and where in its text the page
    /// begins and ends.
    fn page(&self, label: &str) -> Option<(usize, usize, usize)> {
        for id in [format!("p{label}"), format!("p{label}-approx")] {
            let needle = format!("id=\"{id}\"");
            if let Some((c, at)) = self.files.iter().enumerate().find_map(|(c, (_, t))| t.find(&needle).map(|at| (c, at))) {
                let t = self.files[c].1;
                // (up to the mark of the next page)
                let from = at + needle.len();
                let end = t[from..].match_indices("id=\"p").find(|(k, _)| crate::page_label(t[from + k + 4..].split('"').next().unwrap_or("")).is_some()).map_or(t.len(), |(k, _)| from + k);
                return Some((c, at, end));
            }
        }
        None
    }

    /// The anchor of what a mention names, and the chapter it is in.
    fn target(&self, m: &Mention, near: Option<usize>) -> Option<(usize, String)> {
        let id = match m.kind {
            Kind::Equation => crate::equation_id(&m.number),
            Kind::Figure => format!("fig-{}", m.number),
            Kind::Table => format!("table-{}", m.number),
            Kind::Problem => format!("problem-{}", m.number),
            Kind::Section => {
                // the heading that begins with the number
                let begins = format!("</a>{} ", m.number);
                return self.files.iter().enumerate().find_map(|(c, (_, t))| {
                    let line = t.lines().find(|l| l.starts_with('#') && l.contains(&begins))?;
                    let id = line.split("id=\"").nth(1)?.split('"').next()?;
                    Some((c, id.to_string()))
                });
            }
        };
        // (a figure's part, "3.9b", is in figure 3.9; a problem's too)
        let ids = [id.clone(), id.trim_end_matches(|c: char| c.is_ascii_lowercase()).to_string()];
        ids.into_iter().find_map(|id| self.chapter_of(&id, near).map(|c| (c, id)))
    }
}

/// Is a block of Markdown only marks — anchors, comments, a page's bar —
/// that stand over the block they belong to?
fn only_marks(block: &str) -> bool {
    !block.trim().is_empty() && block.lines().all(|l| {
        let l = l.trim();
        (l.starts_with("<a id=\"") && l.ends_with("></a>")) || (l.starts_with("<!--") && l.ends_with("-->")) || l.starts_with("<hr class=\"page\"")
    })
}

/// The end of the block in which `at` lies; of the block under it, if it
/// is only marks over that block (an equation's anchor and its picture's
/// mark stand over the formula) and `through` is set. A caption's
/// closing tags stand above the note.
fn block_end(text: &str, at: usize, through: bool) -> usize {
    let next = |from: usize| text[from..].find("\n\n").map_or(text.len(), |k| from + k);
    let mut end = next(at);
    while through && end < text.len() {
        let start = text[..end].rfind("\n\n").map_or(0, |k| k + 2);
        if !only_marks(&text[start..end]) {
            break;
        }
        end = next(end + 2);
    }
    // (mdBun's mark of a changed equation stays on the line under it)
    while text[end..].starts_with("\n\n</div>") {
        end = next(end + 2);
    }
    end
}

/// The print of an entry: what the record knows it by.
fn print(e: &Entry) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    let text = format!("{}\u{0}{}", e.file, crate::emit::blocks_markdown(&e.blocks));
    for b in text.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

/// An entry as a note: an alert that names the sheet, with what the
/// entry names linked. `link`: the address of what a mention names.
fn note_text(e: &Entry, link: &dyn Fn(&Mention) -> Option<String>, placed: bool) -> String {
    let blocks: Vec<Block> = e
        .blocks
        .iter()
        .map(|b| match b {
            Block::Para(inl) => {
                let mut out: Vec<Inline> = Vec::new();
                for x in inl {
                    // (a piece of text in its type: plain, italic, bold)
                    let (t, mark): (&String, &str) = match x {
                        Inline::Text(t) => (t, ""),
                        Inline::Emph(t) => (t, "_"),
                        Inline::Strong(t) => (t, "**"),
                        other => {
                            out.push(other.clone());
                            continue;
                        }
                    };
                    let piece = |t: &str| match x {
                        Inline::Emph(_) => Inline::Emph(t.to_string()),
                        Inline::Strong(_) => Inline::Strong(t.to_string()),
                        _ => Inline::Text(t.to_string()),
                    };
                    let mut last = 0;
                    for m in mentions(t) {
                        let Some(href) = link(&m) else { continue };
                        if m.start > last {
                            out.push(piece(&t[last..m.start]));
                        }
                        out.push(Inline::Link { text: format!("{mark}{}{mark}", escape_text(&t[m.start..m.end])), href });
                        last = m.end;
                    }
                    if last < t.len() {
                        out.push(piece(&t[last..]));
                    }
                }
                Block::Para(out)
            }
            other => other.clone(),
        })
        .collect();
    let body = crate::emit::blocks_markdown(&blocks);
    let mut s = String::from("> [!IMPORTANT]\n");
    for (k, line) in body.trim().lines().enumerate() {
        if k == 0 {
            // (the sheet, at the entry's page: it lies beside the book's files)
            let address: String = e.file.chars().map(|c| if c.is_ascii_alphanumeric() || "-_.~".contains(c) { c.to_string() } else { c.to_string().bytes().map(|b| format!("%{b:02X}")).collect() }).collect();
            let sheet = format!("[{}]({address}#page={})", escape_text(&e.file), e.sheet_page);
            let source = if placed { sheet } else { format!("{sheet}; its place was not found in the book") };
            s.push_str(&format!("> **Erratum** ({source}) — {line}\n"));
        } else if line.is_empty() {
            s.push_str(">\n");
        } else {
            s.push_str(&format!("> {line}\n"));
        }
    }
    s.trim_end().to_string()
}

/// The words an entry quotes (“…”), without the dots of what it leaves out.
fn quoted(e: &Entry) -> Vec<String> {
    let text: String = e.blocks.iter().filter_map(|b| if let Block::Para(inl) = b { Some(crate::plain(inl)) } else { None }).collect::<Vec<_>>().join(" ");
    let mut out = Vec::new();
    let mut rest = text.as_str();
    while let Some(i) = rest.find('“') {
        let Some(j) = rest[i..].find('”') else { break };
        let q = rest[i + '“'.len_utf8()..i + j].trim_matches(|c: char| c == '.' || c == '…' || c == ',' || c.is_whitespace());
        if q.chars().filter(|c| c.is_alphabetic()).count() >= 5 && !q.contains(". .") {
            out.push(q.to_string());
        }
        rest = &rest[i + j + '”'.len_utf8()..];
    }
    out
}

/// The notes for the entries that are not in the book yet: each with its
/// place, found in the chapters' texts as they are converted now (`files`:
/// each chapter's file name without .md, and its text). Also the prints of
/// those entries, for the record, and the entries that found no place.
pub(crate) fn notes(errata: &Errata, book: &Book, files: &[(&str, &str)], have: &[Note]) -> (Vec<Note>, Vec<String>, Vec<String>) {
    let places = Places { files, numbers: book.chapters.iter().map(|c| crate::structure::chapter_number(c).map(|n| n.to_string()).or_else(|| c.title.strip_prefix("Appendix ").and_then(|r| r.split_whitespace().next()).map(|l| l.trim_end_matches([':', '.']).to_string()))).collect() };
    let (mut out, mut prints, mut lost) = (Vec::new(), Vec::new(), Vec::new());
    for e in &errata.entries {
        let p = print(e);
        if errata.placed.contains(&p) || prints.contains(&p) {
            continue;
        }
        // where its page is
        let page = e.pages.iter().find_map(|l| places.page(l));
        let near = page.map(|(c, ..)| c);
        let link = |m: &Mention| places.target(m, near).map(|(c, id)| format!("{}.md#{id}", files[c].0));
        let text = note_text(e, &link, true);
        let astray = note_text(e, &link, false);
        // (in the book already, though the record does not know it: the sheet
        // is read by other rules now than when the entry was put in, or the
        // record is gone. The reader may have written on under the note.)
        let goes_on = |note: &str, t: &str| note.strip_prefix(t).is_some_and(|rest| rest.starts_with("\n>"));
        if have.iter().any(|n| n.text == text || n.text == astray || goes_on(&n.text, &text) || goes_on(&n.text, &astray)) {
            prints.push(p);
            continue;
        }
        // the first thing it names that the book has, and the rest of that list
        let named: Vec<Mention> = e.blocks.iter().filter_map(|b| if let Block::Para(inl) = b { Some(inl) } else { None }).flatten().filter_map(|x| if let Inline::Text(t) | Inline::Emph(t) | Inline::Strong(t) = x { Some(mentions(t)) } else { None }).flatten().collect();
        let mut at: Vec<(usize, usize)> = Vec::new();
        if let Some(k) = named.iter().position(|m| places.target(m, near).is_some()) {
            for m in named[k..].iter().enumerate().take_while(|(i, m)| *i == 0 || m.listed).map(|(_, m)| m) {
                if let Some((c, id)) = places.target(m, near) {
                    let t = files[c].1;
                    let i = t.find(&format!("id=\"{id}\"")).unwrap_or(0);
                    at.push((c, block_end(t, i, true)));
                }
            }
        }
        // the paragraph of its page with words it quotes
        if let (true, Some((c, from, to))) = (at.is_empty(), page) {
            let t = files[c].1;
            // (a page's text may go on in the paragraph its mark stands in)
            let from = t[..from].rfind("\n\n").map_or(0, |k| k + 2);
            if let Some(k) = quoted(e).iter().find_map(|q| t[from..to].find(q.as_str())) {
                at.push((c, block_end(t, from + k, false)));
            }
        }
        // the head of its page, the head of its chapter
        if let (true, Some((c, from, _))) = (at.is_empty(), page) {
            at.push((c, block_end(files[c].1, from, false)));
        }
        if let (true, Some(n)) = (at.is_empty(), &e.chapter) {
            if let Some(c) = places.numbers.iter().position(|x| x.as_deref() == Some(n.as_str())) {
                let t = files[c].1;
                let title = if t.starts_with("# ") { Some(0) } else { t.find("\n# ").map(|k| k + 1) };
                if let Some(i) = title {
                    at.push((c, block_end(t, i, false)));
                }
            }
        }
        // no place: at the front of the book, where a sheet of errata is
        // bound in — under the first block of its first file — and said so
        let found = !at.is_empty();
        if !found {
            lost.push(crate::plain(e.blocks.iter().find_map(|b| if let Block::Para(inl) = b { Some(inl.as_slice()) } else { None }).unwrap_or(&[])).chars().take(80).collect());
            let Some((_, t)) = files.first() else { continue };
            let title = if t.starts_with("# ") { 0 } else { t.find("\n# ").map_or(0, |k| k + 1) };
            at.push((0, block_end(t, title, false)));
        }
        at.dedup();
        for (c, end) in at {
            out.push(crate::userdata::note_at(files[c].1, end, files[c].0, if found { &text } else { &astray }));
        }
        prints.push(p);
    }
    (out, prints, lost)
}

/// The record of the entries put in, written anew: those of before and
/// those of now.
pub(crate) fn record(dir: &Path, errata: &Errata, now: &[String]) {
    let mut all: Vec<&str> = errata.placed.iter().map(String::as_str).chain(now.iter().map(String::as_str)).collect();
    all.sort_unstable();
    all.dedup();
    if !all.is_empty() {
        let _ = crate::emit::write_changed(&dir.join(RECORD), all.join("\n") + "\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_begins_with_its_place() {
        assert_eq!(head("Page 200. Equation (3.297) is missing"), Some((vec!["200".into()], None)));
        assert_eq!(head("Pages 213 and 214. In Figures 3.9 and 3.10"), Some((vec!["213".into(), "214".into()], None)));
        assert_eq!(head("Pages 359 & 360. Problems 5.6 and 5.13."), Some((vec!["359".into(), "360".into()], None)));
        assert_eq!(head("pp. 12–14: the sign"), Some((vec!["12".into(), "14".into()], None)));
        assert_eq!(head("Chapter 1. Somehow, in going"), Some((Vec::new(), Some("1".into()))));
        assert_eq!(head("Appendix B. The table"), Some((Vec::new(), Some("B".into()))));
        assert_eq!(head("Page numbers are those of the first printing."), None);
        assert_eq!(head("Many thanks to all who wrote."), None);
        assert_eq!(head("Chapter one begins here."), None);
    }

    #[test]
    fn a_sheet_is_cut_into_its_entries() {
        let blk = |block: Block, page: usize| Blk { block, page, centered: false, goes_on: false, hangs: false, indent: None };
        let para = |bold: &str, t: &str| Block::Para(vec![Inline::Anchor("page-200".into()), Inline::Strong(bold.into()), Inline::Text(t.into())]);
        let eq = || Block::Equation { latex: "E = mc^{2}".into(), tag: None, source: None, place: None };
        let blks = vec![
            blk(Block::Para(vec![Inline::Text("Errata: Typographical Errors".into())]), 0),
            blk(para("Page 200.", " The formula should read"), 0),
            blk(Block::Anchor("p2".into()), 1),
            blk(eq(), 1),
            blk(para("", "instead of the one printed."), 1),
            blk(para("Chapter 3.", " The symbol changes."), 1),
        ];
        let found = entries(blks, "errata.pdf");
        assert_eq!(found.len(), 2);
        // (the title belongs to no entry; an entry goes on over the sheet's page)
        assert_eq!((found[0].pages.as_slice(), found[0].sheet_page, found[0].blocks.len()), (&["200".to_string()][..], 1, 3));
        assert_eq!((found[1].chapter.as_deref(), found[1].sheet_page, found[1].blocks.len()), (Some("3"), 2, 1));
        // (the sheet's own anchors are not the book's)
        assert!(found.iter().flat_map(|e| &e.blocks).all(|b| !matches!(b, Block::Para(inl) if inl.iter().any(|x| matches!(x, Inline::Anchor(_))))));
        // the same entry has the same print, another one another
        assert_eq!(print(&found[0]), print(&found[0].clone()));
        assert_ne!(print(&found[0]), print(&found[1]));
    }

    #[test]
    fn what_an_entry_names() {
        let shown = |t: &str| mentions(t).iter().map(|m| format!("{:?} {}{}", m.kind, m.number, if m.listed { " +" } else { "" })).collect::<Vec<_>>().join("; ");
        assert_eq!(shown("Equation (3.297) is missing a closing parenthesis"), "Equation 3.297");
        assert_eq!(shown("it is not simple to derive (3.414) from (3.411)."), "Equation 3.414; Equation 3.411");
        assert_eq!(shown("Equations (5.353) and (5.358). The second line"), "Equation 5.353; Equation 5.358 +");
        assert_eq!(shown("Equation 6.101 The lower limit (see p. 3) of 2 sums"), "Equation 6.101");
        assert_eq!(shown("In Figures 3.9 and 3.10, the lower case"), "Figure 3.9; Figure 3.10 +");
        assert_eq!(shown("Problems 5.6, 5.9 & 5.13. These problems"), "Problem 5.6; Problem 5.9 +; Problem 5.13 +");
        assert_eq!(shown("In Section 3.2.3, the mass; the exercise is Problem 2.23."), "Section 3.2.3; Problem 2.23");
        assert_eq!(shown("the factor (2l + 3) and (a) the Tables of content"), "");
    }

    #[test]
    fn entries_go_to_their_places() {
        let para = |t: &str| Block::Para(vec![Inline::Text(t.into())]);
        let entry = |pages: &[&str], chapter: Option<&str>, t: &str| Entry { file: "errata.pdf".into(), sheet_page: 2, pages: pages.iter().map(|p| p.to_string()).collect(), chapter: chapter.map(str::to_string), blocks: vec![para(t)] };
        let one = "<a id=\"p1\"><sup>[p. 1]</sup></a>\n\n# 1 First\n\nWords of page one.\n\n<a id=\"eq-1.2\"></a>\n\n<a id=\"img-0123456789abcdef\"></a>\n<!-- pdf2md:eq 0123456789abcdef -->\n\n```math\nE = mc^{2} \\qquad \\text{(1.2)}\n```\n\nText under the equation.\n\n<hr class=\"page\">\n<a id=\"p2\"><sup>[p. 2]</sup></a>\n\nThe name Tomanaga is misspelled here.\n\n<a id=\"fig-1.1\"></a>**Fig. 1.1** A picture.\n\n<a id=\"fig-1.2\"></a>**Fig. 1.2** Another.\n";
        let two = "<hr class=\"page\">\n<a id=\"p3\"><sup>[p. 3]</sup></a>\n\n# 2 Second\n\n## <a id=\"s-2-1-rotations\"></a>2.1 Rotations\n\nWords of page three.\n";
        let files = [("01-first", one), ("02-second", two)];
        let book = Book { chapters: vec![crate::Chapter { title: "1 First".into(), ..Default::default() }, crate::Chapter { title: "2 Second".into(), ..Default::default() }], ..Default::default() };
        let errata = Errata {
            entries: vec![
                entry(&["1"], None, "Page 1. Equation (1.2) lacks a factor; see Section 2.1."),
                Entry { blocks: vec![Block::Para(vec![Inline::Strong("Page 2.".into()), Inline::Text(" ".into()), Inline::Emph("Figures 1.1 and 1.2.".into()), Inline::Text(" The axes are swapped.".into())])], ..entry(&["2"], None, "") },
                entry(&["2"], None, "Page 2. The name is “Tomonaga”, not “Tomanaga”."),
                entry(&["3"], None, "Page 3. The second line at the top is wrong."),
                entry(&[], Some("2"), "Chapter 2. The symbol changes."),
                entry(&["99"], None, "Page 99. Nothing is there."),
            ],
            placed: HashSet::new(),
        };
        let (notes, prints, lost) = notes(&errata, &book, &files, &[]);
        let placed: Vec<(&str, &str)> = notes.iter().take(6).map(|n| (n.slug.as_deref().unwrap_or(""), n.after.as_str())).collect();
        assert_eq!(
            placed,
            [
                // under the equation, by its picture
                ("01-first", "pdf2md:eq 0123456789abcdef"),
                // under each figure of the list
                ("01-first", "fig 1 1 a picture"),
                ("01-first", "fig 1 2 another"),
                // under the paragraph with the quoted word
                ("01-first", "the name tomanaga is misspelled here"),
                // at the head of the page, of the chapter
                ("02-second", "p 3"),
                ("02-second", "2 second"),
            ]
        );
        // (… and what found no place: at the front of the book, saying so)
        assert_eq!(notes.len(), 7);
        assert_eq!((notes[6].slug.as_deref(), notes[6].after.as_str()), (Some("01-first"), "1 first"));
        assert!(notes[6].text.contains("**Erratum** ([errata.pdf](errata.pdf#page=2); its place was not found in the book) — Page 99."), "{}", notes[6].text);
        assert_eq!(prints.len(), 6);
        assert_eq!(lost, ["Page 99. Nothing is there."]);
        // what an entry names is a link
        assert!(notes[0].text.starts_with("> [!IMPORTANT]\n> **Erratum** ([errata.pdf](errata.pdf#page=2)) — Page 1. [Equation (1.2)](01-first.md#eq-1.2) lacks a factor; see [Section 2.1](02-second.md#s-2-1-rotations)."), "{}", notes[0].text);
        assert!(notes[1].text.contains("— **Page 2.** [_Figures 1.1_](01-first.md#fig-1.1) _and_ [_1.2_](01-first.md#fig-1.2)_._ The axes are swapped."), "{}", notes[1].text);
        // an entry comes once
        let again = Errata { placed: prints.iter().cloned().collect(), ..errata.clone() };
        assert!(super::notes(&again, &book, &files, &[]).0.is_empty());
        let have: Vec<Note> = notes.clone();
        assert!(super::notes(&errata, &book, &files, &have).0.is_empty());
        // (… also where the reader has written on under the notes)
        let have: Vec<Note> = notes.iter().map(|n| Note { text: format!("{}\n>\n> Carried out.", n.text), ..n.clone() }).collect();
        assert!(super::notes(&errata, &book, &files, &have).0.is_empty());
    }
}

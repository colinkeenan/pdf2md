//! Layout-aware PDF reading: every piece of text with its position and font.
//!
//! Plain text (see `extract.rs`) loses everything that tells a human reader
//! what they are looking at: that a "3" is a raised footnote marker, that a
//! line is a heading because it is bigger, that a symbol is math because it is
//! set in a math font. This module keeps that information.
//!
//! We run poppler's `pdftohtml -xml`, which prints something like
//!
//! ```xml
//! <fontspec id="2" size="15" family="YIEKEP+CMR10" color="#000000"/>
//! <text top="159" left="568" width="9" height="15" font="3">x</text>
//! <text top="157" left="576" width="3" height="10" font="8">′</text>
//! ```
//!
//! and turn it into a [`Doc`]: pages -> lines -> spans. Coordinates are in
//! pdftohtml's pixels (1.5 per PDF point); `top` grows downwards.
//!
//! Nothing here guesses about chapters or footnotes yet. That is the job of
//! later stages, which can now ask precise questions ("is this span raised
//! and smaller than its line?") instead of guessing from plain text.

use std::collections::HashMap;
use crate::progress::Step;
use std::path::Path;
use std::process::Command;

/// One font as declared by a `<fontspec>`.
#[derive(Debug, Clone)]
pub struct Font {
    /// Size in pdftohtml pixels (a 10 pt font is 15).
    pub size: f32,
    /// Font name without the random subset prefix: "YIEKEP+CMR10" -> "CMR10".
    pub family: String,
    /// True for fonts that are only used for mathematics (see [`is_math_font`]).
    pub math: bool,
    /// The colour its text is printed in (red, green, blue): a bar drawn in
    /// the colour of the text beside it is a bar of the text.
    pub color: [u8; 3],
}

/// Is a span raised (superscript), lowered (subscript) or on the baseline?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Script {
    Normal,
    Super,
    Sub,
}

/// One `<text>` element: a run of characters in a single font.
#[derive(Debug, Clone)]
pub struct Span {
    pub text: String,
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    /// Index into [`Doc::fonts`].
    pub font: usize,
    pub bold: bool,
    pub italic: bool,
    /// Filled in when spans are grouped into lines.
    pub script: Script,
    /// A drawn bar sits right above it (Ā). Set by [`read_pdf`].
    pub overline: bool,
    /// Where the piece is not in one weight throughout ("dx′" with only
    /// its x bold): for each character, 1 if it is bold, 2 if italic, 3 if
    /// both. Empty for a piece in one weight (see `textmath`).
    pub styles: Vec<u8>,
    /// LaTeX read from an equation image (see [`crate::ocr`]); the span
    /// stands for that whole piece of math.
    pub tex: Option<String>,
    /// The PDF page this text links to (an internal link, as in a linked
    /// table of contents or index).
    pub link: Option<u32>,
    /// A web address this text links to, and the words of the link itself
    /// (the span can hold more text than the link: "…org/. So then").
    pub url: Option<String>,
    pub url_text: Option<String>,
    /// Where on the page `link` goes, in pdftohtml's pixels from the top
    /// (read from the PDF's link annotation; see [`crate::annots`]).
    pub link_top: Option<f32>,
    /// An equation image that could not be read, inside a line of text: it
    /// stays a small picture in the sentence (the PDF page it is on).
    pub picture: Option<u32>,
    /// The equation image this span was read from (its cache key).
    pub image_key: Option<String>,
}

impl Span {
    pub fn right(&self) -> f32 {
        self.left + self.width
    }
    pub fn bottom(&self) -> f32 {
        self.top + self.height
    }
}

/// Spans that sit on the same baseline, sorted left to right.
#[derive(Debug, Clone)]
pub struct Line {
    pub spans: Vec<Span>,
    /// Position and font size of the line's largest span (its "main" text).
    pub top: f32,
    pub left: f32,
    pub right: f32,
    pub size: f32,
    /// 0 on normal pages; 1 = left column, 2 = right column on two-column
    /// pages (set by `pages.rs`).
    pub col: u8,
    /// Fraction/root bars inside this line (set by `blocks.rs`).
    pub bars: Vec<Rule>,
}

/// A thin horizontal bar drawn on the page (fraction bar, overline, root
/// bar). Not text, so it comes from `pdftocairo -svg`, not `pdftohtml`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rule {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

/// A tall bracket drawn on the page, read from its glyph outline in the
/// SVG (pdftohtml gives such glyphs no character, or drops them).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Delim {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
    /// one of ( ) [ ] | ⟨ ⟩ { }
    pub kind: char,
}

#[derive(Debug, Clone)]
pub struct Page {
    /// Physical page number in the PDF (1 = first sheet), not the printed one.
    pub number: u32,
    pub width: f32,
    pub height: f32,
    pub lines: Vec<Line>,
    pub rules: Vec<Rule>,
    /// Panels of colour drawn behind text (a table's grey ground), with
    /// how light each is, 0 (black) to 1 (white).
    pub shades: Vec<(Rule, f32)>,
    /// Bars of grey drawn down the page beside the text (the mark of a
    /// passage set apart: the bar runs down its left side).
    pub side_bars: Vec<Rule>,
    /// Pictures (drawings, images) with their labels, top to bottom.
    pub figures: Vec<Figure>,
    /// Frames and ruled grids with text in them: tables, not drawings.
    pub grids: Vec<Grid>,
    /// Frames drawn around a title's number or first letter, in larger
    /// type (a chapter's "I.1", the Q of the book's title).
    pub frames: Vec<Figure>,
    /// Embedded images (pictures or, in ebook-made PDFs, equations).
    pub images: Vec<PageImage>,
    /// Printed pages that start on this page (ebook-made PDFs without page
    /// numbers): height where each starts, and its number. From the index.
    pub marks: Vec<(f32, String)>,
    /// Blocks read from images that go between the lines: program code
    /// (an image read as text) and horizontal rules. Height and block.
    pub codes: Vec<(f32, crate::Block)>,
    /// How far to the left everything on this page was moved, to the
    /// margin of the pages on the other side of the paper (see
    /// `even_margins`); 0 on most pages. A place on the PDF page itself is
    /// this much further right.
    pub shift: f32,
    /// The printed page's height, where the page was unfolded from two
    /// columns into one (see [`crate::columns`]); else 0.
    pub unfolded: f32,
    /// … and where, on the unfolded page, a column begins that goes on
    /// from the one before it (the right column under the left one).
    pub turns: Vec<f32>,
}

/// A frame drawn in lines around text, or a grid of such lines: where its
/// vertical lines stand (left to right) and its horizontal ones (top
/// down), in pdftohtml's pixels. Two of each are a box around text; more
/// are the columns and rows of a table.
#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    pub xs: Vec<f32>,
    pub ys: Vec<f32>,
    /// The rules across it that are drawn, where its lines are not (a table
    /// of numbers between rules, see `ruled_number_table`: its columns and
    /// rows are read from where its numbers stand); empty for a grid drawn
    /// in lines.
    pub across: Vec<Rule>,
}

/// A picture on a page: a drawing or an embedded image together with the
/// text labels inside it, in pdftohtml's pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Figure {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

#[derive(Debug, Clone)]
pub struct Doc {
    pub fonts: Vec<Font>,
    pub pages: Vec<Page>,
    /// The most common font size, weighted by number of characters.
    /// Anything clearly bigger is a heading candidate; smaller is a
    /// footnote/superscript candidate.
    pub body_size: f32,
    /// Pages whose text is set sideways (see [`crate::upright`]).
    pub sideways: Vec<(u32, bool)>,
    /// Where the gutter is, in a document set in two columns
    /// (see [`crate::columns`]).
    pub gutter: Option<f32>,
    /// … and, once its pages are unfolded, how far its right column stood
    /// from its left one (else 0): what runs across both columns is that
    /// much wider than a column.
    pub column_offset: f32,
}

/// Fonts that only ever contain math symbols. TeX books use the Computer
/// Modern / AMS fonts; others use names containing "Math" or "Symbol".
/// The fonts of letters with a doubled stem that TeX has besides its own
/// (the packages dsfont, bbm, bbold): ℝ, and the 1 of the identity.
pub fn doubled_font(family: &str) -> bool {
    let f = family.to_uppercase();
    ["DSROM", "DSSS", "BBM", "BBOLD"].iter().any(|p| f.starts_with(p))
}

pub fn is_math_font(family: &str) -> bool {
    if doubled_font(family) {
        return true;
    }
    const PREFIXES: &[&str] = &["CMMI", "CMSY", "CMEX", "MSAM", "MSBM", "EUFM", "EUEX", "RSFS", "MTMI", "MTSY", "MTEX", "LASY"];
    const CONTAINS: &[&str] = &["MATH", "SYMBOL", "STIX", "EULER"];
    let f = family.to_uppercase();
    PREFIXES.iter().any(|p| f.starts_with(p)) || CONTAINS.iter().any(|c| f.contains(c))
}

/// Bold fonts: TeX's bold math italic (CMMIB), bold symbols (CMBSY), bold
/// roman (CMBX), bold sans (CMSSBX), and fonts named "...Bold...".
pub fn is_bold_font(family: &str) -> bool {
    let f = family.to_uppercase();
    ["CMMIB", "CMBSY", "CMBX", "CMSSBX", "EUFB", "EURB"].iter().any(|p| f.starts_with(p))
        || f.contains("BOLD")
        || f.ends_with("-BD")
}

/// TeX's italic and slanted text fonts (CMTI, CMSL, and their bold
/// forms): pdftohtml does not mark every PDF's as italic.
pub fn is_italic_font(family: &str) -> bool {
    let f = family.to_uppercase();
    ["CMTI", "CMSL", "CMBXTI", "CMBXSL", "CMSSI", "CMITT"].iter().any(|p| f.starts_with(p))
}

/// Clean up extracted text: expand ligatures ("ﬁ" -> "fi") and drop
/// invisible control / private-use characters that some TeX fonts produce.
/// A letter with an accent that TeX fonts draw as two glyphs ("¨o" in
/// "Schr¨odinger") as one character.
fn compose(accent: char, letter: char) -> Option<char> {
    let (from, to) = match accent {
        '¨' => ("aeiouyAEIOU", "äëïöüÿÄËÏÖÜ"),
        '´' => ("aeiouyAEIOUc", "áéíóúýÁÉÍÓÚć"),
        '`' => ("aeiouAEIOU", "àèìòùÀÈÌÒÙ"),
        'ˆ' => ("aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
        '˜' => ("anoANO", "ãñõÃÑÕ"),
        'ˇ' => ("cszrCSZR", "čšžřČŠŽŘ"),
        _ => return None,
    };
    from.chars().position(|c| c == letter).and_then(|k| to.chars().nth(k))
}

/// An accent glyph followed by a letter as one letter (precomposed where
/// Unicode has one, else the letter with a combining accent).
pub fn compose_accents(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        // (not an accent in its turn: "ˆ" counts as a letter, and the two
        // accents of a twice accented letter, "¨ˆ", are no letter with one)
        let next = chars.peek().copied().filter(|n| n.is_alphabetic() && !matches!(n, 'ˆ' | 'ˇ' | '˜' | '˙' | '¨' | '´' | '¯' | '˘'));
        let combining = match c {
            '¨' => Some('\u{308}'),
            '´' => Some('\u{301}'),
            'ˆ' => Some('\u{302}'),
            '˜' => Some('\u{303}'),
            'ˇ' => Some('\u{30C}'),
            '˙' => Some('\u{307}'),
            _ => None,
        };
        // (a grave accent only inside a word, before a vowel: "Civit`a";
        // after a blank the sign opens a quotation or a piece of code)
        if c == '`' && out.chars().last().is_some_and(char::is_alphabetic) {
            if let Some(l) = next.and_then(|n| compose(c, n)) {
                out.push(l);
                chars.next();
                continue;
            }
        }
        match (next, combining) {
            (Some(n), Some(m)) => {
                match compose(c, n) {
                    Some(l) => out.push(l),
                    None => {
                        out.push(n);
                        out.push(m);
                    }
                }
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
}

pub fn clean_text(t: &str) -> String {
    let t = compose_accents(t);
    let mut out = String::with_capacity(t.len());
    let chars = t.chars();
    for c in chars {
        match c {
            'ﬀ' => out.push_str("ff"),
            'ﬁ' => out.push_str("fi"),
            'ﬂ' => out.push_str("fl"),
            'ﬃ' => out.push_str("ffi"),
            'ﬄ' => out.push_str("ffl"),
            '\u{E000}'..='\u{F8FF}' => {}
            // MathematicalPi (labels in drawn figures): its Greek letters
            // and signs come out as pictures of control characters
            '\u{2423}'..='\u{243A}' => out.push("αβγδεζηθικλμνξοπρστυφχψω".chars().nth(c as usize - 0x2423).unwrap_or(c)),
            '\u{2AF9}' => out.push('+'),
            '\u{2AFA}' => out.push('−'),
            '\u{2B48}' => out.push('·'),
            // TeX's text companion fonts (TS1), where the PDF does not say
            // what their glyphs are: the bullet of a list, the daggers
            '\u{88}' => out.push('•'),
            '\u{84}' => out.push('†'),
            '\u{85}' => out.push('‡'),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// Pages given to one `pdftocairo`.
const SVG_PART: usize = 8;

/// `pdftocairo -svg` of `total` pages from page `first` on, as the parts it
/// was made in, each with its number of pages. The program writes nothing
/// before it is through with all its pages, which takes minutes for a
/// scanned book: run on a few pages at a time (on all processors) it tells
/// how far it is. None if it is missing or fails: the conversion still
/// works, just without drawn bars, brackets and pictures.
fn svg_parts(path: &Path, first: usize, total: usize) -> Option<Vec<(usize, String)>> {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    let run = |from: Option<usize>, to: usize| -> Option<String> {
        let mut cmd = Command::new("pdftocairo");
        cmd.arg("-svg");
        if let Some(from) = from {
            cmd.args(["-f", &from.to_string(), "-l", &to.to_string()]);
        }
        let out = cmd.arg(path).arg("-").stdin(std::process::Stdio::null()).output().ok()?;
        // (some pages make the program fail a check of its own when it is
        // through, after the last page is written: what it wrote is whole
        // if it ends as an SVG file ends)
        let whole = String::from_utf8_lossy(&out.stdout).trim_end().ends_with("</svg>");
        (out.status.success() || whole).then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    };
    crate::progress::report(Step::Drawings, 0, total.max(1));
    if total == 0 {
        // (the number of pages is not known: all at once)
        let svg = run(None, 0)?;
        let pages = svg_pages(&svg).len();
        crate::progress::report(Step::Drawings, 1, 1);
        return Some(vec![(pages, svg)]);
    }
    let ranges: Vec<(usize, usize)> = (0..total).step_by(SVG_PART).map(|at| (first + at, first + (at + SVG_PART).min(total) - 1)).collect();
    let parts: Vec<std::sync::Mutex<Option<String>>> = ranges.iter().map(|_| std::sync::Mutex::new(None)).collect();
    let (next, done, failed) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicBool::new(false));
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get()).min(ranges.len());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while !failed.load(Ordering::Relaxed) {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(from, to)) = ranges.get(i) else { break };
                    match run(Some(from), to) {
                        Some(svg) => *parts[i].lock().unwrap_or_else(|e| e.into_inner()) = Some(svg),
                        None => failed.store(true, Ordering::Relaxed),
                    }
                    if std::env::var_os("PDF2MD_SVGDEBUG").is_some() && failed.load(Ordering::Relaxed) {
                        eprintln!("SVG pages {from} to {to}: pdftocairo failed");
                    }
                    let pages = done.fetch_add(to + 1 - from, Ordering::Relaxed) + to + 1 - from;
                    // (the step is over when the parts are read, below)
                    crate::progress::report(Step::Drawings, pages.min(total - 1), total);
                }
            });
        }
    });
    if failed.load(Ordering::Relaxed) {
        return None;
    }
    let parts = ranges.iter().zip(parts).map(|(&(from, to), part)| Some((to + 1 - from, part.into_inner().ok()??))).collect();
    parts
}

/// Read a PDF. `pages` limits it to a range (first, last), both 1-based.
pub fn read_pdf(path: &Path, pages: Option<(u32, u32)>) -> Result<Doc, String> {
    let mut doc = read_text(path, pages)?;
    read_drawings(&mut doc, path, pages);
    Ok(doc)
}

/// How many pages are read: all of the PDF, or the range asked for.
fn pages_read(path: &Path, pages: Option<(u32, u32)>) -> usize {
    let in_all = crate::progress::page_count(path);
    match pages {
        // (a range may name more pages than there are)
        Some((first, last)) => (if in_all > 0 { last.min(in_all as u32) } else { last } + 1).saturating_sub(first) as usize,
        None => in_all,
    }
}

/// The text of a PDF with its positions and fonts (`pdftohtml`).
pub fn read_text(path: &Path, pages: Option<(u32, u32)>) -> Result<Doc, String> {
    let mut cmd = Command::new("pdftohtml");
    // -xml: XML with positions; -i: skip images; -q: quiet; -stdout: no files
    cmd.args(["-xml", "-i", "-q", "-stdout", "-nodrm"]);
    if let Some((first, last)) = pages {
        cmd.args(["-f", &first.to_string(), "-l", &last.to_string()]);
    }
    cmd.arg(path);
    // how many pages there are to read, to tell how far it is
    let total = pages_read(path, pages);
    let (ok, stdout, stderr) = crate::progress::run_counting(cmd, b"<page ", Step::Text, total).map_err(|e| {
        format!("could not run pdftohtml ({e}); install poppler (Arch) or poppler-utils")
    })?;
    if !ok {
        return Err(format!("pdftohtml failed: {}", String::from_utf8_lossy(&stderr).trim()));
    }
    let xml = String::from_utf8_lossy(&stdout);
    let mut doc = parse_xml_with(&xml, &crate::glyphs::lost_fonts(path))?;
    text_macrons(&mut doc);
    doc.sideways = crate::upright::sideways_pages(&xml);
    add_link_positions(&mut doc, path);
    printed_page_marks(&mut doc);
    crate::progress::report(Step::Text, total, total);
    Ok(doc)
}

/// A bar set over a letter of the text font: the Ψ̄ of a spinor written
/// with an upright capital, the 3̄ of a representation in bold. TeX draws
/// the bar as a piece of its own over the letter; over a letter of a
/// math font the formula's rules set it (`mathtex::put_accents`), over
/// one of the text font nothing did, and it stood loose beside the
/// formula. It is written into the letter's piece, as the mark that
/// follows its letter.
fn text_macrons(doc: &mut Doc) {
    let math: Vec<bool> = doc.fonts.iter().map(|f| f.math).collect();
    let sizes: Vec<f32> = doc.fonts.iter().map(|f| f.size).collect();
    // (A stroke of TeX's symbol font, the one that makes ≠ of =, set
    // inside a word of the text font, "ma" and "trix": it strikes nothing,
    // and the page shows a speck at most. It is no piece.)
    let symbol_font: Vec<bool> = doc.fonts.iter().map(|f| f.family.to_uppercase().starts_with("CMSY")).collect();
    for page in doc.pages.iter_mut() {
        for line in page.lines.iter_mut() {
            let word = |s: &Span| !math.get(s.font).copied().unwrap_or(false) && s.script == Script::Normal;
            let strays: Vec<usize> = (1..line.spans.len().saturating_sub(1))
                .filter(|&k| {
                    let (before, s, after) = (&line.spans[k - 1], &line.spans[k], &line.spans[k + 1]);
                    let size = sizes.get(s.font).copied().unwrap_or(s.height);
                    s.text.trim() == "6" && symbol_font.get(s.font).copied().unwrap_or(false) && word(before) && word(after) && before.text.ends_with(char::is_alphabetic) && after.text.starts_with(char::is_alphabetic) && s.left - before.right() < 0.3 * size && after.left - s.left < 0.5 * size && after.left > s.left + 1.0
                })
                .collect();
            for k in strays.into_iter().rev() {
                line.spans.remove(k);
            }
        }
    }
    for page in doc.pages.iter_mut() {
        for line in page.lines.iter_mut() {
            let mut k = 0;
            while k < line.spans.len() {
                let a = line.spans[k].clone();
                let size = sizes.get(a.font).copied().unwrap_or(a.height);
                let mid = a.left + a.width / 2.0;
                let under = (a.text.trim() == "¯").then(|| {
                    (0..line.spans.len()).find(|&j| {
                        let b = &line.spans[j];
                        j != k && !math.get(b.font).copied().unwrap_or(false) && b.left - 1.0 <= mid && b.right() >= mid && b.top >= a.top - 1.0 && b.top - a.top <= 0.75 * size && (sizes.get(b.font).copied().unwrap_or(b.height) - size).abs() <= 0.2 * size && b.text.chars().any(char::is_alphanumeric)
                    })
                });
                let Some(Some(j)) = under else {
                    k += 1;
                    continue;
                };
                // which of the piece's characters: by their usual widths
                let b = &mut line.spans[j];
                let chars: Vec<char> = b.text.chars().collect();
                let widths: Vec<f32> = chars.iter().map(|&c| char_width(c)).collect();
                let scale = b.width / widths.iter().sum::<f32>().max(0.01);
                let mut x = b.left;
                let mut at = chars.len() - 1;
                for (i, w) in widths.iter().enumerate() {
                    x += w * scale;
                    if mid < x {
                        at = i;
                        break;
                    }
                }
                // (an upright Greek capital or a figure: the bar over an h
                // is the stroke of ħ, and has its own rule)
                if !(('\u{391}'..='\u{3a9}').contains(&chars[at]) || chars[at].is_ascii_digit()) {
                    k += 1;
                    continue;
                }
                b.text = chars[..=at].iter().chain(std::iter::once(&'\u{304}')).chain(chars[at + 1..].iter()).collect();
                line.spans.remove(k);
            }
        }
    }
}

/// What is drawn on the pages (`pdftocairo -svg`): bars, tall brackets,
/// pictures, and the images, which are read if they are equations. If
/// pdftocairo is missing the conversion still works, just without them.
pub fn read_drawings(doc: &mut Doc, path: &Path, pages: Option<(u32, u32)>) {
    let total = pages_read(path, pages);
    let first = pages.map_or(1, |(first, _)| first as usize);
    let parts = svg_parts(path, first, total);
    let lost = crate::glyphs::lost_fonts(path);
    if !lost.is_empty() {
        if let Some(parts) = &parts {
            restore_glyphs(doc, path, parts, &lost);
        }
        drop_empty(doc, &lost);
    }
    if let Some(parts) = &parts {
        restore_slots(doc, path, parts);
        restore_epsilons(doc, path, parts);
        split_shifted(doc, parts);
        split_woven(doc, parts);
        centred_dots(doc, parts);
    }
    if let Some(parts) = parts {
        // Lost big brackets are a TeX font problem; in books without
        // TeX's math fonts, outlines of large text glyphs are no brackets.
        let tex_math = doc.fonts.iter().any(|f| {
            let u = f.family.to_uppercase();
            ["CMMI", "CMSY", "CMEX", "CMR", "MSAM", "MSBM"].iter().any(|p| u.starts_with(p))
        });
        // what each part holds, page by page, in one row for the book
        fn all<T>(parts: &[(usize, String)], parse: impl Fn(&str) -> Vec<Vec<T>>) -> Vec<Vec<T>> {
            let mut out = Vec::new();
            for (pages, svg) in parts {
                let mut of_part = parse(svg);
                of_part.resize_with(*pages, Vec::new);
                out.append(&mut of_part);
            }
            out
        }
        // (black rules, and those in the colour of the text they stand by:
        // a fraction bar among blue letters is blue. A coloured line with
        // no text of its colour near it is of a drawing.)
        let fonts = doc.fonts.clone();
        let mut tinted: Vec<Vec<Rule>> = Vec::new();
        for (page, r) in doc.pages.iter_mut().zip(all(&parts, parse_svg_rules_inked)) {
            let of_text = |rule: &Rule, ink: [u8; 3]| {
                page.lines.iter().flat_map(|l| &l.spans).any(|s| {
                    let Some(f) = fonts.get(s.font) else { return false };
                    (0..3).all(|k| f.color[k].abs_diff(ink[k]) <= 10) && !s.text.trim().is_empty() && s.right() >= rule.left - f.size && s.left <= rule.right + f.size && s.bottom() >= rule.top - 1.5 * f.size && s.top <= rule.bottom + 1.5 * f.size
                })
            };
            // (… the colour of words on the page: the letters set in a
            // drawing by the program that drew it, in its own black, are
            // single ones, and a bar among them is of the drawing)
            let of_words = |ink: [u8; 3]| {
                page.lines.iter().flat_map(|l| &l.spans).any(|s| {
                    fonts.get(s.font).is_some_and(|f| (0..3).all(|k| f.color[k].abs_diff(ink[k]) <= 10)) && s.text.split(|c: char| !c.is_alphabetic()).any(|w| w.chars().count() >= 4)
                })
            };
            let kept: Vec<(Rule, [u8; 3])> = r.into_iter().filter(|(rule, ink)| *ink == [0; 3] || (of_words(*ink) && of_text(rule, *ink))).collect();
            tinted.push(kept.iter().filter(|(_, ink)| *ink != [0; 3]).map(|(rule, _)| *rule).collect());
            page.rules = kept.into_iter().map(|(rule, _)| rule).collect();
        }
        // Frames and grids of lines with text in them are tables. (Not the
        // frame of a chapter's number or title, in larger type.) Their
        // lines are no fraction bars or overlines of the text in them.
        let body = doc.body_size;
        for (page, segments) in doc.pages.iter_mut().zip(all(&parts, parse_svg_segments)) {
            page.grids = find_grids(&segments);
            // (a frame around large type: kept apart, for the title)
            page.frames = page
                .grids
                .iter()
                .filter(|g| g.xs.len() == 2 && g.ys.len() == 2)
                .map(|g| Figure { left: g.xs[0], right: g.xs[1], top: g.ys[0], bottom: g.ys[1] })
                .filter(|f| page.lines.iter().flat_map(|l| l.spans.iter()).any(|s| s.height >= 1.2 * body && s.left >= f.left - 3.0 && s.left < f.right && s.top >= f.top - 0.5 * s.height && s.top < f.bottom))
                .collect();
            page.grids.retain(|g| {
                // (a line may go on to the equation's number at the margin)
                let inside: Vec<&Line> = page.lines.iter().filter(|l| l.top >= g.ys[0] - 3.0 && l.top < g.ys[g.ys.len() - 1] && l.left >= g.xs[0] - 3.0 && l.left < g.xs[g.xs.len() - 1]).collect();
                // (or a frame around a part of a displayed equation, its
                // line beginning left of the frame: Baumann (2.95)
                // "ṅ/n = −3 ȧ/a ⇒ [n(t) ∝ a⁻³]", kept as a formula, not a
                // picture with the equation's letters on it)
                let part = || {
                    let (l, r, t, b) = (g.xs[0], g.xs[g.xs.len() - 1], g.ys[0], g.ys[g.ys.len() - 1]);
                    g.xs.len() == 2 && g.ys.len() == 2 && page.lines.iter().any(|ln| ln.top >= t - 3.0 && ln.top < b && ln.left < l - 3.0 && ln.size < 1.3 * body && ln.spans.iter().any(|s| s.left >= l && s.right() <= r && !s.text.trim().is_empty()))
                };
                (!inside.is_empty() && inside.iter().all(|l| l.size < 1.3 * body)) || part()
            });
            let grids = page.grids.clone();
            page.rules.retain(|r| !grids.iter().any(|g| g.ys.iter().any(|y| (r.top - y).abs() < 2.5) && r.left >= g.xs[0] - 3.0 && r.right <= g.xs[g.xs.len() - 1] + 3.0 && r.right - r.left >= 0.9 * (g.xs[1] - g.xs[0])));
        }
        for (page, s) in doc.pages.iter_mut().zip(all(&parts, parse_svg_shades)) {
            page.shades = s;
        }
        for (page, b) in doc.pages.iter_mut().zip(all(&parts, parse_svg_side_bars)) {
            page.side_bars = b;
        }
        roots_to_radicands(doc);
        mark_overlines(doc);
        if tex_math {
            insert_delims(doc, all(&parts, parse_svg_delims));
        }
        let mut strokes: Vec<Vec<Figure>> = Vec::new();
        let (figures, pieces): (Vec<Vec<Figure>>, Vec<Vec<Figure>>) = all(&parts, |svg| figures_pieces_strokes(svg).into_iter().map(|of_page| vec![of_page]).collect())
            .into_iter()
            .map(|mut of_page| of_page.pop().unwrap_or_default())
            .map(|(figures, pieces, drawn)| {
                strokes.push(drawn);
                (figures, pieces)
            })
            .unzip();
        let body = doc.body_size;
        for ((page, f), pieces) in doc.pages.iter_mut().zip(figures).zip(&pieces) {
            page.figures = f;
            // (a table of numbers between rules is a table: Lucid's Table A.1)
            if let Some((grid, across)) = ruled_number_table(page, body) {
                page.rules.retain(|r| !across.contains(r));
                page.grids.push(grid);
            }
            let drawings = boxes_of_text(page, pieces, body);
            // (a grid is a table: no picture with the text as its labels)
            let grids = page.grids.clone();
            page.figures.retain(|f| !grids.iter().any(|g| f.left >= g.xs[0] - 4.0 && f.right <= g.xs[g.xs.len() - 1] + 4.0 && f.top >= g.ys[0] - 4.0 && f.bottom <= g.ys[g.ys.len() - 1] + 4.0));
            // The light panel a table (or the note under it) stands on is
            // no picture: its text is text, not the labels of a drawing.
            let panels: Vec<Rule> = page.shades.iter().filter(|(_, light)| *light >= 0.7).map(|(p, _)| *p).collect();
            // (a drawing that stands in a box of text, on the box's ground,
            // is a picture: see `boxes_of_text`)
            page.figures.retain(|f| {
                if drawings.contains(f) {
                    return true;
                }
                let area = (f.right - f.left) * (f.bottom - f.top);
                let covered: f32 = panels
                    .iter()
                    .map(|p| (f.right.min(p.right) - f.left.max(p.left)).max(0.0) * (f.bottom.min(p.bottom) - f.top.max(p.top)).max(0.0))
                    .sum();
                area <= 0.0 || covered < 0.5 * area
            });
        }
        for (page, imgs) in doc.pages.iter_mut().zip(all(&parts, parse_svg_images)) {
            page.images = imgs;
            // (a photograph in a book that is not typeset is left as it
            // was: no image to be read)
            if !tex_math {
                page.images.retain(|im| !im.photo);
            }
        }
        // A page that is one picture and no text (the book's cover) is
        // that picture, whatever kind of image it is: it is not read for
        // words or formulas.
        for (page, images) in doc.pages.iter_mut().zip(all(&parts, parse_svg_image_boxes)) {
            let whole = |f: &&Figure| f.right - f.left >= 0.7 * page.width && f.bottom - f.top >= 0.7 * page.height;
            if let (true, Some(cover)) = (page.lines.is_empty(), images.iter().find(whole)) {
                page.figures = vec![Figure { left: cover.left.max(0.0), right: cover.right.min(page.width), top: cover.top.max(0.0), bottom: cover.bottom.min(page.height) }];
                page.images.clear();
            }
        }
        // (in a typeset book: an ebook's pages mix fonts freely, and its
        // tables stand on drawn panels)
        if tex_math {
            // (… and the thin black bars filled in, up and down: TeX's own
            // rule for the bar of a bra-ket)
            formula_strokes(doc, all(&parts, parse_svg_segments), all(&parts, parse_svg_upright_bars), &pieces);
            lettered_figures(doc, pieces);
        }
        // (a coloured bar inside a drawn picture is of the drawing, or of
        // a label in it: "1/z" beside a line of a diagram)
        for (page, tinted) in doc.pages.iter_mut().zip(&tinted) {
            let figures = page.figures.clone();
            page.rules.retain(|r| !(tinted.contains(r) && figures.iter().any(|f| r.left >= f.left - 4.0 && r.right <= f.right + 4.0 && r.top >= f.top - 4.0 && r.bottom <= f.bottom + 4.0)));
        }
        // labels of drawn pictures (text pieces); an embedded image has
        // its labels in its pixels, so text around it is never one
        captioned_figures(doc, &strokes);
        take_figure_labels(doc);
        letters_on_images(doc);
        place_images(doc);
        join_split_equations(doc);
        title_words(doc);
    }
    even_margins(doc);
}

/// A book printed on both sides of the paper has its text further in on
/// the right-hand pages than on the left-hand ones (the wider margin is at
/// the spine). Everything after this goes by one left and one right margin
/// for the book, so the pages with the wider left margin are moved over to
/// the others': every place on them, and `Page::shift` says by how much
/// (for what is cut from the PDF page afterwards).
fn even_margins(doc: &mut Doc) {
    let body = doc.body_size;
    // where the full lines of the odd pages begin and end, and those of
    // the even pages: most of them at the margins
    let of_kind = |odd: bool| -> Option<(f32, f32)> {
        let (mut lefts, mut rights): (HashMap<i32, usize>, HashMap<i32, usize>) = Default::default();
        let mut lines = 0;
        for p in doc.pages.iter().filter(|p| (p.number % 2 == 1) == odd) {
            for l in p.lines.iter().filter(|l| l.size == body && l.right - l.left > 0.5 * p.width) {
                *lefts.entry(l.left.round() as i32).or_default() += 1;
                *rights.entry(l.right.round() as i32).or_default() += 1;
                lines += 1;
            }
        }
        let most = |counts: &HashMap<i32, usize>| counts.iter().max_by_key(|&(&v, &c)| (c, -v)).map(|(&v, &c)| (v as f32, c));
        let ((left, n), (right, m)) = (most(&lefts)?, most(&rights)?);
        (lines >= 40 && n * 3 >= lines && m * 3 >= lines).then_some((left, right))
    };
    let (Some((odd, odd_right)), Some((even, even_right))) = (of_kind(true), of_kind(false)) else { return };
    // (both margins moved by the same: the text is as wide on both sides)
    if (odd - even).abs() < body || ((odd - even) - (odd_right - even_right)).abs() > 2.0 {
        return;
    }
    let by = (odd - even).abs();
    let wider_odd = odd > even;
    for page in doc.pages.iter_mut().filter(|p| (p.number % 2 == 1) == wider_odd) {
        page.shift = by;
        for l in &mut page.lines {
            l.left -= by;
            l.right -= by;
            for s in &mut l.spans {
                s.left -= by;
            }
            for r in &mut l.bars {
                r.left -= by;
                r.right -= by;
            }
        }
        for r in page.rules.iter_mut().chain(page.shades.iter_mut().map(|(r, _)| r)).chain(page.side_bars.iter_mut()) {
            r.left -= by;
            r.right -= by;
        }
        for f in page.figures.iter_mut().chain(page.frames.iter_mut()) {
            f.left -= by;
            f.right -= by;
        }
        for g in &mut page.grids {
            for x in &mut g.xs {
                *x -= by;
            }
        }
        for i in &mut page.images {
            i.left -= by;
            i.right -= by;
        }
    }
}

/// A glyph drawn on a page (`<use xlink:href="#glyph-4-5" x=".." y=".."/>`),
/// in points: where it starts on its base line, and the left, right and
/// top edge of what is drawn.
#[derive(Clone, Copy)]
struct Placed {
    x: f32,
    y: f32,
    ink: (f32, f32, f32),
    /// the drawing's number of the glyph's font ("glyph-3-12": 3)
    font: u32,
}

/// The glyphs of each page in the order they are drawn.
fn parse_svg_uses(svg: &str) -> Vec<Vec<Placed>> {
    let text = |tag: &str, name: &str| -> Option<String> { tag.split(&format!(" {name}=\"")).nth(1)?.split('"').next().map(str::to_string) };
    // how far each glyph's outline reaches
    let mut inks: HashMap<&str, (f32, f32, f32)> = HashMap::new();
    let defs = svg.split("</defs>").next().unwrap_or("");
    for g in defs.split("<g id=\"").skip(1) {
        let Some((id, body)) = g.split_once('"') else { continue };
        let body = body.split("</g>").next().unwrap_or("");
        let Some(d) = body.split(" d=\"").nth(1).and_then(|r| r.split('"').next()) else { continue };
        let o = outline(d);
        if !o.pts.is_empty() {
            inks.insert(id, (o.bbox.0, o.bbox.1, o.bbox.2));
        }
    }
    svg_pages(svg)
        .into_iter()
        .map(|page| {
            page.split("<use ")
                .skip(1)
                .filter_map(|tag| {
                    let tag = format!(" {}", tag.split("/>").next()?);
                    let id = text(&tag, "xlink:href")?;
                    let id = id.strip_prefix("#glyph")?;
                    let (x, y): (f32, f32) = (text(&tag, "x")?.parse().ok()?, text(&tag, "y")?.parse().ok()?);
                    let ink = inks.get(format!("glyph{id}").as_str()).map_or((x, x, y), |(l, r, t)| (x + l, x + r, y + t));
                    let font = id.trim_start_matches('-').split('-').next().and_then(|n| n.parse().ok()).unwrap_or(0);
                    Some(Placed { x, y, ink, font })
                })
                .collect()
        })
        .collect()
}

/// Pieces woven into each other. TeX sets ⟨a|A|a⟩ from two fonts, and
/// pdftohtml gives the brackets as one piece, "⟨ | | ⟩", with blanks
/// where the letters stand, and letters as another, "A a", with a blank
/// where a bar stands: from the text alone, where each word of such a
/// piece is can only be guessed. The page's drawing has each glyph's
/// place. A piece of brackets with a blank in which another piece stands
/// is cut into its words, each where its glyphs are drawn (a piece whose
/// characters and glyphs do not count the same stays whole); the letters
/// are then parted by the bars that stand in their blanks (`mathtex`).
fn split_woven(doc: &mut Doc, parts: &[(usize, String)]) {
    let math: Vec<bool> = doc.fonts.iter().map(|f| f.math).collect();
    let symbols: Vec<bool> = doc.fonts.iter().map(|f| f.family.to_uppercase().starts_with("CMSY")).collect();
    if !math.iter().any(|m| *m) {
        return;
    }
    let mut uses: Vec<Vec<Placed>> = Vec::new();
    for (pages, svg) in parts {
        let mut of_part = parse_svg_uses(svg);
        of_part.resize_with(*pages, Vec::new);
        uses.append(&mut of_part);
    }
    for (page, placed) in doc.pages.iter_mut().zip(uses) {
        // (the brackets of bra-kets: bars and angle brackets — in TeX's
        // symbol font, where the PDF does not name its glyphs, the letters
        // j, h and i)
        let is_brackets = |s: &Span| !s.text.trim().is_empty() && s.text.split_whitespace().all(|w| w.chars().all(|c| "|⟨⟩".contains(c) || (symbols.get(s.font).copied().unwrap_or(false) && "jhi".contains(c))));
        // (first the brackets and the short pieces of letters; then, with
        // each bracket where it is drawn, the runs of words they stand in)
        for words in [false, true] {
        // (left, right, top, bottom, is of brackets) of every piece that
        // holds something
        let boxes: Vec<(f32, f32, f32, f32, bool)> = page.lines.iter().flat_map(|l| &l.spans).filter(|s| !s.text.trim().is_empty()).map(|s| (s.left, s.right(), s.top, s.bottom(), is_brackets(s))).collect();
        for line in page.lines.iter_mut() {
            let pieces_before = line.spans.len();
            let mut si = 0;
            while si < line.spans.len() {
                let s = line.spans[si].clone();
                si += 1;
                let chars: Vec<char> = s.text.chars().filter(|c| !c.is_whitespace()).collect();
                // (bra-kets only: a piece of brackets that reaches over
                // another piece, and a piece of letters or signs — short
                // ones, "A a", ") =" — that a piece of brackets reaches
                // over: one stands in the other's blanks)
                let brackets = is_brackets(&s);
                // A run of words with the bar and bracket of a ket drawn
                // inside it, "= + , while the south" around |+⟩: it is cut
                // at each of them, by where its own glyphs are drawn.
                let cuts: Vec<f32> = if !words || brackets || s.text.trim().chars().count() < 2 {
                    Vec::new()
                } else {
                    let mut v: Vec<f32> = boxes.iter().filter(|b| b.4 && b.0 > s.left + 1.0 && b.1 < s.right() - 1.0 && (0.5 * (b.2 + b.3) - (s.top + 0.5 * s.height)).abs() <= 0.3 * s.height).map(|b| b.0).collect();
                    v.sort_by(f32::total_cmp);
                    v
                };
                if !cuts.is_empty() && !s.text.split_whitespace().all(|w| w.chars().count() <= 3) {
                    let inside = |g: &&Placed| 1.5 * g.x >= s.left - 1.5 && 1.5 * g.x < s.right() - 0.5 && 1.5 * g.y >= s.top && 1.5 * g.y <= s.bottom() + 2.0;
                    let Some(first) = placed.iter().filter(inside).min_by(|a, b| (1.5 * a.x - s.left).abs().total_cmp(&(1.5 * b.x - s.left).abs())) else { continue };
                    let mut glyphs: Vec<&Placed> = placed.iter().filter(inside).filter(|g| g.font == first.font && (g.y - first.y).abs() < 0.6).collect();
                    glyphs.sort_by(|a, b| a.x.total_cmp(&b.x));
                    if glyphs.len() != chars.len() {
                        continue;
                    }
                    // (each character with the part it is in: how many of
                    // the brackets stand before it)
                    let part = |g: usize| cuts.iter().filter(|c| 1.5 * glyphs[g].x >= **c - 0.5).count();
                    let mut pieces: Vec<Span> = Vec::new();
                    let (mut g, mut text, mut from) = (0, String::new(), 0);
                    for c in s.text.chars() {
                        if !c.is_whitespace() {
                            if g > 0 && part(g) != part(g - 1) {
                                let mut piece = s.clone();
                                let left = if from == 0 { s.left } else { 1.5 * glyphs[from].x };
                                (piece.text, piece.left, piece.width) = (std::mem::take(&mut text), left, (1.5 * glyphs[g - 1].ink.1 - left).max(1.0));
                                pieces.push(piece);
                                from = g;
                            }
                            g += 1;
                        }
                        text.push(c);
                    }
                    let mut piece = s.clone();
                    let left = if from == 0 { s.left } else { 1.5 * glyphs[from].x };
                    (piece.text, piece.left, piece.width) = (text, left, (s.right() - left).max(1.0));
                    pieces.push(piece);
                    if pieces.len() > 1 {
                        let n = pieces.len();
                        line.spans.splice(si - 1..si, pieces);
                        si += n - 1;
                    }
                    continue;
                }
                if words {
                    continue;
                }
                if !(brackets || s.text.split_whitespace().all(|w| w.chars().count() <= 3)) || !(brackets || math.get(s.font).copied().unwrap_or(false) || chars.len() <= 4) || !s.text.trim().contains(' ') || chars.len() > 24 {
                    continue;
                }
                let same = |b: &(f32, f32, f32, f32, bool)| (b.0 - s.left).abs() < 0.1 && (b.2 - s.top).abs() < 0.1 && (b.1 - s.right()).abs() < 0.1;
                let held = boxes.iter().any(|b| !same(b) && (brackets || b.4) && b.0.max(s.left) + 2.0 < b.1.min(s.right()) && (0.5 * (b.2 + b.3) - (s.top + 0.5 * s.height)).abs() <= 0.3 * s.height && !(b.0 >= s.right() - 2.0 || b.1 <= s.left + 2.0));
                if !held {
                    continue;
                }
                // its glyphs: those of one font of the drawing on one line,
                // the font and line of the glyph at its left edge
                let inside = |g: &&Placed| 1.5 * g.x >= s.left - 1.5 && 1.5 * g.x < s.right() - 0.5 && 1.5 * g.y >= s.top && 1.5 * g.y <= s.bottom() + 2.0;
                let Some(first) = placed.iter().filter(inside).min_by(|a, b| (1.5 * a.x - s.left).abs().total_cmp(&(1.5 * b.x - s.left).abs())) else { continue };
                let mut glyphs: Vec<&Placed> = placed.iter().filter(inside).filter(|g| g.font == first.font && (g.y - first.y).abs() < 0.6).collect();
                glyphs.sort_by(|a, b| a.x.total_cmp(&b.x));
                if glyphs.len() != chars.len() {
                    continue;
                }
                let mut pieces: Vec<Span> = Vec::new();
                let mut g = 0;
                for word in s.text.split_whitespace() {
                    let n = word.chars().count();
                    let left = if g == 0 { s.left } else { 1.5 * glyphs[g].x };
                    let right = if g + n == glyphs.len() { s.right() } else { (1.5 * glyphs[g + n - 1].ink.1).max(left + 1.0) };
                    let mut piece = s.clone();
                    (piece.text, piece.left, piece.width) = (word.to_string(), left, (right - left).max(1.0));
                    pieces.push(piece);
                    g += n;
                }
                let n = pieces.len();
                line.spans.splice(si - 1..si, pieces);
                si += n - 1;
            }
            // (a line's pieces stand from the left: the words between two
            // brackets come between them)
            if line.spans.len() != pieces_before {
                line.spans.sort_by(|a, b| a.left.total_cmp(&b.left));
            }
        }
        }
    }
}

/// Three full stops drawn higher than the letters of their line: the dots
/// of "and so on" at the middle of the line, ⋯. Some books set them so in
/// their text font (Zee: "J(x₁) ⋯ J(x_s)", "V(q̂₁, q̂₂, ⋯, q̂_N)", "+ ⋯ ]"),
/// and set others on the line in the same formula ("dx₁ … dx_s"). The
/// piece's box does not show it — the dots come in one piece with a comma
/// or a bracket — but the drawing of the page has each glyph's own height.
/// Dots a tenth of their size or more above the letters of their size on
/// their line are written as centred dots, "· · ·" (TeX's own fonts have a
/// sign of their own for them and are left alone).
fn centred_dots(doc: &mut Doc, parts: &[(usize, String)]) {
    let fonts = doc.fonts.clone();
    let tex = |f: usize| fonts.get(f).is_none_or(|f| f.family.to_uppercase().starts_with("CM"));
    if !doc.pages.iter().flat_map(|p| &p.lines).flat_map(|l| &l.spans).any(|s| !tex(s.font) && (s.text.contains(". . .") || s.text.contains("..."))) {
        return;
    }
    let mut uses: Vec<Vec<Placed>> = Vec::new();
    for (pages, svg) in parts {
        let mut of_part = parse_svg_uses(svg);
        of_part.resize_with(*pages, Vec::new);
        uses.append(&mut of_part);
    }
    for (page, placed) in doc.pages.iter_mut().zip(uses) {
        for li in 0..page.lines.len() {
            for si in 0..page.lines[li].spans.len() {
                let s = &page.lines[li].spans[si];
                if tex(s.font) || !(s.text.contains(". . .") || s.text.contains("...")) {
                    continue;
                }
                let size = fonts[s.font].size;
                // each glyph of a piece, left to right, with its baseline
                let glyphs = |p: &Span| -> Option<Vec<(f32, f32)>> {
                    let mut v: Vec<(f32, f32)> = placed.iter().map(|g| (1.5 * g.x, 1.5 * g.y)).filter(|&(x, y)| x >= p.left - 1.5 && x < p.right() - 1.5 && y >= p.top && y <= p.bottom() + 2.0).collect();
                    v.sort_by(|a, b| a.0.total_cmp(&b.0));
                    (v.len() == p.text.chars().filter(|c| !c.is_whitespace()).count()).then_some(v)
                };
                let Some(own) = glyphs(s) else { continue };
                let chars: Vec<char> = s.text.chars().filter(|c| !c.is_whitespace()).collect();
                // the baselines of the line's letters in the dots' size, near
                // the dots' height (not a numerator or denominator)
                let dot_y = own.iter().zip(&chars).filter(|(_, c)| **c == '.').map(|(g, _)| g.1).fold(f32::MIN, f32::max);
                let mut bases: Vec<f32> = Vec::new();
                for o in &page.lines[li].spans {
                    if (fonts.get(o.font).map_or(0.0, |f| f.size) - size).abs() >= 0.5 || (o.left - s.left).abs() > 12.0 * size {
                        continue;
                    }
                    let oc: Vec<char> = o.text.chars().filter(|c| !c.is_whitespace()).collect();
                    let Some(og) = glyphs(o) else { continue };
                    bases.extend(og.iter().zip(&oc).filter(|(g, c)| c.is_alphanumeric() && (g.1 - dot_y).abs() <= 0.4 * size).map(|(g, _)| g.1));
                }
                let Some(line_y) = bases.iter().copied().max_by_key(|&y| bases.iter().filter(|&&o| (o - y).abs() < 0.5).count()) else { continue };
                let out = centre_dot_runs(&s.text, &own, line_y, size);
                if out != s.text {
                    page.lines[li].spans[si].text = out;
                }
            }
        }
    }
}

/// The runs of three full stops in `text` (glyphs `own`, one per character
/// that is not a blank, with their baselines) that stand a tenth of `size`
/// or more above `line_y`, as centred dots.
fn centre_dot_runs(text: &str, own: &[(f32, f32)], line_y: f32, size: f32) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut at = Vec::new(); // index of each character's glyph
    let mut g = 0;
    for c in &chars {
        at.push(if c.is_whitespace() { None } else { g += 1; Some(g - 1) });
    }
    let mut out = chars.clone();
    let dots: Vec<usize> = (0..chars.len()).filter(|&i| chars[i] == '.').collect();
    for w in dots.windows(3) {
        // (three in a row, with nothing but blanks between them)
        if !(w[0]..w[2]).all(|i| chars[i] == '.' || chars[i] == ' ') {
            continue;
        }
        let raised = w.iter().all(|&i| at[i].is_some_and(|k| line_y - own[k].1 >= 0.1 * size));
        if raised {
            for &i in w {
                out[i] = '·';
            }
        }
    }
    out.into_iter().collect()
}

/// Glyphs drawn over the letter they belong to: their place is where they
/// are drawn, not where the type moves on.
const OVER: [&str; 4] = ["\u{20d7}", "\u{338}", "˜", "ˆ"];

/// The index of an index in TeX's smallest type. TeX has no smaller type
/// for it, so it sets it in the same size, only lower (the B of μ_B in an
/// exponent's exponent), and pdftohtml gives letter and index as one piece,
/// "iµB Bt/": nothing in the piece says which letters hang lower. Its box
/// does, by being taller than its type; and the drawing of the page has
/// each glyph's own height. Such a piece is cut where its glyphs change
/// height, and the lowered (or raised) letters get a type a step smaller,
/// as an index has everywhere else, so that they are read as one.
fn split_shifted(doc: &mut Doc, parts: &[(usize, String)]) {
    // (the design size a TeX font is named by: "CMMI5" is of 5 points)
    let smallest = |f: &Font| {
        let digits: String = f.family.chars().rev().take_while(char::is_ascii_digit).collect::<Vec<_>>().into_iter().rev().collect();
        f.family.to_uppercase().starts_with("CM") && !f.family.to_uppercase().starts_with("CMEX") && digits.parse::<u32>().is_ok_and(|d| d <= 6)
    };
    let small: HashMap<usize, usize> = (0..doc.fonts.len())
        .filter(|&i| smallest(&doc.fonts[i]))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|i| {
            let mut f = doc.fonts[i].clone();
            f.size *= 0.7;
            doc.fonts.push(f);
            (i, doc.fonts.len() - 1)
        })
        .collect();
    if small.is_empty() {
        return;
    }
    let sizes: Vec<f32> = doc.fonts.iter().map(|f| f.size).collect();
    let mut uses: Vec<Vec<Placed>> = Vec::new();
    for (pages, svg) in parts {
        let mut of_part = parse_svg_uses(svg);
        of_part.resize_with(*pages, Vec::new);
        uses.append(&mut of_part);
    }
    for (page, placed) in doc.pages.iter_mut().zip(uses) {
        for line in page.lines.iter_mut() {
            let mut si = 0;
            while si < line.spans.len() {
                let s = line.spans[si].clone();
                si += 1;
                let (Some(&index_font), size) = (small.get(&s.font), sizes[s.font]) else { continue };
                let chars: Vec<char> = s.text.chars().filter(|c| !c.is_whitespace()).collect();
                if s.height < size + 2.0 || chars.len() < 2 {
                    continue;
                }
                // its glyphs, left to right, each with the height it stands at
                let mut inside: Vec<(f32, f32)> = placed.iter().map(|g| (1.5 * g.x, 1.5 * g.y)).filter(|&(x, y)| x >= s.left - 1.5 && x < s.right() - 1.5 && y >= s.top && y <= s.bottom() + 2.0).collect();
                inside.sort_by(|a, b| a.0.total_cmp(&b.0));
                // (a glyph begins at its left edge: the last of the piece
                // well before the piece's end, the first of the next at it)
                if inside.len() != chars.len() {
                    continue;
                }
                // (the height most of them stand at is the piece's line)
                let line_y = inside.iter().map(|&(_, y)| y).max_by_key(|&y| inside.iter().filter(|&&(_, o)| (o - y).abs() < 0.8).count()).unwrap_or(0.0);
                let step = |y: f32| if y - line_y >= 0.8 { 1 } else if line_y - y >= 0.8 { -1 } else { 0 };
                if inside.iter().all(|&(_, y)| step(y) == 0) {
                    continue;
                }
                let highest = inside.iter().map(|&(_, y)| y - line_y).fold(0.0f32, f32::min);
                let mut pieces: Vec<Span> = Vec::new();
                let mut k = 0;
                while k < chars.len() {
                    let mut e = k + 1;
                    while e < chars.len() && step(inside[e].1) == step(inside[k].1) {
                        e += 1;
                    }
                    let mut piece = s.clone();
                    piece.text = chars[k..e].iter().collect();
                    piece.left = if k == 0 { s.left } else { inside[k].0 };
                    piece.width = (if e < chars.len() { inside[e].0 } else { s.right() } - piece.left).max(1.0);
                    let moved = inside[k].1 - line_y;
                    if step(inside[k].1) == 0 {
                        (piece.top, piece.height) = (s.top - highest, size);
                    } else {
                        piece.font = index_font;
                        (piece.top, piece.height) = (s.top - highest + moved + if moved > 0.0 { 0.3 * size } else { 0.0 }, 0.7 * size);
                    }
                    pieces.push(piece);
                    k = e;
                }
                let n = pieces.len();
                line.spans.splice(si - 1..si, pieces);
                si += n - 1;
            }
        }
    }
}

/// Where a glyph stands (from the left), and what it is to be written as
/// (None: as pdftohtml gave it).
type Rewritten = (f32, Option<String>);

/// The signs of TeX's big-symbol font as `mathtex` reads them. pdftohtml
/// gives a glyph of that font as the letter of its place in the font ("X"
/// the sum sign of a display, "P" the one of a line, "Z" and "R" the
/// integral signs), unless the PDF's font has a table of characters: then
/// it gives what the table says, "∑" for both sums, or "\u{fffd}" where the
/// table has none. The PDF's own list of the glyphs it draws says which
/// each one is, and the page's drawing where it stands: each piece of
/// such a font is written as it would have come without the table. A
/// piece that has not as many characters as glyphs is left alone.
///
/// So with TeX's font of math letters, where its table gives a Greek
/// letter by another one (one lecture's notes have ν as "β" in the small
/// type of indices, another as "δ"; the large type has it right): the
/// glyph's place in the font says which letter it is. And with a glyph of
/// any of TeX's fonts that its table has no character for at all (the
/// prime and the angle brackets of the symbol font, Λ of the upright one,
/// ∂ and the arrow over a vector): it came as "\u{fffd}".
fn restore_slots(doc: &mut Doc, path: &Path, parts: &[(usize, String)]) {
    if !doc.fonts.iter().any(|f| f.family.to_uppercase().starts_with("CM")) {
        return;
    }
    let (Some(first), Some(last)) = (doc.pages.first().map(|p| p.number), doc.pages.last().map(|p| p.number)) else { return };
    let Some(glyphs) = crate::glyphs::read_where(path, first, last, &|font, _| font.misnamed()) else { return };
    let debug = std::env::var_os("PDF2MD_GLYPHDEBUG").is_some();
    let mut uses: Vec<Vec<Placed>> = Vec::new();
    for (pages, svg) in parts {
        let mut of_part = parse_svg_uses(svg);
        of_part.resize_with(*pages, Vec::new);
        uses.append(&mut of_part);
    }
    let families: Vec<String> = doc.fonts.iter().map(|f| f.family.clone()).collect();
    let sizes: Vec<f32> = doc.fonts.iter().map(|f| f.size).collect();
    let one_column = doc.gutter.is_none();
    let body = doc.body_size;
    let same = |base: &str, family: &str| base == family || base.strip_prefix(family).is_some_and(|rest| rest.starts_with('-'));
    let (mut written, mut left) = (0, 0);
    for (page, placed) in doc.pages.iter_mut().zip(uses) {
        let Some(shown) = glyphs.pages.get(&page.number) else { continue };
        // (a space is a glyph that draws nothing: it may not be in the SVG)
        let Some(drawn) = glyphs.drawn(shown, &placed.iter().map(|g| g.font).collect::<Vec<_>>()) else {
            if debug {
                eprintln!("SLOTS page {}: {} shown, {} drawn", page.number, shown.len(), placed.len());
            }
            continue;
        };
        let before = written;
        // the glyphs of each piece of such a font: where, and what
        let mut of_span: HashMap<(usize, usize), Vec<Rewritten>> = HashMap::new();
        // (pieces of a nameless font: letters of a formula, whatever font
        // and size pdftohtml gives them)
        let mut drawn_letters: Vec<(usize, usize)> = Vec::new();
        for (&(f, code), at) in drawn.iter().zip(&placed) {
            let info = &glyphs.fonts[f];
            // (a blank is no character of its piece — unless it is a sign
            // by its place: one font's table gives its sum sign as a blank)
            if !info.misnamed() || (info.blank(code) && info.slot_text(code).is_none_or(|t| t.trim().is_empty())) {
                continue;
            }
            let (x, y) = (1.5 * at.x, 1.5 * at.y);
            // (of two pieces at the glyph's place, a glyph without a
            // character that gets a name is of the one without characters,
            // and one that has a character of the other: the arrow over
            // a p that begins "p, t p, t", with a nameless piece at the
            // same place)
            let has_character = matches!(info.glyph(code), crate::glyphs::Glyph::Known(t) if !t.trim().is_empty() && !t.contains('\u{fffd}'));
            let gets_name = !has_character && info.slot_text(code).is_some_and(|t| !t.trim().is_empty());
            let mut best: Option<((usize, usize), f32)> = None;
            for (li, line) in page.lines.iter().enumerate() {
                for (si, s) in line.spans.iter().enumerate() {
                    // (a nameless font goes by any name in pdftohtml's
                    // text: its glyphs are the pieces without a character)
                    let its_font = if info.nameless() { s.text.contains('\u{fffd}') } else { same(&info.base, &families[s.font]) };
                    if !its_font || y < s.top - 3.0 || y > s.bottom() + 3.0 {
                        continue;
                    }
                    // (a glyph that starts at the right edge of one piece
                    // and the left edge of the next is the next one's)
                    let off = (s.left - x).max(x - (s.right() - 1.0).max(s.left)).max(0.0);
                    let nameless = s.text.contains('\u{fffd}') && s.text.trim().chars().all(|c| c == '\u{fffd}');
                    let other_kind = !info.nameless() && ((gets_name && !s.text.contains('\u{fffd}') && !s.text.trim().is_empty()) || (has_character && nameless));
                    let score = f32::from(x >= s.right() - 1.5) + 0.01 * (x - s.left).abs() + 0.5 * f32::from(other_kind);
                    if off <= 1.5 && best.is_none_or(|(_, o)| score < o) {
                        best = Some(((li, si), score));
                    }
                }
            }
            match best {
                Some((span, _)) => {
                    if info.nameless() {
                        drawn_letters.push(span);
                    }
                    of_span.entry(span).or_default().push((x, info.slot_text(code)))
                }
                None => {
                    left += 1;
                    if debug {
                        eprintln!("SLOTS page {}: no piece for {} {code} at {x:.0},{y:.0}", page.number, info.base);
                    }
                }
            }
        }
        // A glyph that gets a name, found in a piece that has a character
        // for each of its other glyphs: the arrow over a letter, drawn at
        // the letter's place, whose nameless character pdftohtml put at
        // the end of the piece before. That character goes, and the glyph
        // is a piece of its own where it is drawn.
        let mut strays: Vec<(f32, String, usize)> = Vec::new();
        for (&(li, si), found) in of_span.iter_mut() {
            let s = &page.lines[li].spans[si];
            let chars = s.text.chars().filter(|c| !c.is_whitespace()).count();
            let named = found.iter().filter(|f| f.1.as_deref().is_some_and(|t| !t.trim().is_empty())).count();
            // (a letter that gets a name is no such mark: the ℓ left out
            // of "k m", below)
            let letters = found.iter().any(|f| f.1.as_deref().is_some_and(|t| t.chars().any(char::is_alphabetic)));
            if chars > 0 && found.len() > chars && named == found.len() - chars && !s.text.contains('\u{fffd}') && !letters {
                let (out, keep): (Vec<Rewritten>, Vec<Rewritten>) = std::mem::take(found).into_iter().partition(|f| f.1.as_deref().is_some_and(|t| !t.trim().is_empty()));
                strays.extend(out.into_iter().filter_map(|f| Some((f.0, f.1?, s.font))));
                *found = keep;
            }
        }
        let mut emptied: Vec<(usize, usize)> = Vec::new();
        for (x, name, font) in strays {
            // the nearest piece that has a nameless character too many
            let donor = (0..page.lines.len())
                .flat_map(|li| (0..page.lines[li].spans.len()).map(move |si| (li, si)))
                .filter(|&(li, si)| {
                    let s = &page.lines[li].spans[si];
                    // (of the glyph's own font)
                    families.get(s.font) == families.get(font) && s.text.contains('\u{fffd}') && s.text.chars().filter(|c| !c.is_whitespace()).count() > of_span.get(&(li, si)).map_or(0, Vec::len)
                })
                .map(|(li, si)| {
                    let s = &page.lines[li].spans[si];
                    ((li, si), (s.left - x).max(x - s.right()).max(0.0))
                })
                .filter(|&((li, si), away)| away <= 4.0 * sizes.get(page.lines[li].spans[si].font).copied().unwrap_or(10.0))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let Some(((li, si), _)) = donor else { continue };
            if debug {
                eprintln!("SLOTS page {}: stray {name:?} at {x:.0} takes a place of {:?}", page.number, page.lines[li].spans[si].text);
            }
            let s = &mut page.lines[li].spans[si];
            if let Some(at) = s.text.rfind('\u{fffd}') {
                s.text.replace_range(at..at + '\u{fffd}'.len_utf8(), "");
            }
            let mut piece = s.clone();
            // (the arrow over a vector as a mark that finds its letter)
            piece.text = if name == "~" { "\u{20d7}".to_string() } else { name };
            (piece.left, piece.width) = (x, (0.45 * sizes.get(piece.font).copied().unwrap_or(10.0)).max(1.0));
            if s.text.trim().is_empty() {
                emptied.push((li, si));
            }
            page.lines[li].spans.push(piece);
            written += 1;
        }
        let mut split_off: Vec<(usize, Span)> = Vec::new();
        for ((li, si), mut found) in of_span {
            let s = &mut page.lines[li].spans[si];
            found.sort_by(|a, b| a.0.total_cmp(&b.0));
            // (a piece that is all blank: its glyphs are what it holds)
            if s.text.trim().is_empty() {
                let text: String = found.iter().filter_map(|f| f.1.as_deref()).collect();
                if !text.trim().is_empty() {
                    written += found.len();
                    s.text = text;
                }
                continue;
            }
            // (more glyphs than characters: the letter under an arrow is
            // drawn at the arrow's place and has a piece of its own. Where
            // the piece has as many characters without a name as glyphs
            // that get one, each takes its glyph's, in their order)
            let named: Vec<&str> = found.iter().filter_map(|f| f.1.as_deref()).collect();
            // (… or all its glyphs get one and the same: the pieces of a
            // tall bar, drawn one over the other)
            let alike = found.len() > 1 && found.iter().all(|f| f.1.is_some() && f.1 == found[0].1) && s.text.contains('\u{fffd}') && s.text.trim().chars().all(|c| c == '\u{fffd}');
            if alike {
                s.text = found[0].1.clone().unwrap_or_default();
                written += 1;
                continue;
            }
            // (an empty piece of math letters taken for an ϵ holds other
            // glyphs that get names: ℓℓ′ of δ_{ℓℓ′} in the solutions manual)
            if s.text.trim() == "ϵ" && found.len() > 1 && found.iter().all(|f| f.1.as_deref().is_some_and(|t| !t.trim().is_empty())) {
                s.text = found.iter().filter_map(|f| f.1.as_deref()).collect();
                written += found.len();
                continue;
            }
            if s.text.chars().filter(|c| !c.is_whitespace()).count() != found.len() && !named.is_empty() && s.text.chars().filter(|c| *c == '\u{fffd}').count() == named.len() {
                let mut names = named.iter();
                s.text = s.text.chars().map(|c| if c == '\u{fffd}' { names.next().map_or(String::new(), |t| t.to_string()) } else { c.to_string() }).collect();
                written += named.len();
                continue;
            }
            // (… or the glyphs that get a name are left out of the piece's
            // characters, each as a blank or without a trace: the ℓ of a
            // font cut down to the glyphs used, "k m" for kℓm and "j " for
            // jℓ in the solutions manual's indices. The others take the
            // piece's characters in their order; the ϵ is left to
            // `restore_epsilons`)
            let unnamed = found.iter().filter(|f| f.1.is_none()).count();
            if !named.is_empty() && !s.text.contains('\u{fffd}') && !named.iter().any(|t| t.contains('ϵ')) && s.text.chars().filter(|c| !c.is_whitespace()).count() == unnamed {
                let mut chars = s.text.chars().peekable();
                let mut text = String::new();
                for f in &found {
                    match f.1.as_deref() {
                        Some(t) => {
                            // (a blank where it stands is its place)
                            if chars.peek().is_some_and(|c| c.is_whitespace()) {
                                chars.next();
                            }
                            text.push_str(t);
                        }
                        None => {
                            for c in chars.by_ref() {
                                text.push(c);
                                if !c.is_whitespace() {
                                    break;
                                }
                            }
                        }
                    }
                }
                text.extend(chars);
                written += named.len();
                s.text = text;
                continue;
            }
            // (… or a piece of the big-symbol font with more glyphs than
            // characters, each of which gets a name: a glyph whose code is
            // a control character, the root sign at code 10 of the
            // solutions manual's renumbered font, is left out of the text
            // and its place is in the piece before, "[" with "√" behind
            // it. Each glyph is a piece of its own where it is drawn — not
            // the pieces of a tall bracket, drawn one over the other.)
            if families[s.font].to_uppercase().starts_with("CMEX") && found.len() > s.text.chars().filter(|c| !c.is_whitespace()).count() && named.len() == found.len() && named.iter().all(|t| !t.trim().is_empty()) && found.windows(2).all(|w| w[1].0 - w[0].0 > 2.0) {
                let right = s.right();
                let template = s.clone();
                for (k, f) in found.iter().enumerate() {
                    let mut piece = template.clone();
                    piece.text = f.1.clone().unwrap_or_default();
                    piece.left = f.0;
                    piece.width = (found.get(k + 1).map_or(right, |n| n.0) - f.0).max(1.0);
                    if k == 0 {
                        *s = piece;
                    } else {
                        split_off.push((li, piece));
                    }
                }
                written += found.len();
                continue;
            }
            if s.text.chars().filter(|c| !c.is_whitespace()).count() != found.len() {
                left += found.len();
                if debug {
                    eprintln!("SLOTS page {}: {:?} of {} has {} glyphs: {:?}", page.number, s.text, families[s.font], found.len(), found);
                }
                continue;
            }
            // (each character is one glyph, in their order; a glyph that
            // is to stay keeps its character, a space its place)
            let mut glyph = found.iter();
            let mut text = String::new();
            for c in s.text.chars() {
                match if c.is_whitespace() { None } else { glyph.next() } {
                    Some((_, Some(t))) => text.push_str(t),
                    _ => text.push(c),
                }
            }
            if text.trim() != s.text.trim() {
                written += found.len();
                s.text = if text.trim().is_empty() { String::new() } else { text };
            }
        }
        for (li, piece) in split_off {
            page.lines[li].spans.push(piece);
        }
        for (li, si) in drawn_letters {
            let s = &mut page.lines[li].spans[si];
            // (a piece given no height at all stands on its line's foot: it
            // is a letter of the book's own size there)
            let flat = s.height < 2.0;
            let want = if flat { body } else { 1.1 * s.height };
            let near = |k: &usize| (sizes[*k] - want).abs();
            if let Some(k) = (0..families.len()).filter(|&k| families[k].starts_with("CMMI")).min_by(|a, b| near(a).total_cmp(&near(b))).filter(|_| !s.text.contains('\u{fffd}')) {
                s.font = k;
                if flat {
                    (s.top, s.height) = (s.top - 0.75 * sizes[k], 0.87 * sizes[k]);
                }
            }
        }
        // (TeX's big slash, "1/n²" under a root sign: a sign of the line
        // like any other, in the upright type of its size and on the
        // line, not a tall sign whose box stands a line higher)
        for line in page.lines.iter_mut() {
            for s in line.spans.iter_mut().filter(|s| s.text.trim() == "/" && families[s.font].to_uppercase().starts_with("CMEX")) {
                let size = sizes[s.font];
                let near = |k: &usize| (sizes[*k] - size).abs();
                if let Some(k) = (0..families.len()).filter(|&k| families[k].starts_with("CMR")).min_by(|a, b| near(a).total_cmp(&near(b))) {
                    (s.font, s.top, s.height) = (k, s.top + size, 0.93 * sizes[k]);
                    written += 1;
                }
            }
        }
        emptied.sort_unstable_by(|a, b| b.cmp(a));
        for (li, si) in emptied {
            if page.lines[li].spans[si].text.trim().is_empty() {
                page.lines[li].spans.remove(si);
            }
        }
        // (the page's lines were made of its pieces before the signs were
        // known for what they are — which line a display's sum or integral
        // sign is of goes by the sign: they are made again)
        if written > before && one_column {
            let spans: Vec<Span> = std::mem::take(&mut page.lines).into_iter().flat_map(|l| l.spans).collect();
            page.lines = group_lines(spans, &|s| sizes.get(s.font).copied().unwrap_or(s.height), &|s| families.get(s.font).is_some_and(|f| f.starts_with("CMEX")));
        }
    }
    if debug {
        eprintln!("SLOTS {written} glyphs written by their places in the font, {left} left");
    }
}

/// TeX's ϵ among other letters. In a PDF that does not say what its
/// letters mean pdftohtml has no character for the ϵ of the math italic
/// font: alone it comes as an empty piece (see [`parse_xml_with`]), among
/// other letters of its font it is left out without a trace, "iH/" for
/// "iϵH/". The PDF's own list of the glyphs it draws has it, and the
/// page's drawing says where each glyph stands: the ϵ is written into its
/// piece, where it stands among the piece's letters. A piece whose letters
/// and glyphs do not count the same with it is left alone.
fn restore_epsilons(doc: &mut Doc, path: &Path, parts: &[(usize, String)]) {
    if !doc.fonts.iter().any(|f| f.family.to_uppercase().starts_with("CMMI")) {
        return;
    }
    let (Some(first), Some(last)) = (doc.pages.first().map(|p| p.number), doc.pages.last().map(|p| p.number)) else { return };
    let Some(glyphs) = crate::glyphs::read_where(path, first, last, &|font, code| font.unnamed_epsilon(code)) else { return };
    let debug = std::env::var_os("PDF2MD_GLYPHDEBUG").is_some();
    let mut uses: Vec<Vec<Placed>> = Vec::new();
    for (pages, svg) in parts {
        let mut of_part = parse_svg_uses(svg);
        of_part.resize_with(*pages, Vec::new);
        uses.append(&mut of_part);
    }
    let families: Vec<String> = doc.fonts.iter().map(|f| f.family.clone()).collect();
    let same = |base: &str, family: &str| base == family || base.strip_prefix(family).is_some_and(|rest| rest.starts_with('-'));
    let (mut written, mut left) = (0, 0);
    for (page, placed) in doc.pages.iter_mut().zip(uses) {
        let Some(shown) = glyphs.pages.get(&page.number) else { continue };
        // (a space is a glyph that draws nothing: it may not be in the SVG)
        let Some(drawn) = glyphs.drawn(shown, &placed.iter().map(|g| g.font).collect::<Vec<_>>()) else {
            if debug {
                eprintln!("EPSILON page {}: {} shown, {} drawn", page.number, shown.len(), placed.len());
            }
            continue;
        };
        let at = |k: usize| (1.5 * placed[k].x, 1.5 * placed[k].y);
        // the pieces an ϵ stands in, each with the height of its line
        let mut pieces: Vec<(usize, usize, f32)> = Vec::new();
        for gi in (0..drawn.len()).filter(|&gi| glyphs.fonts[drawn[gi].0].unnamed_epsilon(drawn[gi].1)) {
            let (x, y) = at(gi);
            let base = &glyphs.fonts[drawn[gi].0].base;
            let mut best: Option<((usize, usize), f32)> = None;
            for (li, line) in page.lines.iter().enumerate() {
                for (si, s) in line.spans.iter().enumerate() {
                    if !same(base, &families[s.font]) || y < s.top - 3.0 || y > s.bottom() + 3.0 {
                        continue;
                    }
                    // (a glyph that starts at the right edge of one piece
                    // and the left edge of the next is the next one's)
                    let off = (s.left - x).max(x - (s.right() - 1.0).max(s.left)).max(0.0);
                    let score = f32::from(x >= s.right() - 1.5) + 0.01 * (x - s.left).abs();
                    if off <= 1.5 && best.is_none_or(|(_, o)| score < o) {
                        best = Some(((li, si), score));
                    }
                }
            }
            match best {
                Some(((li, si), _)) if !pieces.iter().any(|p| (p.0, p.1) == (li, si)) => pieces.push((li, si, y)),
                Some(_) => {}
                None => {
                    left += 1;
                    if debug {
                        eprintln!("EPSILON page {}: no piece at {x:.0},{y:.0}", page.number);
                    }
                }
            }
        }
        for (li, si, y) in pieces {
            let s = &page.lines[li].spans[si];
            // its glyphs, left to right (those on the ϵ's line: the row of
            // a limit set right over it is another piece): which are the ϵ
            let mut inside: Vec<(f32, bool)> = (0..drawn.len())
                .filter(|&k| same(&glyphs.fonts[drawn[k].0].base, &families[s.font]))
                .filter(|&k| at(k).0 >= s.left - 1.5 && at(k).0 < s.right() - 0.5 && (at(k).1 - y).abs() <= 0.8)
                .map(|k| (at(k).0, glyphs.fonts[drawn[k].0].unnamed_epsilon(drawn[k].1)))
                .collect();
            inside.sort_by(|a, b| a.0.total_cmp(&b.0));
            let letters = s.text.chars().filter(|c| !c.is_whitespace()).count();
            let lost = inside.iter().filter(|g| g.1).count();
            if letters == inside.len() {
                continue;
            }
            if letters + lost != inside.len() {
                left += lost;
                if debug {
                    eprintln!("EPSILON page {}: {:?} has {} glyphs, {lost} of them ϵ", page.number, s.text, inside.len());
                }
                continue;
            }
            let (mut text, mut g) = (String::new(), 0);
            for c in s.text.chars() {
                if !c.is_whitespace() {
                    while inside.get(g).is_some_and(|i| i.1) {
                        text.push('ϵ');
                        g += 1;
                    }
                    g += 1;
                }
                text.push(c);
            }
            text.extend(inside[g.min(inside.len())..].iter().filter(|i| i.1).map(|_| 'ϵ'));
            page.lines[li].spans[si].text = text;
            written += lost;
        }
    }
    if debug {
        eprintln!("EPSILON {written} written into their pieces, {left} left");
    }
}

thread_local! {
    /// The pages of each PDF (by its path) whose glyphs could not be
    /// restored and that hold a glyph of a formula left blank: their
    /// equations are taken as the second reader reads them (see
    /// [`blind_pages`] and `second::read`).
    static BLIND: std::cell::RefCell<HashMap<String, std::collections::HashSet<u32>>> = Default::default();
}

/// The pages of the PDF at `path` whose formulas have glyphs the PDF does
/// not name and that could not be restored from its fonts and drawing:
/// Zangwill's pages 115, 331, 369 and 846, where ε, ≫, ∫ and the primes
/// came out blank ("4π_0", "r  R", "( )").
pub fn blind_pages(path: &Path) -> std::collections::HashSet<u32> {
    BLIND.with_borrow(|b| b.get(&path.to_string_lossy().to_string()).cloned().unwrap_or_default())
}

/// Write the glyphs pdftohtml left out into the empty pieces of text it
/// gave for them. What each glyph is, the PDF's fonts say by its name
/// ([`crate::glyphs`]); where it is, the SVG says: both list the glyphs of
/// a page in the order they are drawn. A page where the two do not count
/// the same number of glyphs is left alone.
fn restore_glyphs(doc: &mut Doc, path: &Path, parts: &[(usize, String)], lost: &HashMap<String, bool>) {
    use crate::glyphs::Glyph;
    let (Some(first), Some(last)) = (doc.pages.first().map(|p| p.number), doc.pages.last().map(|p| p.number)) else { return };
    let Some(glyphs) = crate::glyphs::read(path, first, last) else { return };
    let debug = std::env::var_os("PDF2MD_GLYPHDEBUG").is_some();
    // (=all: every glyph of every font, with its place)
    let debug_all = std::env::var("PDF2MD_GLYPHDEBUG").is_ok_and(|v| v == "all");
    let mut uses: Vec<Vec<Placed>> = Vec::new();
    for (pages, svg) in parts {
        let mut of_part = parse_svg_uses(svg);
        of_part.resize_with(*pages, Vec::new);
        uses.append(&mut of_part);
    }
    let families: Vec<String> = doc.fonts.iter().map(|f| f.family.strip_prefix("CMEX/").unwrap_or(&f.family).to_string()).collect();
    let extension: Vec<bool> = doc.fonts.iter().map(|f| f.family.starts_with("CMEX/")).collect();
    let kept: Vec<bool> = doc.fonts.iter().map(|f| lossy(&f.family, lost).is_some()).collect();
    let same = |base: &str, family: &str| base == family || base.strip_prefix(family).is_some_and(|rest| rest.starts_with('-'));
    let (mut filled, mut missed, mut pages_off) = (0, 0, 0);
    let fonts = doc.fonts.clone();
    let mut blind = std::collections::HashSet::new();
    for (page, placed) in doc.pages.iter_mut().zip(uses) {
        let Some(shown) = glyphs.pages.get(&page.number) else { continue };
        // (a space is a glyph that draws nothing: it may not be in the SVG)
        let Some(drawn) = glyphs.drawn(shown, &placed.iter().map(|g| g.font).collect::<Vec<_>>()) else {
            pages_off += 1;
            if debug {
                eprintln!("GLYPHS page {}: {} shown, {} drawn", page.number, shown.len(), placed.len());
            }
            // (a page left so with a glyph of a formula blank: its formulas
            // lack letters the rules cannot know)
            let blank = |s: &Span| fonts.get(s.font).is_some_and(|f| f.math && !f.family.starts_with("CMEX")) && s.text.chars().all(|c| c.is_whitespace() || c == '\u{fffd}');
            if page.lines.iter().flat_map(|l| &l.spans).any(blank) {
                blind.insert(page.number);
            }
            continue;
        };
        // An arrow or stroke over a figure or letter of the text font (the
        // 0 of "(m, 0⃗)", which stands in a piece of prose, "0, 0"): the
        // character under it is cut out of its piece and is math, so the
        // arrow finds it. It is the glyph drawn right after the arrow.
        let px = |k: usize| (1.5 * placed[k].x, 1.5 * placed[k].y);
        for gi in 0..drawn.len().saturating_sub(1) {
            let (f, code) = drawn[gi];
            if !matches!(glyphs.fonts[f].glyph(code), Glyph::Lost(t) if OVER.contains(&t)) || lossy(&glyphs.fonts[f].base, lost).is_none() {
                continue;
            }
            let (bf, bcode) = drawn[gi + 1];
            let base_font = &glyphs.fonts[bf];
            let Glyph::Known(letter) = base_font.glyph(bcode) else { continue };
            let (xb, yb) = px(gi + 1);
            if is_math_font(&base_font.base) || letter.chars().count() != 1 || !letter.chars().all(char::is_alphanumeric) || (xb - px(gi).0).abs() > 12.0 {
                continue;
            }
            let found = page.lines.iter().enumerate().find_map(|(li, line)| {
                let si = line.spans.iter().position(|s| same(&base_font.base, &families[s.font]) && xb >= s.left - 1.5 && xb < s.right() - 0.5 && yb >= s.top - 3.0 && yb <= s.bottom() + 3.0)?;
                Some((li, si))
            });
            let Some((li, si)) = found else { continue };
            let span = page.lines[li].spans[si].clone();
            // the glyphs of the piece, left to right: the letter is one of
            // them, and the piece's characters are those glyphs
            let mut inside: Vec<usize> = (0..drawn.len())
                .filter(|&k| glyphs.fonts[drawn[k].0].base == base_font.base && !matches!(glyphs.fonts[drawn[k].0].glyph(drawn[k].1), Glyph::Known(t) if t.trim().is_empty()))
                .filter(|&k| px(k).0 >= span.left - 1.5 && px(k).0 < span.right() - 0.5 && (px(k).1 - yb).abs() <= 0.5)
                .collect();
            inside.sort_by(|&a, &b| px(a).0.total_cmp(&px(b).0));
            let chars: Vec<(usize, char)> = span.text.char_indices().filter(|(_, c)| !c.is_whitespace()).collect();
            let Some(rank) = inside.iter().position(|&k| k == gi + 1) else { continue };
            if chars.len() != inside.len() || chars[rank].1.to_string() != letter || chars.len() < 2 {
                continue;
            }
            // a math font of the piece's size, for the letter
            let size = doc.fonts.get(span.font).map_or(0.0, |f| f.size);
            let Some(math) = doc.fonts.iter().position(|f| f.math && lossy(&f.family, lost) == Some(false) && (f.size - size).abs() < 0.5) else { continue };
            let at = chars[rank].0;
            let after = at + chars[rank].1.len_utf8();
            let next_x = inside.get(rank + 1).map_or(span.right(), |&k| px(k).0);
            let mut pieces = Vec::new();
            for (text, left, right, font) in [(&span.text[..at], span.left, xb, span.font), (&span.text[at..after], xb, next_x, math), (&span.text[after..], next_x, span.right(), span.font)] {
                if !text.trim().is_empty() {
                    let mut piece = span.clone();
                    (piece.text, piece.left, piece.width, piece.font) = (text.to_string(), left, (right - left).max(1.0), font);
                    pieces.push(piece);
                }
            }
            page.lines[li].spans.splice(si..=si, pieces);
        }
        // the glyphs of each piece of text, in pdftohtml's pixels
        // (each with its code in the font)
        type Shown = Vec<(Placed, Glyph, u8)>;
        let mut of_span: HashMap<(usize, usize), Shown> = HashMap::new();
        for (&(f, code), at) in drawn.iter().zip(&placed) {
            let info = &glyphs.fonts[f];
            if debug_all {
                eprintln!("GLYPH page {} {:6.1} {:6.1} {} {code} {:?} {:?}", page.number, 1.5 * at.x, 1.5 * at.y, info.base, info.name(code), info.glyph(code));
            }
            if lossy(&info.base, lost).is_none() {
                continue;
            }
            let glyph = info.glyph(code);
            if debug && glyph == Glyph::Unknown {
                eprintln!("GLYPHS unknown {} {:?} {code}", info.base, info.name(code));
            }
            let at = Placed { x: 1.5 * at.x, y: 1.5 * at.y, ink: (1.5 * at.ink.0, 1.5 * at.ink.1, 1.5 * at.ink.2), font: at.font };
            // the piece of this font the glyph starts in (its base line is
            // inside the piece's box, or at its top: big symbols hang)
            let mut best: Option<((usize, usize), f32)> = None;
            for (li, line) in page.lines.iter().enumerate() {
                for (si, s) in line.spans.iter().enumerate() {
                    if !kept[s.font] || !same(&info.base, &families[s.font]) || at.y < s.top - 3.0 || at.y > s.bottom() + 3.0 {
                        continue;
                    }
                    // (a glyph that starts at the right edge of one piece
                    // and the left edge of the next is the next one's)
                    let off = (s.left - at.x).max(at.x - (s.right() - 1.0).max(s.left)).max(0.0);
                    let score = f32::from(at.x >= s.right() - 1.5) + 0.01 * (at.x - s.left).abs();
                    if off <= 1.5 && best.is_none_or(|(_, o)| score < o) {
                        best = Some(((li, si), score));
                    }
                }
            }
            match best {
                Some((span, _)) => of_span.entry(span).or_default().push((at, glyph, code)),
                None if matches!(glyph, Glyph::Lost(_)) => {
                    missed += 1;
                    if debug {
                        eprintln!("GLYPHS page {}: no place for {glyph:?} of {} at {:.0},{:.0}", page.number, info.base, at.x, at.y);
                    }
                }
                None => {}
            }
        }
        // (the pieces of a line from its end, so that one cut into its
        // glyphs leaves the places of those before it)
        let mut spans: Vec<_> = of_span.into_iter().collect();
        spans.sort_by_key(|s| std::cmp::Reverse(s.0));
        // big symbols written, to be hung where they are drawn: line, the
        // piece's place as pdftohtml gave it, the top of what is drawn
        let mut hung: Vec<(usize, f32, f32, f32)> = Vec::new();
        // (strokes found again, to be joined to the sign they are drawn
        // through: line, piece, where the stroke begins)
        let mut strokes: Vec<(usize, usize, f32)> = Vec::new();
        for ((li, si), mut found) in spans {
            if !found.iter().any(|(_, g, _)| matches!(g, Glyph::Lost(_))) {
                continue;
            }
            found.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
            // A glyph whose character the font's table lacks may stand in
            // the text all the same, as the character of its code where
            // that is one of the keyboard's: the Γ of a font of math
            // letters at the place of the quotation mark, Σ at "#". In a
            // font of symbols such a character is that glyph: it is
            // written right, and no longer lost.
            if doc.fonts.get(page.lines[li].spans[si].font).is_some_and(|f| f.math) {
                let text = &mut page.lines[li].spans[si].text;
                for (_, g, code) in found.iter_mut() {
                    let Glyph::Lost(t) = *g else { continue };
                    let raw = char::from(*code);
                    if !(raw.is_ascii_punctuation() && !"()[]{}|/+-=<>.,;:!*".contains(raw)) || OVER.contains(&t) {
                        continue;
                    }
                    if let Some(at) = text.find(raw) {
                        text.replace_range(at..at + 1, t);
                        *g = Glyph::Known(t.to_string());
                    }
                }
            }
            let lost_here = found.iter().filter(|(_, g, _)| matches!(g, Glyph::Lost(_))).count();
            if lost_here == 0 {
                continue;
            }
            // (a glyph nothing is known of is left out)
            let found: Vec<(Placed, bool, String)> = found
                .into_iter()
                .filter_map(|(at, g, _)| match g {
                    Glyph::Known(t) => Some((at, false, clean_text(&t))),
                    Glyph::Lost(t) => Some((at, true, t.to_string())),
                    Glyph::Unknown => None,
                })
                .collect();
            let span = page.lines[li].spans[si].clone();
            let over = |t: &str| OVER.contains(&t);
            // one glyph, or the glyphs of a big-symbol font (which pdftohtml
            // writes without spaces): the piece stays one
            // (one glyph: what pdftohtml wrote for it, if anything, is
            // written over. But not by an arrow or a stroke, which is
            // drawn over a letter: the ∇ under a lost arrow starts left
            // of the piece and is not among its glyphs here)
            if extension[span.font] || (found.len() == 1 && (span.text.trim().is_empty() || !over(&found[0].2))) {
                let s = &mut page.lines[li].spans[si];
                s.text = found.iter().filter(|f| f.1).map(|f| f.2.as_str()).collect();
                if let [(at, _, t)] = found.as_slice() {
                    if over(t) {
                        (s.left, s.width) = (at.ink.0, (at.ink.1 - at.ink.0).max(1.0));
                        if t == "\u{338}" {
                            strokes.push((li, si, at.ink.0));
                        }
                    }
                }
                if extension[span.font] && !s.text.is_empty() && !found.iter().any(|f| over(&f.2)) {
                    let top = found.iter().filter(|f| f.1).map(|f| f.0.ink.2).fold(f32::MAX, f32::min);
                    hung.push((li, s.left, s.top, top));
                }
                filled += lost_here;
                continue;
            }
            // Text with gaps. What pdftohtml gave must be what is known of
            // it (it knows some glyphs by their names, too).
            let given: String = span.text.split_whitespace().collect();
            let join = |with: &dyn Fn(&(Placed, bool, String)) -> bool| -> String { found.iter().filter(|f| with(f)).flat_map(|f| f.2.split_whitespace()).collect() };
            if join(&|_| true) == given {
                continue;
            }
            if !given.is_empty() && join(&|f| !f.1 || given.contains(f.2.as_str())) != given {
                // not what pdftohtml gave: its text stays, and the lost
                // glyphs are pieces of their own beside it
                if debug {
                    eprintln!("GLYPHS page {}: {:?} does not go into {:?}", page.number, found.iter().map(|f| &f.2).collect::<Vec<_>>(), span.text);
                }
                // Its text holds a letter of another font ("i" before a
                // lost Λ): where the characters it gives are, in their
                // order, the glyphs that are known, each stands where its
                // glyph is drawn, a character between them right after the
                // one before it, and the lost glyphs go in at their places.
                let known: Vec<&(Placed, bool, String)> = found.iter().filter(|f| !f.1).collect();
                let mut placed: Vec<(f32, f32, String)> = Vec::new();
                let (mut k, mut x) = (0, span.left);
                for c in given.chars() {
                    match known.get(k).filter(|f| f.2 == c.to_string()) {
                        Some(f) => {
                            x = f.0.x;
                            k += 1;
                        }
                        None => x += 0.01,
                    }
                    placed.push((x, 0.0, c.to_string()));
                }
                if k == known.len() && !found.iter().any(|f| f.1 && over(&f.2)) {
                    placed.extend(found.iter().filter(|f| f.1).map(|(at, _, t)| (at.x, 0.0, t.clone())));
                    placed.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let pieces: Vec<Span> = (0..placed.len())
                        .map(|k| {
                            let mut s = span.clone();
                            s.text = placed[k].2.clone();
                            s.left = placed[k].0;
                            s.width = (placed.get(k + 1).map_or(span.right(), |n| n.0) - s.left).max(0.5);
                            s
                        })
                        .collect();
                    page.lines[li].spans.splice(si..=si, pieces);
                    filled += lost_here;
                    continue;
                }
                let pieces: Vec<Span> = found
                    .iter()
                    .filter(|f| f.1)
                    .map(|(at, _, t)| {
                        let mut s = span.clone();
                        s.text = t.clone();
                        (s.left, s.width) = if over(t) { (at.ink.0, (at.ink.1 - at.ink.0).max(1.0)) } else { (at.x, (at.ink.1 - at.x).max(1.0)) };
                        s
                    })
                    .collect();
                page.lines[li].spans.splice(si + 1..si + 1, pieces);
                filled += lost_here;
                continue;
            }
            // each glyph is a piece of its own, where it is drawn
            let pieces: Vec<Span> = found
                .iter()
                .enumerate()
                .map(|(k, (at, _, t))| {
                    let mut s = span.clone();
                    s.text = t.clone();
                    let next = found.get(k + 1).map_or(span.right(), |n| n.0.x);
                    (s.left, s.width) = if over(t) { (at.ink.0, (at.ink.1 - at.ink.0).max(1.0)) } else { (at.x, (next - at.x).max(1.0)) };
                    s
                })
                .collect();
            page.lines[li].spans.splice(si..=si, pieces);
            filled += lost_here;
        }
        // A big symbol hangs from its base line, and pdftohtml's box for it
        // is around that line, not around the symbol; how far above, each
        // font has its own way. The box starts where the symbol is drawn
        // now, and the symbol goes to the line at or under that (as
        // `group_lines` does for TeX's), away from the limit set over it.
        let fonts = doc.fonts.clone();
        let size_of = |s: &Span| fonts.get(s.font).map_or(s.height, |f| f.size);
        let mut remake = vec![false; page.lines.len()];
        // The stroke of "≠" drawn through a sign that begins a longer piece
        // ("= 0. The corresponding group …", sign and words in one font):
        // behind that piece it would be a stroke through nothing, at the
        // end of the sentence. The sign is written struck, and the stroke
        // is done with. (A sign that is a piece of its own gets its stroke
        // where the formula is built.)
        for (li, si, x) in strokes {
            let line = &mut page.lines[li];
            let Some(sj) = (0..line.spans.len()).find(|&j| {
                let o = &line.spans[j];
                let rest = o.text.trim_start();
                j != si && rest.chars().count() > 1 && rest.chars().next().is_some_and(|c| struck(c).is_some()) && x >= o.left - 0.3 * o.height && x <= o.left + 0.5 * o.height
            }) else {
                continue;
            };
            let o = &mut line.spans[sj];
            let at = o.text.len() - o.text.trim_start().len();
            let Some(sign) = o.text[at..].chars().next() else { continue };
            let Some(new) = struck(sign) else { continue };
            o.text.replace_range(at..at + sign.len_utf8(), &new.to_string());
            line.spans[si].text.clear();
        }
        for (li, left, top, ink_top) in hung {
            let Some(si) = page.lines[li].spans.iter().position(|s| extension[s.font] && s.left == left && s.top == top) else { continue };
            let mut s = page.lines[li].spans.remove(si);
            s.top = ink_top;
            let to = (0..page.lines.len())
                .filter(|&k| k == li || !page.lines[k].spans.is_empty())
                .filter(|&k| page.lines[k].top >= s.top - 0.3 * s.height && page.lines[k].top <= s.top + 3.0 * s.height)
                .min_by(|&a, &b| page.lines[a].top.total_cmp(&page.lines[b].top))
                .unwrap_or(li);
            page.lines[to].spans.push(s);
            (remake[li], remake[to]) = (true, true);
        }
        for (k, line) in page.lines.iter_mut().enumerate() {
            if remake[k] && !line.spans.is_empty() {
                *line = Line { col: line.col, bars: std::mem::take(&mut line.bars), ..make_line_but(std::mem::take(&mut line.spans), &size_of, &|s: &Span| extension[s.font]) };
            }
        }
        page.lines.retain(|l| !l.spans.is_empty());
        page.lines.sort_by(|a, b| a.top.total_cmp(&b.top));
        // An arrow or stroke is drawn high over its letter, and its empty
        // piece may have been put with the line above: it goes to the
        // line that has a letter under it.
        let under = |line: &Line, a: &Span| {
            let mid = a.left + a.width / 2.0;
            line.spans.iter().any(|s| !OVER.contains(&s.text.as_str()) && !s.text.trim().is_empty() && s.left <= mid && s.right() >= mid && s.top < a.bottom() && s.bottom() > a.top + 0.25 * a.height)
        };
        let mut remake = vec![false; page.lines.len()];
        for li in 0..page.lines.len() {
            let mut k = 0;
            while k < page.lines[li].spans.len() {
                let a = page.lines[li].spans[k].clone();
                let stray = OVER[..2].contains(&a.text.as_str()) && !under(&page.lines[li], &a);
                let to = if stray { (0..page.lines.len()).find(|&j| j != li && under(&page.lines[j], &a)) } else { None };
                match to {
                    Some(j) => {
                        let a = page.lines[li].spans.remove(k);
                        page.lines[j].spans.push(a);
                        (remake[li], remake[j]) = (true, true);
                    }
                    None => k += 1,
                }
            }
        }
        for (k, line) in page.lines.iter_mut().enumerate() {
            if remake[k] && !line.spans.is_empty() {
                *line = Line { col: line.col, bars: std::mem::take(&mut line.bars), ..make_line_but(std::mem::take(&mut line.spans), &size_of, &|s: &Span| extension[s.font]) };
            }
        }
        page.lines.retain(|l| !l.spans.is_empty());
    }
    if debug {
        eprintln!("GLYPHS {filled} written, {missed} without a place, {pages_off} pages not counted alike; blind {blind:?}");
    }
    BLIND.with_borrow_mut(|b| b.insert(path.to_string_lossy().to_string(), blind));
}

/// The pieces of text kept for [`restore_glyphs`] that are still empty
/// stand for nothing.
fn drop_empty(doc: &mut Doc, lost: &HashMap<String, bool>) {
    let fonts = doc.fonts.clone();
    let size_of = |s: &Span| fonts.get(s.font).map_or(s.height, |f| f.size);
    let empty = |s: &Span| s.text.trim().is_empty() && fonts.get(s.font).is_some_and(|f| !f.family.starts_with("CMEX") && lossy(&f.family, lost).is_some());
    for page in doc.pages.iter_mut() {
        for line in page.lines.iter_mut() {
            if line.spans.iter().any(empty) {
                let mut spans = std::mem::take(&mut line.spans);
                spans.retain(|s| !empty(s));
                if !spans.is_empty() {
                    *line = Line { col: line.col, bars: std::mem::take(&mut line.bars), ..make_line(spans, &size_of) };
                }
            }
        }
        page.lines.retain(|l| !l.spans.is_empty());
    }
}

/// Pictures on each page of `pdftocairo -svg` output, in pdftohtml's
/// pixels: every drawn path that is not a glyph or a thin bar (fraction
/// bars and rules are used elsewhere), and every embedded image. Pieces
/// close together are one picture, and pictures side by side in a row
/// (four little diagrams) are one too.
pub fn parse_svg_figures(svg: &str) -> Vec<Vec<Figure>> {
    figures_and_pieces(svg).into_iter().map(|(figures, _)| figures).collect()
}

/// The pictures of each page, and every drawn piece (a stroke, a filled
/// shape; no glyph, no thin bar) whether it came to be part of a picture
/// or not: both in pdftohtml's pixels.
fn figures_and_pieces(svg: &str) -> Vec<(Vec<Figure>, Vec<Figure>)> {
    figures_pieces_strokes(svg).into_iter().map(|(figures, pieces, _)| (figures, pieces)).collect()
}

/// … and, third, everything drawn on the page that is no glyph: the
/// pieces, and the thin bars and black lines besides (a drawing made of
/// nothing else is found by its caption, see [`captioned_figures`]).
fn figures_pieces_strokes(svg: &str) -> Vec<(Vec<Figure>, Vec<Figure>, Vec<Figure>)> {
    let attr = |tag: &str, name: &str| -> Option<f32> {
        tag.split(&format!(" {name}=\"")).nth(1)?.split('"').next()?.trim_end_matches("px").parse().ok()
    };
    // matrix(a, b, c, d, e, f)
    let transform = |tag: &str| -> [f32; 6] {
        tag.split("transform=\"matrix(")
            .nth(1)
            .and_then(|r| r.split(')').next())
            .map(|m| {
                let v: Vec<f32> = m.split(',').filter_map(|t| t.trim().parse().ok()).collect();
                if v.len() == 6 { [v[0], v[1], v[2], v[3], v[4], v[5]] } else { [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] }
            })
            .unwrap_or([1.0, 0.0, 0.0, 1.0, 0.0, 0.0])
    };
    let apply = |m: &[f32; 6], x: f32, y: f32| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
    // (the clipping frames the drawing names, see below: they are defined
    // once for all its pages)
    let mut frames: HashMap<&str, (f32, f32, f32, f32)> = HashMap::new();
    for def in svg.split("<clipPath id=\"").skip(1) {
        let (Some(id), Some(d)) = (def.split('"').next(), def.split("</clipPath>").next().and_then(|c| c.split(" d=\"").nth(1)).and_then(|r| r.split('"').next())) else { continue };
        let nums: Vec<f32> = d.split(|c: char| c.is_ascii_alphabetic() || c.is_whitespace() || c == ',').filter_map(|t| t.parse().ok()).collect();
        let pts: Vec<(f32, f32)> = nums.chunks(2).filter(|c| c.len() == 2).map(|c| (c[0], c[1])).collect();
        if pts.len() >= 3 && !d.contains(['C', 'Q']) {
            let (l, r) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.0), b.max(p.0)));
            let (t, b) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
            frames.insert(id, (l, r, t, b));
        }
    }
    svg_pages(svg)
        .into_iter()
        .map(|page| {
            let body = page.split("</defs>").last().unwrap_or(page);
            // What is drawn inside a clipping frame shows only within it:
            // a white ground laid under a small emblem is cut to the emblem
            // but drawn far wider (over the caption and the heading that
            // follows, and off the page: they became part of the picture).
            // For each piece, by where its tag begins, the frame in force.
            let mut framed: HashMap<usize, (f32, f32, f32, f32)> = HashMap::new();
            if !frames.is_empty() {
                let mut open: Vec<Option<(f32, f32, f32, f32)>> = Vec::new();
                let mut at = 0;
                while let Some(k) = body[at..].find('<') {
                    at += k;
                    let rest = &body[at..];
                    if rest.starts_with("<g ") || rest.starts_with("<g>") {
                        let tag = &rest[..rest.find('>').unwrap_or(rest.len())];
                        let own = tag.split("clip-path=\"url(#").nth(1).and_then(|r| r.split(')').next()).and_then(|id| frames.get(id).copied());
                        // (a frame within a frame shows only where both do:
                        // the white square of a small emblem in Baumann's
                        // Fig. 4.1 is cut to itself inside the emblem's own
                        // small frame; as itself it reached off the page and
                        // over the caption, and the picture was taken for text)
                        let outer = open.last().copied().flatten();
                        let both = match (own, outer) {
                            (Some(a), Some(o)) => Some((a.0.max(o.0), a.1.min(o.1), a.2.max(o.2), a.3.min(o.3))),
                            (a, o) => a.or(o),
                        };
                        if !tag.ends_with('/') {
                            open.push(both);
                        }
                    } else if rest.starts_with("</g>") {
                        open.pop();
                    } else if rest.starts_with("<path ") || rest.starts_with("<image ") {
                        if let Some(frame) = open.last().copied().flatten() {
                            framed.insert(at, frame);
                        }
                    }
                    at += 1;
                }
            }
            let frame_of = |tag: &str, lead: usize| framed.get(&(tag.as_ptr() as usize - body.as_ptr() as usize - lead)).copied();
            // (left, right, top, bottom, is an image)
            let mut boxes: Vec<(f32, f32, f32, f32, bool)> = Vec::new();
            let mut drawn: Vec<(f32, f32, f32, f32)> = Vec::new();
            let mut strokes: Vec<(f32, f32, f32, f32)> = Vec::new();
            // (a long curved stroke: a drawing even where it is the only piece)
            let mut curves: Vec<(f32, f32, f32, f32)> = Vec::new();
            for tag in body.split("<path ").skip(1) {
                // (the outline of a clipping frame is no piece: it is drawn nowhere)
                let at = tag.as_ptr() as usize - body.as_ptr() as usize;
                if body[..at].rfind("<clipPath").is_some_and(|open| body[..at].rfind("</clipPath>").is_none_or(|close| close < open)) {
                    continue;
                }
                let frame = frame_of(tag, "<path ".len());
                let tag = format!(" {}", tag.split("/>").next().unwrap_or(""));
                if tag.contains(" id=\"") {
                    continue;
                }
                let Some(d) = tag.split(" d=\"").nth(1).and_then(|r| r.split('"').next()) else { continue };
                let nums: Vec<f32> = d
                    .split(|c: char| c.is_ascii_alphabetic() || c.is_whitespace() || c == ',')
                    .filter_map(|t| t.parse().ok())
                    .collect();
                if nums.len() < 4 {
                    continue;
                }
                let m = transform(&tag);
                let pts: Vec<(f32, f32)> = nums.chunks(2).filter(|c| c.len() == 2).map(|c| apply(&m, c[0], c[1])).collect();
                let (l, r) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.0), b.max(p.0)));
                let (t, b) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
                // (of a shape filled with the white of the paper, no
                // outline, as much as its clipping frame shows: the rest of
                // it is not there to see. The curves of a plot, cut at the
                // plot's frame, are left as drawn: their reach took the
                // numbers along the axes into the picture. But not further
                // than the numbers stand: a curve of a logarithmic plot,
                // drawn far under its frame, took the caption and half the
                // page under it (Baumann Fig. 2.6, p. 32).)
                let paper = !tag.contains("stroke=") && tag.split(" fill=\"rgb(").nth(1).and_then(|r| r.split(')').next()).is_some_and(|rgb| rgb.split(',').all(|c| c.trim() == "100%"));
                // (a side is cut only where the curve runs far past it)
                // (and one drawn off the page is no piece, as below, before it is cut)
                let off = b - t > 1200.0 || t < -50.0;
                // (a filled shape, not a stroke, shows only within its frame: cut at it,
                // the shading of a sphere drawn far wider, Baumann Fig. A.8)
                let reach: f32 = if tag.contains("stroke=") { 12.0 } else { 0.0 };
                const FAR: f32 = 60.0;
                let (l, r, t, b) = match frame {
                    Some(f) if paper && (l < f.0 - 1.0 || r > f.1 + 1.0 || t < f.2 - 1.0 || b > f.3 + 1.0) => (l.max(f.0), r.min(f.1), t.max(f.2), b.min(f.3)),
                    Some(f) if l < f.0 - FAR || r > f.1 + FAR || t < f.2 - 1.0 || b > f.3 + FAR => (
                        if l < f.0 - FAR { f.0 - reach } else { l },
                        if r > f.1 + FAR { f.1 + reach } else { r },
                        // (over the frame no axis numbers stand: cut at it, the curves
                        // leaving a plot's top came near the running head, Fig. 5.6)
                        if t < f.2 - 1.0 { f.2 } else { t },
                        if b > f.3 + FAR { f.3 + reach } else { b },
                    ),
                    _ => (l, r, t, b),
                };
                if r < l || b < t {
                    continue;
                }
                // a thin filled bar without curves: a fraction bar or rule
                let bar = !tag.contains("stroke=") && !d.contains(['C', 'Q']) && ((b - t <= 1.5) || (r - l <= 1.5));
                // a background box reaching far off the page (ebooks have
                // them) is no drawing
                let off_page = off || b - t > 1200.0 || t < -50.0;
                // a low band filled with a light tint, no outline: the
                // ground of a table's head or of an equation set on grey,
                // not a piece of a drawing (with the rules of the table
                // and the bars of its roots it made a "picture" of half
                // the table)
                let light = tag.split(" fill=\"rgb(").nth(1).and_then(|r| r.split(')').next()).is_some_and(|rgb| {
                    let v: Vec<f32> = rgb.split(',').filter_map(|c| c.trim().trim_end_matches('%').parse().ok()).collect();
                    v.len() == 3 && v.iter().all(|c| *c >= 80.0)
                });
                let band = light && !tag.contains("stroke=") && !d.contains(['C', 'Q']) && pts.len() <= 5 && b - t <= 40.0;
                if !off_page && !band && !paper {
                    strokes.push((l, r, t, b));
                }
                if !bar && !off_page && !band {
                    boxes.push((l, r, t, b, false));
                    // (a fraction bar drawn as a thin stroke is a piece of a
                    // drawing only together with something else: a formula
                    // of many stacked fractions is no drawing)
                    // (a black one: a coloured line is a line of the drawing)
                    if stroked_rule(tag.trim_start()).is_none_or(|(_, ink)| ink != [0; 3]) {
                        drawn.push((l, r, t, b));
                        if tag.contains("stroke=") && d.contains('C') && r - l >= 30.0 && b - t >= 30.0 {
                            curves.push((l, r, t, b));
                        }
                    }
                }
            }
            for tag in body.split("<image ").skip(1) {
                let tag = format!(" {}", tag.split('>').next().unwrap_or(""));
                let (Some(w), Some(h)) = (attr(&tag, "width"), attr(&tag, "height")) else { continue };
                let (x, y) = (attr(&tag, "x").unwrap_or(0.0), attr(&tag, "y").unwrap_or(0.0));
                let m = transform(&tag);
                let pts = [apply(&m, x, y), apply(&m, x + w, y + h)];
                let (l, r) = (pts[0].0.min(pts[1].0), pts[0].0.max(pts[1].0));
                let (t, b) = (pts[0].1.min(pts[1].1), pts[0].1.max(pts[1].1));
                boxes.push((l, r, t, b, true));
                strokes.push((l, r, t, b));
            }
            // pieces close together form one picture
            let mut groups: Vec<(f32, f32, f32, f32, usize, bool)> =
                boxes.iter().map(|&(l, r, t, b, img)| (l, r, t, b, 1, img)).collect();
            let near = |a: &(f32, f32, f32, f32, usize, bool), b: &(f32, f32, f32, f32, usize, bool)| {
                let gap = 12.0;
                let close = a.0 <= b.1 + gap && b.0 <= a.1 + gap && a.2 <= b.3 + gap && b.2 <= a.3 + gap;
                // side by side in a row
                let v_overlap = a.3.min(b.3) - a.2.max(b.2);
                let row = v_overlap > 0.5 * (a.3 - a.2).min(b.3 - b.2) && (b.0 - a.1).max(a.0 - b.1) < 100.0;
                close || (row && a.4 >= 2 && b.4 >= 2)
            };
            loop {
                let mut merged = false;
                'outer: for i in 0..groups.len() {
                    for j in i + 1..groups.len() {
                        if near(&groups[i], &groups[j]) {
                            let (a, b) = (groups[i], groups[j]);
                            groups[i] = (a.0.min(b.0), a.1.max(b.1), a.2.min(b.2), a.3.max(b.3), a.4 + b.4, a.5 || b.5);
                            groups.remove(j);
                            merged = true;
                            break 'outer;
                        }
                    }
                }
                if !merged {
                    break;
                }
            }
            let mut figs: Vec<Figure> = groups
                .into_iter()
                // a real picture: an image, or several strokes of some size
                // (or a wide strip of many pieces: a legend drawn as paths)
                .filter(|g| g.5 || (g.4 >= 3 && g.1 - g.0 >= 15.0 && g.3 - g.2 >= 15.0) || (g.4 >= 8 && g.1 - g.0 >= 40.0) || curves.iter().any(|p| p.0 >= g.0 - 0.1 && p.1 <= g.1 + 0.1 && p.2 >= g.2 - 0.1 && p.3 <= g.3 + 0.1))
                .filter(|g| g.5 || drawn.iter().any(|p| p.0 >= g.0 - 0.1 && p.1 <= g.1 + 0.1 && p.2 >= g.2 - 0.1 && p.3 <= g.3 + 0.1))
                .map(|g| Figure { left: g.0 * 1.5, right: g.1 * 1.5, top: g.2 * 1.5, bottom: g.3 * 1.5 })
                .collect();
            figs.sort_by(|a, b| a.top.total_cmp(&b.top));
            let pieces = drawn.iter().map(|p| Figure { left: p.0 * 1.5, right: p.1 * 1.5, top: p.2 * 1.5, bottom: p.3 * 1.5 }).collect();
            let strokes = strokes.iter().map(|p| Figure { left: p.0 * 1.5, right: p.1 * 1.5, top: p.2 * 1.5, bottom: p.3 * 1.5 }).collect();
            (figs, pieces, strokes)
        })
        .collect()
}

/// Upright strokes inside a formula: the columns of a matrix shown as a
/// line over and under each column's name, "( | v₁ | )". They are thin
/// black lines drawn up and down, a letter's height or a few, between the
/// tall brackets of the formula. Such strokes are no drawing: a "picture"
/// made of nothing else is none (the letters beside them went into it),
/// and each stroke is a piece of the formula, "|", where its middle is.
fn formula_strokes(doc: &mut Doc, segments: Vec<Vec<(f32, f32, f32, f32)>>, filled: Vec<Vec<(f32, f32, f32, f32)>>, pieces: &[Vec<Figure>]) {
    let body = doc.body_size;
    let fonts = doc.fonts.clone();
    let is_cmex = |s: &Span| fonts.get(s.font).is_some_and(|f| f.family.starts_with("CMEX"));
    let size_of = |s: &Span| fonts.get(s.font).map_or(s.height, |f| f.size);
    // (the stroke is written in the font of the formula's signs)
    let Some(font) = ["CMSY", "CMR", "CMMI"].iter().find_map(|p| fonts.iter().position(|f| f.family.starts_with(p) && (f.size - body).abs() < 0.5)) else { return };
    for (((page, segs), filled), pieces) in doc.pages.iter_mut().zip(segments).zip(filled).zip(pieces) {
        // the upright lines, those that go on from each other as one
        let mut ups: Vec<(f32, f32, f32)> = segs.iter().filter(|s| (s.0 - s.2).abs() < 0.5).map(|s| (s.0, s.1.min(s.3), s.1.max(s.3))).collect();
        ups.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut joined: Vec<(f32, f32, f32)> = Vec::new();
        for u in ups {
            match joined.last_mut().filter(|j| (j.0 - u.0).abs() < 0.5 && u.1 <= j.2 + 1.0) {
                Some(j) => j.2 = j.2.max(u.2),
                None => joined.push(u),
            }
        }
        // (a bar filled in, TeX's own rule, is a formula's only inside a
        // bra-ket: such rules also part the columns of a table of formulas)
        let drawn = joined.len();
        joined.extend(filled.iter().map(|s| (s.0, s.1.min(s.3), s.1.max(s.3))));
        let strokes: Vec<(f32, f32, f32)> = joined
            .into_iter()
            .enumerate()
            .filter(|&(k, (x, top, bottom))| {
                let tall = bottom - top;
                if tall < 0.6 * body || tall > 6.0 * body || page.grids.iter().any(|g| x >= g.xs[0] - 3.0 && x <= g.xs[g.xs.len() - 1] + 3.0 && top >= g.ys[0] - 3.0 && bottom <= g.ys[g.ys.len() - 1] + 3.0) {
                    return false;
                }
                // (a piece of a tall bracket on either side, at its height)
                // (… or an angle bracket of the symbol font in the stroke's
                // own line: the bar of a bra-ket drawn as a rule, "⟨φ, σ₁ |
                // φ, σ₂⟩", of which the text has no character at all)
                let angle = |s: &Span| fonts.get(s.font).is_some_and(|f| f.family.starts_with("CMSY")) && matches!(s.text.trim(), "h" | "i" | "⟨" | "⟩") && s.top < bottom && s.bottom() > top && tall <= 2.0 * body;
                let bracket = |s: &Span| angle(s) || (is_cmex(s) && !matches!(s.text.trim(), "X" | "P" | "Z" | "R" | "Y" | "Q" | "I" | "H") && s.top < bottom + body && s.bottom() > top - body);
                let before = page.lines.iter().flat_map(|l| &l.spans).any(|s| bracket(s) && s.right() <= x + 1.0 && x - s.right() < 12.0 * body);
                let behind = page.lines.iter().flat_map(|l| &l.spans).any(|s| bracket(s) && s.left >= x - 1.0 && s.left - x < 12.0 * body);
                // (inside the bra-ket: the nearest angle bracket before it
                // opens, the nearest behind it closes — a rule between two
                // columns of formulas has a closed one before it)
                let nearest = |left: bool| {
                    page.lines
                        .iter()
                        .flat_map(|l| &l.spans)
                        .filter(|s| angle(s) && if left { s.right() <= x + 1.0 } else { s.left >= x - 1.0 })
                        .min_by(|a, b| (a.left - x).abs().total_cmp(&(b.left - x).abs()))
                        .map(|s| s.text.trim().to_string())
                };
                let cmex_pair = |left: bool| page.lines.iter().flat_map(|l| &l.spans).any(|s| !angle(s) && bracket(s) && if left { s.right() <= x + 1.0 && x - s.right() < 12.0 * body } else { s.left >= x - 1.0 && s.left - x < 12.0 * body });
                let in_braket = matches!(nearest(true).as_deref(), Some("h" | "⟨")) && matches!(nearest(false).as_deref(), Some("i" | "⟩"));
                before && behind && (in_braket || (k < drawn && cmex_pair(true) && cmex_pair(false)))
            })
            .map(|(_, stroke)| stroke)
            .collect();
        if strokes.is_empty() {
            continue;
        }
        let is_stroke = |p: &Figure| strokes.iter().any(|&(x, top, bottom)| (p.left - x).abs() <= 1.5 && (p.right - x).abs() <= 1.5 && p.top >= top - 1.0 && p.bottom <= bottom + 1.0);
        page.figures.retain(|f| {
            let inside: Vec<&Figure> = pieces.iter().filter(|p| p.left >= f.left - 0.5 && p.right <= f.right + 0.5 && p.top >= f.top - 0.5 && p.bottom <= f.bottom + 0.5).collect();
            inside.is_empty() || !inside.iter().all(|p| is_stroke(p))
        });
        // (not where the picture stays: its strokes are the picture's)
        let free: Vec<(f32, f32, f32)> = strokes.into_iter().filter(|&(x, top, bottom)| !page.figures.iter().any(|f| x >= f.left - 1.0 && x <= f.right + 1.0 && top >= f.top - 1.0 && bottom <= f.bottom + 1.0)).collect();
        if page.lines.is_empty() {
            continue;
        }
        let mut changed = vec![false; page.lines.len()];
        for (x, top, bottom) in free {
            let c = (top + bottom) / 2.0;
            let span = Span {
                text: "|".to_string(),
                left: x - 1.5,
                top: c - 0.5 * body,
                width: 3.0,
                height: body,
                font,
                bold: false,
                italic: false,
                script: Script::Normal,
                overline: false,
            styles: Vec::new(),
                tex: None,
                link: None,
                url: None,
                url_text: None,
                link_top: None,
                picture: None,
                image_key: None,
            };
            // the line whose middle is nearest the stroke's
            let k = (0..page.lines.len())
                .min_by(|&a, &b| {
                    let ca = page.lines[a].top + page.lines[a].size / 2.0;
                    let cb = page.lines[b].top + page.lines[b].size / 2.0;
                    (ca - c).abs().total_cmp(&(cb - c).abs())
                })
                .unwrap_or(0);
            page.lines[k].spans.push(span);
            changed[k] = true;
        }
        for (k, l) in page.lines.iter_mut().enumerate() {
            if changed[k] {
                let col = l.col;
                *l = make_line_but(std::mem::take(&mut l.spans), &size_of, &|s: &Span| is_cmex(s));
                l.col = col;
            }
        }
    }
}

/// Font families that only letter the book's figures. A figure made in
/// another program and set into the book brings its own fonts (Times or
/// Helvetica in a book set in Computer Modern): a family that is no TeX
/// font, holds under a hundredth of the book's characters and stands on
/// few of its pages. None in a book with fewer than 20 pages.
fn figure_fonts(doc: &Doc) -> Vec<bool> {
    let base = |family: &str| family.trim_end_matches(|c: char| c.is_ascii_digit()).split('-').next().unwrap_or("").to_string();
    let tex = |family: &str| {
        let u = family.to_uppercase();
        ["CM", "MS", "LASY", "EU", "RSFS", "LCIRCLE", "LINE", "MT"].iter().any(|p| u.starts_with(p))
    };
    let mut chars: HashMap<String, usize> = HashMap::new();
    let mut on_pages: HashMap<String, usize> = HashMap::new();
    for page in &doc.pages {
        let mut seen: Vec<String> = Vec::new();
        for s in page.lines.iter().flat_map(|l| l.spans.iter()) {
            let Some(f) = doc.fonts.get(s.font) else { continue };
            let b = base(&f.family);
            *chars.entry(b.clone()).or_default() += s.text.chars().filter(|c| !c.is_whitespace()).count();
            if !seen.contains(&b) {
                seen.push(b);
            }
        }
        for b in seen {
            *on_pages.entry(b).or_default() += 1;
        }
    }
    let all: usize = chars.values().sum();
    let body = doc.fonts.iter().filter(|f| f.size == doc.body_size).map(|f| base(&f.family)).max_by_key(|b| chars.get(b).copied().unwrap_or(0)).unwrap_or_default();
    doc.fonts
        .iter()
        .map(|f| {
            let b = base(&f.family);
            // (not a cut of one of the book's own families: "ScalaSans" for
            // titles beside "Scala" for the text)
            let own = chars.iter().any(|(other, n)| n * 100 >= all && b.chars().take(4).eq(other.chars().take(4)));
            doc.pages.len() >= 20 && !b.is_empty() && b != body && !own && !tex(&f.family) && !f.math && chars.get(&b).copied().unwrap_or(0) * 100 < all && on_pages.get(&b).copied().unwrap_or(0) * 5 < doc.pages.len()
        })
        .collect()
}

/// Pictures told by their lettering: text in a figure font, with the
/// strokes drawn around it. A drawing of a few thin lines (a potential
/// step with its axes) is no picture by its strokes alone, but its labels
/// say it is one. Labels close together are of one picture; it reaches as
/// far as the drawn pieces near them, and takes in the pictures it meets.
fn lettered_figures(doc: &mut Doc, pieces: Vec<Vec<Figure>>) {
    let lettering = figure_fonts(doc);
    if !lettering.iter().any(|f| *f) {
        return;
    }
    let body = doc.body_size;
    for (page, pieces) in doc.pages.iter_mut().zip(pieces) {
        let labels: Vec<Figure> = page
            .lines
            .iter()
            .flat_map(|l| l.spans.iter())
            .filter(|s| lettering.get(s.font).copied().unwrap_or(false) && !s.text.trim().is_empty())
            .map(|s| Figure { left: s.left, right: s.right(), top: s.top, bottom: s.bottom() })
            // (lettering in or right beside a picture found by its strokes
            // is that picture's already)
            .filter(|l| !page.figures.iter().any(|f| l.left >= f.left - body && l.right <= f.right + body && l.top >= f.top - 1.2 * body && l.bottom <= f.bottom + 1.2 * body))
            .collect();
        if labels.is_empty() {
            continue;
        }
        let near = |a: &Figure, b: &Figure, by: f32| a.left <= b.right + by && b.left <= a.right + by && a.top <= b.bottom + by && b.top <= a.bottom + by;
        let join = |a: &Figure, b: &Figure| Figure { left: a.left.min(b.left), right: a.right.max(b.right), top: a.top.min(b.top), bottom: a.bottom.max(b.bottom) };
        // labels within four lines of each other, as one
        let mut found: Vec<Figure> = Vec::new();
        for l in labels {
            let mut all = l;
            while let Some(k) = found.iter().position(|f| near(f, &all, 4.0 * body)) {
                all = join(&all, &found.remove(k));
            }
            found.push(all);
        }
        for lettered in found {
            // (lines of sentences in such a font are text set in another
            // type, the publisher's page under its emblem: the lettering
            // of a drawing is a few words here and there)
            let sentences = page
                .lines
                .iter()
                .filter(|l| l.top >= lettered.top - 1.0 && l.top + l.size <= lettered.bottom + 1.0 && l.spans.iter().all(|s| s.text.trim().is_empty() || lettering.get(s.font).copied().unwrap_or(false)))
                .filter(|l| l.spans.iter().flat_map(|s| s.text.split_whitespace()).filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3).count() >= 6)
                .count();
            if sentences >= 3 {
                continue;
            }
            let mut area = lettered;
            let mut rest = pieces.clone();
            let mut strokes = 0;
            while let Some(k) = rest.iter().position(|p| near(p, &area, 2.0 * body) && p.bottom - p.top < 0.6 * page.height) {
                area = join(&area, &rest.remove(k));
                strokes += 1;
            }
            // (it must not have grown over the page's text: then it is the
            // lettering alone)
            let prose = |a: &Figure| page.lines.iter().filter(|l| l.size == body && l.right - l.left > 0.5 * page.width && l.top >= a.top && l.top + l.size <= a.bottom && !l.spans.iter().any(|s| lettering.get(s.font).copied().unwrap_or(false))).count();
            if prose(&area) >= 2 {
                area = lettered;
            }
            // (lettering without a stroke near it is text in another
            // font: an address, a quotation; and what stands in the frame
            // of a title is the title)
            let framed = page.frames.iter().any(|f| near(f, &lettered, 0.0));
            if strokes == 0 || framed {
                continue;
            }
            while let Some(k) = page.figures.iter().position(|f| near(f, &area, 0.0)) {
                area = join(&area, &page.figures.remove(k));
            }
            page.figures.push(area);
        }
        page.figures.sort_by(|a, b| a.top.total_cmp(&b.top));
    }
}

/// A figure's caption stands right under the figure. So what is drawn
/// between the text above and the caption is the picture, and the words
/// and letters set there are its lettering, however the drawing is made
/// and wherever its lettering stands: a capacitor of four thin lines (no
/// picture by its strokes alone: fraction bars are such strokes), the
/// name of a plot's axis a little way under the plot or beside it, two
/// diagrams side by side with "(a)" and "(b)" under them. The pictures
/// found there become one, with the lettering from their top down to the
/// caption; where none was found, the strokes right over the caption and
/// the lettering among them are the picture.
///
/// The text above ends with the lowest sentence over the caption (a line
/// of four words), heading, numbered equation, caption or page head, and
/// the lines that go on from it. Where a picture reaches up beside that
/// text, the text stands beside the picture and nothing is done. A line
/// that only begins like a caption ("Figure 4.6 shows …" in the text's
/// own type) is none.
fn captioned_figures(doc: &mut Doc, strokes: &[Vec<Figure>]) {
    if doc.gutter.is_some() {
        return;
    }
    let m = doc.body_size;
    let debug = std::env::var("PDF2MD_IMGDEBUG").is_ok();
    let typeset = doc.fonts.iter().any(|f| {
        let u = f.family.to_uppercase();
        ["CMMI", "CMSY", "CMEX", "CMR", "MSAM", "MSBM"].iter().any(|p| u.starts_with(p))
    });
    // (what is drawn at one place on page after page is the page's own
    // dress, the bar beside the running head: no stroke of a drawing)
    let place = |s: &Figure| ((s.left / 3.0).round() as i32, (s.right / 3.0).round() as i32, (s.top / 3.0).round() as i32, (s.bottom / 3.0).round() as i32);
    let mut seen: HashMap<(i32, i32, i32, i32), usize> = HashMap::new();
    for of_page in strokes {
        let mut here: Vec<(i32, i32, i32, i32)> = of_page.iter().map(place).collect();
        here.sort();
        here.dedup();
        for at in here {
            *seen.entry(at).or_default() += 1;
        }
    }
    let dress = |s: &Figure| seen.get(&place(s)).is_some_and(|n| *n >= 5 && *n * 5 >= strokes.len());
    for (page, strokes) in doc.pages.iter_mut().zip(strokes) {
        let first_top = page.lines.iter().map(|l| l.top).fold(f32::MAX, f32::min);
        // (the words of a line that run on, one after the other: the most
        // in one run. Names set apart along a plot, "conditions", "sound
        // waves", "damping", are no sentence of four words.)
        let words = |l: &Line| {
            let mut pieces: Vec<&Span> = l.spans.iter().filter(|s| !s.text.trim().is_empty()).collect();
            pieces.sort_by(|a, b| a.left.total_cmp(&b.left));
            let (mut most, mut run, mut end) = (0, 0, f32::MIN);
            for s in pieces {
                if s.left - end > 1.5 * m {
                    run = 0;
                }
                run += s.text.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3).count();
                most = most.max(run);
                end = end.max(s.right());
            }
            most
        };
        let caption = |l: &Line| {
            let t = plain_text(l);
            let t = t.trim_start();
            (t.starts_with("Fig") || t.starts_with("FIG")) && crate::links::starts_like_caption(t) && (l.size < m - 0.5 || l.spans.iter().find(|s| !s.text.trim().is_empty()).is_some_and(|s| s.bold))
        };
        let numbered = |l: &Line| plain_text(l).split_whitespace().last().is_some_and(is_eq_number);
        let mut order: Vec<usize> = (0..page.lines.len()).collect();
        order.sort_by(|&a, &b| page.lines[a].top.total_cmp(&page.lines[b].top));
        // (the lines of the text: sentences and what else ends a picture's
        // room, and the lines that go on from them, close under them and
        // not far in from where they begin)
        let mut wall = vec![false; page.lines.len()];
        let mut last: Option<usize> = None;
        for &i in &order {
            let l = &page.lines[i];
            let goes_on = last.is_some_and(|w| {
                let w = &page.lines[w];
                l.top - (w.top + w.size) < 0.6 * m && l.top > w.top && l.left <= w.left + 3.0 * m && (l.size - w.size).abs() <= 1.0
            });
            if l.top <= first_top + 0.5 || words(l) >= 4 || numbered(l) || (l.size >= 1.3 * m && words(l) >= 1) || caption(l) || goes_on {
                wall[i] = true;
                last = Some(i);
            }
        }
        let captions: Vec<usize> = order.iter().copied().filter(|&i| caption(&page.lines[i])).collect();
        for ci in captions {
            let top = page.lines[ci].top;
            let over = order.iter().filter(|&&i| wall[i] && page.lines[i].top < top - 1.0).map(|&i| page.lines[i].top + page.lines[i].size).fold(0.0, f32::max);
            if top - over < 1.5 * m {
                continue;
            }
            // (text beside a picture: left as it is)
            if page.figures.iter().any(|f| f.top < over - 2.0 && f.bottom > over + 2.0 && f.top < top) {
                continue;
            }
            let between = |f: &Figure| f.top >= over - 2.0 && f.bottom <= top + 0.5 * m && f.bottom > f.top;
            // (a picture that reaches a little way into its own caption,
            // by a part of it that does not show, ends over the caption)
            // (… and a picture that took the bar and the line of the
            // page's head along begins under them, with its own strokes
            // and the lettering in it)
            let cut = |f: &Figure| {
                let mut f = *f;
                if f.top >= over - 2.0 && f.top < top - 2.0 * m && f.bottom > top + 0.5 * m && f.bottom <= top + 3.0 * m {
                    f.bottom = top - 1.0;
                }
                let within = |s: &Figure| s.left >= f.left - 1.0 && s.right <= f.right + 1.0 && s.top >= f.top - 1.0 && s.bottom <= f.bottom + 1.0;
                if f.top >= over - 2.0 && f.bottom <= top + 0.5 * m && strokes.iter().any(|s| within(s) && dress(s)) {
                    let own = strokes.iter().filter(|s| within(s) && !dress(s)).map(|s| s.top);
                    let lettered = page.lines.iter().flat_map(|l| l.spans.iter()).filter(|s| !s.text.trim().is_empty() && s.left >= f.left - 1.0 && s.right() <= f.right + 1.0 && s.top >= f.top - 1.0 && s.bottom() <= f.bottom + 1.0).map(|s| s.top);
                    let begins = own.chain(lettered).fold(f32::MAX, f32::min);
                    if begins < f.bottom && begins > f.top + 2.0 {
                        f.top = begins;
                    }
                }
                f
            };
            // (not the page's dress, found as a "picture" of its own)
            let dressed = |f: &Figure| {
                let mut of_it = strokes.iter().filter(|s| s.left >= f.left - 1.0 && s.right <= f.right + 1.0 && s.top >= f.top - 1.0 && s.bottom <= f.bottom + 1.0).peekable();
                of_it.peek().is_some() && of_it.all(dress)
            };
            let mut found: Vec<Figure> = page.figures.iter().map(cut).filter(|f| between(f) && !dressed(f)).collect();
            // (in a typeset book an image is a picture, and stands here
            // with the lettering set around it: the numbers along the
            // axes of a map of colours)
            if typeset {
                found.extend(page.images.iter().map(|im| Figure { left: im.left, right: im.right, top: im.top, bottom: im.bottom }).filter(|f| between(f) && !page.figures.iter().any(|o| o == f)));
            }
            // (a frame drawn there is the frame of a plot, the numbers of
            // its axes in it and around it: no table)
            let framed = |g: &Grid| Figure { left: g.xs[0], right: g.xs[g.xs.len() - 1], top: g.ys[0], bottom: g.ys[g.ys.len() - 1] };
            found.extend(page.grids.iter().filter(|g| g.xs.len() == 2 && g.ys.len() == 2).map(framed).filter(|f| between(f)));
            // (the lettering: each line between, as the box of its pieces)
            // (… down from `edge`, the top of what is drawn. Over it, line
            // upon line, only what is short, or the numbers along an
            // axis, or a word or two that name it: a formula set apart
            // right over a picture is the text's)
            let letters = |edge: f32| -> Vec<Figure> {
                let boxed = |l: &Line| l.spans.iter().filter(|s| !s.text.trim().is_empty()).fold(Figure { left: f32::MAX, right: f32::MIN, top: f32::MAX, bottom: f32::MIN }, |a, s| Figure { left: a.left.min(s.left), right: a.right.max(s.right()), top: a.top.min(s.top), bottom: a.bottom.max(s.bottom()) });
                let free = |i: usize, l: &Line| !wall[i] && l.top + l.size <= top + 1.0 && l.top >= over - 1.0;
                let mut out: Vec<Figure> = page.lines.iter().enumerate().filter(|(i, l)| free(*i, l) && l.top + l.size > edge + 2.0).map(|(_, l)| boxed(l)).filter(|b| b.right > b.left).collect();
                let mut edge = edge;
                let mut above: Vec<&Line> = page.lines.iter().enumerate().filter(|(i, l)| free(*i, l) && l.top + l.size <= edge + 2.0).map(|(_, l)| l).collect();
                above.sort_by(|a, b| b.top.total_cmp(&a.top));
                for l in above {
                    let b = boxed(l);
                    let text = plain_text(l);
                    let figures = text.chars().any(|c| c.is_ascii_digit()) && text.chars().all(|c| c.is_ascii_digit() || c.is_whitespace() || ".,−-–+×◦°%".contains(c));
                    let named = text.split_whitespace().count() <= 3 && !text.contains('=') && b.right - b.left <= 0.35 * page.width && text.chars().filter(|c| c.is_alphabetic()).count() >= 3;
                    if b.right <= b.left || l.top + l.size < edge - 1.2 * m || !(b.right - b.left <= 6.0 * m || figures || named) {
                        break;
                    }
                    edge = edge.min(b.top);
                    out.push(b);
                }
                out
            };
            let join = |a: &Figure, b: &Figure| Figure { left: a.left.min(b.left), right: a.right.max(b.right), top: a.top.min(b.top), bottom: a.bottom.max(b.bottom) };
            // (from the caption upwards, as far as one thing follows the
            // other within four lines)
            let chain = |mut parts: Vec<(Figure, bool)>| -> Option<(Figure, usize, usize)> {
                parts.sort_by(|a, b| b.0.bottom.total_cmp(&a.0.bottom));
                let mut area: Option<Figure> = None;
                let (mut drawn, mut all) = (0, 0);
                for (p, stroke) in parts {
                    let reach = area.map_or(top, |a| a.top);
                    if reach - p.bottom > 4.0 * m {
                        break;
                    }
                    area = Some(area.map_or(p, |a| join(&a, &p)));
                    drawn += stroke as usize;
                    all += 1;
                }
                area.map(|a| (a, drawn, all))
            };
            if found.is_empty() {
                // (no picture: the strokes over the caption, no line
                // across the page among them, with the lettering)
                let drawn: Vec<Figure> = strokes.iter().copied().filter(|s| between(s) && s.right - s.left < 0.6 * page.width && !dress(s)).collect();
                // (the drawing reaches as high as its strokes that are no
                // flat bars: a formula set apart over it, with the bars of
                // its fractions, is not of it)
                let all: Vec<(Figure, bool)> = drawn.iter().map(|s| (*s, true)).chain(letters(over).into_iter().map(|l| (l, false))).collect();
                let Some((reach, _, _)) = chain(all) else { continue };
                let hull = drawn.iter().filter(|s| s.bottom - s.top > 2.3 && s.top >= reach.top - 0.5).map(|s| s.top).fold(f32::MAX, f32::min);
                if hull == f32::MAX {
                    continue;
                }
                let parts: Vec<(Figure, bool)> = drawn.iter().filter(|s| s.top >= hull - 1.2 * m).map(|s| (*s, true)).chain(letters(hull).into_iter().map(|l| (l, false))).collect();
                let Some((mut area, n, _)) = chain(parts) else { continue };
                area.bottom = area.bottom.min(top - crate::emit::FIGURE_ROOM - 2.0).max(area.top + 1.0);
                // (strokes: a drawing has a few, or one of some height)
                let tall = drawn.iter().any(|s| s.bottom - s.top >= m && s.top >= area.top - 0.5 && s.bottom <= area.bottom + 0.5);
                if n < 3 && !tall {
                    continue;
                }
                if page.grids.iter().any(|g| area.left >= g.xs[0] - 4.0 && area.right <= g.xs[g.xs.len() - 1] + 4.0 && area.top >= g.ys[0] - 4.0 && area.bottom <= g.ys[g.ys.len() - 1] + 4.0) {
                    continue;
                }
                if debug {
                    eprintln!("CAPTIONED page {} new {:.0}..{:.0} x {:.0}..{:.0} strokes {n}", page.number, area.left, area.right, area.top, area.bottom);
                }
                page.figures.push(area);
            } else {
                let edge = found.iter().map(|f| f.top).fold(f32::MAX, f32::min);
                // (images in a row with a name under each, portraits: the
                // names are text, as the row is written with them)
                let images = |f: &Figure| page.images.iter().any(|im| (im.left - f.left).abs() < 1.0 && (im.top - f.top).abs() < 1.0 && (im.right - f.right).abs() < 1.0 && (im.bottom - f.bottom).abs() < 1.0);
                let foot = found.iter().map(|f| f.bottom).fold(f32::MIN, f32::max);
                let named = page.lines.iter().enumerate().any(|(i, l)| {
                    let text = plain_text(l);
                    !wall[i] && l.top >= foot - 2.0 && l.top + l.size <= top + 1.0 && !text.contains('=') && text.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3).count() >= 2
                });
                if named && found.iter().all(images) {
                    continue;
                }
                let parts: Vec<(Figure, bool)> = found.iter().map(|f| (*f, true)).chain(letters(edge).into_iter().map(|l| (l, false))).collect();
                let Some((mut area, n, all)) = chain(parts) else { continue };
                // (it ends clear of its caption: a picture is cut out with
                // room around it, and the caption's first line showed at
                // its foot)
                area.bottom = area.bottom.min(top - crate::emit::FIGURE_ROOM - 2.0).max(area.top + 1.0);
                // (nothing but one picture there: it is as it was, an image
                // without lettering an image still)
                if n == 0 || (all == 1 && (page.figures.contains(&area) || !page.figures.iter().any(|f| between(&cut(f))))) {
                    continue;
                }
                // (the pictures it took in are that one now)
                let inside = |f: &Figure| f.left >= area.left - 0.5 && f.right <= area.right + 0.5 && f.top >= area.top - 0.5 && f.bottom <= area.bottom + crate::emit::FIGURE_ROOM + 1.0;
                if debug && !found.contains(&area) {
                    eprintln!("CAPTIONED page {} {:.0}..{:.0} x {:.0}..{:.0} of {} pictures", page.number, area.left, area.right, area.top, area.bottom, found.iter().filter(|f| inside(f)).count());
                }
                page.figures.retain(|f| !(between(&cut(f)) && inside(&cut(f))));
                if typeset {
                    page.images.retain(|im| !inside(&Figure { left: im.left, right: im.right, top: im.top, bottom: im.bottom }));
                }
                page.grids.retain(|g| !(g.xs.len() == 2 && g.ys.len() == 2 && inside(&framed(g))));
                page.figures.push(area);
            }
            page.figures.sort_by(|a, b| a.top.total_cmp(&b.top));
        }
    }
}

/// The labels of a picture (x₁, G₁ …) are text: take the text inside it, or
/// just around it on lines that lie within it, into the picture, and out
/// of the text flow.
fn take_figure_labels(doc: &mut Doc) {
    let m = doc.body_size;
    let tex_math = doc.fonts.iter().any(|f| {
        let u = f.family.to_uppercase();
        ["CMMI", "CMSY", "CMEX", "CMR", "MSAM", "MSBM"].iter().any(|p| u.starts_with(p))
    });
    let lettering = if tex_math { figure_fonts(doc) } else { Vec::new() };
    for page in doc.pages.iter_mut() {
        // A "picture" that would take whole lines of prose as its labels is
        // no picture (background boxes of an ebook page): drop it.
        page.figures.retain(|f| {
            // (a picture told by its lettering is one, large words in it or not)
            if page.lines.iter().flat_map(|l| l.spans.iter()).any(|s| lettering.get(s.font).copied().unwrap_or(false) && s.left >= f.left - 1.0 && s.right() <= f.right + 1.0 && s.top >= f.top - 1.0 && s.bottom() <= f.bottom + 1.0) {
                return true;
            }
            let (l, r, t, b) = (f.left - m, f.right + m, f.top - 1.2 * m, f.bottom + 1.2 * m);
            let prose = page
                .lines
                .iter()
                .filter(|line| line.top < b && line.top + line.size > t && line.left >= l && line.right <= r)
                .filter(|line| line.spans.iter().map(|s| s.text.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3).count()).sum::<usize>() >= 6)
                .count();
            // A panel of light grey with a few lines of an example on it,
            // between its formulas, is a shaded box of text and no picture
            // (the end of an example at the top of a page: three lines of
            // words, the rest formulas, and all of it went into a "picture").
            // The "picture" is the panel itself, and two lines on it or
            // more are sentences' lines, of four words at least.
            let panel = page.shades.iter().any(|(p, light)| *light >= 0.7 && (p.left - f.left).abs() <= 8.0 && (p.right - f.right).abs() <= 8.0 && (p.top - f.top).abs() <= 8.0 && (p.bottom - f.bottom).abs() <= 8.0);
            let sentences = page
                .lines
                .iter()
                .filter(|line| line.top >= f.top - 2.0 && line.top + line.size <= f.bottom + 2.0 && line.left >= f.left - 2.0 && line.right <= f.right + 2.0 && (line.size - m).abs() <= 2.0)
                .filter(|line| line.spans.iter().map(|s| s.text.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3).count()).sum::<usize>() >= 4)
                .count();
            if std::env::var("PDF2MD_IMGDEBUG").is_ok() {
                eprintln!("FIGURE page {} {:.0}..{:.0} x {:.0}..{:.0} panel {panel} sentences {sentences} prose {prose}", page.number, f.left, f.right, f.top, f.bottom);
            }
            // (… or three such lines, where the panel is drawn in a way that
            // is not known for one)
            if (panel && sentences >= 2) || sentences >= 3 {
                return false;
            }
            // Nor is a frame or rule drawn around a title (the boxed number
            // and the line under a chapter's title): the labels of a drawing
            // are never words set clearly larger than the book's text.
            // (or a number of a part alone in its frame, "II", beside the title)
            let sizes = &doc.fonts;
            let large = |s: &Span| sizes.get(s.font).map_or(s.height, |f| f.size) >= 1.3 * m;
            let titled = page.lines.iter().any(|line| {
                line.size >= 1.3 * m
                    && line.top >= t
                    && line.top + line.size <= b
                    && line.left >= l
                    && line.right <= r
                    && line.spans.iter().any(|s| s.text.split_whitespace().any(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3))
            }) || page.lines.iter().flat_map(|line| line.spans.iter()).any(|s| {
                large(s) && s.left >= f.left - 1.0 && s.right() <= f.right + 1.0 && s.top >= f.top - 0.5 * s.height && s.bottom() <= f.bottom + 0.5 * s.height && s.text.trim().chars().all(|c| "IVXLN0123456789".contains(c)) && !s.text.trim().is_empty()
            });
            prose <= 3 && !titled
        });
        let bottoms: Vec<(f32, f32, f32)> = page.figures.iter().map(|f| (f.left, f.right, f.bottom)).collect();
        let boxes: Vec<(f32, f32, f32, f32)> = page.figures.iter().map(|f| (f.left, f.right, f.top, f.bottom)).collect();
        for (fi, f) in page.figures.iter_mut().enumerate() {
            let (l, r, t, b) = (f.left - m, f.right + m, f.top - 1.2 * m, f.bottom + 1.2 * m);
            // A word or two alone on a line, no line of text right over or
            // under them: where they stand at the side of a picture, within
            // its height, they name an axis ("time" at the arrow's end).
            let solitary: Vec<bool> = page
                .lines
                .iter()
                .map(|line| {
                    let text = plain_text(line);
                    let text = text.trim();
                    let words = text.split_whitespace().count();
                    (1..=2).contains(&words)
                        && text.chars().count() <= 14
                        && text.chars().all(|c| c.is_alphabetic() || c == ' ')
                        && !page.lines.iter().any(|o| !std::ptr::eq(o, line) && (o.top - line.top).abs() < 1.6 * m && o.left < line.right + m && o.right > line.left - m)
                })
                .collect();
            let first_top = page.lines.iter().map(|l| l.top).fold(f32::MAX, f32::min);
            for (li, line) in page.lines.iter_mut().enumerate() {
                // the picture's caption ("Fig. 3.6 …", "Table 5.1 …") is text
                if crate::links::starts_like_caption(&plain_text(line)) {
                    continue;
                }
                // (nor is the page's first line, wholly over the picture, a
                // label of it: the running head and the page's number,
                // Baumann p. 195 over the two plots of Fig. 5.6)
                if line.top <= first_top + 0.5 && line.top + line.size <= f.top + 1.0 {
                    continue;
                }
                // "(a)" over this picture and under another one names the
                // picture above it: it is no lettering of this one
                let text = plain_text(line);
                let panel = text.trim().len() == 3 && text.trim().starts_with('(') && text.trim().ends_with(')');
                if panel && line.top + line.size <= f.top + 1.0 && bottoms.iter().any(|&(fl, fr, fb)| fb <= line.top + 1.0 && line.top - fb < 4.0 * m && fl < line.right && fr > line.left) {
                    continue;
                }
                // a whole line beside the picture is prose, not a label
                let line_inside = line.left >= l && line.right <= r;
                // (nor is a line all in the lettering of drawings that stands
                // beside the picture, within its height: the Feynman rule
                // written next to its vertex)
                let pi = |s: &Span| doc.fonts.get(s.font).is_some_and(|f| f.family.contains("MathematicalPi") || f.family == "Symbol");
                // (… or under it, within its width: the vertex's factor
                // written below the vertex)
                let beside = line.top >= f.top && line.top + line.size <= f.bottom && line.left < f.right + 4.0 * m && line.right > f.left - 4.0 * m;
                // (not what stands in the next picture, or nearer over it)
                let other = boxes.iter().enumerate().any(|(k, o)| k != fi && line.right > o.0 && line.left < o.1 && ((line.top >= o.2 - 1.0 && line.top <= o.3) || (o.2 >= line.top && o.2 - (line.top + line.size) < line.top - f.bottom)));
                let under = !other && line.top >= f.bottom && line.top - f.bottom < 3.0 * m && line.left >= f.left - m && line.right <= f.right + m;
                let lettered = !lettering.is_empty()
                    && (beside || under)
                    && line.spans.iter().all(|s| s.text.trim().is_empty() || pi(s) || lettering.get(s.font).copied().unwrap_or(false))
                    && line.spans.iter().any(|s| lettering.get(s.font).copied().unwrap_or(false));
                let spans = std::mem::take(&mut line.spans);
                // ... but a tiny label right beside it, far from the rest of
                // its line (an axis label "x" next to a formula), is one
                // (labels inside the picture are not "the rest of its line")
                let (fl, fr, ft, fb) = (f.left, f.right, f.top, f.bottom);
                let inside = |s: &Span| s.left >= fl - 1.0 && s.right() <= fr + 1.0 && s.top >= ft - 1.0 && s.bottom() <= fb + 1.0;
                // (a label may be a few pieces set close together, "c, λ":
                // they are far from the rest as one)
                let lonely = |s: &Span| {
                    let apart = |a: &Span, b: &Span| (a.left - b.right()).max(b.left - a.right());
                    let mut label: Vec<&Span> = vec![s];
                    loop {
                        let more: Vec<&Span> = spans.iter().filter(|o| !inside(o) && !label.iter().any(|k| std::ptr::eq(*k, *o)) && label.iter().any(|k| apart(k, o) < 0.5 * m)).collect();
                        if more.is_empty() {
                            break;
                        }
                        label.extend(more);
                    }
                    let chars: usize = label.iter().map(|k| k.text.trim().chars().count()).sum();
                    // (or a value named, "λ = 10⁵" at the end of a curve)
                    let mut parts: Vec<&&Span> = label.iter().collect();
                    parts.sort_by(|a, b| a.left.total_cmp(&b.left));
                    let text: String = parts.iter().map(|k| k.text.trim()).collect();
                    let named = text.split_once('=').is_some_and(|(name, value)| (1..=2).contains(&name.trim().chars().count()) && !value.trim().is_empty() && value.trim().chars().all(|c| c.is_ascii_digit() || c == '.' || c == '−'));
                    (chars <= if label.len() > 1 { 4 } else { 3 } || (named && chars <= 8))
                        && spans
                            .iter()
                            .filter(|o| !label.iter().any(|k| std::ptr::eq(*k, *o)) && !inside(o))
                            .all(|o| label.iter().all(|k| apart(k, o) >= 2.0 * m))
                };
                let mut kept = Vec::new();
                // (where the piece taken last ends, and how many letters
                // were taken for standing right behind such a piece)
                let mut taken: Option<f32> = None;
                // (and where the piece taken last begins, for the label's
                // words in front of it: "Cladding" before "(n₂)" at a
                // drawing's left, Zangwill Fig. 19.13)
                let mut taken_from: Option<f32> = None;
                // (… a label whose piece nearest the picture is in it or across its edge)
                let mut from_inside = false;
                let mut chained = 0;
                // (the pieces nearest the picture first, outwards on each
                // side: a label's piece at its edge widens it for the rest,
                // the "10" of "10⁻¹" left of a plot whose "−1" touches it)
                let middle = (f.left + f.right) / 2.0;
                let mut order: Vec<usize> = (0..spans.len()).collect();
                order.sort_by(|&a, &b| {
                    let (sa, sb) = (&spans[a], &spans[b]);
                    match (sa.right() <= middle, sb.right() <= middle) {
                        (true, true) => sb.right().total_cmp(&sa.right()),
                        (false, false) => a.cmp(&b),
                        (x, _) => if x { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater },
                    }
                });
                for &si in &order {
                    let s = &spans[si];
                    // (… or a letter or two of its lettering across the picture's edge, within
                    // its height, as the picture stands with the labels taken
                    // so far: the index of the label at its corner)
                    // (… or a number of an axis across it: the "0" under a
                    // plot's corner, Baumann Fig. 2.6)
                    // (a line of numbers only, the axis's row of them: a
                    // figure of a formula beside a picture stays there)
                    let figures = |s: &Span| { let n = s.text.trim().trim_start_matches(['−', '-']); !n.is_empty() && n.chars().count() <= 4 && n.chars().all(|c| c.is_ascii_digit() || c == '.') };
                    let number = figures(s) && spans.iter().all(|o| matches!(o.text.trim(), "" | "−" | "-") || figures(o));
                    let across = ((pi(s) || lettering.get(s.font).copied().unwrap_or(false)) && s.text.trim().chars().count() <= 3 || number) && s.left <= f.right + 1.0 && s.right() >= f.left - 1.0 && s.top >= f.top - 1.0 && s.bottom() <= f.bottom + 1.0;
                    let inside = inside(s) || across;
                    let near = s.left < r && s.right() > l && s.top < b && s.bottom() > t;
                    let axis_name = solitary[li] && line.top >= f.top - 1.0 && line.top + line.size <= f.bottom + 0.5 * m && ((line.left >= f.right - 1.0 && line.left - f.right < 3.0 * m) || (line.right <= f.left + 1.0 && f.left - line.right < 3.0 * m));
                    let around = lettered || axis_name || near && (line_inside || lonely(s));
                    // (… or the rest of a label whose first piece is in the
                    // picture: "(" at its edge, and "R, B)" right behind it)
                    let count = s.text.trim().chars().count();
                    let follows = !inside && !around && count <= 4 && chained + count <= 6 && s.top >= f.top - 1.0 && s.bottom() <= f.bottom + 1.0 && taken.is_some_and(|x| s.left >= x - 1.0 && s.left - x < 0.35 * m);
                    let words = s.text.split_whitespace().count().max(1);
                    let precedes = !inside && !around && !follows && from_inside && (1..=2).contains(&words) && count <= 12 && chained + count <= 14 && s.top >= f.top - 1.0 && s.bottom() <= f.bottom + 1.0 && s.right() <= middle && taken_from.is_some_and(|x| s.right() <= x + 1.0 && x - s.right() < 0.35 * m);
                    if follows || precedes {
                        chained += count;
                    }
                    let s = s.clone();
                    if inside || around || follows || precedes {
                        taken = Some(s.right());
                        taken_from = Some(s.left);
                        from_inside = inside || (precedes && from_inside);
                        f.left = f.left.min(s.left);
                        f.right = f.right.max(s.right());
                        f.top = f.top.min(s.top);
                        f.bottom = f.bottom.max(s.bottom());
                    } else {
                        kept.push((si, s));
                    }
                }
                kept.sort_by_key(|(si, _)| *si);
                line.spans = kept.into_iter().map(|(_, s)| s).collect();
            }
            page.lines.retain(|l| !l.spans.is_empty());
        }
    }
}

/// A "picture" with three lines of sentences on it (of four words at
/// least, in the size of the book's text, wholly inside it) is a box of
/// text: an example or an application set apart on a ground of grey, or
/// in a frame, its formulas between its sentences. Its lines are the
/// book's text. A drawing that stands in the box is a picture still: the
/// drawn pieces inside the box that are not as wide or as tall as the
/// box (its ground, its frame, the bar down its side), those that lie
/// close together and make something of a picture's size with no
/// sentence across it. (A "picture" that is a panel of light grey, edge
/// to edge, is such a box with one line of a sentence on it: the last
/// lines of an example at the head of a page, with its drawing.)
/// The answer: the drawings found in the boxes.
fn boxes_of_text(page: &mut Page, pieces: &[Figure], body: f32) -> Vec<Figure> {
    let sentence = |l: &Line| (l.size - body).abs() <= 2.0 && l.spans.iter().map(|s| s.text.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3).count()).sum::<usize>() >= 4;
    // (… or running across its edge: the box is narrower than the text
    // where its "picture" is a bar down its side with the heading's bar
    // and a drawing)
    let within = |l: &Line, f: &Figure| l.top >= f.top - 2.0 && l.top + l.size <= f.bottom + 2.0 && l.left >= f.left - 2.0 && (l.right <= f.right + 2.0 || (l.left < f.right - 2.0 * body && l.right > f.right + 2.0 * body));
    let mut out: Vec<Figure> = Vec::new();
    let mut drawings: Vec<Figure> = Vec::new();
    for f in std::mem::take(&mut page.figures) {
        let ground = page.shades.iter().any(|(p, light)| *light >= 0.7 && (p.left - f.left).abs() <= 8.0 && (p.right - f.right).abs() <= 8.0 && (p.top - f.top).abs() <= 8.0 && (p.bottom - f.bottom).abs() <= 8.0);
        let sentences = page.lines.iter().filter(|l| within(l, &f) && sentence(l)).count();
        if sentences < 3 && !(ground && sentences >= 1) {
            out.push(f);
            continue;
        }
        let (wide, tall) = (0.9 * (f.right - f.left), 0.9 * (f.bottom - f.top));
        let mut groups: Vec<(Figure, usize)> = pieces
            .iter()
            .filter(|p| p.left >= f.left - 1.0 && p.right <= f.right + 1.0 && p.top >= f.top - 1.0 && p.bottom <= f.bottom + 1.0 && p.right - p.left < wide && p.bottom - p.top < tall)
            .map(|p| (*p, 1))
            .collect();
        let near = |a: &Figure, b: &Figure| a.left <= b.right + 18.0 && b.left <= a.right + 18.0 && a.top <= b.bottom + 18.0 && b.top <= a.bottom + 18.0;
        loop {
            let mut merged = false;
            'outer: for i in 0..groups.len() {
                for j in i + 1..groups.len() {
                    if near(&groups[i].0, &groups[j].0) {
                        let (a, b) = (groups[i], groups[j]);
                        groups[i] = (Figure { left: a.0.left.min(b.0.left), right: a.0.right.max(b.0.right), top: a.0.top.min(b.0.top), bottom: a.0.bottom.max(b.0.bottom) }, a.1 + b.1);
                        groups.remove(j);
                        merged = true;
                        break 'outer;
                    }
                }
            }
            if !merged {
                break;
            }
        }
        drawings.extend(groups.into_iter().filter(|(g, n)| *n >= 3 && g.right - g.left >= 60.0 && g.bottom - g.top >= 60.0 && !page.lines.iter().any(|l| sentence(l) && l.top >= g.top && l.top + l.size <= g.bottom && l.left < g.right && l.right > g.left)).map(|(g, _)| g));
    }
    out.extend(drawings.iter().copied());
    out.sort_by(|a, b| a.top.total_cmp(&b.top));
    page.figures = out;
    drawings
}

/// A letter or a word or two set as text on top of an embedded picture
/// (the "A" that names a curve of a plot which is itself an image) is
/// lettering of that picture, though the picture holds the rest of its
/// lettering in its pixels: the piece of the page cut out for the picture
/// shows it, and it is no line of the text. Only a line in the text's
/// size or smaller that lies wholly inside the picture, on a picture of
/// some size that is no page's ground.
fn letters_on_images(doc: &mut Doc) {
    let body = doc.body_size;
    for page in doc.pages.iter_mut() {
        let pictures: Vec<(f32, f32, f32, f32)> = page
            .images
            .iter()
            .filter(|im| im.right - im.left >= 90.0 && im.bottom - im.top >= 90.0 && (im.right - im.left < 0.7 * page.width || im.bottom - im.top < 0.7 * page.height))
            .map(|im| (im.left, im.right, im.top, im.bottom))
            .collect();
        if pictures.is_empty() {
            continue;
        }
        page.lines.retain(|l| {
            let text = plain_text(l);
            // (in type no larger than the text's: a chapter's number set in
            // white on a black tab is the title's)
            let short = l.size <= 1.2 * body && text.chars().count() <= 24 && text.split_whitespace().count() <= 4 && l.spans.iter().all(|s| s.tex.is_none() && s.picture.is_none());
            !(short && pictures.iter().any(|p| l.spans.iter().all(|s| s.left >= p.0 + 1.0 && s.right() <= p.1 - 1.0 && s.top >= p.2 + 1.0 && s.bottom() <= p.3 - 1.0)))
        });
    }
}

/// An image embedded in a page (a raster picture, or in ebook-made PDFs
/// an equation), in pdftohtml's pixels, with its PNG data as base64.
#[derive(Debug, Clone)]
pub struct PageImage {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
    pub png_base64: String,
    /// A JPEG (a photograph, a scanned drawing), not a PNG: `png_base64`
    /// holds it all the same. Never a formula; a picture of a typeset book.
    pub photo: bool,
}

/// Where the embedded images of each page stand, of any kind (PNG, JPEG),
/// written in place or once in `<defs>` and placed with `<use>`; in
/// pdftohtml's pixels.
fn parse_svg_image_boxes(svg: &str) -> Vec<Vec<Figure>> {
    let attr = |tag: &str, name: &str| -> Option<String> { Some(tag.split(&format!(" {name}=\"")).nth(1)?.split('"').next()?.to_string()) };
    let num = |tag: &str, name: &str| attr(tag, name).and_then(|v| v.trim_end_matches("px").parse::<f32>().ok());
    let size = |tag: &str| Some((num(tag, "x").unwrap_or(0.0), num(tag, "y").unwrap_or(0.0), num(tag, "width")?, num(tag, "height")?));
    let place = |tag: &str, (x, y, w, h): (f32, f32, f32, f32)| {
        let m: Vec<f32> = attr(tag, "transform")
            .and_then(|t| Some(t.strip_prefix("matrix(")?.trim_end_matches(')').split(',').filter_map(|v| v.trim().parse().ok()).collect()))
            .filter(|m: &Vec<f32>| m.len() == 6)
            .unwrap_or(vec![1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
        let p = |x: f32, y: f32| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
        let (a, b) = (p(x, y), p(x + w, y + h));
        Figure { left: a.0.min(b.0) * 1.5, right: a.0.max(b.0) * 1.5, top: a.1.min(b.1) * 1.5, bottom: a.1.max(b.1) * 1.5 }
    };
    let mut by_id = HashMap::new();
    for defs in svg.split("<defs>").skip(1) {
        for tag in defs.split("</defs>").next().unwrap_or("").split("<image ").skip(1) {
            let tag = format!(" {}", tag.split('>').next().unwrap_or(""));
            if let (Some(id), Some(at)) = (attr(&tag, "id"), size(&tag)) {
                by_id.insert(id, at);
            }
        }
    }
    svg_pages(svg)
        .into_iter()
        .map(|page| {
            let body = page.split("</defs>").last().unwrap_or(page);
            let mut out = Vec::new();
            for tag in body.split('<').skip(1) {
                let tag = tag.split('>').next().unwrap_or("");
                if let Some(rest) = tag.strip_prefix("image ") {
                    let rest = format!(" {rest}");
                    if let Some(at) = size(&rest) {
                        out.push(place(&rest, at));
                    }
                } else if let Some(rest) = tag.strip_prefix("use ") {
                    let rest = format!(" {rest}");
                    if let Some(at) = attr(&rest, "xlink:href").and_then(|h| by_id.get(h.trim_start_matches('#')).copied()) {
                        out.push(place(&rest, at));
                    }
                }
            }
            out
        })
        .collect()
}

/// The embedded images of each page of `pdftocairo -svg` output. Cairo
/// writes an image either in place or once in <defs> (`<image id=…>`) and
/// places it with `<use xlink:href="#id" transform=…>`.
pub fn parse_svg_images(svg: &str) -> Vec<Vec<PageImage>> {
    let attr = |tag: &str, name: &str| -> Option<String> { Some(tag.split(&format!(" {name}=\"")).nth(1)?.split('"').next()?.to_string()) };
    let num = |tag: &str, name: &str| attr(tag, name).and_then(|v| v.trim_end_matches("px").parse::<f32>().ok());
    let transform = |tag: &str| -> [f32; 6] {
        attr(tag, "transform")
            .and_then(|t| {
                let v: Vec<f32> = t.strip_prefix("matrix(")?.trim_end_matches(')').split(',').filter_map(|x| x.trim().parse().ok()).collect();
                (v.len() == 6).then(|| [v[0], v[1], v[2], v[3], v[4], v[5]])
            })
            .unwrap_or([1.0, 0.0, 0.0, 1.0, 0.0, 0.0])
    };
    let place = |m: [f32; 6], x: f32, y: f32, w: f32, h: f32, data: String| {
        let photo = data.starts_with("/9j/");
        let p = |x: f32, y: f32| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
        let (a, b) = (p(x, y), p(x + w, y + h));
        PageImage {
            left: a.0.min(b.0) * 1.5,
            right: a.0.max(b.0) * 1.5,
            top: a.1.min(b.1) * 1.5,
            bottom: a.1.max(b.1) * 1.5,
            png_base64: data,
            photo,
        }
    };
    let image = |tag: &str| -> Option<(f32, f32, f32, f32, String)> {
        let href = attr(tag, "xlink:href")?;
        let data = href.strip_prefix("data:image/png;base64,").or_else(|| href.strip_prefix("data:image/jpeg;base64,"))?.to_string();
        Some((num(tag, "x").unwrap_or(0.0), num(tag, "y").unwrap_or(0.0), num(tag, "width")?, num(tag, "height")?, data))
    };
    // <defs> of a single page, or shared by all pages at the top
    let mut by_id = std::collections::HashMap::new();
    for defs in svg.split("<defs>").skip(1) {
        let defs = defs.split("</defs>").next().unwrap_or("");
        for tag in defs.split("<image ").skip(1) {
            let tag = format!(" {}", tag.split('>').next().unwrap_or(""));
            if let (Some(id), Some(img)) = (attr(&tag, "id"), image(&tag)) {
                by_id.insert(id, img);
            }
        }
    }
    svg_pages(svg)
        .into_iter()
        .map(|page| {
            let body = page.split("</defs>").last().unwrap_or(page);
            let mut out = Vec::new();
            for tag in body.split('<').skip(1) {
                let tag = tag.split('>').next().unwrap_or("");
                if let Some(rest) = tag.strip_prefix("image ") {
                    let rest = format!(" {rest}");
                    if let Some((x, y, w, h, d)) = image(&rest) {
                        out.push(place(transform(&rest), x, y, w, h, d));
                    }
                } else if let Some(rest) = tag.strip_prefix("use ") {
                    let rest = format!(" {rest}");
                    let Some(id) = attr(&rest, "xlink:href").and_then(|h| h.strip_prefix('#').map(str::to_string)) else { continue };
                    if let Some((x, y, w, h, d)) = by_id.get(&id) {
                        out.push(place(transform(&rest), *x, *y, *w, *h, d.clone()));
                    }
                }
            }
            out
        })
        .collect()
}

/// Embedded images: a picture with a "Fig." caption right below it (or
/// at the top of the next page, when the picture ends its page) is a
/// figure, and so is every image of a typeset book (one with TeX's math
/// fonts); any other image is first given to the math recognizer, and
/// becomes a piece of math in its line (inline, or a displayed equation
/// when it stands alone), or a figure if the recognizer says it is a
/// drawing or cannot read it.
fn place_images(doc: &mut Doc) {
    // A typeset book sets its formulas in math fonts: an image in it is
    // a picture, with a caption or without, and none is read as math.
    let typeset = doc.fonts.iter().any(|f| {
        let u = f.family.to_uppercase();
        ["CMMI", "CMSY", "CMEX", "CMR", "MSAM", "MSBM"].iter().any(|p| u.starts_with(p))
    });
    // (a photograph in a book of another kind is left as it was: not read)
    if !typeset {
        for p in doc.pages.iter_mut() {
            p.images.retain(|im| !im.photo);
        }
    }
    // "Fig. 2.6", or a bold "Figure 4.1" — not prose that starts with
    // "Figure 2.6 shows …"
    let is_caption = |l: &Line| {
        let t: String = l.spans.iter().map(|s| s.text.as_str()).collect();
        let t = t.trim_start();
        t.strip_prefix("Fig.").is_some_and(|r| r.trim_start().starts_with(|c: char| c.is_ascii_alphanumeric()))
            || (t.starts_with("Figure ") && crate::links::starts_like_caption(t) && l.spans.iter().find(|s| !s.text.trim().is_empty()).is_some_and(|s| s.bold))
    };
    // does each page's following page start with a caption?
    let top_line = |p: &Page| p.lines.iter().min_by(|a, b| a.top.total_cmp(&b.top)).is_some_and(is_caption);
    let next_starts: Vec<bool> = (0..doc.pages.len()).map(|i| doc.pages.get(i + 1).is_some_and(top_line)).collect();
    let captioned = |page: &Page, caption_follows: bool, im: &PageImage| {
        im.bottom - im.top >= 60.0
            && (page.lines.iter().any(|l| l.top >= im.bottom - 2.0 && l.top < im.bottom + 60.0 && is_caption(l))
                // the picture ends its page, the caption starts the next
                || (caption_follows && !page.lines.iter().any(|l| l.top >= im.bottom - 2.0) && !page.images.iter().any(|o| o.top >= im.bottom - 2.0)))
    };
    let captioned = |page: &Page, caption_follows: bool, im: &PageImage| typeset || captioned(page, caption_follows, im);
    let wanted: Vec<&str> = doc
        .pages
        .iter()
        .zip(&next_starts)
        .flat_map(|(p, &nx)| p.images.iter().filter(move |im| !captioned(p, nx, im) && !crate::ocr::is_rule(&im.png_base64)).map(|im| im.png_base64.as_str()))
        .collect();
    if doc.pages.iter().all(|p| p.images.is_empty()) {
        return;
    }
    let readings = crate::ocr::recognize(&wanted);
    let font = doc.fonts.len();
    doc.fonts.push(Font { size: doc.body_size, family: "ImageMath".into(), math: true, color: [0; 3] });
    let picture_font = doc.fonts.len();
    doc.fonts.push(Font { size: doc.body_size, family: "ImagePicture".into(), math: false, color: [0; 3] });
    let fonts = doc.fonts.clone();
    let size_of = |s: &Span| fonts.get(s.font).map_or(s.height, |f| f.size);
    for (page, &nx) in doc.pages.iter_mut().zip(&next_starts) {
        // which images are figures by their caption (asked while the page
        // still holds its images)
        let by_caption: Vec<bool> = page.images.iter().map(|im| captioned(page, nx, im)).collect();
        let images = std::mem::take(&mut page.images);
        let mut changed = vec![false; page.lines.len()];
        for (im, &has_caption) in images.iter().zip(&by_caption) {
            let captioned = |_: &Page, _: &PageImage| has_caption;
            if crate::ocr::is_rule(&im.png_base64) {
                page.codes.push((im.top, crate::Block::Rule));
                continue;
            }
            let fig = Figure { left: im.left, right: im.right, top: im.top, bottom: im.bottom };
            let reading = if captioned(page, im) { None } else { readings.get(&crate::ocr::key(&im.png_base64)) };
            if let Some(crate::ocr::Reading::Code(code)) = reading {
                page.codes.push((im.top, crate::Block::Code { text: code.clone(), key: Some(crate::ocr::key(&im.png_base64)) }));
                continue;
            }
            let tex = match reading {
                Some(crate::ocr::Reading::Latex(tex)) => Some(tex.clone()),
                _ => None,
            };
            // not read: a picture; inside a line of text it stays there
            let in_text = |l: &Line| {
                l.top < im.bottom && l.top + l.size > im.top && l.spans.iter().any(|s| s.tex.is_none() && s.text.chars().any(char::is_alphabetic))
            };
            let drawing = matches!(reading, Some(crate::ocr::Reading::Drawing)) || captioned(page, im);
            if tex.is_none() && (drawing || !page.lines.iter().any(in_text)) {
                if std::env::var("PDF2MD_IMGDEBUG").is_ok() {
                    let kind = if captioned(page, im) { "captioned" } else { match reading { Some(crate::ocr::Reading::Drawing) => "drawing", Some(crate::ocr::Reading::Unreadable) => "unreadable", _ => "no reading" } };
                    eprintln!("IMGFIG page {} {:.0}x{:.0} {kind}", page.number, (im.right - im.left) / 1.5 * 96.0 / 72.0, (im.bottom - im.top) / 1.5 * 96.0 / 72.0);
                }
                page.figures.push(fig);
                continue;
            }
            let number = page.number;
            let span = Span {
                text: String::new(),
                left: im.left,
                top: im.top,
                width: im.right - im.left,
                height: im.bottom - im.top,
                font: if tex.is_some() { font } else { picture_font },
                bold: false,
                italic: false,
                script: Script::Normal,
                overline: false,
            styles: Vec::new(),
                picture: tex.is_none().then_some(number),
                tex,
                link: None,
                url: None,
                url_text: None,
                link_top: None,
                image_key: Some(crate::ocr::key(&im.png_base64)),
            };
            // the line it shares the most height with, else a line of its own
            let overlap = |l: &Line| (im.bottom.min(l.top + l.size) - im.top.max(l.top)).max(0.0);
            match (0..page.lines.len()).filter(|&k| overlap(&page.lines[k]) > 0.0).max_by(|&a, &b| overlap(&page.lines[a]).total_cmp(&overlap(&page.lines[b]))) {
                Some(k) => {
                    // inside a piece of text: the text goes around it
                    let spans = &mut page.lines[k].spans;
                    let inside = |s: &Span| s.tex.is_none() && s.picture.is_none() && s.left + 2.0 < im.left && im.right + 2.0 < s.right();
                    if let Some(j) = spans.iter().position(inside) {
                        if let Some((before, after)) = split_around(&spans[j], im.left, im.right) {
                            spans[j] = before;
                            spans.push(after);
                        }
                    }
                    spans.push(span);
                    changed[k] = true;
                }
                None => {
                    page.lines.push(make_line(vec![span], &size_of));
                    changed.push(false);
                }
            }
        }
        for (k, l) in page.lines.iter_mut().enumerate() {
            if changed[k] {
                let col = l.col;
                *l = make_line(std::mem::take(&mut l.spans), &size_of);
                l.col = col;
            }
        }
        page.lines.sort_by(|a, b| a.top.total_cmp(&b.top));
        page.figures.sort_by(|a, b| a.top.total_cmp(&b.top));
    }
}

/// About how wide a character of the text font is, in type sizes: to tell
/// where inside a piece of text a place on the page is.
/// A sign with the stroke of "≠" through it.
fn struck(c: char) -> Option<char> {
    Some(match c {
        '=' => '≠',
        '≡' => '≢',
        '∈' => '∉',
        '<' => '≮',
        '>' => '≯',
        '∼' => '≁',
        '≃' => '≄',
        '⊂' => '⊄',
        '∥' => '∦',
        _ => return None,
    })
}

pub(crate) fn char_width(c: char) -> f32 {
    match c {
        'i' | 'j' | 'l' | 't' | 'f' | 'r' | 'I' | '.' | ',' | ';' | ':' | '\'' | '’' | '′' | '!' | '|' | '(' | ')' | '-' => 0.3,
        ' ' | '\u{a0}' => 0.27,
        'm' | 'w' | 'M' | 'W' => 0.8,
        c if c.is_uppercase() => 0.68,
        _ => 0.48,
    }
}

/// A piece of text with an image somewhere inside it (an ebook's symbol
/// drawn as a picture, in a sentence the PDF holds as one piece): the text
/// before the image and the text after it. The PDF does not say where in
/// the text the image is, only where on the page: the place is the gap
/// between words nearest to it, by the usual widths of the letters -- and
/// of the gaps near there, one the text itself marks as the place: wider
/// than the other gaps of the piece, or before a hyphen or a comma
/// ("an  -polarized beam").
fn split_around(s: &Span, left: f32, right: f32) -> Option<(Span, Span)> {
    let width = char_width;
    let chars: Vec<(usize, char)> = s.text.char_indices().collect();
    let total: f32 = chars.iter().map(|&(_, c)| width(c)).sum();
    if total <= 0.0 || s.width <= 0.0 {
        return None;
    }
    let scale = s.width / total;
    // gaps between words: (first byte, byte after, spaces, where on the page)
    let mut gaps: Vec<(usize, usize, usize, f32)> = Vec::new();
    let (mut x, mut i) = (s.left, 0);
    while i < chars.len() {
        if chars[i].1.is_whitespace() {
            let (start, x0) = (i, x);
            while i < chars.len() && chars[i].1.is_whitespace() {
                x += width(chars[i].1) * scale;
                i += 1;
            }
            if start > 0 && i < chars.len() {
                gaps.push((chars[start].0, chars[i].0, i - start, (x0 + x) / 2.0));
            }
        } else {
            x += width(chars[i].1) * scale;
            i += 1;
        }
    }
    let usual = gaps.iter().map(|g| g.2).min()?;
    let before_mark = |g: &(usize, usize, usize, f32)| s.text[g.1..].starts_with(['-', '‐', ',', '.', ';', ':', ')', '′', '’']);
    let centre = (left + right) / 2.0;
    let off = |g: &(usize, usize, usize, f32)| (g.3 - centre).abs();
    let near = 5.0 * s.width / chars.len() as f32;
    let nearest = |marked: bool| {
        gaps.iter().filter(|g| !marked || ((g.2 > usual || before_mark(g)) && off(g) <= near)).min_by(|a, b| off(a).total_cmp(&off(b)))
    };
    let g = nearest(true).or_else(|| nearest(false))?;
    if std::env::var("PDF2MD_IMGDEBUG").is_ok() {
        let marked = (g.2 > usual || before_mark(g)) && off(g) <= near;
        let mask = |t: &str| t.chars().map(|c| if c.is_alphabetic() { 'w' } else { c }).collect::<String>();
        eprintln!("IMGSPLIT marked={marked} off={:.0} near={near:.0} gaps={} |{}⟦⟧{}|", off(g), gaps.len(), mask(&s.text[..g.0]), mask(&s.text[g.0..]));
    }
    let (mut before, mut after) = (s.clone(), s.clone());
    before.text = format!("{} ", &s.text[..g.0]);
    before.width = (left - s.left - 1.0).max(1.0);
    after.text = if before_mark(g) { s.text[g.1..].to_string() } else { format!(" {}", &s.text[g.1..]) };
    after.left = right + 1.0;
    after.width = (s.right() - right - 1.0).max(1.0);
    Some((before, after))
}

/// Where each internal link goes on its target page: the PDF's link
/// annotation under the span (pdftohtml only tells the page).
fn add_link_positions(doc: &mut Doc, path: &Path) {
    if !doc.pages.iter().flat_map(|p| p.lines.iter().flat_map(|l| &l.spans)).any(|s| s.link.is_some()) {
        return;
    }
    let annots = crate::annots::read_links(path);
    let (mut linked, mut placed) = (0, 0);
    for page in doc.pages.iter_mut() {
        let Some(list) = annots.get(&page.number) else { continue };
        for s in page.lines.iter_mut().flat_map(|l| l.spans.iter_mut()) {
            let Some(n) = s.link else { continue };
            linked += 1;
            let (cx, cy) = ((s.left + s.right()) / 2.0, s.top + s.height / 2.0);
            if let Some(a) = list.iter().find(|a| a.dest_page == n && cx >= a.left - 2.0 && cx <= a.right + 2.0 && cy >= a.top - 4.0 && cy <= a.bottom + 4.0) {
                s.link_top = a.dest_top;
                placed += a.dest_top.is_some() as usize;
            }
        }
    }
    if std::env::var("PDF2MD_LINKDEBUG").is_ok() {
        eprintln!("LINKS annotations on {} pages, {} in all; linked spans {linked}, with a target position {placed}", annots.len(), annots.values().map(Vec::len).sum::<usize>());
    }
}

/// Ebook-made PDFs have no printed page numbers, but their index does: each
/// number links to the spot where that printed page began. Collect those
/// spots (all citations of a page must agree, and the pages must come in
/// order; the few that do not are dropped) as page marks.
fn printed_page_marks(doc: &mut Doc) {
    use std::collections::BTreeMap;
    let mut cited: BTreeMap<u32, Vec<(u32, f32)>> = BTreeMap::new();
    let page_number = |s: &Span| -> Option<(u32, u32, f32)> {
        let (Some(n), Some(top)) = (s.link, s.link_top) else { return None };
        let t = s.text.trim().trim_end_matches([',', ';']);
        if s.script != Script::Normal || t.is_empty() || t.len() > 4 || !t.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        Some((t.parse().ok()?, n, top))
    };
    for page in &doc.pages {
        // only index pages: many linked page numbers (a linked year or
        // volume number elsewhere is no printed page)
        let found: Vec<(u32, u32, f32)> = page.lines.iter().flat_map(|l| &l.spans).filter_map(page_number).collect();
        if found.len() < 15 {
            continue;
        }
        for (p, n, top) in found {
            cited.entry(p).or_default().push((n, top));
        }
    }
    // a page whose citations all go to one spot
    let pairs: Vec<(u32, u32, f32)> = cited
        .into_iter()
        .filter_map(|(p, v)| {
            let (n, top) = v[0];
            v.iter().all(|&(m, t)| m == n && (t - top).abs() < 3.0).then_some((p, n, top))
        })
        .collect();
    // the longest run in which later pages come later in the PDF
    let later = |a: &(u32, u32, f32), b: &(u32, u32, f32)| (b.1, b.2) > (a.1, a.2);
    let mut best: Vec<usize> = vec![1; pairs.len()];
    let mut prev: Vec<Option<usize>> = vec![None; pairs.len()];
    for i in 0..pairs.len() {
        for j in 0..i {
            if later(&pairs[j], &pairs[i]) && best[j] + 1 > best[i] {
                best[i] = best[j] + 1;
                prev[i] = Some(j);
            }
        }
    }
    let Some(mut k) = (0..pairs.len()).max_by_key(|&i| best[i]) else { return };
    if best[k] < 20 {
        return;
    }
    let mut chain = vec![k];
    while let Some(j) = prev[k] {
        chain.push(j);
        k = j;
    }
    chain.reverse();
    for &i in &chain {
        let (p, n, top) = pairs[i];
        if let Some(page) = doc.pages.iter_mut().find(|pg| pg.number == n) {
            page.marks.push((top, p.to_string()));
        }
    }
    // Pages the index does not cite: spaced between the known pages on
    // either side by the amount of text, marked as estimates.
    let mut estimates: Vec<(u32, f32, String)> = Vec::new();
    for w in chain.windows(2) {
        let ((p1, n1, t1), (p2, n2, t2)) = (pairs[w[0]], pairs[w[1]]);
        // (a printed page is about one PDF page: a far larger gap is no
        // run of uncited pages but a wrong pair)
        if p2 <= p1 + 1 || p2 - p1 > 2 * (n2 - n1) + 3 {
            continue;
        }
        // the lines between the two known spots, with their amount of text
        let lines: Vec<(u32, f32, usize)> = doc
            .pages
            .iter()
            .filter(|pg| pg.number >= n1 && pg.number <= n2)
            .flat_map(|pg| pg.lines.iter().map(move |l| (pg.number, l.top, l.spans.iter().map(|s| s.text.chars().count().max(if s.tex.is_some() { 10 } else { 0 })).sum::<usize>())))
            .filter(|&(n, t, _)| (n, t) > (n1, t1 + 1.0) && (n, t) < (n2, t2 - 1.0))
            .collect();
        let total: usize = lines.iter().map(|l| l.2).sum();
        if total == 0 {
            continue;
        }
        let missing = p2 - p1;
        let mut cum = 0usize;
        let mut k = 1;
        for &(n, t, c) in &lines {
            while k < missing && cum >= total * k as usize / missing as usize {
                estimates.push((n, t, format!("{}-approx", p1 + k)));
                k += 1;
            }
            cum += c;
        }
        // (rounding can leave the last ones: on the last line)
        if let Some(&(n, t, _)) = lines.last() {
            while k < missing {
                estimates.push((n, t, format!("{}-approx", p1 + k)));
                k += 1;
            }
        }
    }
    for (n, t, label) in estimates {
        if let Some(page) = doc.pages.iter_mut().find(|pg| pg.number == n) {
            page.marks.push((t, label));
        }
    }
    for page in doc.pages.iter_mut() {
        page.marks.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
}

/// An equation number like "(1.2)", "(3.425b)" or "(A.3)".
fn is_eq_number(t: &str) -> bool {
    let t = t.trim();
    let Some(inner) = t.strip_prefix('(').and_then(|r| r.strip_suffix(')')) else { return false };
    let inner = inner.trim_end_matches(|c: char| c.is_ascii_lowercase());
    let mut parts = inner.split('.');
    let first = parts.next().unwrap_or("");
    let rest: Vec<&str> = parts.collect();
    !first.is_empty()
        && first.chars().all(|c| c.is_ascii_alphanumeric())
        && !rest.is_empty()
        && rest.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

/// Ebook-made PDFs sometimes put an equation's number at the bottom of one
/// page and the equation itself at the top of the next. Move the number
/// onto the equation's line, at the right margin where it belongs.
fn join_split_equations(doc: &mut Doc) {
    let fonts = doc.fonts.clone();
    let size_of = |s: &Span| fonts.get(s.font).map_or(s.height, |f| f.size);
    let is_math = |s: &Span| s.tex.is_some() || fonts.get(s.font).is_some_and(|f| f.math);
    for k in 0..doc.pages.len().saturating_sub(1) {
        let lone_number = doc.pages[k].lines.last().is_some_and(|l| is_eq_number(&l.spans.iter().map(|s| s.text.as_str()).collect::<String>()));
        let next_is_equation = doc.pages[k + 1].lines.first().is_some_and(|l| {
            l.spans.iter().any(|s| s.tex.is_some())
                && l.spans.iter().all(|s| is_math(s) || s.text.trim().chars().all(|c| ".,;".contains(c)))
        });
        if !(lone_number && next_is_equation) {
            continue;
        }
        let Some(number) = doc.pages[k].lines.pop() else { continue };
        let first = &mut doc.pages[k + 1].lines[0];
        let (top, height) = (first.top, first.size);
        let mut spans = std::mem::take(&mut first.spans);
        for mut s in number.spans {
            // keep its x (the right margin); move it onto the equation's line
            s.top = top + (height - s.height) / 2.0;
            spans.push(s);
        }
        let col = first.col;
        *first = make_line(spans, &size_of);
        first.col = col;
    }
}

/// The page parts of `pdftocairo -svg` output (several pages are wrapped
/// in <page> elements; a single page is not).
fn svg_pages(svg: &str) -> Vec<&str> {
    if svg.contains("<page>") {
        svg.split("<page>").skip(1).collect()
    } else {
        vec![svg.split("</defs>").last().unwrap_or(svg)]
    }
}

/// A glyph outline: its points and how much of it is straight or curved.
#[derive(Clone)]
struct Outline {
    pts: Vec<(f32, f32)>,
    straight: f32,
    curve: f32,
    curves: usize,
    /// number of glyphs joined into this outline
    pieces: usize,
    /// left, right, top, bottom
    bbox: (f32, f32, f32, f32),
    /// the number of the page's font that a placed glyph is of
    font: Option<u32>,
}

fn outline(d: &str) -> Outline {
    let (mut straight, mut curve) = (0.0f32, 0.0f32);
    let mut pts = Vec::new();
    let mut cmd = ' ';
    let mut cur = (0.0f32, 0.0f32);
    let mut buf: Vec<f32> = Vec::new();
    for t in d.split_whitespace() {
        if let Ok(v) = t.parse::<f32>() {
            buf.push(v);
            if buf.len().is_multiple_of(2) {
                pts.push((buf[buf.len() - 2], buf[buf.len() - 1]));
            }
            let need = match cmd { 'C' => 6, 'Q' => 4, 'M' | 'L' => 2, _ => usize::MAX };
            if buf.len() == need {
                let end = (buf[need - 2], buf[need - 1]);
                let len = ((end.0 - cur.0).powi(2) + (end.1 - cur.1).powi(2)).sqrt();
                match cmd {
                    'L' => straight += len,
                    'C' | 'Q' => curve += len,
                    _ => {}
                }
                cur = end;
                buf.clear();
            }
        } else {
            cmd = t.chars().next().unwrap_or(' ');
            buf.clear();
        }
    }
    let bbox = pts.iter().fold((f32::MAX, f32::MIN, f32::MAX, f32::MIN), |(a, b, c, e), p| {
        (a.min(p.0), b.max(p.0), c.min(p.1), e.max(p.1))
    });
    Outline { pts, straight, curve, curves: d.matches('C').count(), pieces: 1, bbox, font: None }
}

/// Classify an outline (one glyph, or the stacked pieces of a tall
/// extensible bracket) as a bracket, from its shape: straight lines with
/// the long vertical strokes on one side are [ or ]; mostly curved outlines
/// whose extreme left (right) reaches the middle height are ( or ); a thin
/// straight bar is |; straight lines meeting in a point at mid-height are
/// ⟨ or ⟩. Returns (kind, min x, max x, min y, max y) in points.
fn classify_outline(o: &Outline) -> Option<(char, f32, f32, f32, f32)> {
    let pts = &o.pts;
    if pts.len() < 4 {
        return None;
    }
    let (x0, x1) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.0), b.max(p.0)));
    let (y0, y1) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
    let (w, h) = (x1 - x0, y1 - y0);
    // taller than ordinary text (a 10 pt parenthesis is 10 pt tall), narrow
    if h < 10.8 || w > 0.7 * h {
        return None;
    }
    let mid = (y0 + y1) / 2.0;
    // does the outline reach the middle height near the left (right) edge?
    let reaches_mid = |x: f32| {
        let ys: Vec<f32> = pts.iter().filter(|p| (p.0 - x).abs() <= 0.2 * w).map(|p| p.1).collect();
        let lo = ys.iter().fold(f32::MAX, |a, &b| a.min(b));
        let hi = ys.iter().fold(f32::MIN, |a, &b| a.max(b));
        lo <= mid + 0.2 * h && hi >= mid - 0.2 * h && hi - lo < 0.9 * h
            || ys.iter().any(|&y| (y - mid).abs() <= 0.2 * h)
    };
    let cusp = |x: f32| {
        let ys: Vec<f32> = pts.iter().filter(|p| (p.0 - x).abs() <= 0.25 * w).map(|p| p.1).collect();
        let lo = ys.iter().fold(f32::MAX, |a, &b| a.min(b));
        let hi = ys.iter().fold(f32::MIN, |a, &b| a.max(b));
        !ys.is_empty() && hi - lo < 0.15 * h && (lo + hi) / 2.0 > mid - 0.1 * h && (lo + hi) / 2.0 < mid + 0.1 * h
    };
    // total length of vertical strokes left and right of the middle
    let mid_x = (x0 + x1) / 2.0;
    let (mut vert_left, mut vert_right) = (0.0f32, 0.0f32);
    for k in 0..pts.len() {
        let (a, b) = (pts[k], pts[(k + 1) % pts.len()]);
        if (a.0 - b.0).abs() < 0.05 {
            if a.0 < mid_x {
                vert_left += (a.1 - b.1).abs();
            } else {
                vert_right += (a.1 - b.1).abs();
            }
        }
    }
    // a big root sign (√): its right edge is only reached at the top, where
    // the long stroke ends; an angle bracket reaches it at top and bottom
    let right_ys: Vec<f32> = pts.iter().filter(|p| (p.0 - x1).abs() <= 0.2 * w).map(|p| p.1).collect();
    if !right_ys.is_empty() && right_ys.iter().all(|&y| y <= y0 + 0.25 * h) {
        return None;
    }
    // a brace built from pieces: a point at mid-height on one side, and
    // straight vertical stems (an angle bracket has only slanted strokes)
    let stems = vert_left + vert_right >= 0.5 * h;
    let kind = if o.pieces > 1 && stems && cusp(x1) && !cusp(x0) {
        '}'
    } else if o.pieces > 1 && stems && cusp(x0) && !cusp(x1) {
        '{'
    } else if o.curve <= o.straight {
        if w < 1.2 {
            '|'
        } else if vert_left >= 1.5 * h && vert_right < 0.5 * h {
            // (a tall round bracket built from pieces: the long straight
            // piece between its two curved ends is most of it, and a
            // square bracket's; the ends of a square one have no curve)
            if o.pieces > 1 && o.curve > 0.1 * h { '(' } else { '[' }
        } else if vert_right >= 1.5 * h && vert_left < 0.5 * h {
            if o.pieces > 1 && o.curve > 0.1 * h { ')' } else { ']' }
        } else if reaches_mid(x0) && !reaches_mid(x1) {
            // (a brace drawn as one glyph with long straight stems: an
            // angle bracket has only slanted strokes)
            if stems { '{' } else { '⟨' }
        } else if reaches_mid(x1) && !reaches_mid(x0) {
            if stems { '}' } else { '⟩' }
        } else {
            return None;
        }
    } else if reaches_mid(x0) && !reaches_mid(x1) {
        // a brace has a sharp point at mid-height: near its outer edge the
        // outline is only at the point, where a parenthesis bulges over a
        // long stretch
        if (o.pieces == 1 && o.curves > 30) || cusp(x0) { '{' } else { '(' }
    } else if reaches_mid(x1) && !reaches_mid(x0) {
        if (o.pieces == 1 && o.curves > 30) || cusp(x1) { '}' } else { ')' }
    } else {
        return None; // e.g. an integral sign
    };
    Some((kind, x0, x1, y0, y1))
}

/// Tall brackets on each page of `pdftocairo -svg` output, in pdftohtml's
/// pixels. Glyph outlines are defined once (`<g id="glyph-4-5"><path d=..>`)
/// and placed with `<use xlink:href="#glyph-4-5" x=".." y=".."/>`.
pub fn parse_svg_delims(svg: &str) -> Vec<Vec<Delim>> {
    let mut outlines: std::collections::HashMap<String, Outline> = std::collections::HashMap::new();
    let defs = svg.split("</defs>").next().unwrap_or("");
    for g in defs.split("<g id=\"").skip(1) {
        let Some((id, body)) = g.split_once('"') else { continue };
        let body = body.split("</g>").next().unwrap_or("");
        let Some(d) = body.split(" d=\"").nth(1).and_then(|r| r.split('"').next()) else { continue };
        outlines.insert(id.to_string(), outline(d));
    }
    let attr = |tag: &str, name: &str| -> Option<String> {
        tag.split(&format!(" {name}=\"")).nth(1)?.split('"').next().map(str::to_string)
    };
    svg_pages(svg)
        .into_iter()
        .map(|page| {
            // every placed glyph, moved to its place on the page (points)
            let mut placed: Vec<Outline> = page
                .split("<use ")
                .skip(1)
                .filter_map(|tag| {
                    let tag = format!(" {}", tag.split("/>").next()?);
                    let id = attr(&tag, "xlink:href")?.trim_start_matches('#').to_string();
                    let o = outlines.get(&id)?;
                    let x: f32 = attr(&tag, "x")?.parse().ok()?;
                    let y: f32 = attr(&tag, "y")?.parse().ok()?;
                    let mut o = o.clone();
                    // ("glyph-4-5": the fifth glyph of the page's font 4)
                    o.font = id.strip_prefix("glyph-").and_then(|r| r.split('-').next()).and_then(|f| f.parse().ok());
                    for p in o.pts.iter_mut() {
                        p.0 += x;
                        p.1 += y;
                    }
                    o.bbox = (o.bbox.0 + x, o.bbox.1 + x, o.bbox.2 + y, o.bbox.3 + y);
                    (o.pts.len() >= 4).then_some(o)
                })
                .collect();
            // Tall brackets are often built from pieces (top hook, straight
            // extension, bottom hook) stacked at one x: join touching narrow
            // pieces into one outline before classifying.
            let bbox = |o: &Outline| o.bbox;
            placed.sort_by(|a, b| a.bbox.2.total_cmp(&b.bbox.2));
            // (sorted by top, so many glyphs of the text beside a tall
            // bracket come between its pieces: search all narrow stacks)
            let mut stacks: Vec<Outline> = Vec::new();
            for o in placed {
                let (l, r, t, b) = bbox(&o);
                // (a piece wider than it is tall is no piece of a tall
                // bracket: the end of a brace laid under a bracketed term
                // stands right under the bracket's foot, in the same font)
                let narrow = r - l <= 8.0 && r - l <= b - t;
                // (the pieces of one bracket are glyphs of one font: the
                // prime of the line below, right under a bracket's foot,
                // is no piece of it)
                let joined = narrow
                    && stacks.iter_mut().rev().filter(|s| s.bbox.1 - s.bbox.0 <= 8.0 && s.bbox.1 - s.bbox.0 <= s.bbox.3 - s.bbox.2 && s.bbox.3 >= t - 3.0 && s.font == o.font).any(|s| {
                        let (sl, sr, _, sb) = bbox(s);
                        let overlap = r.min(sr) - l.max(sl);
                        // (the pieces of a brace share only its thin stem)
                        let fits = sr - sl <= 8.0 && overlap >= (0.5 * (r - l).min(sr - sl)).min(0.9);
                        if fits && t <= sb + 1.0 && t >= sb - 3.0 {
                            s.pts.extend(o.pts.iter().copied());
                            s.straight += o.straight;
                            s.curve += o.curve;
                            s.curves += o.curves;
                            s.pieces += o.pieces;
                            s.bbox = (sl.min(l), sr.max(r), s.bbox.2.min(t), sb.max(o.bbox.3));
                            true
                        } else {
                            false
                        }
                    });
                if !joined {
                    stacks.push(o);
                }
            }
            if std::env::var_os("PDF2MD_SVGDEBUG").is_some() {
                for s in &stacks {
                    if s.bbox.3 - s.bbox.2 > 10.0 && s.bbox.1 - s.bbox.0 < 12.0 {
                        eprintln!("stack {:?} pieces {} -> {:?}", s.bbox, s.pieces, classify_outline(s).map(|c| c.0));
                    }
                }
            }
            stacks
                .iter()
                .filter_map(classify_outline)
                .map(|(kind, x0, x1, y0, y1)| Delim {
                    left: x0 * 1.5,
                    right: x1 * 1.5,
                    top: y0 * 1.5,
                    bottom: y1 * 1.5,
                    kind,
                })
                .collect()
        })
        .collect()
}

/// Where the words of a piece of text stand that holds several names set
/// far apart, "friction      gravity": (word, left, right). The first
/// word stands at the piece's left end and the last at its right end, each
/// as wide as its letters usually are; the others are spread between.
pub(crate) fn word_boxes(text: &str, left: f32, right: f32, size: f32) -> Vec<(String, f32, f32)> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let natural = |w: &str| (w.chars().map(char_width).sum::<f32>() * size).min(right - left);
    match words.as_slice() {
        [] => Vec::new(),
        [one] => vec![(one.to_string(), left, right)],
        [first, between @ .., last] => {
            let (a, b) = (left + natural(first), right - natural(last));
            let mut out = vec![(first.to_string(), left, a)];
            let step = (b - a) / (between.len() + 1) as f32;
            for (k, w) in between.iter().enumerate() {
                let c = a + step * (k + 1) as f32;
                out.push((w.to_string(), c - 0.5 * natural(w), c + 0.5 * natural(w)));
            }
            out.push((last.to_string(), b, right));
            out
        }
    }
}

/// One span per word, spread over the span's width by character count.
/// A table of numbers set between rules across its columns, the rows
/// close under each other with no line around a cell (Lucid's Table A.1,
/// p. 485: three columns of Newton's method, f(x), f′(x), xₙ, a rule under
/// the head and over each group, the result of each group in a box): the
/// grid of its rows and columns, as a table framed by lines has one, and
/// the rules that are its own. Without it the rows were formulas whose
/// rules were fraction bars, and the boxed results pictures. Rows of
/// numbers only, six of them at least and as many numbers in each, in
/// columns that do not touch; two rules at least that reach over all
/// columns and no further than a few letters beyond; the table is what
/// stands from the first of them to the last, every line of it within
/// the rules' width (a line of text running past it: no table).
fn ruled_number_table(page: &Page, body: f32) -> Option<(Grid, Vec<Rule>)> {
    let number = |w: &str| {
        let w = w.trim_start_matches(['-', '−', '+']);
        w.chars().any(|c| c.is_ascii_digit()) && w.chars().all(|c| c.is_ascii_digit() || c == '.') && w.matches('.').count() <= 1
    };
    let rows: Vec<(&Line, Vec<Span>)> = page
        .lines
        .iter()
        .map(|l| (l, l.spans.iter().flat_map(split_span_words).collect::<Vec<_>>()))
        .filter(|(_, w)| w.len() >= 2 && w.iter().all(|s| number(&s.text)))
        .collect();
    let k = (2..=8).max_by_key(|&k| rows.iter().filter(|(_, w)| w.len() == k).count())?;
    let rows: Vec<&(&Line, Vec<Span>)> = rows.iter().filter(|(_, w)| w.len() == k).collect();
    if rows.len() < 6 {
        return None;
    }
    // (the columns: number i of each row left of number i + 1 of every row)
    let mut xs = Vec::new();
    for i in 0..k - 1 {
        let right = rows.iter().map(|(_, w)| w[i].right()).fold(f32::MIN, f32::max);
        let next = rows.iter().map(|(_, w)| w[i + 1].left).fold(f32::MAX, f32::min);
        if right > next - 0.3 * body {
            return None;
        }
        xs.push((right + next) / 2.0);
    }
    let first = rows.iter().map(|(_, w)| w[0].left).fold(f32::MAX, f32::min);
    let last = rows.iter().map(|(_, w)| w[k - 1].right()).fold(f32::MIN, f32::max);
    let across: Vec<Rule> = page.rules.iter().filter(|r| r.bottom - r.top <= 3.0 && r.left <= first + 1.0 && r.left >= first - 3.0 * body && r.right >= last - 1.0 && r.right <= last + 3.0 * body).copied().collect();
    if across.len() < 2 {
        return None;
    }
    let (left, right) = (across.iter().map(|r| r.left).fold(f32::MAX, f32::min), across.iter().map(|r| r.right).fold(f32::MIN, f32::max));
    let (top, bottom) = (across.iter().map(|r| r.top).fold(f32::MAX, f32::min), across.iter().map(|r| r.bottom).fold(f32::MIN, f32::max));
    let (row_top, row_bottom) = (rows.iter().map(|(l, _)| l.top).fold(f32::MAX, f32::min), rows.iter().map(|(l, _)| l.top + l.size).fold(f32::MIN, f32::max));
    // (the rules hold the rows: from a few lines over the first to a few
    // under the last)
    if top > row_top || bottom < row_bottom - body || row_top - top > 5.0 * body || bottom - row_bottom > 5.0 * body {
        return None;
    }
    let mut inside: Vec<&Line> = page.lines.iter().filter(|l| l.top + l.size / 2.0 > top && l.top + l.size / 2.0 < bottom).collect();
    if inside.iter().any(|l| l.left < left - body || l.right > right + body) {
        return None;
    }
    inside.sort_by(|a, b| a.top.total_cmp(&b.top));
    let mut ys = vec![top];
    for w in inside.windows(2) {
        if w[1].top - w[0].top >= 0.5 * body {
            ys.push((w[0].top + w[1].top + w[0].size) / 2.0);
        }
    }
    ys.push(bottom);
    let mut all = vec![left];
    all.extend(xs);
    all.push(right);
    Some((Grid { xs: all, ys, across: across.clone() }, across))
}

pub(crate) fn split_span_words(s: &Span) -> Vec<Span> {
    let chars: Vec<char> = s.text.chars().collect();
    let n = chars.len().max(1) as f32;
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && !chars[i].is_whitespace() {
            i += 1;
        }
        let mut t = s.clone();
        t.text = chars[start..i].iter().collect();
        t.left = s.left + s.width * start as f32 / n;
        t.width = s.width * (i - start) as f32 / n;
        out.push(t);
    }
    out
}

/// Put the brackets found in the SVG into the text as spans of the
/// big-symbol font, replacing the empty pieces pdftohtml gives for them (or
/// filling in the ones it dropped). Brackets that are ordinary text-font
/// characters are already there and left alone.
fn insert_delims(doc: &mut Doc, delims: Vec<Vec<Delim>>) {
    // (TeX's own big-symbol font: not the font of another package's
    // integral signs that goes by its name, in which a bracket is no sign)
    // (… and of its fonts the one of the book's own size: a bracket written
    // in a small one counts as small)
    let own = |f: &Font| f.family.starts_with("CMEX") && !f.family.contains('-') && !f.family.contains('/');
    let nearest = |fits: &dyn Fn(&Font) -> bool| (0..doc.fonts.len()).filter(|&k| fits(&doc.fonts[k])).min_by(|&a, &b| (doc.fonts[a].size - doc.body_size).abs().total_cmp(&(doc.fonts[b].size - doc.body_size).abs()));
    let font = match nearest(&own).or_else(|| nearest(&|f: &Font| f.family.starts_with("CMEX/"))) {
        Some(i) => i,
        None => {
            doc.fonts.push(Font { size: doc.body_size, family: "CMEX10".into(), math: true, color: [0; 3] });
            doc.fonts.len() - 1
        }
    };
    let fonts = doc.fonts.clone();
    let body = doc.body_size;
    let is_cmex = |s: &Span| fonts.get(s.font).is_some_and(|f| f.family.starts_with("CMEX"));
    let size_of = |s: &Span| fonts.get(s.font).map_or(s.height, |f| f.size);
    for (page, ds) in doc.pages.iter_mut().zip(delims) {
        let mut changed = vec![false; page.lines.len()];
        // (the pieces of a brace laid on its side, "|", "{z" and "}" in a
        // row: no bracket takes the place of one, though the end of the
        // brace stand right under a tall bracket's foot)
        let brace_rows: Vec<f32> = page.lines.iter().flat_map(|l| &l.spans).filter(|s| is_cmex(s) && s.text.contains('z') && s.text.trim().chars().all(|c| "|{}z ".contains(c))).map(|s| s.top).collect();
        let of_a_brace = |s: &Span| is_cmex(s) && !s.text.trim().is_empty() && s.text.trim().chars().all(|c| "|{}z ".contains(c)) && brace_rows.iter().any(|t| (t - s.top).abs() <= 3.0);
        // (a bracket no taller than the book's type, where the text has an
        // empty piece of the big-symbol font, is that piece: "\\big[" in
        // small type, and the outline says which bracket. So is its
        // partner of the same height, whose piece pdftohtml dropped.)
        let tall_enough: Vec<bool> = ds
            .iter()
            .map(|d| d.bottom - d.top >= 1.08 * body || page.lines.iter().flat_map(|l| &l.spans).any(|s| is_cmex(s) && s.text.trim().is_empty() && s.left < d.right - 0.5 && s.right() > d.left + 0.5 && s.top < d.bottom && s.bottom() > d.top))
            .collect();
        // (a bracket at whose place a piece of the big-symbol font without
        // a character stands is surely a bracket, and not in the text yet;
        // so is its partner of the same height, whose piece pdftohtml dropped)
        let nameless: Vec<bool> = ds.iter().map(|d| page.lines.iter().flat_map(|l| &l.spans).any(|s| is_cmex(s) && s.left < d.right - 0.5 && s.right() > d.left + 0.5 && s.top < d.bottom && s.bottom() > d.top && s.text.chars().all(|c| c.is_whitespace() || c == '\u{fffd}'))).collect();
        let sure: Vec<bool> = ds.iter().enumerate().map(|(k, d)| nameless[k] || ds.iter().zip(&nameless).any(|(p, ok)| *ok && (p.top - d.top).abs() <= 1.0 && (p.bottom - d.bottom).abs() <= 1.0 && "([{".contains(d.kind) && ")]}".contains(p.kind) && p.left > d.right)).collect();
        let partnered: Vec<bool> = ds
            .iter()
            .map(|d| ds.iter().zip(&tall_enough).any(|(p, ok)| *ok && (p.top - d.top).abs() <= 1.0 && (p.bottom - d.bottom).abs() <= 1.0 && (("([{".contains(p.kind) && ")]}".contains(d.kind)) || (")]}".contains(p.kind) && "([{".contains(d.kind)))))
            .collect();
        for (di, d) in ds.into_iter().enumerate() {
            let overlaps = |s: &Span| s.left < d.right - 0.5 && s.right() > d.left + 0.5 && s.top < d.bottom && s.bottom() > d.top;
            let has_piece = sure[di];
            let as_text = page.lines.iter().flat_map(|l| &l.spans).any(|s| {
                // (the bracket is in the text, or it is a stroke of a large
                // letter or figure of a title: the "1" of a chapter's number)
                // (in TeX's symbol font the brackets are the letters h i ⟨⟩,
                // f g {}, j |: the ket of "\left| ψ \right>" at its usual size)
                let symbols = fonts.get(s.font).is_some_and(|f| f.family.starts_with("CMSY"));
                // (a piece of several words with another bracket in it is not
                // this one, which stands in a blank of the piece: "1)  log"
                // with a tall "[" before the "log" — unless the word at the
                // bracket's place has one)
                let brackets = |t: &str| t.chars().any(|c| "()[]|{}⟨⟩".contains(c));
                let in_text = if has_piece && s.text.trim().contains(' ') && !s.text.contains(d.kind) { split_span_words(s).iter().any(|w| overlaps(w) && brackets(&w.text)) } else { brackets(s.text.trim()) };
                !is_cmex(s) && overlaps(s) && (in_text || (symbols && s.text.trim().chars().any(|c| "hifgj".contains(c))) || (size_of(s) >= 1.3 * body && s.text.chars().any(char::is_alphanumeric)))
            });
            // (a stroke of a letter drawn as a bare outline — a glyph the PDF
            // uses once may come so: the "j" of a heading — lies inside a
            // word of the text and is no taller than it)
            let in_word = page.lines.iter().flat_map(|l| &l.spans).any(|s| {
                !fonts.get(s.font).is_some_and(|f| f.math) && s.left <= d.left && s.right() >= d.right && s.top < d.bottom && s.bottom() > d.top && d.bottom - d.top <= 1.05 * s.height && s.text.split_whitespace().any(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3)
            });
            if as_text || in_word || page.lines.is_empty() {
                continue;
            }
            // (the sign of an integral round a closed path, ∮, is no
            // bracket, though its loop is drawn like one)
            if page.lines.iter().flat_map(|l| &l.spans).any(|s| is_cmex(s) && overlaps(s) && matches!(s.text.trim(), "H" | "I")) {
                continue;
            }
            // (taller than the book's ordinary type: in 12 pt type an
            // italic f is as tall as a tall bracket of a 10 pt book)
            if !tall_enough[di] && !partnered[di] {
                continue;
            }
            // (a bracket stands among the page's text: a curved stroke out
            // in the margin, beyond every line, is none — a letter of a
            // running head that stands sideways there)
            let (text_left, text_right) = page.lines.iter().fold((f32::MAX, f32::MIN), |(l, r), line| (l.min(line.left), r.max(line.right)));
            if d.right < text_left - body || d.left > text_right + body {
                continue;
            }
            // (a bracket drawn where a piece of a small big-symbol font
            // stands — TeX's "\\big[" in an exponent, CMEX7 — is of that
            // size: it belongs to the exponent, not to the line. That piece
            // is one sign of the bracket's own width: a root sign that
            // begins at the bracket is wider, and stays)
            let small = page.lines.iter().flat_map(|l| &l.spans).find(|s| is_cmex(s) && overlaps(s) && !of_a_brace(s) && s.text.trim().chars().count() == 1 && (s.left - d.left).abs() <= 4.0 && (s.right() - d.right).abs() <= 4.0 && size_of(s) < 0.85 * body).map(|s| (s.font, s.text.trim().to_string()));
            for (k, l) in page.lines.iter_mut().enumerate() {
                if let Some((f, t)) = &small {
                    let before = l.spans.len();
                    l.spans.retain(|s| !(s.font == *f && overlaps(s) && s.text.trim() == t));
                    changed[k] |= l.spans.len() != before;
                }
                // A lost bracket can sit in the space inside a span ("c α"
                // with the "(" between them): split such spans into words.
                if l.spans.iter().any(|s| s.left < d.left && s.right() > d.right && s.text.trim().contains(' ') && s.top < d.bottom && s.bottom() > d.top) {
                    l.spans = l
                        .spans
                        .drain(..)
                        .flat_map(|s| {
                            if s.left < d.left && s.right() > d.right && s.text.trim().contains(' ') {
                                split_span_words(&s)
                            } else {
                                vec![s]
                            }
                        })
                        .collect();
                    changed[k] = true;
                }
                // "DX" (a big ⟨ and a Σ in one span): one span per character
                if l.spans.iter().any(|s| is_cmex(s) && overlaps(s) && s.text.trim().chars().count() > 1) {
                    l.spans = l
                        .spans
                        .drain(..)
                        .flat_map(|s| {
                            if is_cmex(&s) && overlaps(&s) && s.text.trim().chars().count() > 1 {
                                let spaced: String = s.text.trim().chars().map(|c| format!("{c} ")).collect();
                                let mut t = s.clone();
                                t.text = spaced.trim_end().to_string();
                                split_span_words(&t)
                            } else {
                                vec![s]
                            }
                        })
                        .collect();
                    changed[k] = true;
                }
                let before = l.spans.len();
                l.spans.retain(|s| {
                    // (… or the character of a tall bracket's place in TeX's
                    // font: "!" for the tallest ")")
                    !(is_cmex(s) && overlaps(s) && !of_a_brace(s) && (s.text.trim().is_empty() || "()[]|{}⟨⟩DE!\"#".contains(s.text.trim())))
                });
                changed[k] |= l.spans.len() != before;
            }
            let span = Span {
                text: d.kind.to_string(),
                left: d.left,
                top: d.top,
                width: d.right - d.left,
                height: d.bottom - d.top,
                font: small.as_ref().map_or(font, |(f, _)| *f),
                bold: false,
                italic: false,
                script: Script::Normal,
                overline: false,
            styles: Vec::new(),
                tex: None,
                link: None,
                url: None,
                url_text: None,
                link_top: None,
                picture: None,
                image_key: None,
            };
            // the line whose centre is nearest the bracket's centre
            let c = (d.top + d.bottom) / 2.0;
            let k = (0..page.lines.len())
                .filter(|&k| !page.lines[k].spans.is_empty())
                .min_by(|&a, &b| {
                    let ca = page.lines[a].top + page.lines[a].size / 2.0;
                    let cb = page.lines[b].top + page.lines[b].size / 2.0;
                    (ca - c).abs().total_cmp(&(cb - c).abs())
                })
                .unwrap_or(0);
            page.lines[k].spans.push(span);
            changed[k] = true;
        }
        // The pieces of one brace stand in one line, the line of its
        // middle piece: an end that stands where a letter or a bracket of
        // the formula stands had gone to the line below.
        let middles: Vec<(usize, f32)> = page.lines.iter().enumerate().flat_map(|(k, l)| l.spans.iter().filter(|s| of_a_brace(s) && s.text.contains('z')).map(move |s| (k, s.top))).collect();
        for (k, top) in middles {
            for j in (0..page.lines.len()).filter(|j| *j != k) {
                let (mine, rest): (Vec<Span>, Vec<Span>) = std::mem::take(&mut page.lines[j].spans).into_iter().partition(|s| of_a_brace(s) && (s.top - top).abs() <= 3.0);
                page.lines[j].spans = rest;
                if !mine.is_empty() {
                    page.lines[k].spans.extend(mine);
                    (changed[j], changed[k]) = (true, true);
                }
            }
        }
        // (… and not in a line of the text farther down: pieces that had
        // no name when the lines were made, and went to the sentence under
        // the formula, are a line of their own, under their formula)
        let mut rows: Vec<(usize, Vec<Span>)> = Vec::new();
        for k in 0..page.lines.len() {
            let l = &page.lines[k];
            let Some(piece) = l.spans.iter().find(|s| of_a_brace(s)) else { continue };
            let (top, reach) = (piece.top, piece.top + 1.2 * piece.height);
            let words = l.spans.iter().filter(|s| !is_cmex(s)).flat_map(|s| s.text.split_whitespace()).filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3).count();
            let below = l.spans.iter().filter(|s| !is_cmex(s) && !s.text.trim().is_empty()).all(|s| s.top > reach);
            if words >= 4 && below {
                let (mine, rest): (Vec<Span>, Vec<Span>) = std::mem::take(&mut page.lines[k].spans).into_iter().partition(|s| of_a_brace(s) && (s.top - top).abs() <= 3.0);
                page.lines[k].spans = rest;
                changed[k] = true;
                rows.push((k, mine));
            }
        }
        for (k, l) in page.lines.iter_mut().enumerate() {
            if changed[k] && !l.spans.is_empty() {
                let col = l.col;
                // (an integral sign that begins the line is not what the
                // line's height is told by: its box stands high over it)
                *l = make_line_but(std::mem::take(&mut l.spans), &size_of, &|s: &Span| is_cmex(s) && matches!(s.text.trim(), "Z" | "R" | "I" | "H"));
                l.col = col;
            }
        }
        for (k, mine) in rows.into_iter().rev() {
            let col = page.lines[k].col;
            let mut row = make_line(mine, &size_of);
            row.col = col;
            page.lines.insert(k, row);
        }
        page.lines.retain(|l| !l.spans.is_empty());
    }
}

/// The straight black lines stroked on each page (`M x y L x y` with a
/// matrix), across or up and down, in pdftohtml's pixels: (x0, y0, x1, y1).
fn parse_svg_segments(svg: &str) -> Vec<Vec<(f32, f32, f32, f32)>> {
    svg_pages(svg)
        .into_iter()
        .map(|page| {
            let body = page.split("</defs>").last().unwrap_or(page);
            body.split("<path ")
                .skip(1)
                .filter_map(|tag| {
                    let tag = tag.split("/>").next()?;
                    let attr = |name: &str| tag.split(&format!("{name}=\"")).nth(1)?.split('"').next();
                    if attr("fill") != Some("none") || attr("stroke") != Some("rgb(0%, 0%, 0%)") || tag.contains("stroke-dasharray") {
                        return None;
                    }
                    let mut words = attr(" d")?.split_whitespace();
                    let (Some("M"), Some(x0), Some(y0), Some("L"), Some(x1), Some(y1), None) = (words.next(), words.next(), words.next(), words.next(), words.next(), words.next(), words.next()) else { return None };
                    let (x0, y0, x1, y1): (f32, f32, f32, f32) = (x0.parse().ok()?, y0.parse().ok()?, x1.parse().ok()?, y1.parse().ok()?);
                    let m: Vec<f32> = match attr("transform") {
                        Some(t) => t.strip_prefix("matrix(")?.trim_end_matches(')').split(',').filter_map(|v| v.trim().parse().ok()).collect(),
                        None => vec![1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
                    };
                    if m.len() != 6 || m[1].abs() > 1e-3 || m[2].abs() > 1e-3 {
                        return None;
                    }
                    let at = |x: f32, y: f32| (1.5 * (m[0] * x + m[4]), 1.5 * (m[3] * y + m[5]));
                    let (a, b) = (at(x0, y0), at(x1, y1));
                    ((a.0 - b.0).abs() < 0.5 || (a.1 - b.1).abs() < 0.5).then_some((a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)))
                })
                .collect()
        })
        .collect()
}

/// The thin black bars filled in on each page that stand upright, each
/// as the line down its middle: (x, top, x, bottom) in pdftohtml's pixels.
/// TeX draws a rule so, "M x y L x y L x y L x y Z", not as a stroke.
fn parse_svg_upright_bars(svg: &str) -> Vec<Vec<(f32, f32, f32, f32)>> {
    svg_pages(svg)
        .into_iter()
        .map(|page| {
            let body = page.split("</defs>").last().unwrap_or(page);
            body.split("<path ")
                .skip(1)
                .filter_map(|tag| {
                    let tag = tag.split("/>").next()?;
                    let attr = |name: &str| tag.split(&format!("{name}=\"")).nth(1)?.split('"').next();
                    if attr("fill") != Some("rgb(0%, 0%, 0%)") || tag.contains("stroke=") || tag.contains("transform=") {
                        return None;
                    }
                    let nums: Vec<f32> = attr(" d")?.split_whitespace().filter_map(|w| w.parse().ok()).collect();
                    let letters: String = attr(" d")?.split_whitespace().filter(|w| w.parse::<f32>().is_err()).collect();
                    if !(letters == "MLLLZM" || letters == "MLLLZ") || nums.len() < 8 {
                        return None;
                    }
                    let xs = [nums[0], nums[2], nums[4], nums[6]];
                    let ys = [nums[1], nums[3], nums[5], nums[7]];
                    let (x0, x1) = (xs.iter().copied().fold(f32::MAX, f32::min), xs.iter().copied().fold(f32::MIN, f32::max));
                    let (y0, y1) = (ys.iter().copied().fold(f32::MAX, f32::min), ys.iter().copied().fold(f32::MIN, f32::max));
                    (x1 - x0 <= 1.0 && y1 - y0 >= 5.0).then_some((0.75 * (x0 + x1), 1.5 * y0, 0.75 * (x0 + x1), 1.5 * y1))
                })
                .collect()
        })
        .collect()
}

/// Frames and grids among the straight lines of a page: vertical lines of
/// one height, with horizontal lines from the first to the last of them
/// at their top, at their foot and maybe between.
fn find_grids(segments: &[(f32, f32, f32, f32)]) -> Vec<Grid> {
    // lines drawn in pieces (a table's upright lines, row by row) are one
    let joined = |mut pieces: Vec<(f32, f32, f32)>| -> Vec<(f32, f32, f32)> {
        // (where it stands, from, to)
        // (pieces of one line may differ by a hair in where they stand)
        pieces.sort_by(|a, b| a.0.round().total_cmp(&b.0.round()).then(a.1.total_cmp(&b.1)));
        let mut out: Vec<(f32, f32, f32)> = Vec::new();
        for p in pieces {
            match out.last_mut() {
                Some(l) if (l.0 - p.0).abs() < 1.0 && p.1 <= l.2 + 4.0 => l.2 = l.2.max(p.2),
                _ => out.push(p),
            }
        }
        out
    };
    let upright = joined(segments.iter().filter(|s| (s.0 - s.2).abs() < 0.5 && s.3 - s.1 >= 8.0).map(|s| (s.0, s.1, s.3)).collect());
    let across = joined(segments.iter().filter(|s| (s.1 - s.3).abs() < 0.5 && s.2 - s.0 >= 8.0).map(|s| (s.1, s.0, s.2)).collect());
    let mut grids: Vec<Grid> = Vec::new();
    for &(_, top, bottom) in &upright {
        let mut xs: Vec<f32> = upright.iter().filter(|u| (u.1 - top).abs() < 3.0 && (u.2 - bottom).abs() < 3.0).map(|u| u.0).collect();
        xs.sort_by(f32::total_cmp);
        xs.dedup_by(|a, b| (*a - *b).abs() < 2.0);
        if xs.len() < 2 {
            continue;
        }
        let (left, right) = (xs[0], xs[xs.len() - 1]);
        let mut ys: Vec<f32> = across.iter().filter(|a| a.1 <= left + 3.0 && a.2 >= right - 3.0 && a.0 >= top - 3.0 && a.0 <= bottom + 3.0).map(|a| a.0).collect();
        ys.sort_by(f32::total_cmp);
        ys.dedup_by(|a, b| (*a - *b).abs() < 2.0);
        if ys.len() < 2 || (ys[0] - top).abs() > 3.0 || (ys[ys.len() - 1] - bottom).abs() > 3.0 {
            continue;
        }
        let grid = Grid { xs, ys, across: Vec::new() };
        if !grids.contains(&grid) {
            grids.push(grid);
        }
    }
    grids
}

/// A rule drawn as a stroke, not as a filled rectangle (some typesetters
/// draw their fraction bars so): a thin black line from one point straight
/// across to another,
/// `<path fill="none" stroke-width="0.448" … stroke="rgb(0%, 0%, 0%)" …
/// d="M 0.0007 -0.0005 L 10.53 -0.0005" transform="matrix(1, 0, 0, -1, 158, 320)"/>`.
fn stroked_rule(tag: &str) -> Option<(Rule, [u8; 3])> {
    let attr = |name: &str| tag.split(&format!("{name}=\"")).nth(1)?.split('"').next();
    if attr("fill") != Some("none") || tag.contains("stroke-dasharray") {
        return None;
    }
    let ink = svg_color(attr("stroke")?)?;
    let width: f32 = attr("stroke-width")?.parse().ok()?;
    let d = attr(" d")?;
    let mut words = d.split_whitespace();
    let (Some("M"), Some(x0), Some(y0), Some("L"), Some(x1), Some(y1), None) = (words.next(), words.next(), words.next(), words.next(), words.next(), words.next(), words.next()) else { return None };
    let (x0, y0, x1, y1): (f32, f32, f32, f32) = (x0.parse().ok()?, y0.parse().ok()?, x1.parse().ok()?, y1.parse().ok()?);
    // matrix(a, b, c, d, e, f)
    let m: Vec<f32> = match attr("transform") {
        Some(t) => t.strip_prefix("matrix(")?.trim_end_matches(')').split(',').filter_map(|v| v.trim().parse().ok()).collect(),
        None => vec![1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
    };
    if m.len() != 6 || m[1].abs() > 1e-3 || m[2].abs() > 1e-3 {
        return None;
    }
    let (x0, x1) = ((m[0] * x0 + m[4]).min(m[0] * x1 + m[4]), (m[0] * x0 + m[4]).max(m[0] * x1 + m[4]));
    let (y0, y1) = (m[3] * y0 + m[5], m[3] * y1 + m[5]);
    let width = width * m[3].abs();
    ((y1 - y0).abs() < 0.05 && width <= 1.5 && x1 - x0 >= 2.0).then(|| (Rule { left: x0 * 1.5, right: x1 * 1.5, top: (y0 - width / 2.0) * 1.5, bottom: (y0 + width / 2.0) * 1.5 }, ink))
}

/// A straight stroke that runs across or down the page, of whatever
/// thickness, as the rectangle of ink it lays (pdftohtml's pixels), and
/// how light that ink is, 0 (black) to 1 (white).
fn stroked_band(tag: &str) -> Option<(Rule, f32)> {
    let attr = |name: &str| tag.split(&format!("{name}=\"")).nth(1)?.split('"').next();
    if attr("fill") != Some("none") || tag.contains("stroke-dasharray") || attr("stroke-linecap").is_some_and(|c| c != "butt") {
        return None;
    }
    let ink = svg_color(attr("stroke")?)?;
    let width: f32 = attr("stroke-width")?.parse().ok()?;
    let d = attr(" d")?;
    let mut words = d.split_whitespace();
    let (Some("M"), Some(x0), Some(y0), Some("L"), Some(x1), Some(y1), None) = (words.next(), words.next(), words.next(), words.next(), words.next(), words.next(), words.next()) else { return None };
    let (x0, y0, x1, y1): (f32, f32, f32, f32) = (x0.parse().ok()?, y0.parse().ok()?, x1.parse().ok()?, y1.parse().ok()?);
    let m: Vec<f32> = match attr("transform") {
        Some(t) => t.strip_prefix("matrix(")?.trim_end_matches(')').split(',').filter_map(|v| v.trim().parse().ok()).collect(),
        None => vec![1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
    };
    if m.len() != 6 || m[1].abs() > 1e-3 || m[2].abs() > 1e-3 {
        return None;
    }
    let (ax, bx) = (m[0] * x0 + m[4], m[0] * x1 + m[4]);
    let (ay, by) = (m[3] * y0 + m[5], m[3] * y1 + m[5]);
    let (half_x, half_y) = if (ay - by).abs() < 0.05 {
        (0.0, width * m[3].abs() / 2.0)
    } else if (ax - bx).abs() < 0.05 {
        (width * m[0].abs() / 2.0, 0.0)
    } else {
        return None;
    };
    let light = ink.iter().map(|&c| f32::from(c)).sum::<f32>() / 765.0;
    Some((Rule { left: (ax.min(bx) - half_x) * 1.5, right: (ax.max(bx) + half_x) * 1.5, top: (ay.min(by) - half_y) * 1.5, bottom: (ay.max(by) + half_y) * 1.5 }, light))
}

/// The bars of grey drawn down each page of `pdftocairo -svg` output, in
/// pdftohtml's pixels: a straight stroke from top to bottom, 1.5 to 6 pt
/// thick and two lines of text long at least, of grey ink (a black line
/// is of a drawing or a table). Such a bar beside the text marks what
/// stands next to it as a passage set apart.
pub fn parse_svg_side_bars(svg: &str) -> Vec<Vec<Rule>> {
    svg_pages(svg)
        .into_iter()
        .map(|chunk| {
            chunk
                .split("<path ")
                .skip(1)
                .filter_map(|tag| stroked_band(tag.split("/>").next().unwrap_or("")))
                .filter(|(b, light)| (0.2..0.9).contains(light) && (2.25..=9.0).contains(&(b.right - b.left)) && b.bottom - b.top >= 30.0)
                .map(|(b, _)| b)
                .collect()
        })
        .collect()
}

/// A colour as the SVG writes it, "rgb(0%, 0%, 100%)": red, green, blue.
fn svg_color(c: &str) -> Option<[u8; 3]> {
    let parts: Vec<f32> = c.strip_prefix("rgb(")?.trim_end_matches(')').split(',').filter_map(|v| v.trim().trim_end_matches('%').parse().ok()).collect();
    (parts.len() == 3).then(|| [0, 1, 2].map(|k| (parts[k] * 2.55).round().clamp(0.0, 255.0) as u8))
}

/// Thin horizontal black rectangles on each page of `pdftocairo -svg`
/// output, in pdftohtml's pixels (1.5 per point).
///
/// A rule is written as
/// `<path fill-rule="nonzero" fill="rgb(0%, 0%, 0%)" ... d="M x0 y0 L x1 y0 L x1 y1 L x0 y1 Z ..."/>`.
/// Glyph outlines live in `<defs>` with an `id`, and figures use strokes
/// or curves, so those are skipped.
pub fn parse_svg_rules(svg: &str) -> Vec<Vec<Rule>> {
    parse_svg_rules_inked(svg).into_iter().map(|page| page.into_iter().filter(|r| r.1 == [0; 3]).map(|r| r.0).collect()).collect()
}

/// As [`parse_svg_rules`], in whatever colour: each rule with its colour.
/// (The answers to a problem set are printed in blue, fraction bars and
/// all: see [`read_drawings`], which keeps the bars of the text.)
fn parse_svg_rules_inked(svg: &str) -> Vec<Vec<(Rule, [u8; 3])>> {
    let mut pages = Vec::new();
    for chunk in svg_pages(svg) {
        let mut rules = Vec::new();
        for tag in chunk.split("<path ").skip(1) {
            let tag = tag.split("/>").next().unwrap_or("");
            if let Some(rule) = stroked_rule(tag) {
                rules.push(rule);
                continue;
            }
            let Some(ink) = tag.split("fill=\"").nth(1).and_then(|c| c.split('"').next()).and_then(svg_color) else { continue };
            if tag.contains("id=\"") || tag.contains("transform=") {
                continue;
            }
            let Some(d) = tag.split("d=\"").nth(1).and_then(|r| r.split('"').next()) else { continue };
            if d.contains(['C', 'Q', 'A']) {
                continue; // curves: a glyph or a drawing, not a bar
            }
            // one path may hold several rectangles, each closed by Z
            for piece in d.split('Z') {
                let nums: Vec<f32> = piece
                    .split(|c: char| c.is_ascii_alphabetic() || c.is_whitespace() || c == ',')
                    .filter_map(|t| t.parse().ok())
                    .collect();
                if nums.len() < 8 {
                    continue;
                }
                let xs = nums.iter().step_by(2);
                let ys = nums.iter().skip(1).step_by(2);
                let (x0, x1) = xs.fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
                let (y0, y1) = ys.fold((f32::MAX, f32::MIN), |(a, b), &y| (a.min(y), b.max(y)));
                if y1 - y0 <= 1.5 && x1 - x0 >= 2.0 {
                    rules.push((Rule { left: x0 * 1.5, right: x1 * 1.5, top: y0 * 1.5, bottom: y1 * 1.5 }, ink));
                }
            }
        }
        pages.push(rules);
    }
    pages
}

/// The panels of colour on each page of `pdftocairo -svg` output, in
/// pdftohtml's pixels: rectangles filled with something between black and
/// white, big enough to stand behind a line of text or more (the grey
/// ground of a table and of its caption in an ebook-made PDF).
pub fn parse_svg_shades(svg: &str) -> Vec<Vec<(Rule, f32)>> {
    let mut pages = Vec::new();
    for chunk in svg_pages(svg) {
        let mut shades = Vec::new();
        for tag in chunk.split("<path ").skip(1) {
            let tag = tag.split("/>").next().unwrap_or("");
            // (a panel laid as one stroke of a very thick pen, as wide as
            // the panel or as tall: a line of grey 381 pt thick drawn down
            // the middle of the text is the ground of an example)
            if let Some((band, light)) = stroked_band(tag).filter(|(b, light)| (0.3..0.98).contains(light) && b.right - b.left >= 30.0 && b.bottom - b.top >= 15.0) {
                shades.push((band, light));
                continue;
            }
            if tag.contains("id=\"") || tag.contains("transform=") {
                continue;
            }
            // fill="rgb(86.2%, 86.2%, 87%)": how light it is
            let Some(rgb) = tag.split("fill=\"rgb(").nth(1).and_then(|r| r.split(')').next()) else { continue };
            let parts: Vec<f32> = rgb.split(',').filter_map(|v| v.trim().trim_end_matches('%').parse().ok()).collect();
            if parts.len() != 3 {
                continue;
            }
            let light = parts.iter().sum::<f32>() / 300.0;
            if !(0.3..0.98).contains(&light) {
                continue;
            }
            let Some(d) = tag.split("d=\"").nth(1).and_then(|r| r.split('"').next()) else { continue };
            if d.contains(['C', 'Q', 'A']) {
                continue;
            }
            for piece in d.split('Z') {
                let nums: Vec<f32> = piece.split(|c: char| c.is_ascii_alphabetic() || c.is_whitespace() || c == ',').filter_map(|t| t.parse().ok()).collect();
                if nums.len() != 8 {
                    continue;
                }
                let (x0, x1) = nums.iter().step_by(2).fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
                let (y0, y1) = nums.iter().skip(1).step_by(2).fold((f32::MAX, f32::MIN), |(a, b), &y| (a.min(y), b.max(y)));
                if x1 - x0 >= 20.0 && y1 - y0 >= 10.0 {
                    shades.push((Rule { left: x0 * 1.5, right: x1 * 1.5, top: y0 * 1.5, bottom: y1 * 1.5 }, light));
                }
            }
        }
        pages.push(shades);
    }
    pages
}

/// A root sign is of the line that holds what stands under its bar. Lines
/// are put together from the heights of their pieces, and the box of a
/// root sign stands high: between a sentence and the display under it the
/// sign went to the sentence (the display then read "e = e_B" for
/// e = √Z₃ e_B), or the root of a small matrix in a sentence to the
/// display over it. The bar begins at the sign's right edge, in its box; the
/// line with the most pieces right under the bar, within its width, is
/// the sign's.
fn roots_to_radicands(doc: &mut Doc) {
    let fonts = doc.fonts.clone();
    let size_of = |s: &Span| fonts.get(s.font).map_or(s.height, |f| f.size);
    // (the sign by its character, or by its place in TeX's fonts of signs)
    let root = |s: &Span| {
        let family = fonts.get(s.font).map_or("", |f| f.family.as_str()).to_uppercase();
        let t = s.text.trim();
        t == "√" || (family.starts_with("CMEX") && matches!(t, "p" | "q" | "r" | "s")) || (family.starts_with("CMSY") && t == "p")
    };
    for page in doc.pages.iter_mut() {
        // (a root sign given in one piece with the sign before it, "≡ √" in
        // MIT QFT II's lecture 16, a ≡ mr/√(x(1−x)): each sign a piece)
        for line in page.lines.iter_mut() {
            if line.spans.iter().any(|s| s.text.contains('√') && s.text.trim().contains(char::is_whitespace)) {
                line.spans = line.spans.iter().flat_map(|s| if s.text.contains('√') && s.text.trim().contains(char::is_whitespace) { split_span_words(s) } else { vec![s.clone()] }).collect();
            }
        }
        loop {
            let mut step: Option<(usize, usize, usize)> = None;
            'find: for (li, line) in page.lines.iter().enumerate() {
                for (si, s) in line.spans.iter().enumerate() {
                    if !root(s) {
                        continue;
                    }
                    if std::env::var_os("PDF2MD_ROOTDEBUG").is_some() {
                        let near: Vec<_> = page.rules.iter().filter(|r| (r.top - s.top).abs() < 30.0 && (r.left - s.right()).abs() < 40.0).map(|r| (r.left.round(), r.right.round(), r.top.round())).collect();
                        eprintln!("ROOT {:?} line {li} left {:.1} right {:.1} top {:.1} h {:.1} near {:?}", s.text, s.left, s.right(), s.top, s.height, near);
                    }
                    let Some(bar) = page.rules.iter().find(|r| (r.left - s.right()).abs() <= 3.0 && r.top >= s.top - 3.0 && r.top <= s.bottom() + 3.0 && r.right - r.left >= 2.0) else { continue };
                    let reach = 1.3 * size_of(s).max(s.height);
                    let under = |l: &Line| l.spans.iter().filter(|n| !root(n) && !n.text.trim().is_empty() && n.left >= bar.left - 2.0 && n.left + n.width / 2.0 <= bar.right + 2.0 && n.top >= bar.bottom - 3.0 && n.top <= bar.bottom + reach).map(|n| n.top - bar.bottom).fold(f32::MAX, f32::min);
                    // (its own line has nothing at all under the bar: a
                    // radicand that is part of a longer piece stays)
                    let here = line.spans.iter().filter(|n| !root(n) && !n.text.trim().is_empty() && n.left < bar.right && n.right() > bar.left && n.top >= bar.bottom - 0.6 * reach && n.top <= bar.bottom + reach).count();
                    // (the line whose piece stands nearest under the bar; a
                    // line in type as large as the sign's own: the halves
                    // of a small fraction in a sentence are put together
                    // later, root and all)
                    let best = (0..page.lines.len()).filter(|&m| m != li).map(|m| (under(&page.lines[m]), m)).min_by(|a, b| a.0.total_cmp(&b.0));
                    if let Some((gap, m)) = best {
                        // (… and clear of its own line: the rows of a
                        // fraction that stands in a sentence reach into
                        // the sentence's line, and are put together later)
                        let clear = page.lines[m].top >= line.top + line.size - 2.0 || page.lines[m].top + page.lines[m].size <= line.top + 2.0;
                        if here == 0 && gap < f32::MAX && page.lines[m].size >= 0.85 * line.size && clear {
                            if std::env::var_os("PDF2MD_ROOTDEBUG").is_some() {
                                eprintln!("ROOTMOVE from line {li} (size {:.1}, top {:.1}, {:?}) to {m} (size {:.1}, top {:.1}, {:?}) gap {gap:.1} bar {:?}", line.size, line.top, line.spans.iter().map(|n| n.text.chars().take(12).collect::<String>()).collect::<Vec<_>>(), page.lines[m].size, page.lines[m].top, page.lines[m].spans.iter().map(|n| n.text.chars().take(12).collect::<String>()).take(8).collect::<Vec<_>>(), (bar.left.round(), bar.right.round(), bar.top.round()));
                            }
                            step = Some((li, si, m));
                            break 'find;
                        }
                    }
                }
            }
            let Some((li, si, m)) = step else { break };
            let s = page.lines[li].spans.remove(si);
            page.lines[m].spans.push(s);
            for k in [li, m] {
                let line = &mut page.lines[k];
                if !line.spans.is_empty() {
                    let (col, bars) = (line.col, std::mem::take(&mut line.bars));
                    *line = Line { col, bars, ..make_line(std::mem::take(&mut line.spans), &size_of) };
                }
            }
            page.lines.retain(|l| !l.spans.is_empty());
        }
    }
}

/// A bar just above a single span, with nothing above the bar (so it is not
/// a fraction bar) and no root sign right before it, is an overline: Ā.
fn mark_overlines(doc: &mut Doc) {
    let fonts = doc.fonts.clone();
    let size_of = |s: &Span| fonts.get(s.font).map_or(s.height, |f| f.size);
    for page in doc.pages.iter_mut() {
        // The numerator of a small fraction may come in one piece with the
        // letters before it ("αx ∂" over "∂x": an exponent and, behind a
        // gap, the ∂ of ∂/∂x). The word over the bar is cut off, or the
        // bar would be a line over its denominator.
        for r in page.rules.clone() {
            let under = page.lines.iter().flat_map(|l| l.spans.iter()).any(|t| t.left >= r.left - 2.0 && t.right() <= r.right + 3.0 && t.top >= r.bottom - 3.0 && t.top <= r.bottom + 0.5 * t.height);
            if !under {
                continue;
            }
            for line in page.lines.iter_mut() {
                let found = (0..line.spans.len()).find(|&k| {
                    let s = &line.spans[k];
                    let above = s.bottom() <= r.top + 3.0 && s.bottom() >= r.top - 0.5 * s.height && s.left < r.right && s.right() > r.left;
                    let sticks_out = s.left < r.left - 2.0 || s.right() > r.right + 2.0;
                    above && sticks_out && s.text.trim().contains(' ') && {
                        let words = split_span_words(s);
                        let over: Vec<&Span> = words.iter().filter(|w| w.left < r.right && w.right() > r.left).collect();
                        // (one word or several, all of them within the bar)
                        !over.is_empty() && over.len() < words.len() && over.iter().all(|w| w.left >= r.left - 2.0 && w.right() <= r.right + 2.0)
                    }
                });
                if let Some(k) = found {
                    let words = split_span_words(&line.spans[k]);
                    line.spans.splice(k..=k, words);
                    let (col, bars) = (line.col, std::mem::take(&mut line.bars));
                    *line = Line { col, bars, ..make_line(std::mem::take(&mut line.spans), &size_of) };
                }
            }
        }
        let all: Vec<(f32, f32, f32, f32, String, String)> = page
            .lines
            .iter()
            .flat_map(|l| l.spans.iter())
            .map(|s| {
                let fam = fonts.get(s.font).map_or(String::new(), |f| f.family.clone());
                (s.left, s.right(), s.top, s.bottom(), s.text.clone(), fam)
            })
            .collect();
        let mut overline_bars: Vec<usize> = Vec::new();
        // (line, span, bar left, bar right) of each overline found
        let mut marks: Vec<(usize, usize, f32, f32)> = Vec::new();
        for (ri, r) in page.rules.iter().enumerate() {
            for (li, line) in page.lines.iter_mut().enumerate() {
                for (si, s) in line.spans.iter_mut().enumerate() {
                    // (the bar may sit a little inside the top of the box)
                    let under = r.bottom >= s.top - 4.0 && r.bottom <= s.top + 0.25 * s.height;
                    let fits = r.left >= s.left - 2.0 && r.right <= s.right() + 3.0;
                    // over one letter of a longer span ("ūu") is enough
                    let n = s.text.chars().count().max(1) as f32;
                    if !(under && fits && r.right - r.left >= (0.5 * s.width).min(0.7 * s.width / n)) {
                        continue;
                    }
                    let overlaps = |a: &(f32, f32, f32, f32, String, String)| a.0 < r.right && a.1 > r.left;
                    // a fraction bar has a numerator right above it, lying
                    // within the bar's width (text sticking out past the bar
                    // is just the line above)
                    let above: Vec<_> = all
                        .iter()
                        .filter(|a| overlaps(a) && a.3 <= r.top + 3.0 && a.3 >= r.top - 0.5 * s.height && a.2 < r.top)
                        .collect();
                    // ... together with its scripts (the ⁺ of "A⁺" in the
                    // line above sticks out past the bar of Ā)
                    let scripts: Vec<_> = all
                        .iter()
                        // (a large bracket's box is short and begins at
                        // the numerator's side: no script of it)
                        .filter(|t| !t.5.starts_with("CMEX") && !t.4.trim().chars().all(|c| "()[]{}|".contains(c)))
                        .filter(|t| {
                            above.iter().any(|a| {
                                (t.0 - a.1).abs() <= 1.5 && t.3 - t.2 < 0.85 * (a.3 - a.2) && t.2 < a.3 && t.3 > a.2
                            })
                        })
                        .collect();
                    // (an accent may lean out past the bar's end: the hat of
                    // a bold θ̂ over ∂φ, the solutions manual's ∂θ̂/∂φ)
                    let accent = |a: &(f32, f32, f32, f32, String, String)| !a.4.trim().is_empty() && a.4.trim().chars().all(|c| "ˆ˜¯˙¨ˇ´`^~".contains(c));
                    let numerator = !above.is_empty()
                        && above.iter().chain(&scripts).all(|a| accent(a) || (a.0 >= r.left - 2.0 && a.1 <= r.right + 2.0));
                    // (a root sign, which a bar begins at: by its character
                    // — not any piece of the symbol fonts: the ψ̄ behind an
                    // opening "⟨" or "{" has its bar begin there too)
                    let root = all.iter().any(|a| {
                        let sign = a.4.trim();
                        // (… nor a sum, an integral, a product: TeX sets
                        // those in capitals of its font of signs, "X" Σ,
                        // "Z" ∫ — Dyson's Σ_λ ψ̄(x) in (555), (583))
                        let brackets = sign.is_empty() || (sign.chars().count() == 1 && ("()[]{}⟨⟩|fghij".contains(sign) || (a.5.starts_with("CMEX") && sign.chars().all(|c| c.is_ascii_uppercase()))));
                        // (in TeX's font of signs the root is "p" alone: the
                        // minus before ψ̄ in Dyson's (500), the ℛ of δ_ℛ ψ̄
                        // in (294) are none)
                        ((a.5.starts_with("CMEX") && !brackets) || (a.5.starts_with("CMSY") && !brackets && sign == "p") || a.4.contains('√'))
                            && (r.left - a.1).abs() < 3.0
                            && a.2 < s.bottom()
                            && a.3 > r.top - 2.0
                    });
                    if std::env::var_os("PDF2MD_OVERLINEDEBUG").is_some() {
                        eprintln!("OVL bar {:.1}..{:.1}@{:.1} span {:?} {:.1}..{:.1} numerator {numerator} root {root} above {:?}", r.left, r.right, r.top, s.text, s.left, s.right(), above.iter().map(|a| a.4.clone()).collect::<Vec<_>>());
                    }
                    if !numerator && !root {
                        marks.push((li, si, r.left, r.right));
                        overline_bars.push(ri);
                    }
                }
            }
        }
        // Mark the letters under each bar; a bar over part of a span splits
        // it (glyphs spread evenly over its width). Last spans first, so the
        // indices stay valid.
        marks.sort_by_key(|m| std::cmp::Reverse((m.0, m.1)));
        for (li, si, bl, br) in marks {
            let s = page.lines[li].spans[si].clone();
            let chars: Vec<char> = s.text.chars().collect();
            let n = chars.len().max(1);
            // (where each glyph begins, by rough widths: commas, dots and
            // spaces are narrow — the ψ̄ of ", . . . , ψ̄" in Dyson's (488)
            // came out a bar over the space before it)
            let weight = |c: char| if c.is_whitespace() { 0.35 } else { crate::mathtex::rough_width(c) };
            let total: f32 = chars.iter().map(|&c| weight(c)).sum::<f32>().max(0.001);
            let mut at = vec![s.left];
            for &c in &chars {
                at.push(at[at.len() - 1] + s.width * weight(c) / total);
            }
            let middle = |k: usize| (at[k] + at[k + 1]) / 2.0;
            let first = (0..chars.len()).find(|&k| middle(k) >= bl).unwrap_or(n - 1).min(n - 1);
            let mut last = (0..chars.len()).rfind(|&k| middle(k) <= br).map_or(first + 1, |k| k + 1).max(first + 1).min(n);
            // punctuation is never under a bar (",ψ̄")
            let mut first = first;
            let punct = |c: char| c.is_whitespace() || ",;.:()[]".contains(c);
            while first + 1 < last && punct(chars[first]) {
                first += 1;
            }
            while last > first + 1 && punct(chars[last - 1]) {
                last -= 1;
            }
            if first == 0 && last == n {
                page.lines[li].spans[si].overline = true;
                continue;
            }
            let piece = |a: usize, b: usize, over: bool| {
                let mut p = s.clone();
                p.text = chars[a..b].iter().collect();
                p.left = at[a];
                p.width = at[b] - at[a];
                p.overline = over;
                p
            };
            let mut parts = Vec::new();
            if first > 0 {
                parts.push(piece(0, first, s.overline));
            }
            parts.push(piece(first, last, true));
            if last < n {
                parts.push(piece(last, n, s.overline));
            }
            page.lines[li].spans.splice(si..si + 1, parts);
        }
        // What is left are fraction bars and root bars (used by mathtex).
        let mut ri = 0;
        page.rules.retain(|_| {
            ri += 1;
            !overline_bars.contains(&(ri - 1))
        });
    }
}

/// Turn pdftohtml's XML into a [`Doc`]. Separate from [`read_pdf`] so tests
/// can feed it a hand-written XML string.
pub fn parse_xml(xml: &str) -> Result<Doc, String> {
    parse_xml_with(xml, &HashMap::new())
}

/// The family a font goes by here. A big-symbol font that pdftohtml cannot
/// read ("MTEX") goes as TeX's, "CMEX/MTEX": its glyphs are written as
/// pdftohtml writes TeX's (see [`restore_glyphs`]) and read like them.
fn family_name(raw: &str, lost: &HashMap<String, bool>) -> String {
    // "YIEKEP+CMR10" -> "CMR10"
    let family = raw.split_once('+').map_or(raw, |(_, f)| f);
    // (the integral signs of the esint package: big operators like those
    // of TeX's own extension font, under their own letters)
    if family.to_lowercase().starts_with("esint") {
        return format!("CMEX-{family}");
    }
    match lossy(family, lost) {
        Some(true) => format!("CMEX/{family}"),
        _ => family.to_string(),
    }
}

/// Is the font one pdftohtml loses glyphs of (and is it a big-symbol font)?
/// (pdftohtml drops the style from a name: "Scala" for "Scala-Bold")
fn lossy(family: &str, lost: &HashMap<String, bool>) -> Option<bool> {
    let family = family.strip_prefix("CMEX/").unwrap_or(family);
    lost.iter().find(|(base, _)| *base == family || base.strip_prefix(family).is_some_and(|rest| rest.starts_with('-'))).map(|(_, ext)| *ext)
}

/// As [`parse_xml`], told which fonts pdftohtml loses glyphs of
/// ([`crate::glyphs::lost_fonts`]): their empty pieces of text are kept, to
/// be filled in from the PDF.
pub fn parse_xml_with(xml: &str, lost: &HashMap<String, bool>) -> Result<Doc, String> {
    // The XML starts with a <!DOCTYPE ...> line, which roxmltree rejects
    // unless we allow it.
    let opts = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..Default::default()
    };
    let tree = roxmltree::Document::parse_with_options(xml, opts).map_err(|e| e.to_string())?;

    // Fonts are declared once, on the first page that uses them, and then
    // referred to by id from every page. Ids are small numbers, so a Vec
    // indexed by id works; missing ids are filled with a placeholder.
    let mut fonts: Vec<Font> = Vec::new();
    let mut pages = Vec::new();

    let num = |n: roxmltree::Node, name: &str| -> f32 {
        n.attribute(name).and_then(|v| v.parse().ok()).unwrap_or(0.0)
    };

    for page_node in tree.descendants().filter(|n| n.has_tag_name("page")) {
        let mut spans = Vec::new();
        for n in page_node.children().filter(|n| n.is_element()) {
            if n.has_tag_name("fontspec") {
                let id = num(n, "id") as usize;
                let family = family_name(n.attribute("family").unwrap_or(""), lost);
                if fonts.len() <= id {
                    fonts.resize(
                        id + 1,
                        Font { size: 0.0, family: String::new(), math: false, color: [0; 3] },
                    );
                }
                // color="#0000ff"
                let color = n.attribute("color").and_then(|c| c.strip_prefix('#')).filter(|c| c.len() == 6 && c.is_ascii()).map_or([0; 3], |c| [0, 2, 4].map(|k| u8::from_str_radix(&c[k..k + 2], 16).unwrap_or(0)));
                fonts[id] = Font {
                    size: num(n, "size"),
                    math: is_math_font(&family),
                    family,
                    color,
                };
            } else if n.has_tag_name("text") {
                // The text may be wrapped in <b>, <i> or <a> tags; collect
                // all text inside, and note whether <b>/<i> appeared.
                let text: String = n
                    .descendants()
                    .filter(|d| d.is_text())
                    .filter_map(|d| d.text())
                    .collect();
                // (esint's signs as the letters TeX's extension font has
                // for them: ∫ in a display and in the text, ∮)
                // (words beyond the sheet's edge are not on the page: a
                // line stamped under every page's foot, cut off with the
                // margin)
                let (sheet_w, sheet_h) = (num(page_node, "width"), num(page_node, "height"));
                if sheet_h > 0.0 && (num(n, "top") >= sheet_h - 1.0 || num(n, "top") + num(n, "height") <= 1.0 || num(n, "left") >= sheet_w - 1.0 || num(n, "left") + num(n, "width") <= 1.0) {
                    continue;
                }
                // (LaTeX's fonts of circle arcs and slanted lines draw
                // pictures: the rounded corner of a caption's tab is no
                // letter "t")
                if fonts.get(num(n, "font") as usize).is_some_and(|f| {
                    let u = f.family.to_uppercase();
                    u.starts_with("LCIRCLE") || (u.starts_with("LINE") && u.trim_start_matches("LINE").trim_start_matches('W').chars().all(|c| c.is_ascii_digit()))
                }) {
                    continue;
                }
                let esint = fonts.get(num(n, "font") as usize).is_some_and(|f| f.family.starts_with("CMEX-esint"));
                let text = if esint { text.chars().map(|c| match c { 'ˆ' => 'Z', '´' => 'R', '˛' => 'I', c => c }).collect() } else { text };
                // (TeX's symbol font has the prime where the figure 0 is; a
                // PDF that does not say what its letters mean gives "0")
                let symbols = fonts.get(num(n, "font") as usize).is_some_and(|f| f.family.starts_with("CMSY"));
                let text = if symbols && !text.trim().is_empty() && text.trim().chars().all(|c| c == '0') { text.replace('0', "′") } else { text };
                // (the 1 of a font of doubled letters is the identity's)
                let text = if fonts.get(num(n, "font") as usize).is_some_and(|f| doubled_font(&f.family)) { text.replace('1', "𝟙") } else { text };
                // (… and the foot of "↦" where the figure 7 is: TeX draws
                // that arrow as the foot and "→" over it)
                let text = if symbols && text.contains('7') { text.replace("7→", "↦").replace("7 →", "↦") } else { text };
                // (TeX's math italic font has no bracket: what such a PDF
                // gives as "(" is the arrow over a vector, as "~" elsewhere)
                let italic_math = fonts.get(num(n, "font") as usize).is_some_and(|f| f.family.starts_with("CMMI"));
                let text = if italic_math && text.contains('(') { text.replace('(', "~") } else { text };
                // (its ϵ has a name pdftohtml knows no character for, and
                // comes as an empty piece: the one glyph of the font that does)
                let text = if italic_math && text.trim().is_empty() && num(n, "width") >= 2.0 { "ϵ".to_string() } else { text };
                // (and its ℓ comes as "`", by the place it has in the font)
                let text = if italic_math && text.contains('`') { text.replace('`', "ℓ") } else { text };
                // (a word cut at the line's end with a hyphen that is only
                // there when the word is cut)
                let text = text.replace('\u{ad}', "-");
                // (a piece of a tall bracket given in one piece with a sign
                // beside it, the top of a brace and the integral sign of the
                // first row behind it: the piece of the bracket has no
                // character here, and the sign stands where its glyph is,
                // not at the head of the two)
                let piece = |c: &char| ('\u{E000}'..='\u{F8FF}').contains(c);
                let (glyphs, before, behind) = (text.chars().count(), text.chars().take_while(piece).count(), text.chars().rev().take_while(piece).count());
                let beside_piece = fonts.get(num(n, "font") as usize).is_some_and(|f| f.family.starts_with("CMEX")) && before + behind > 0 && before + behind < glyphs;
                let (cut_left, cut_right) = if beside_piece { (before as f32 / glyphs as f32, behind as f32 / glyphs as f32) } else { (0.0, 0.0) };
                let text = clean_text(&text);
                // Zero-width text is rotated (e.g. the arXiv stamp in the
                // margin); it is not part of the book's text. Except the
                // slash of ≠ (CMSY "6" overprinted on "="): pdftohtml gives
                // it no width, so it gets the width of the sign it strikes.
                // (in another way of making a PDF the slash comes named as
                // what it is, a stroke over the next sign: the same glyph)
                let symbol_font = fonts.get(num(n, "font") as usize).is_some_and(|f| f.family.contains("CMSY"));
                let text = if symbol_font && text.trim() == "\u{338}" { "6".to_string() } else { text };
                let not_slash = text.trim() == "6" && symbol_font;
                let width = if not_slash { 0.8 * num(n, "height") } else { num(n, "width") * (1.0 - cut_left - cut_right) };
                // (nor is an empty piece kept to be filled in: an accent
                // moves the type on by nothing)
                let to_fill = text.trim().is_empty() && fonts.get(num(n, "font") as usize).is_some_and(|f| lossy(&f.family, lost).is_some());
                if width < 0.5 && !to_fill {
                    continue;
                }
                // Empty text is skipped, except for glyphs of TeX's big-symbol
                // font: those are pieces of tall brackets (around matrices),
                // whose position we need even though they have no character.
                let id = num(n, "font") as usize;
                let cmex = fonts.get(id).is_some_and(|f| f.family.starts_with("CMEX"));
                // The AMS symbol font's box (□, the d'Alembertian) also comes
                // out empty; it is by far its most common glyph in physics.
                let msam = fonts.get(id).is_some_and(|f| f.family.starts_with("MSAM"));
                let text = if text.trim().is_empty() && msam { "□".to_string() } else { text };
                let kept = fonts.get(id).is_some_and(|f| lossy(&f.family, lost).is_some());
                // (what pdftohtml gives for a big-symbol font it cannot read
                // is the glyph's number as a character: nothing)
                let text = if fonts.get(id).is_some_and(|f| f.family.starts_with("CMEX/")) { String::new() } else { text };
                if text.trim().is_empty() && !cmex && !kept {
                    continue;
                }
                // (which of its characters are bold, where not all are)
                let styles: Vec<u8> = {
                    let mut v: Vec<u8> = Vec::new();
                    for d in n.descendants().filter(|d| d.is_text()) {
                        let within = |tag: &str| d.ancestors().take_while(|a| *a != n).any(|a| a.has_tag_name(tag));
                        let style = within("b") as u8 | (within("i") as u8) << 1;
                        v.extend(std::iter::repeat_n(style, d.text().map_or(0, |t| t.chars().count())));
                    }
                    if v.len() == text.chars().count() && v.iter().any(|x| x & 1 != v[0] & 1) { v } else { Vec::new() }
                };
                spans.push(Span {
                    text,
                    left: num(n, "left") + cut_left * num(n, "width"),
                    top: num(n, "top"),
                    width,
                    height: num(n, "height"),
                    font: num(n, "font") as usize,
                    bold: n.descendants().any(|d| d.has_tag_name("b")),
                    italic: n.descendants().any(|d| d.has_tag_name("i")),
                    script: Script::Normal,
                    overline: false,
            styles,
                    tex: None,
                    link: n
                        .descendants()
                        .find(|d| d.has_tag_name("a"))
                        .and_then(|a| a.attribute("href"))
                        .filter(|h| !h.contains("://") && !h.starts_with("mailto:"))
                        .and_then(|h| h.rsplit_once('#'))
                        .and_then(|(_, n)| n.parse().ok()),
                    url: n
                        .descendants()
                        .find(|d| d.has_tag_name("a"))
                        .and_then(|a| a.attribute("href"))
                        .filter(|h| h.starts_with("http://") || h.starts_with("https://") || h.starts_with("mailto:"))
                        .map(str::to_string),
                    url_text: n
                        .descendants()
                        .find(|d| d.has_tag_name("a"))
                        .map(|a| clean_text(&a.descendants().filter(|d| d.is_text()).filter_map(|d| d.text()).collect::<String>())),
                    link_top: None,
                    picture: None,
                    image_key: None,
                });
            }
        }
        pages.push((
            num(page_node, "number") as u32,
            num(page_node, "width"),
            num(page_node, "height"),
            spans,
        ));
    }

    // The 1 with a doubled stem, the identity. TeX has that figure only in
    // a font drawn dot by dot, which the PDF holds without a name ("F67")
    // and gives in a size that says nothing: the "1" came out as a small
    // index of what follows it. Where all that such a font prints is that
    // figure, it is written as the sign it is, in the math font nearest
    // to its height.
    let nameless = |f: &Font| f.family.len() >= 2 && f.family.starts_with('F') && f.family[1..].chars().all(|c| c.is_ascii_digit());
    for id in 0..fonts.len() {
        if !nameless(&fonts[id]) || !fonts.iter().any(|f| f.family.starts_with("CMMI")) {
            continue;
        }
        let mut uses = pages.iter().flat_map(|p| &p.3).filter(|s| s.font == id).peekable();
        if uses.peek().is_none() || !uses.all(|s| s.text.trim() == "1") {
            continue;
        }
        for s in pages.iter_mut().flat_map(|p| p.3.iter_mut()).filter(|s| s.font == id) {
            let near = |k: &usize| (fonts[*k].size - 1.1 * s.height).abs();
            if let Some(k) = (0..fonts.len()).filter(|&k| fonts[k].family.starts_with("CMMI")).min_by(|a, b| near(a).total_cmp(&near(b))) {
                (s.text, s.font) = ("𝟙".to_string(), k);
            }
        }
    }

    let size_of = |s: &Span| fonts.get(s.font).map_or(s.height, |f| f.size);

    // ħ drawn as an italic h with a small minus sign over the top of its
    // stem (Zangwill's MathTime fonts have no ħ): the two are one letter.
    // Left apart, the minus stood as an exponent of the h or of the letter
    // before it ("i h^{-}", "e^{-} h"), and in a sentence on a line of its own.
    let math_font = |s: &Span| fonts.get(s.font).is_some_and(|f| f.math);
    for (_, _, _, spans) in pages.iter_mut() {
        let mut gone = vec![false; spans.len()];
        for m in 0..spans.len() {
            let bar = &spans[m];
            if bar.text.trim() != "\u{2212}" || !math_font(bar) {
                continue;
            }
            let (bc, bs) = (bar.top + 0.5 * bar.height, size_of(bar));
            let h = (0..spans.len()).find(|&k| {
                let s = &spans[k];
                let hs = size_of(s);
                k != m && !gone[k] && s.text.starts_with('h') && math_font(s) && bs <= 0.85 * hs
                    && (bar.left - s.left).abs() <= 0.3 * hs
                    && bar.left + bar.width <= s.left + 0.9 * hs
                    && bc >= s.top && bc <= s.top + 0.6 * s.height
            });
            if let Some(k) = h {
                spans[k].text.replace_range(0..1, "ħ");
                gone[m] = true;
            }
        }
        // ∉ drawn as ∈ with a slash of the math letters over it: one sign
        // (left apart, "r = 0 ∈ / V")
        for m in 0..spans.len() {
            let slash = &spans[m];
            if slash.text.trim() != "/" || !math_font(slash) || gone[m] {
                continue;
            }
            let (sx, sy) = (slash.left + 0.5 * slash.width, slash.top + 0.5 * slash.height);
            let on = (0..spans.len()).find(|&k| {
                let s = &spans[k];
                k != m && s.text.trim() == "∈" && sx > s.left && sx < s.left + s.width && sy > s.top && sy < s.top + s.height
            });
            if let Some(k) = on {
                spans[k].text = spans[k].text.replace('∈', "∉");
                gone[m] = true;
            }
        }
        // The grey square that closes a box of text (Zangwill's Examples
        // and Applications, ■ in the AMS font): the end of the box, which
        // the box drawn around the text shows; no letter of the text. In
        // a formula it stood as \Box behind the last row.
        for (k, s) in spans.iter().enumerate() {
            let grey_square = fonts.get(s.font).is_some_and(|f| f.family.contains("MSAM") && f.color != [0; 3] && f.color[0] == f.color[1] && f.color[1] == f.color[2]);
            if grey_square && matches!(s.text.trim(), "□" | "■") {
                gone[k] = true;
            }
        }
        let mut i = 0;
        spans.retain(|_| {
            i += 1;
            !gone[i - 1]
        });
    }

    // Body size: count characters per font size, take the most common.
    let mut counts: Vec<(f32, usize)> = Vec::new();
    for (_, _, _, spans) in &pages {
        for s in spans {
            let size = size_of(s);
            let n = s.text.chars().count();
            match counts.iter_mut().find(|(sz, _)| *sz == size) {
                Some((_, c)) => *c += n,
                None => counts.push((size, n)),
            }
        }
    }
    let body_size = counts.iter().max_by_key(|(_, c)| *c).map_or(0.0, |(s, _)| *s);

    // (a document in two columns: the lines of each column are found on
    // their own, so that a line of one never takes pieces of the other
    // that stand at nearly its height — see `crate::columns`)
    let gutter = crate::columns::gutter_of(&pages.iter().map(|(_, width, _, spans)| (*width, spans.as_slice())).collect::<Vec<_>>());
    let big_symbol = |s: &Span| fonts.get(s.font).is_some_and(|f| f.family.starts_with("CMEX"));
    let pages = pages
        .into_iter()
        .map(|(number, width, height, spans)| Page {
            number,
            width,
            height,
            lines: match gutter {
                Some(g) => {
                    let mut lines: Vec<Line> = crate::columns::parts(spans, g).into_iter().flat_map(|part| group_lines(part, &size_of, &big_symbol)).collect();
                    lines.sort_by(|a, b| a.top.total_cmp(&b.top));
                    lines
                }
                None => group_lines(spans, &size_of, &big_symbol),
            },
            rules: Vec::new(),
            shades: Vec::new(),
            side_bars: Vec::new(),
            figures: Vec::new(),
            grids: Vec::new(),
            frames: Vec::new(),
            images: Vec::new(),
            marks: Vec::new(),
            codes: Vec::new(),
            shift: 0.0,
            unfolded: 0.0,
            turns: Vec::new(),
        })
        .collect();

    let mut doc = Doc { fonts, pages, body_size, sideways: Vec::new(), gutter, column_offset: 0.0 };
    split_accents(&mut doc);
    accents_over_letters(&mut doc);
    blank_pages(&mut doc);
    large_capitals(&mut doc);
    title_words(&mut doc);
    Ok(doc)
}

/// TeX draws "ö" as two glyphs, the dots and then the o under them, and
/// the text may be cut between the two ("The Schr¨" and "odinger
/// Equation", in a heading's wider type). The accent goes to the piece
/// with its letter.
fn split_accents(doc: &mut Doc) {
    let fonts = doc.fonts.clone();
    for page in doc.pages.iter_mut() {
        for line in page.lines.iter_mut() {
            for k in 0..line.spans.len().saturating_sub(1) {
                let (a, b) = line.spans.split_at_mut(k + 1);
                let (s, next) = (&mut a[k], &mut b[0]);
                let Some(accent) = s.text.chars().last().filter(|c| "¨´`ˆ˜ˇ".contains(*c)) else { continue };
                let prose = |f: usize| fonts.get(f).is_some_and(|f| !f.math);
                if s.font != next.font || !prose(s.font) || s.text.chars().count() < 2 || next.left > s.right() + 1.0 || !next.text.starts_with(char::is_alphabetic) {
                    continue;
                }
                s.text.pop();
                next.text = compose_accents(&format!("{accent}{}", next.text));
            }
        }
    }
}

/// A hat or tilde set over a letter of a formula comes after its letter,
/// at the letter's place, and the text that follows is one piece with it
/// ("ẑ, such as the region": "z", then "ˆ, such as the region" beginning
/// inside the z). The accent is a piece of its own, over its letter.
fn accents_over_letters(doc: &mut Doc) {
    let fonts = doc.fonts.clone();
    let size_of = |s: &Span| fonts.get(s.font).map_or(s.height, |f| f.size);
    for line in doc.pages.iter_mut().flat_map(|p| p.lines.iter_mut()) {
        let mut k = 0;
        while k < line.spans.len() {
            let s = &line.spans[k];
            let mut cs = s.text.chars();
            let accent = cs.next().filter(|c| "ˆ˜¯˙".contains(*c));
            let rest: String = cs.collect();
            let under = accent
                .filter(|_| !rest.trim().is_empty())
                .and_then(|accent| {
                    line.spans.iter().position(|p| {
                        let t = p.text.trim();
                        let n = t.chars().count();
                        // (also over the last letter of a run of math letters,
                        // "DψDψ" with "¯." behind it, "Bz" with "ˆ, we
                        // obtained", and a bar over a figure: the 3̄ of a
                        // representation, "¯ +" at its place)
                        let letters = t.chars().all(char::is_alphabetic) && (n == 1 || ("¯˙".contains(accent) && n <= 3) || (n <= 6 && fonts.get(p.font).is_some_and(|f| f.math)));
                        let figure = accent == '¯' && n == 1 && t.chars().all(|c| c.is_ascii_digit()) && (size_of(p) - size_of(s)).abs() <= 0.2 * size_of(s);
                        !std::ptr::eq(p, s) && (letters || figure) && p.left <= s.left + 1.0 && p.right() >= s.left + 2.0 && (p.top - s.top).abs() < 0.5 * size_of(s)
                    })
                });
            if let (Some(letter), Some(accent)) = (under, accent) {
                let w = (0.5 * size_of(s)).min(0.5 * s.width);
                let mut hat = s.clone();
                (hat.text, hat.width) = (accent.to_string(), w);
                let s = &mut line.spans[k];
                (s.text, s.left, s.width) = (rest, s.left + w, s.width - w);
                line.spans.insert(k, hat);
                k += 1;
                // (a letter that begins where the piece did stood behind it
                // in the line, and now behind the words that follow its
                // accent: "λ" after "¯) writing it in the form". It goes
                // before its accent.)
                if letter >= k {
                    let p = line.spans.remove(letter + 1);
                    line.spans.insert(k - 1, p);
                    k += 1;
                }
            }
            k += 1;
        }
    }
}

/// A page that says only that it is blank ("This page intentionally left
/// blank") is a blank page.
fn blank_pages(doc: &mut Doc) {
    for page in doc.pages.iter_mut() {
        let words: Vec<String> = page.lines.iter().flat_map(|l| l.spans.iter()).flat_map(|s| s.text.split_whitespace()).map(str::to_lowercase).collect();
        let has = |w: &str| words.iter().any(|x| x.trim_matches(|c: char| !c.is_alphabetic()) == w);
        if words.len() <= 8 && has("page") && has("intentionally") && has("blank") {
            page.lines.clear();
        }
    }
}

/// A title's first letter set larger than the rest ("Q" and "uantum Field
/// Theory") is the first letter of its word: one piece of text with it.
fn large_capitals(doc: &mut Doc) {
    let fonts = doc.fonts.clone();
    let size_of = |s: &Span| fonts.get(s.font).map_or(s.height, |f| f.size);
    for line in doc.pages.iter_mut().flat_map(|p| p.lines.iter_mut()) {
        let [first, second, ..] = line.spans.as_slice() else { continue };
        let mut letters = first.text.trim().chars();
        let capital = matches!((letters.next(), letters.next()), (Some(c), None) if c.is_uppercase());
        let goes_on = second.text.starts_with(char::is_lowercase) && second.left - first.right() <= size_of(first);
        // (in a title: both larger than the text, and no math, where a
        // capital has its index after it)
        let title = size_of(second) >= 1.15 * doc.body_size && [first, second].iter().all(|s| !fonts.get(s.font).is_some_and(|f| f.math));
        if !capital || !goes_on || !title || size_of(first) < 1.15 * size_of(second) {
            continue;
        }
        let mut spans = std::mem::take(&mut line.spans);
        let capital = spans.remove(0);
        spans[0].text = format!("{}{}", capital.text.trim(), spans[0].text);
        spans[0].width = spans[0].right() - capital.left;
        spans[0].left = capital.left;
        *line = Line { col: line.col, bars: std::mem::take(&mut line.bars), ..make_line(spans, &size_of) };
    }
}

/// Words larger than the book's text are no index or exponent: a title
/// beside its much larger chapter number ("I.1 Who Needs It?") is on the
/// line like the number.
fn title_words(doc: &mut Doc) {
    let fonts = &doc.fonts;
    let body = doc.body_size;
    for line in doc.pages.iter_mut().flat_map(|p| p.lines.iter_mut()) {
        if line.size < 1.3 * body {
            continue;
        }
        let mut right = f32::MIN;
        for s in line.spans.iter_mut() {
            let font = fonts.get(s.font);
            let size = font.map_or(s.height, |f| f.size);
            let words = s.text.split_whitespace().any(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3);
            if s.script != Script::Normal && size >= body && words && !font.is_some_and(|f| f.math) {
                s.script = Script::Normal;
                // (the title's second line starts under its first)
                if s.left < right && !s.text.starts_with(' ') {
                    s.text.insert(0, ' ');
                }
            }
            right = right.max(s.right());
        }
    }
}

/// Group a page's spans into lines and mark superscripts/subscripts.
///
/// Two passes:
/// 1. Big spans first (largest font size first). A big span joins a line when
///    its vertical middle falls inside that line's *main* span (its first,
///    largest span); otherwise it starts a new line.
/// 2. Small spans (clearly smaller than the biggest text on the page) then
///    join the line they overlap vertically the most. A raised "′" at
///    252..262 next to a "ψ" at 255..270 therefore joins ψ's line even though
///    it starts higher up. A small span overlapping no line (the "3" above a
///    summation sign, say) gets a line of its own.
///
/// Glyphs of TeX's big-symbol font (tall brackets, big Σ, root signs) are
/// reported with a small box at the *top* of the glyph, while the glyph
/// reaches down over the formula. They are set aside and then attached to
/// the nearest line at or below their top.
/// A small piece that stands right under a big sign, within its width.
fn under_sign(sign: &Span, s: &Span) -> bool {
    let mid = s.left + (s.right() - s.left) / 2.0;
    // (a sign the PDF names no character for, MathTime's large integral
    // with its limits over and under it, is given a box of only its top:
    // its foot, and the lower limit, stand well under the box)
    let reach = if sign.text.trim().is_empty() { 1.6 } else { 0.9 };
    !matches!(sign.text.trim(), "∫" | "∮") && mid > sign.left - 1.0 && mid < sign.right() + 1.0 && s.top >= sign.bottom() - 2.0 && s.top - sign.bottom() <= reach * sign.height
}

fn group_lines(
    spans: Vec<Span>,
    size_of: &dyn Fn(&Span) -> f32,
    big_symbol: &dyn Fn(&Span) -> bool,
) -> Vec<Line> {
    let (symbols, mut spans): (Vec<Span>, Vec<Span>) = spans.into_iter().partition(|s| big_symbol(s));
    // Largest font first; within one size, top to bottom, left to right.
    // (dots of "and so on" after the rest of their size: raised among the
    // indices of a symbol, they would begin the line with a box half a line
    // too high, and the lower indices of the line above would fall into it)
    // (so is the arrow set over a vector: its box stands higher than the
    // letters', and the letters of an index under the line would only
    // touch it)
    let dots_only = |s: &Span| !s.text.trim().is_empty() && (s.text.chars().all(|c| c.is_whitespace() || matches!(c, '.' | '…' | '·' | '⋯')) || s.text.trim() == "\u{20d7}");
    spans.sort_by(|a, b| {
        size_of(b)
            .total_cmp(&size_of(a))
            .then(dots_only(a).cmp(&dots_only(b)))
            .then(a.top.total_cmp(&b.top))
            .then(a.left.total_cmp(&b.left))
    });

    // Each group is one line; its first span is the main span.
    let mut groups: Vec<Vec<Span>> = Vec::new();
    // By how much a piece and a line's main span share their height.
    let most_overlap = |groups: &[Vec<Span>], s: &Span| -> Option<(usize, f32)> {
        groups
            .iter()
            .enumerate()
            .map(|(k, g)| (k, s.bottom().min(g[0].bottom()) - s.top.max(g[0].top)))
            .filter(|(_, overlap)| *overlap > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1))
    };
    // Pieces that only touch a line so far (the tall box of a "=" reaches
    // up into the line above its own, which comes after it): they wait
    // until all lines are there.
    let mut touching: Vec<Span> = Vec::new();
    let mut roots: Vec<Span> = Vec::new();
    let mut dots: Vec<Span> = Vec::new();
    let mut loose: Vec<Span> = Vec::new();
    // full stops with a small letter close beside them, at their height
    let among_small: Vec<bool> = spans
        .iter()
        .map(|s| {
            s.text.trim() == "."
                && spans.iter().any(|n| {
                    size_of(n) < 0.85 * size_of(s)
                        && (n.left - s.right()).max(s.left - n.right()) < 0.5 * size_of(s)
                        && n.bottom().min(s.bottom()) - n.top.max(s.top) >= 0.5 * n.height
                })
        })
        .collect();
    for (s, among_small) in spans.into_iter().zip(among_small) {
        let small = groups
            .first()
            .is_some_and(|g| size_of(&s) < size_of(&g[0]) * 0.85);
        // (a root sign's box sits high: no line starts with it, on a page
        // with a heading or without one)
        if s.text.trim() == "√" && !groups.is_empty() {
            roots.push(s);
            continue;
        }
        let found = if small {
            // vertical overlap between the span and each line's main span
            let best = most_overlap(&groups, &s);
            if let Some((k, overlap)) = best {
                let main = &groups[k][0];
                let mid = s.top + s.height / 2.0;
                let own_size = size_of(&s) >= size_of(main) * 0.85;
                if own_size && overlap < 0.5 * s.height.min(main.height) && (mid < main.top || mid > main.bottom()) {
                    touching.push(s);
                    continue;
                }
            }
            // (a small piece that only touches a line: the upper limit of
            // a sum between the text line above and its display. It waits
            // for the line whose pieces it stands closest to.)
            if let Some((k, overlap)) = best {
                if size_of(&s) < size_of(&groups[k][0]) * 0.85 && overlap < 0.4 * s.height {
                    loose.push(s);
                    continue;
                }
            }
            best.map(|(k, _)| k)
        } else {
            let mid = s.top + s.height / 2.0;
            groups.iter().position(|g| mid >= g[0].top && mid <= g[0].bottom())
        };
        match found {
            Some(k) => groups[k].push(s),
            None if among_small => dots.push(s),
            None => groups.push(vec![s]),
        }
    }
    // (Where every letter of a line only touches the row of numerators set
    // over it, the line has not begun: its first letter begins it, when it
    // has company at its height.)
    let company: Vec<Option<usize>> = touching
        .iter()
        .map(|s| {
            let c = touching
                .iter()
                .filter(|t| {
                    let mid = t.top + t.height / 2.0;
                    !std::ptr::eq(*t, s) && mid >= s.top && mid <= s.bottom()
                })
                .count();
            (c >= 2).then_some(c)
        })
        .collect();
    let mut begun: Vec<usize> = Vec::new();
    for (s, company) in touching.into_iter().zip(company) {
        let mid = s.top + s.height / 2.0;
        // (a line begun here takes the pieces at its height)
        let in_begun = begun.iter().copied().find(|&k| mid >= groups[k][0].top && mid <= groups[k][0].bottom());
        let best = most_overlap(&groups, &s);
        let half = best.is_some_and(|(k, overlap)| overlap >= 0.5 * s.height.min(groups[k][0].height));
        // (and outnumbers the row it touches: a few numerators over a long
        // line are of that line)
        let shared = |a: &Span, b: &Span| a.bottom().min(b.bottom()) - a.top.max(b.top);
        let begins = !half && company.is_some_and(|c| best.is_none_or(|(k, _)| c + 1 > groups[k].iter().filter(|p| size_of(p) >= 0.85 * size_of(&groups[k][0]) && shared(p, &s) <= shared(p, &groups[k][0])).count()));
        // (a piece of words that only grazes a line, the box of a tall
        // bracket reaching down into its own: the last words of a paragraph,
        // "(dimensionless).", on a page with a heading, where every piece
        // of the text's size waits here, is a line of its own)
        let words = s.text.split_whitespace().any(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3);
        // (… a sign that heads its line, not words: the big numeral of a
        // chapter's title has the title's words beside it, which it may
        // only touch, and they are of its line)
        let grazes = best.is_some_and(|(k, overlap)| {
            let main = &groups[k][0];
            let sign = !main.text.chars().any(char::is_alphanumeric);
            sign && s.top > main.top && overlap < 0.2 * s.height.min(main.height)
        });
        match (in_begun, best) {
            (Some(k), _) => groups[k].push(s),
            (None, _) if words && grazes && company.is_none() => groups.push(vec![s]),
            (None, _) if begins => {
                begun.push(groups.len());
                groups.push(vec![s]);
            }
            (None, Some((k, _))) => groups[k].push(s),
            (None, None) => groups.push(vec![s]),
        }
    }
    // The pieces that went to the row above for want of this line come to
    // it: signs that share more of their height with it, and small letters
    // whose nearest letter beside them is one of its own.
    for n in begun {
        let shared = |a: &Span, b: &Span| a.bottom().min(b.bottom()) - a.top.max(b.top);
        let beside = |a: &Span, b: &Span| (a.left - b.right()).max(b.left - a.right()).max(0.0);
        for k in 0..groups.len() {
            if k == n {
                continue;
            }
            // (a piece set a little high that came first and stood alone,
            // the raised dots of "T^{μ…}", is of this line with what it took)
            if groups[k].is_empty() || groups[n].is_empty() {
                continue;
            }
            let first = &groups[k][0];
            let few = groups[k].iter().map(|p| p.text.trim().chars().count()).sum::<usize>() <= 6;
            if few && shared(first, &groups[n][0]) >= 0.4 * first.height.min(groups[n][0].height) {
                let all = std::mem::take(&mut groups[k]);
                groups[n].extend(all);
                continue;
            }
            let mut j = 1;
            while j < groups[k].len() {
                let p = &groups[k][j];
                let moves = if size_of(p) >= 0.85 * size_of(&groups[n][0]) {
                    shared(p, &groups[n][0]) > shared(p, &groups[k][0]).max(0.0)
                } else {
                    let nearest = |g: &[Span]| g.iter().filter(|q| !std::ptr::eq(*q, p) && size_of(q) > size_of(p) && shared(p, q) > 0.0).map(|q| beside(p, q)).fold(f32::MAX, f32::min);
                    nearest(&groups[n]) < nearest(&groups[k])
                };
                if moves {
                    let p = groups[k].remove(j);
                    groups[n].push(p);
                } else {
                    j += 1;
                }
            }
        }
    }
    groups.retain(|g| !g.is_empty());
    // A full stop among small letters begins no line: the dot of a product
    // in an exponent stands half a line above its text line, comes before
    // it, and would take the "=" signs of that line as they pass. It stands
    // raised, so it is of the line under it.
    for s in dots {
        let under: Vec<Vec<Span>> = groups.iter().map(|g| if g[0].top < s.top { vec![Span { height: 0.0, ..g[0].clone() }] } else { vec![g[0].clone()] }).collect();
        // (one that only touches a line is a full stop on a line of its own)
        match most_overlap(&under, &s).or_else(|| most_overlap(&groups, &s)) {
            Some((k, overlap)) if overlap >= 0.25 * s.height => groups[k].push(s),
            _ => groups.push(vec![s]),
        }
    }
    // Pieces far from the rest of their line that touch the small letters
    // of the line beside it: the full stop that is the dot of a product in
    // an exponent, e^{−(i/2)J·A⁻¹·J}, stands as high as the numerator of the
    // fraction before the e, and the "−1" with it. They are of the line
    // whose small letters they stand among.
    let apart = |a: &Span, b: &Span| (a.left - b.right()).max(b.left - a.right());
    loop {
        let mut to_move: Option<(usize, Vec<usize>, usize)> = None;
        'search: for k in 0..groups.len() {
            let main_size = size_of(&groups[k][0]);
            for j in 1..groups[k].len() {
                // the pieces close to this one, as one
                let mut cluster = vec![j];
                loop {
                    let more: Vec<usize> = (1..groups[k].len()).filter(|i| !cluster.contains(i) && cluster.iter().any(|&c| apart(&groups[k][c], &groups[k][*i]) < main_size)).collect();
                    if more.is_empty() {
                        break;
                    }
                    cluster.extend(more);
                }
                let chars: usize = cluster.iter().map(|&c| groups[k][c].text.trim().chars().count()).sum();
                let far = (0..groups[k].len()).filter(|i| !cluster.contains(i)).all(|i| cluster.iter().all(|&c| apart(&groups[k][c], &groups[k][i]) >= 2.0 * main_size));
                if chars > 6 || !far {
                    continue;
                }
                let s = &groups[k][j];
                let among = (0..groups.len()).find(|&m| {
                    m != k
                        && groups[m].iter().any(|n| {
                            let shared = s.bottom().min(n.bottom()) - s.top.max(n.top);
                            // (small letters that have their own line's
                            // pieces beside them: not an index set apart
                            // from its line, which this piece is the base of)
                            let at_home = groups[m].iter().any(|o| !std::ptr::eq(o, n) && apart(o, n) < 0.5 * size_of(&groups[m][0]));
                            at_home && size_of(n) < 0.85 * size_of(&groups[m][0]) && apart(s, n) < 0.3 * size_of(&groups[m][0]) && shared >= 0.5 * s.height.min(n.height)
                        })
                });
                if let Some(m) = among {
                    to_move = Some((k, cluster, m));
                    break 'search;
                }
            }
        }
        let Some((k, mut cluster, m)) = to_move else { break };
        cluster.sort_unstable_by(|a, b| b.cmp(a));
        for c in cluster {
            let s = groups[k].remove(c);
            groups[m].push(s);
        }
    }
    // A small piece that goes on, at their height, right after the small
    // letters of the line beside its own, and has nothing of its own line
    // before it there: the "+" of the ϕ⁺ that heads a column set in the
    // text, which stands in the height of the line above.
    loop {
        let mut to_move: Option<(usize, usize, usize)> = None;
        'find: for k in 0..groups.len() {
            let main_size = size_of(&groups[k][0]);
            for j in 1..groups[k].len() {
                let s = &groups[k][j];
                if size_of(s) >= 0.85 * main_size || s.text.trim().is_empty() || s.text.trim() == "√" {
                    continue;
                }
                let follows = |n: &Span| n.right() >= s.left - 0.3 * size_of(s) && n.right() <= s.left + 1.0 && n.bottom().min(s.bottom()) - n.top.max(s.top) >= 0.6 * n.height.min(s.height);
                if groups[k].iter().any(|n| !std::ptr::eq(n, s) && n.right() >= s.left - 0.5 * main_size && n.right() <= s.left + 1.0 && n.bottom() > s.top && n.top < s.bottom()) {
                    continue;
                }
                let among = (0..groups.len()).find(|&m| m != k && groups[m].iter().skip(1).any(|n| size_of(n) < 0.85 * size_of(&groups[m][0]) && (size_of(n) - size_of(s)).abs() < 0.3 * size_of(n) && follows(n)));
                if let Some(m) = among {
                    to_move = Some((k, j, m));
                    break 'find;
                }
            }
        }
        let Some((k, j, m)) = to_move else { break };
        let s = groups[k].remove(j);
        groups[m].push(s);
    }
    // A small piece that stands over the inside of a run of words is no
    // script of that line (a raised letter would end the run): right under
    // a small letter of the line above, it is the lower index there, set
    // under the upper one ("ϵ" with λ₁ over μ₁, the μ₁ down in the next line).
    let lift = |groups: &mut Vec<Vec<Span>>| {
        loop {
            let mut to_move: Option<(usize, usize, usize)> = None;
            'over: for k in 0..groups.len() {
                let main_size = size_of(&groups[k][0]);
                for j in 1..groups[k].len() {
                    let s = &groups[k][j];
                    if size_of(s) >= 0.85 * main_size || s.text.trim().is_empty() || s.text.trim() == "√" {
                        continue;
                    }
                    let words = |n: &Span| size_of(n) >= 0.85 * main_size && n.text.split_whitespace().any(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3);
                    let over_words = groups[k].iter().any(|n| words(n) && n.left < s.left - 1.0 && n.right() > s.right() + 1.0 && s.bottom() <= n.top + 0.15 * n.height);
                    // (the letter it is the index of may be one of the line's own
                    // size, ending where it begins: the k of k_λ)
                    // (… or has, in the line above, a small letter right over it
                    // and another of its size at its own height: the lower
                    // indices of that line stand there, and it is one of them)
                    // (not one that follows a letter of its own line: its script)
                    let based = groups[k].iter().any(|n| size_of(n) >= 0.85 * main_size && n.right() >= s.left - 0.5 * main_size && n.right() <= s.left + 1.0 && n.bottom() > s.top && n.top < s.bottom());
                    // (… and stands clear above the letters of its line, where a
                    // raised letter reaches down among them)
                    let letters_top = groups[k].iter().filter(|n| size_of(n) >= 0.85 * main_size && n.text.chars().any(char::is_alphanumeric)).map(|n| n.top).fold(f32::MIN, f32::max);
                    if !over_words && (based || s.bottom() > letters_top + 0.15 * main_size) {
                        continue;
                    }
                    let above = (0..groups.len()).find(|&m| {
                        let over = |n: &Span| n.top < s.top && n.bottom() >= s.top - 0.5 * s.height && n.left < s.right() && n.right() > s.left - s.height;
                        let small = |n: &Span| size_of(n) < 0.85 * size_of(&groups[m][0]);
                        m != k
                            && groups[m][0].top < groups[k][0].top
                            && groups[m].iter().any(|n| !std::ptr::eq(n, s) && over(n) && (small(n) || (over_words && (n.right() - s.left).abs() <= 2.0 && n.bottom() > s.top)))
                            && (over_words || groups[m].iter().any(|c| small(c) && size_of(c) == size_of(s) && (c.top - s.top).abs() <= 1.0 && !c.text.trim().is_empty()))
                    });
                    if let Some(m) = above {
                        to_move = Some((k, j, m));
                        break 'over;
                    }
                }
            }
            let Some((k, j, m)) = to_move else { break };
            let s = groups[k].remove(j);
            groups[m].push(s);
        }
    };
    lift(&mut groups);
    // a root sign is of the line its foot stands in
    for s in roots {
        let low = s.bottom() - 2.0;
        // (… or begins a point under its foot: the sign's box ends where
        // the line of its radicand begins)
        // (of two such lines, a fraction's own and its denominator's half
        // a line lower, the one whose letters begin right behind the sign:
        // the root in "1 over √2ω" is the denominator's)
        // (where the first has nothing near behind the sign, and the other
        // begins under it, less than a line lower, in the first's size and
        // the sign's: the halves of a small fraction are found later)
        let behind = |k: usize| groups[k].iter().filter(|n| n.left >= s.right() - 2.0).map(|n| n.left - s.right()).fold(f32::MAX, f32::min);
        let foot = |k: usize| size_of(&groups[k][0]) >= 0.85 * size_of(&s) && groups[k][0].top <= low + 2.0 && groups[k][0].bottom() >= low;
        let stands = groups.iter().position(|g| size_of(&g[0]) >= 0.85 * size_of(&s) && g[0].top <= low + 2.0 && g[0].bottom() >= low);
        let stands = stands.map(|first| {
            let size = size_of(&s);
            let lower = (0..groups.len()).find(|&k| k != first && foot(k) && size_of(&groups[k][0]) >= 0.85 * size_of(&groups[first][0]) && size >= 0.85 * size_of(&groups[k][0]) && groups[k][0].top > groups[first][0].top + 0.3 * size && groups[k][0].top < groups[first][0].top + size && behind(k) <= 2.0);
            // (not out of a line of words: the fraction set in a sentence
            // is put together from its three lines later, root and all)
            let words = groups[first].iter().flat_map(|n| n.text.split_whitespace()).filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3).count() >= 2;
            lower.filter(|_| behind(first) >= 0.5 * size && !words).unwrap_or(first)
        });
        // (a root in an exponent stands above its line's letters: it is
        // of the line of the piece right after it, which it is the root of)
        let radicand = || {
            (0..groups.len())
                .flat_map(|k| groups[k].iter().map(move |n| (k, n)))
                .filter(|(k, n)| size_of(n) < 0.85 * size_of(&groups[*k][0]) && s.bottom() <= groups[*k][0].top + 1.0 && n.left >= s.right() - 1.5 && n.left - s.right() < 0.7 * size_of(&s) && n.bottom().min(s.bottom()) - n.top.max(s.top) >= 0.3 * n.height.min(s.height))
                .min_by(|a, b| a.1.left.total_cmp(&b.1.left))
                .map(|(k, _)| k)
                // (not the root in the numerator of a small fraction, which
                // has the denominator under it)
                .filter(|&k| !groups[k].iter().any(|n| size_of(n) < 0.85 * size_of(&groups[k][0]) && n.top >= s.bottom() - 2.0 && n.left < s.right() && n.right() > s.left))
        };
        match stands.or_else(radicand).or_else(|| most_overlap(&groups, &s).map(|(k, _)| k)) {
            Some(k) => groups[k].push(s),
            None => groups.push(vec![s]),
        }
    }
    // A root sign's box sits high, over the line above its radicand: one
    // hanging well below its line moves to the line its bottom falls in.
    // (a √ on a line of its own, between two lines, moves too)
    for k in 0..groups.len() {
        let alone = groups[k].iter().all(|s| s.text.trim() == "√");
        let mut j = if alone { 0 } else { 1 };
        while j < groups[k].len() {
            let s = &groups[k][j];
            let low = s.bottom() - 2.0;
            let hangs = alone || s.bottom() > groups[k][0].bottom() + 0.2 * s.height;
            let target = (s.text.trim() == "√" && hangs)
                .then(|| {
                    // (a line of root signs that have all moved away is empty)
                    (0..groups.len()).find(|&m| m != k && !groups[m].is_empty() && groups[m][0].top > groups[k][0].top && groups[m][0].top <= low && groups[m][0].bottom() >= low)
                })
                .flatten();
            match target {
                Some(m) => {
                    let s = groups[k].remove(j);
                    groups[m].push(s);
                }
                None => j += 1,
            }
        }
    }
    groups.retain(|g| !g.is_empty());
    // The arrow over a letter (an arrow's head and a minus sign run into
    // it, see `mathtex::arrows_over`) stands a line's height over its
    // letter; over a letter in a line of text nothing else stands so high,
    // and the two made a line of their own. They are of their letter's line.
    let mut k = 0;
    while k < groups.len() {
        let g = &groups[k];
        let arrow = g.len() == 2 && g.iter().any(|p| matches!(p.text.trim(), "←" | "→")) && g.iter().any(|p| matches!(p.text.trim(), "−" | "-"));
        let (left, right, top) = g.iter().fold((f32::MAX, f32::MIN, f32::MAX), |(l, r, t), p| (l.min(p.left), r.max(p.right()), t.min(p.top)));
        let home = (0..groups.len()).filter(|&m| arrow && m != k).find(|&m| {
            groups[m].iter().any(|n| {
                let drop = n.top - top;
                n.text.trim().chars().count() == 1 && n.text.trim().chars().all(|c| c.is_alphabetic() || c == '∂' || c == '∇') && drop >= 0.5 * size_of(n) && drop <= 1.1 * size_of(n) && n.left >= left - 2.0 && n.right() <= right + 2.0
            })
        });
        match home {
            Some(m) => {
                let all = groups.remove(k);
                let m = if m > k { m - 1 } else { m };
                groups[m].extend(all);
            }
            None => k += 1,
        }
    }
    // The limit set under "lim" in a line of text, "ε → 0" between this
    // line and the next: small pieces right under the word, which ends its
    // piece of words. They touch the line below and went to it (as an
    // exponent of whatever stands there); they are of the word's line.
    loop {
        let found = (0..groups.len()).find_map(|k| {
            let word = groups[k].iter().find(|w| w.text.trim_end().ends_with(" lim") || w.text.trim() == "lim")?;
            let size = size_of(word);
            // (where the word stands in its piece: its last three letters)
            let (from, to) = (word.right() - 1.6 * size, word.right());
            (0..groups.len()).filter(|&m| m != k).find_map(|m| {
                let j = (0..groups[m].len()).find(|&j| {
                    let p = &groups[m][j];
                    let drop = p.top - word.top;
                    size_of(p) < 0.85 * size && !big_symbol(p) && !p.text.trim().is_empty() && drop > 0.3 * size && drop <= 1.1 * size && p.left >= from - 0.8 * size && p.right() <= to + 1.0 * size && p.left < to
                })?;
                Some((k, m, j))
            })
        });
        let Some((k, m, j)) = found else { break };
        let piece = groups[m].remove(j);
        groups[k].push(piece);
    }
    groups.retain(|g| !g.is_empty());
    // A few small letters that stand right over a line and touch none, at
    // the head of an integral sign: its upper limit, in a line of text or
    // in an exponent. They
    // are no line (one that the integral sign would then go to, which
    // looks for the first line under its top) but of the line under them.
    let mut k = 0;
    while k < groups.len() {
        let g = &groups[k];
        let few = g.iter().map(|p| p.text.trim().chars().count()).sum::<usize>() <= 6;
        let bottom = g.iter().map(Span::bottom).fold(f32::MIN, f32::max);
        let under = (0..groups.len()).find(|&m| {
            let main = &groups[m][0];
            m != k
                && g.iter().all(|p| size_of(p) < 0.85 * size_of(main))
                // (… or over the small letters of an exponent of that line,
                // touching them: the top of an exponent that holds the integral)
                && ((main.top >= bottom - 1.0 && main.top - bottom < 0.3 * size_of(main))
                    || main.top >= bottom - 0.3 * size_of(main) && g.iter().all(|p| groups[m].iter().any(|n| size_of(n) < 0.85 * size_of(main) && n.top < p.bottom() && n.bottom() > p.top && (n.left - p.right()).max(p.left - n.right()) < size_of(main))))
                && g.iter().all(|p| groups[m].iter().any(|n| (n.left - p.right()).max(p.left - n.right()) < 2.0 * size_of(main)))
        });
        // (… of an integral: its sign stands right before them and begins
        // higher. The lower limit of a sum in the line above stays.)
        let limit = symbols.iter().any(|s| {
            let p = &g[0];
            let integral = matches!(s.text.trim(), "" | "∫" | "∮");
            integral && s.top <= p.top && p.top - s.top < 2.0 * size_of(p) && p.left - s.right() < size_of(p) && p.left >= s.right() - 2.0
        });
        match under.filter(|_| few && limit) {
            Some(m) => {
                let all = groups.remove(k);
                let m = if m > k { m - 1 } else { m };
                groups[m].extend(all);
            }
            None => k += 1,
        }
    }
    // A column of two rows set in a sentence, between a pair of big
    // brackets: "the spin-down state (0 over 1)". Its rows stand above and
    // below the line of words, each beginning or joining a line of its
    // own; they and the brackets are of the line of words between them.
    let mut symbols = symbols;
    loop {
        let found = (0..symbols.len()).find_map(|a| {
            let open = &symbols[a];
            let b = (0..symbols.len()).find(|&b| b != a && (symbols[b].top - open.top).abs() <= 2.0 && symbols[b].left > open.right() && symbols[b].left - open.right() < 4.0 * open.height.max(size_of(open)))?;
            let close = &symbols[b];
            // (brackets, drawn in pieces or whole: no sum or integral sign)
            // (… or by the characters of their places in TeX's font, where
            // pdftohtml gives those: "!" for the tallest ")")
            if ![open, close].iter().all(|s| matches!(s.text.trim(), "" | "(" | ")" | "[" | "]" | "!" | "\"" | "#")) {
                return None;
            }
            let between = |n: &Span| n.left >= open.right() - 1.0 && n.right() <= close.left + 1.0;
            let wordy = |n: &Span| n.text.split_whitespace().any(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3);
            // (the line of words the brackets stand in, and the pieces of
            // its size between them: one row above it, one below, each less
            // than a line away)
            (0..groups.len()).find_map(|line| {
                let words = groups[line].iter().find(|n| wordy(n) && !between(n) && n.top >= open.top && n.top <= open.top + 2.0 * open.height.max(size_of(open)))?;
                // (a sentence: a display too may hold a word or two, "and", "for all")
                let count: usize = groups[line].iter().filter(|n| !between(n)).map(|n| n.text.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3).count()).sum();
                if count < 4 {
                    return None;
                }
                // (nothing between the brackets on the line itself — or the
                // middle one of three rows, the others a whole line away)
                let on_line = groups[line].iter().any(|n| between(n) && size_of(n) >= 0.85 * size_of(words) && (n.top - words.top).abs() <= 2.0);
                let reach = if on_line { 1.5 } else { 0.8 };
                let row = |n: &Span| between(n) && size_of(n) >= 0.85 * size_of(words) && (n.top - words.top).abs() > 2.0 && (n.top - words.top).abs() <= reach * words.height;
                let mut rows: Vec<(usize, usize)> = (0..groups.len()).flat_map(|k| (0..groups[k].len()).map(move |j| (k, j))).filter(|&(k, j)| row(&groups[k][j])).collect();
                let above = rows.iter().any(|&(k, j)| groups[k][j].top < words.top);
                let below = rows.iter().any(|&(k, j)| groups[k][j].top > words.top);
                // (a root sign right before a figure of a row goes with it:
                // its box stands higher than the row's)
                let signs: Vec<(usize, usize)> = (0..groups.len())
                    .flat_map(|k| (0..groups[k].len()).map(move |j| (k, j)))
                    .filter(|&(k, j)| {
                        let n = &groups[k][j];
                        n.text.trim() == "√" && between(n) && rows.iter().any(|&(rk, rj)| rk == k && groups[rk][rj].left >= n.right() - 2.0 && groups[rk][rj].left - n.right() < size_of(&groups[rk][rj]))
                    })
                    .collect();
                rows.extend(signs);
                // (a row of three is of a line that holds nothing else: a
                // line of the sentence above or below, its words set one by
                // one, has words outside the brackets too)
                let own_lines = rows.iter().all(|&(k, _)| k == line || groups[k].iter().all(&between));
                (above && below && (!on_line || own_lines) && rows.iter().any(|&(k, _)| k != line)).then_some((a, b, rows, line))
            })
        });
        let Some((a, b, mut rows, line)) = found else { break };
        rows.sort_unstable_by(|x, y| y.cmp(x));
        let mut moved: Vec<Span> = Vec::new();
        let mut donors: Vec<usize> = Vec::new();
        for (k, j) in rows {
            if k != line {
                moved.push(groups[k].remove(j));
                if !donors.contains(&k) {
                    donors.push(k);
                }
            }
        }
        let (first, second) = (a.max(b), a.min(b));
        let (close, open) = (symbols.remove(first), symbols.remove(second));
        // (the lower pieces of brackets drawn in pieces go with them)
        let reach = 3.0 * open.height.max(size_of(&open));
        let pieces: Vec<usize> = (0..symbols.len()).filter(|&k| [&open, &close].iter().any(|c| (symbols[k].left - c.left).abs() <= 1.0 && symbols[k].top > c.top && symbols[k].top - c.top <= reach && symbols[k].text.trim() == c.text.trim())).collect();
        for k in pieces.into_iter().rev() {
            moved.push(symbols.remove(k));
        }
        moved.push(close);
        moved.push(open);
        groups[line].extend(moved);
        // (what a row's line had taken besides goes to the line it touches most)
        let body = size_of(&groups[line][0]);
        let orphans: Vec<usize> = donors.into_iter().filter(|&k| !groups[k].iter().any(|n| size_of(n) >= 0.85 * body)).collect();
        for k in orphans {
            let rest: Vec<Span> = std::mem::take(&mut groups[k]);
            for s in rest {
                let home = (0..groups.len())
                    .filter(|&m| !groups[m].is_empty())
                    .map(|m| (m, s.bottom().min(groups[m][0].bottom()) - s.top.max(groups[m][0].top)))
                    .max_by(|x, y| x.1.total_cmp(&y.1))
                    .map_or(line, |(m, _)| m);
                groups[home].push(s);
            }
        }
    }
    groups.retain(|g| !g.is_empty());
    for s in symbols {
        // (not a line in whose run of words it would stand: a sign in the
        // text parts the words before it from those after; the words under
        // a brace are its label)
        let in_words = |k: usize| groups[k].iter().any(|n| n.left < s.left - 1.0 && n.right() > s.right() + 1.0 && n.top <= s.top + 0.3 * s.height && n.text.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3).count() >= 2);
        // (nor the last line of a paragraph that ends well before the
        // sign: TeX sets a formula close under a short line, and the
        // integral sign of the formula begins at that line's height. With
        // the sign goes its upper limit, which stands in that line too.)
        // (a line of one word too: "Expanding", and the sums under it)
        // (… or "so", a short word of the text's upright type: the two
        // integral signs of the solutions manual's (5.29) went into it)
        // (… and the label of a part, "(a)", which the formula follows)
        let upright_word = |n: &Span, w: &str| !n.italic && ((w.chars().count() >= 2 && w.chars().all(|c| c.is_ascii_lowercase())) || (w.len() == 3 && w.starts_with('(') && w.ends_with(')') && w.as_bytes()[1].is_ascii_lowercase()));
        let wordy = |k: usize| groups[k].iter().filter(|n| !big_symbol(n)).any(|n| n.text.split_whitespace().any(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3 || upright_word(n, w)));
        let far = |k: usize, n: &Span| (n.left - s.right()).max(s.left - n.right()) > 2.0 * size_of(&groups[k][0]);
        // (so does a tall bracket of the formula, which the sign may stand in)
        // (… and the sum or product sign of a display)
        let display_sign = matches!(s.text.trim(), "Z" | "I" | "X" | "Y" | "[" | "]" | "(" | ")" | "{" | "}");
        let candidates: Vec<usize> = (0..groups.len()).filter(|&k| groups[k][0].top >= s.top - 0.3 * s.height && groups[k][0].top <= s.top + 3.0 * s.height).filter(|&k| !in_words(k)).collect();
        let at_head = |n: &Span| !big_symbol(n) && n.left >= s.right() - 2.0 && n.left - s.right() < size_of(n) && n.top >= s.top - 2.0 && n.top <= s.bottom();
        // (a sum or integral sign hangs from the foot of the box given
        // for it: one set large in a line of text, wide apart from the
        // line's words where its limit is wide, hangs about that line's
        // middle and is of it)
        let hangs_in = |k: usize| {
            // (… and the text-size signs, with limits set over and under
            // them in a sentence: "Then, since ∫₀^{2π} dφ ∫₀^π dθ …")
            let depth = match s.text.trim() {
                "X" | "Y" => 1.4,
                "Z" | "I" => 2.22,
                "R" | "H" => 1.11,
                "P" | "Q" => 1.0,
                _ => return false,
            };
            let main = &groups[k][0];
            (s.bottom() + 0.5 * depth * size_of(&s) - (main.top + 0.5 * main.height)).abs() <= 0.8 * size_of(main)
        };
        let short_line = |k: usize| display_sign && !hangs_in(k) && wordy(k) && groups[k].iter().all(|n| far(k, n) || (at_head(n) && size_of(n) < 0.85 * size_of(&groups[k][0]))) && candidates.iter().any(|&m| groups[m][0].top > groups[k][0].top);
        let mut over: Option<usize> = candidates.iter().copied().find(|&k| short_line(k));
        let mut below = candidates.iter().copied().filter(|&k| Some(k) != over).min_by(|&a, &b| groups[a][0].top.total_cmp(&groups[b][0].top));
        // (a display's integral or sum sign is of the one line it hangs
        // in, below the line of text its box reaches into: the last line
        // of a paragraph that runs on over the sign's place, "… because
        // dS = dS r̂," and the two integral signs of the formula under it;
        // what of that line stands at the sign's head, set small, is its
        // upper limit)
        let hung: Vec<usize> = candidates.iter().copied().filter(|&k| hangs_in(k)).collect();
        let mut small_only = false;
        // (… or above the line of a sentence it is set in, where its box
        // reaches into a line of formula — of its own small limits, or of
        // a formula set apart above the sentence: "because Ω = ∫₀^π dθ
        // sin θ ∫₀^α dφ = 2α", whose signs and upper limits had made a
        // formula of their own, "Then, since ∫₀^{2π} dφ …", whose signs had
        // gone into the formula above. Its small limits over it come with
        // it, and those under its foot, a line of their own. Only for a
        // sentence: a formula set apart is built the same either way.)
        let mut limits_line = false;
        // (of two lines it may hang in, the sentence and the row of
        // denominators of the sentence's own fractions, the sentence:
        // "The integral ∫_{−∞}^{∞} dz/r³ = 2/(x² + y²)")
        // (a sentence opens with a word of the text's upright type, or a
        // part's label "(b)"; a formula with a word or two in it, "Q = ∫ dt I
        // = … Φ_B(final) …", opens with its letter)
        let opens_with_word = |k: usize| {
            groups[k].iter().filter(|n| !big_symbol(n) && !n.text.trim().is_empty()).min_by(|a, b| a.left.total_cmp(&b.left)).is_some_and(|n| !n.italic && n.text.trim_start().starts_with(|c: char| c.is_alphabetic() || c == '('))
        };
        let sentence = |k: usize| wordy(k) && opens_with_word(k);
        let in_sentence: Vec<usize> = hung.iter().copied().filter(|&k| sentence(k)).collect();
        let hung = if hung.len() > 1 && in_sentence.len() == 1 { in_sentence } else { hung };
        if let (None, [h], Some(b)) = (over, hung.as_slice(), below) {
            if *h != b && groups[b][0].top < groups[*h][0].top && (wordy(b) || sentence(*h)) {
                (over, below, small_only, limits_line) = (Some(b), Some(*h), true, !wordy(b));
            }
        }
        let limits: Vec<Span> = match (over, below) {
            (Some(o), Some(_)) => {
                let main = size_of(&groups[o][0]);
                let (mut with_sign, mut rest) = (Vec::new(), Vec::new());
                for (j, n) in groups[o].iter().enumerate() {
                    // (in a line of limits, every piece over the sign's
                    // place: "2π" over ∫ begins a little before its head)
                    let over_sign = |n: &Span| {
                        let c = n.left + 0.5 * (n.right() - n.left);
                        c >= s.left - 0.3 * main && c <= s.right() + 1.2 * main && n.top >= s.top - 2.0 && n.top <= s.bottom()
                    };
                    let head = if limits_line { !big_symbol(n) && over_sign(n) } else { j > 0 && at_head(n) && (!small_only || size_of(n) < 0.85 * main) };
                    if head { with_sign.push(n.clone()) } else { rest.push(n.clone()) }
                }
                groups[o] = rest;
                with_sign
            }
            _ => Vec::new(),
        };
        match below {
            Some(k) => {
                if limits_line {
                    let (top, body) = (groups[k][0].top, size_of(&groups[k][0]));
                    let foot = |n: &Span| !big_symbol(n) && size_of(n) < 0.85 * body && n.left >= s.left - body && n.left <= s.right() + 0.5 * body && n.top > top && n.top <= top + 1.6 * body;
                    for m in 0..groups.len() {
                        // (from whatever line it was put in: a line of small
                        // pieces, the row of the sentence's own denominators)
                        if m != k && !groups[m].is_empty() {
                            let (taken, kept): (Vec<Span>, Vec<Span>) = std::mem::take(&mut groups[m]).into_iter().partition(foot);
                            groups[m] = kept;
                            groups[k].extend(taken);
                        }
                    }
                }
                groups[k].push(s);
                groups[k].extend(limits);
            }
            None => groups.push(vec![s]),
        }
        // (a line all of whose pieces went with a sign is none)
        groups.retain(|g| !g.is_empty());
    }
    // (a small piece right over a sum sign set in the text, at the top of
    // the sign's box, is its upper limit: the "∞" that reaches up into the
    // line above and was put there)
    loop {
        let found = (0..groups.len()).find_map(|k| {
            let signs: Vec<&Span> = groups[k].iter().filter(|n| big_symbol(n) && !matches!(n.text.trim(), "∫" | "∮" | "√")).collect();
            (0..groups.len()).filter(|&m| m != k && groups[m][0].top < groups[k][0].top).find_map(|m| {
                let j = (1..groups[m].len()).find(|&j| {
                    let s = &groups[m][j];
                    let mid = s.left + (s.right() - s.left) / 2.0;
                    // (no index of a letter of its own line, which it would follow)
                    let main = size_of(&groups[m][0]);
                    let based = groups[m].iter().any(|n| size_of(n) >= 0.85 * main && n.right() >= s.left - 0.5 * main && n.right() <= s.left + 1.0 && n.bottom() > s.top && n.top < s.bottom());
                    !based && size_of(s) < 0.85 * size_of(&groups[k][0]) && !big_symbol(s) && s.text.trim().chars().count() <= 3 && signs.iter().any(|n| mid > n.left - 1.0 && mid < n.right() + 1.0 && (s.top - n.top).abs() <= 3.0)
                })?;
                Some((m, j, k))
            })
        });
        let Some((m, j, k)) = found else { break };
        let s = groups[m].remove(j);
        groups[k].push(s);
    }
    // (… and the upper limit of an integral sign of the line under it, or
    // of a sum or product sign there: a small piece at the sign's head
    // (beginning where an integral sign does or just behind it, over the
    // middle of a sum sign) that hangs under the foot of the line it was put
    // to and follows no letter there: the "∞" of the display under
    // "Define", which reached a point too far up into that line to wait
    // for its own)
    loop {
        let found = (0..groups.len()).find_map(|k| {
            let summing = |n: &Span| matches!(n.text.trim(), "P" | "X" | "Q" | "Y" | "∑" | "∏");
            let signs: Vec<&Span> = groups[k].iter().filter(|n| big_symbol(n) && (summing(n) || matches!(n.text.trim(), "∫" | "∮" | "Z" | "I" | "R" | "H"))).collect();
            if signs.is_empty() {
                return None;
            }
            (0..groups.len()).filter(|&m| m != k && groups[m][0].top < groups[k][0].top).find_map(|m| {
                let main = &groups[m][0];
                let j = (1..groups[m].len()).find(|&j| {
                    let s = &groups[m][j];
                    let based = groups[m].iter().any(|n| size_of(n) >= 0.85 * size_of(main) && n.right() >= s.left - 0.5 * size_of(main) && n.right() <= s.left + 1.0 && n.bottom() > s.top && n.top < s.bottom());
                    !based
                        && size_of(s) < 0.85 * size_of(&groups[k][0])
                        && size_of(s) < 0.85 * size_of(main)
                        && !big_symbol(s)
                        && s.text.trim().chars().count() <= 3
                        && s.top + s.height / 2.0 > main.bottom()
                        && signs.iter().any(|n| {
                            let tall = size_of(n);
                            let mid = s.left + (s.right() - s.left) / 2.0;
                            // (over the middle of a sum or product sign; at an integral's head)
                            let over = if summing(n) { mid > n.left - 1.0 && mid < n.right() + 1.0 } else { s.left >= n.left - 2.0 && s.left - n.right() <= 0.6 * tall };
                            over && s.bottom() >= n.top - 0.3 * tall && s.bottom() <= n.top + 0.9 * tall
                        })
                })?;
                Some((m, j, k))
            })
        });
        let Some((m, j, k)) = found else { break };
        let s = groups[m].remove(j);
        groups[k].push(s);
    }
    // (a small piece right under a sum sign set in the text is its lower
    // limit, whichever line it touches: the sign's line has it)
    // (with what stands beside it at its height: "n", "=", "1")
    // (left, right, top, bottom, line) of the limits placed
    let mut limits: Vec<(f32, f32, f32, f32, usize)> = Vec::new();
    // (at one height: the box of a "=" is taller than a letter's)
    let level = |n: &Span, top: f32, bottom: f32| n.bottom().min(bottom) - n.top.max(top) >= 0.5 * n.height.min(bottom - top);
    loop {
        let found = (0..loose.len()).find_map(|i| {
            let s = &loose[i];
            let beside = limits.iter().find(|&&(l, r, top, bottom, _)| level(s, top, bottom) && (l - s.right()).max(s.left - r) < 0.7 * s.height).map(|l| l.4);
            // (… or under the tall sign of a sum set apart, clear of its line)
            let under_tall = |sign: &Span| {
                let (tall, mid) = (size_of(sign), s.left + (s.right() - s.left) / 2.0);
                matches!(sign.text.trim(), "P" | "X" | "Q" | "Y" | "∑" | "∏") && mid > sign.left - 1.0 && mid < sign.right() + 1.0 && s.top >= sign.top + 0.8 * tall && s.top - sign.top <= 2.4 * tall
            };
            beside.or_else(|| groups.iter().position(|g| g.iter().any(|n| big_symbol(n) && (under_sign(n, s) || under_tall(n))))).map(|k| (i, k))
        });
        let Some((i, k)) = found else { break };
        let s = loose.remove(i);
        limits.push((s.left, s.right(), s.top, s.bottom(), k));
        groups[k].push(s);
    }
    // (the lower limit of a sum set apart, under its tall sign and clear
    // of every line: its letters made a line of their own, which the next
    // line of text would take. It is of the sign's line.)
    if std::env::var_os("PDF2MD_LIMITDEBUG").is_some() {
        for g in &groups {
            eprintln!("LG {:?}", g.iter().map(|s| format!("{}@{},{}+{} big={} sz={}", s.text, s.left, s.top, s.height, big_symbol(s), size_of(s))).collect::<Vec<_>>());
        }
    }
    loop {
        let found = (0..groups.len()).find_map(|m| {
            (0..groups.len()).filter(|&k| k != m).find(|&k| {
                let size = size_of(&groups[k][0]);
                let small = groups[m].iter().all(|n| !big_symbol(n) && size_of(n) < 0.85 * size);
                // (not where the line also holds the upper limit of a sign
                // of the row below, at that sign's head: rows set close,
                // which the formula's own reading tells apart)
                let of_next = groups[m].iter().any(|s| {
                    groups.iter().flatten().any(|sign| big_symbol(sign) && sign.top >= s.top - 2.0 && sign.top - s.bottom() <= 0.6 * size_of(sign) && s.right() >= sign.left - 2.0 && s.left - sign.right() <= 0.5 * size_of(sign))
                });
                small
                    && !of_next
                    && groups[k].iter().any(|sign| {
                        let tall = size_of(sign);
                        big_symbol(sign) && matches!(sign.text.trim(), "P" | "X" | "Q" | "Y" | "∑" | "∏") && groups[m].iter().any(|s| {
                            let mid = s.left + (s.right() - s.left) / 2.0;
                            mid > sign.left - 1.0 && mid < sign.right() + 1.0 && s.top >= sign.top + 0.8 * tall && s.top - sign.top <= 2.4 * tall
                        })
                    })
            })
            .map(|k| (m, k))
        });
        let Some((m, k)) = found else { break };
        let moved = std::mem::take(&mut groups[m]);
        for s in moved {
            limits.push((s.left, s.right(), s.top, s.bottom(), k));
            groups[k].push(s);
        }
        groups.remove(m);
        for l in &mut limits {
            if l.4 > m {
                l.4 -= 1;
            }
        }
    }
    // (… also where the letters made a line of their own under the sign
    // and only the "=", in its tall box, waited)
    loop {
        let found = limits.iter().find_map(|&(l, r, top, bottom, k)| {
            (0..groups.len()).filter(|&m| m != k).find_map(|m| {
                let size = size_of(&groups[k][0]);
                let small = groups[m].iter().all(|n| size_of(n) < 0.85 * size);
                let j = groups[m].iter().position(|n| level(n, top, bottom) && (l - n.right()).max(n.left - r) < 0.7 * n.height)?;
                // (or it went to the line under it, and stands clear over that)
                let n = &groups[m][j];
                let over = j > 0 && size_of(n) < 0.85 * size && n.bottom() <= groups[m][0].top + 0.3 * n.height;
                (small || over).then_some((m, j, k))
            })
        });
        let Some((m, j, k)) = found else { break };
        let s = groups[m].remove(j);
        limits.push((s.left, s.right(), s.top, s.bottom(), k));
        groups[k].push(s);
        if groups[m].is_empty() {
            groups.remove(m);
            for l in &mut limits {
                if l.4 > m {
                    l.4 -= 1;
                }
            }
        }
    }
    // (those their line keeps first, so that the next finds them there)
    let mut waiting = loose;
    let mut loose: Vec<Span> = Vec::new();
    loop {
        let before = waiting.len();
        let mut rest = Vec::new();
        for s in waiting {
            let home = most_overlap(&groups, &s).map(|(k, _)| k).filter(|&k| groups[k].iter().any(|n| (n.left - s.right()).max(s.left - n.right()) < 2.0 * size_of(&groups[k][0])));
            match home {
                Some(_) => loose.push(s),
                None => rest.push(s),
            }
        }
        waiting = rest;
        let placed: Vec<Span> = std::mem::take(&mut loose);
        for s in placed {
            let k = most_overlap(&groups, &s).map_or(0, |(k, _)| k);
            let size = size_of(&s);
            let at = (1..groups[k].len()).find(|&i| size_of(&groups[k][i]) == size && (groups[k][i].top, groups[k][i].left) >= (s.top, s.left)).unwrap_or(groups[k].len());
            groups[k].insert(at, s);
        }
        if waiting.len() == before || waiting.is_empty() {
            break;
        }
    }
    for s in waiting {
        let away = |n: &Span| (n.left - s.right()).max(s.left - n.right()).max(0.0) + (n.top - s.bottom()).max(s.top - n.bottom()).max(0.0);
        let nearest = (0..groups.len())
            .map(|k| (k, groups[k].iter().map(away).fold(f32::MAX, f32::min)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        // (the line it touches keeps it when that line has a piece beside
        // or over it: an exponent's exponent between two lines of text)
        let touched = most_overlap(&groups, &s).map(|(k, _)| k);
        let at_home = touched.is_some_and(|k| groups[k].iter().any(|n| (n.left - s.right()).max(s.left - n.right()) < 2.0 * size_of(&groups[k][0])));
        match touched.filter(|_| at_home).or(nearest.filter(|(_, d)| *d < size_of(&s)).map(|(k, _)| k)).or(touched) {
            // (in its place among the pieces of its size, which came top to
            // bottom: pieces at one left edge keep that order in the line,
            // and the stroke through a "=" stays before it)
            Some(k) => {
                let size = size_of(&s);
                let at = (1..groups[k].len()).find(|&i| size_of(&groups[k][i]) == size && (groups[k][i].top, groups[k][i].left) >= (s.top, s.left)).unwrap_or(groups[k].len());
                groups[k].insert(at, s);
            }
            None => groups.push(vec![s]),
        }
    }
    // (once more, for the pieces that waited)
    lift(&mut groups);
    // (a small piece right over a sum sign of another line, within the
    // sign's width and standing on its head, is the sum's upper limit:
    // the "∞" over a sum set in a line of text hangs between that line
    // and the one above, and no letter of the line above carries it)
    loop {
        let found = (0..groups.len()).find_map(|m| {
            (1..groups[m].len()).find_map(|j| {
                let s = &groups[m][j];
                let main = size_of(&groups[m][0]);
                if big_symbol(s) || size_of(s) >= 0.85 * main || s.text.trim().is_empty() {
                    return None;
                }
                // (not the index of a letter of its line)
                let based = groups[m].iter().any(|n| !std::ptr::eq(n, s) && !big_symbol(n) && (n.right() - s.left).abs() <= 1.5 && n.bottom().min(s.bottom()) - n.top.max(s.top) >= 0.3 * s.height);
                // (out of a line of words: between the rows of a display
                // the formula's own reading tells whose it is)
                let words = groups[m].iter().any(|n| size_of(n) >= 0.85 * main && n.text.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3).count() >= 2);
                if based || !words {
                    return None;
                }
                let mid = s.left + (s.right() - s.left) / 2.0;
                let k = (0..groups.len()).find(|&k| {
                    k != m
                        && groups[k].iter().any(|sign| {
                            let tall = size_of(sign);
                            big_symbol(sign) && matches!(sign.text.trim(), "P" | "X" | "Q" | "Y") && mid > sign.left - 1.0 && mid < sign.right() + 1.0 && s.bottom() >= sign.top - 0.2 * tall && s.bottom() <= sign.top + 0.3 * tall && s.top < sign.top
                        })
                })?;
                Some((m, j, k))
            })
        });
        let Some((m, j, k)) = found else { break };
        let s = groups[m].remove(j);
        groups[k].push(s);
    }
    // (small pieces that made a line of their own right over a line,
    // behind the head of a tall bracket of that line: the bracket's
    // exponent, "(…)^{3/2}", which stands clear of the line's letters)
    loop {
        let found = (0..groups.len()).find_map(|m| {
            let (left, top, bottom) = groups[m].iter().fold((f32::MAX, f32::MAX, f32::MIN), |(l, t, b), s| (l.min(s.left), t.min(s.top), b.max(s.bottom())));
            let k = (0..groups.len()).find(|&k| {
                let main = &groups[k][0];
                let size = size_of(main);
                // (no piece over another: a small fraction up there is left
                // to be read as it was)
                let row = !groups[m].iter().any(|a| groups[m].iter().any(|b| a.bottom() <= b.top + 1.0 && a.left < b.right() && a.right() > b.left));
                // (nor the upper half of a small fraction whose lower half is
                // in the line: "¼", the 1 right over the 4)
                let half = groups[m].iter().any(|a| groups[k].iter().any(|b| !big_symbol(b) && size_of(b) < 0.85 * size && (b.top - a.bottom()).abs() <= 3.0 && a.left < b.right() && a.right() > b.left));
                k != m
                    && row
                    && !half
                    && groups[m].iter().all(|s| !big_symbol(s) && size_of(s) < 0.85 * size)
                    && (main.top - bottom).abs() <= 0.3 * size
                    && groups[k].iter().any(|b| big_symbol(b) && b.text.trim().chars().all(|c| ")]}".contains(c)) && left >= b.right() - 1.0 && left - b.right() <= 0.8 * size && b.top >= top - 0.6 * size && b.top <= bottom + 0.6 * size && b.left > main.left)
            })?;
            Some((m, k))
        });
        let Some((m, k)) = found else { break };
        let moved = std::mem::take(&mut groups[m]);
        groups[k].extend(moved);
        groups.remove(m);
    }
    // (small pieces that made a line of their own in the row of the raised
    // pieces of a line of words, among that line's pieces: they are of
    // that row — the numerator of a small fraction set in a sentence, one
    // root sign of which stood a hair higher than the other and with it
    // the exponent of the fraction's bracket)
    loop {
        let found = (0..groups.len()).find_map(|m| {
            let k = (0..groups.len()).find(|&k| {
                let main = &groups[k][0];
                let size = size_of(main);
                let words = groups[k].iter().any(|n| size_of(n) >= 0.85 * size && n.text.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3).count() >= 2);
                let (left, right) = groups[k].iter().fold((f32::MAX, f32::MIN), |(l, r), s| (l.min(s.left), r.max(s.right())));
                let raised = |b: &Span| size_of(b) < 0.85 * size && b.top < main.top && b.bottom() > main.top - 0.2 * size;
                k != m
                    && words
                    && groups[m].iter().all(|s| {
                        size_of(s) < 0.85 * size
                            && s.left > left
                            && s.right() < right
                            && s.bottom() <= main.top + 0.1 * size
                            && groups[k].iter().any(|b| raised(b) && (b.top - s.top).abs() <= 2.0 && b.left - s.right() <= 4.0 * size && s.left - b.right() <= 4.0 * size)
                    })
            })?;
            Some((m, k))
        });
        let Some((m, k)) = found else { break };
        let moved = std::mem::take(&mut groups[m]);
        groups[k].extend(moved);
        groups.remove(m);
    }
    // PDF2MD_LINEDEBUG=1: the pieces of each line, as grouped
    if std::env::var_os("PDF2MD_LINEDEBUG").is_some() {
        for g in &groups {
            eprintln!("GROUP {:?}", g.iter().map(|s| format!("{}@{},{}+{}", s.text, s.left, s.top, s.height)).collect::<Vec<_>>());
        }
    }
    let mut lines: Vec<Line> = groups.into_iter().map(|g| make_line(g, size_of)).collect();
    lines.sort_by(|a, b| a.top.total_cmp(&b.top));
    lines
}

/// Build a [`Line`] from spans that belong together: find the main (largest)
/// span, mark smaller raised/lowered spans as superscripts/subscripts, and
/// sort left to right.
pub fn make_line(g: Vec<Span>, size_of: &dyn Fn(&Span) -> f32) -> Line {
    make_line_but(g, size_of, &|_| false)
}

/// [`make_line`] where big symbols (brackets, integral signs of the
/// extension font) are known: one of them is not the line's main span while
/// there are letters, for its box is as tall as the symbol and it may be
/// set in a larger size than the formula.
pub fn make_line_but(mut g: Vec<Span>, size_of: &dyn Fn(&Span) -> f32, big_symbol: &dyn Fn(&Span) -> bool) -> Line {
    let letters = g.iter().any(|s| !big_symbol(s));
    let m = (0..g.len())
        .filter(|&k| !letters || !big_symbol(&g[k]))
        .max_by(|&a, &b| size_of(&g[a]).total_cmp(&size_of(&g[b])).then(b.cmp(&a)))
        .unwrap_or(0);
    let (main_top, main_bottom, main_size, main_h) =
        (g[m].top, g[m].bottom(), size_of(&g[m]), g[m].height);
    for s in &mut g {
        s.script = Script::Normal;
        // Only clearly smaller text counts as a script; same-size text that
        // is slightly offset is just uneven typesetting.
        if size_of(s) < main_size * 0.85 && !big_symbol(s) {
            let shift = main_h * 0.2;
            if s.bottom() < main_bottom - shift {
                s.script = Script::Super;
            } else if s.top > main_top + shift {
                s.script = Script::Sub;
            }
        }
    }
    // (an arrow at its letter's place stands before the letter, as it
    // did when it was the first piece of its line)
    let arrow = |s: &Span| s.text.trim() == "\u{20d7}";
    g.sort_by(|a, b| a.left.total_cmp(&b.left).then(arrow(b).cmp(&arrow(a))));
    Line {
        top: main_top,
        left: g.first().map_or(0.0, |s| s.left),
        right: g.iter().map(|s| s.right()).fold(0.0, f32::max),
        size: main_size,
        col: 0,
        bars: Vec::new(),
        spans: g,
    }
}

impl Doc {
    /// Font size of a span (from its font declaration).
    pub fn size_of(&self, s: &Span) -> f32 {
        self.fonts.get(s.font).map_or(s.height, |f| f.size)
    }
    /// Is the span set in a math-only font?
    pub fn is_math(&self, s: &Span) -> bool {
        self.fonts.get(s.font).is_some_and(|f| f.math)
    }
    pub fn family(&self, s: &Span) -> &str {
        self.fonts.get(s.font).map_or("", |f| f.family.as_str())
    }
}

/// A line's text without markup, words separated by single spaces.
pub fn plain_text(line: &Line) -> String {
    let mut out = String::new();
    let mut prev: Option<f32> = None;
    for s in &line.spans {
        if let Some(r) = prev {
            if s.left - r > line.size * 0.2 {
                out.push(' ');
            }
        }
        out.push_str(&s.text);
        prev = Some(s.right());
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Human-readable dump for looking at what the PDF really contains:
/// one line per text line with position, size and style, superscripts as
/// `^{..}`, subscripts as `_{..}` and math-font text inside `«..»`.
pub fn dump(doc: &Doc) -> String {
    let mut out = format!("body font size: {}\n\nfonts:\n", doc.body_size);
    for (i, f) in doc.fonts.iter().enumerate() {
        if !f.family.is_empty() {
            let math = if f.math { "  (math)" } else { "" };
            out += &format!("  {i:>3}  {:>4}  {}{math}\n", f.size, f.family);
        }
    }
    for p in &doc.pages {
        out += &format!("\n=== page {} ({} x {})\n", p.number, p.width, p.height);
        for r in &p.rules {
            out += &format!("  bar  top {:.1}  x {:.1}..{:.1}\n", r.top, r.left, r.right);
        }
        for f in &p.frames {
            out += &format!("  frame  y {:.0}..{:.0}  x {:.0}..{:.0}\n", f.top, f.bottom, f.left, f.right);
        }
        for g in &p.grids {
            out += &format!("  grid  x {:?}  y {:?}\n", g.xs.iter().map(|x| x.round()).collect::<Vec<_>>(), g.ys.iter().map(|y| y.round()).collect::<Vec<_>>());
        }
        for f in &p.figures {
            out += &format!("  figure  y {:.0}..{:.0}  x {:.0}..{:.0}\n", f.top, f.bottom, f.left, f.right);
        }
        out += "   top  left right size style | text\n";
        for l in &p.lines {
            let main = l.spans.iter().max_by(|a, b| a.height.total_cmp(&b.height));
            let style = match main {
                Some(s) if s.bold && s.italic => "bi",
                Some(s) if s.bold => "b",
                Some(s) if s.italic => "i",
                _ => "",
            };
            out += &format!(
                "  {:>4} {:>5} {:>5} {:>4} {:<5} | {}\n",
                l.top, l.left, l.right, l.size, style, line_text(doc, l)
            );
        }
    }
    out
}

/// A line's text with script and math markup (used by [`dump`]).
pub fn line_text(doc: &Doc, line: &Line) -> String {
    let mut out = String::new();
    let mut prev_right: Option<f32> = None;
    for s in &line.spans {
        // Insert a space when there is a visible gap before this span.
        if let Some(r) = prev_right {
            if s.left - r > line.size * 0.2 && s.script == Script::Normal {
                out.push(' ');
            }
        }
        let math = doc.fonts.get(s.font).is_some_and(|f| f.math);
        let body = if math { format!("«{}»", s.text) } else { s.text.clone() };
        match s.script {
            Script::Normal => out += &body,
            Script::Super => out += &format!("^{{{body}}}"),
            Script::Sub => out += &format!("_{{{body}}}"),
        }
        prev_right = Some(s.right());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dots_drawn_high_are_centred() {
        // Zee p. 46: "q̂₂, ⋯ , q̂_N" — the dots 1.8 above the line of 10 pt
        let own = [(0.0, 402.0), (4.0, 400.2), (8.0, 400.2), (12.0, 400.2), (16.0, 402.0)];
        assert_eq!(centre_dot_runs(", . . . ,", &own, 402.0, 10.0), ", · · · ,");
        // p. 569: "x₁x₂ … x_n" on the line
        let own = [(0.0, 402.0), (4.0, 402.0), (8.0, 402.0)];
        assert_eq!(centre_dot_runs(". . .", &own, 402.0, 10.0), ". . .");
    }

    const XML: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE pdf2xml SYSTEM "pdf2xml.dtd">
<pdf2xml producer="poppler" version="26.10.0">
<page number="12" position="absolute" top="0" left="0" height="1188" width="918">
	<fontspec id="2" size="15" family="YIEKEP+CMR10" color="#000000"/>
	<fontspec id="3" size="15" family="AMQVYY+CMMI10" color="#000000"/>
	<fontspec id="7" size="10" family="NBZHGA+CMMI7" color="#000000"/>
	<fontspec id="8" size="10" family="NRXSJG+CMSY7" color="#000000"/>
<text top="159" left="111" width="452" height="15" font="2">Consider a general transformation: If</text>
<text top="159" left="568" width="9" height="15" font="3">x</text>
<text top="157" left="576" width="3" height="10" font="8">′</text>
<text top="166" left="576" width="7" height="10" font="7">µ</text>
<text top="159" left="590" width="160" height="15" font="2">are the <i>new</i> coordinates:</text>
<text top="208" left="779" width="27" height="15" font="2">(16)</text>
</page>
</pdf2xml>"##;

    #[test]
    fn text_goes_around_an_image_inside_it() {
        let span = |text: &str, left: f32, width: f32| Span {
            text: text.into(),
            left,
            top: 0.0,
            width,
            height: 22.0,
            font: 0,
            bold: false,
            italic: false,
            script: Script::Normal,
            overline: false,
            styles: Vec::new(),
            picture: None,
            tex: None,
            link: None,
            url: None,
            url_text: None,
            link_top: None,
            image_key: None,
        };
        // the image stands before the hyphen, not at the nearer word gap
        let s = span("first  filter  is  an  -polarized  beam,  which", 100.0, 470.0);
        let (a, b) = split_around(&s, 318.0, 330.0).unwrap();
        assert_eq!((a.text.as_str(), b.text.as_str()), ("first  filter  is  an ", "-polarized  beam,  which"));
        assert!(a.right() < 318.0 && b.left > 330.0 && (b.right() - s.right()).abs() < 0.1);
        // two images in one piece: each at its wider gap
        let s = span("Just as   and   in", 100.0, 180.0);
        let (a, b) = split_around(&s, 165.0, 177.0).unwrap();
        assert_eq!((a.text.as_str(), b.text.as_str()), ("Just as ", " and   in"));
        let (c, d) = split_around(&b, 226.0, 238.0).unwrap();
        assert_eq!((c.text.as_str(), d.text.as_str()), (" and ", " in"));
        // no gap between words: left whole
        assert!(split_around(&span("polarized", 100.0, 90.0), 140.0, 150.0).is_none());
    }

    #[test]
    fn reads_rules_from_svg() {
        // one bar (the overline of Ā on Dyson p. ii) and one glyph outline
        let svg = r#"<svg><defs><g id="glyph-0-1"><path d="M 1 1 C 2 2 3 3 4 4 Z"/></g></defs>
<pageSet><page>
<path fill-rule="nonzero" fill="rgb(0%, 0%, 0%)" fill-opacity="1" d="M 146.027344 554.171875 L 153.589844 554.171875 L 153.589844 554.652344 L 146.027344 554.652344 Z M 146.027344 554.171875 "/>
</page></pageSet></svg>"#;
        let pages = parse_svg_rules(svg);
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0].len(), 1);
        let r = pages[0][0];
        assert!((r.left - 219.04).abs() < 0.1 && (r.right - 230.38).abs() < 0.1);
        assert!((r.top - 831.26).abs() < 0.1);
    }

    #[test]
    fn what_stands_over_a_caption_is_the_picture() {
        // A drawing of thin black lines (no picture by its strokes), its
        // lettering over it, in it and beside it, under a formula of the
        // text; and a sentence that only begins like a caption.
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<pdf2xml producer="poppler" version="26.10.0">
<page number="1" position="absolute" top="0" left="0" height="1080" width="831">
	<fontspec id="0" size="14" family="AAAAAA+Times-Roman" color="#000000"/>
	<fontspec id="1" size="13" family="AAAAAA+Times-Roman" color="#000000"/>
<text top="58" left="166" width="574" height="12" font="0">6.5 Simple Dielectric Matter 169</text>
<text top="90" left="166" width="574" height="14" font="0">The field of the plates is found from the charge on them, and we write</text>
<text top="130" left="300" width="240" height="14" font="0">E = E0 + P, and so on to the end.</text>
<text top="196" left="431" width="19" height="14" font="0">–σ</text>
<text top="256" left="415" width="116" height="14" font="0">E = E0 d</text>
<text top="320" left="437" width="3" height="11" font="0">f</text>
<text top="344" left="166" width="564" height="13" font="1"><b>Figure 6.6:</b> A capacitor with fixed plate charge density. Plus and minus signs denote charge</text>
<text top="360" left="166" width="417" height="13" font="1">at the surface of the dielectric.</text>
<text top="420" left="166" width="574" height="14" font="0">Figure 6.6 shows that the field between the plates is weaker than the field outside them.</text>
</page>
</pdf2xml>"##;
        let mut doc = parse_xml(xml).unwrap();
        let stroke = |left: f32, right: f32, top: f32, bottom: f32| Figure { left, right, top, bottom };
        // (the plates, two walls between them, and the bar of the formula's fraction)
        let strokes = vec![vec![stroke(374.0, 531.0, 214.0, 215.0), stroke(374.0, 531.0, 312.0, 313.0), stroke(374.0, 375.0, 214.0, 313.0), stroke(530.0, 531.0, 214.0, 313.0), stroke(330.0, 380.0, 138.0, 139.0)]];
        captioned_figures(&mut doc, &strokes);
        let figures = &doc.pages[0].figures;
        assert_eq!(figures.len(), 1);
        let f = figures[0];
        // (the lettering over the upper plate and under the lower one is in it, the formula is not)
        assert!(f.top <= 196.0 && f.top > 150.0 && f.bottom >= 331.0 && f.bottom < 344.0 - crate::emit::FIGURE_ROOM, "{f:?}");
        assert!(f.left <= 374.0 && f.right >= 531.0);
        // (no picture over the sentence that begins "Figure 6.6 shows")
        let mut doc = parse_xml(&xml.replace("<b>Figure 6.6:</b> A capacitor", "Figure 6.6 shows a capacitor").replace("font=\"1\"", "font=\"0\"")).unwrap();
        captioned_figures(&mut doc, &strokes);
        assert!(doc.pages[0].figures.is_empty());
    }

    #[test]
    fn a_shape_shows_only_where_all_its_clipping_frames_do() {
        // a drawing (three strokes), and beside it a small emblem: a white
        // square in a frame of its own size, inside the emblem's small frame
        let svg = r#"<svg><defs></defs>
<clipPath id="clip-1"><path clip-rule="nonzero" d="M 300 112 L 323 112 L 323 135 L 300 135 Z"/></clipPath>
<clipPath id="clip-3"><path clip-rule="nonzero" d="M 291 263 L 450 104 L 331 -16 L 172 144 Z"/></clipPath>
<path fill="none" stroke-width="1" stroke="rgb(0%, 0%, 0%)" d="M 170 80 L 470 80"/>
<path fill="none" stroke-width="1" stroke="rgb(0%, 0%, 0%)" d="M 170 80 L 320 220"/>
<path fill="none" stroke-width="1" stroke="rgb(0%, 0%, 0%)" d="M 470 80 L 320 220"/>
<g clip-path="url(#clip-1)"><g clip-path="url(#clip-3)">
<path fill-rule="nonzero" fill="rgb(100%, 100%, 100%)" fill-opacity="1" d="M 291 263 L 450 104 L 331 -16 L 172 144 Z"/>
</g></g>
</svg>"#;
        let figures = parse_svg_figures(svg);
        assert_eq!(figures[0].len(), 1);
        let f = figures[0][0];
        // (the square counts as far as the emblem's frame, not off the page)
        assert!(f.top >= 79.0 * 1.5 - 1.0 && f.bottom <= 220.0 * 1.5 + 1.0, "{f:?}");
    }

    #[test]
    fn parses_fonts_lines_and_scripts() {
        let doc = parse_xml(XML).unwrap();
        assert_eq!(doc.fonts[2].family, "CMR10");
        assert!(doc.fonts[3].math && !doc.fonts[2].math);
        assert_eq!(doc.body_size, 15.0);

        let page = &doc.pages[0];
        assert_eq!(page.number, 12);
        assert_eq!(page.lines.len(), 2);

        let l = &page.lines[0];
        let scripts: Vec<Script> = l.spans.iter().map(|s| s.script).collect();
        assert_eq!(
            scripts,
            [Script::Normal, Script::Normal, Script::Super, Script::Sub, Script::Normal]
        );
        assert!(l.spans[4].italic);
        assert_eq!(
            line_text(&doc, l),
            "Consider a general transformation: If «x»^{«′»}_{«µ»} are the new coordinates:"
        );
        assert_eq!(line_text(&doc, &page.lines[1]), "(16)");
    }
}

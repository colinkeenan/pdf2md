//! What the reader adds to a converted book, kept when the book is
//! converted again.
//!
//! * **Notes**: `<details class="mine"> … </details>` blocks and alert
//!   boxes (`> [!NOTE]`, `> [!WARNING]` …); pdf2md never writes either.
//!   Each is put back right after the block it followed (found by that
//!   block's first words; under an equation read from a picture, by the
//!   picture), else after the nearest anchor above it, else at the end of
//!   its chapter.
//! * **Prose fixes** (the conversion got the book's words wrong):
//!   `<span class="fix" data-was="as converted">as in the book</span>`;
//!   redone in the same paragraph.
//!
//! * **Fixes of a displayed equation built from the PDF's text**: the
//!   corrected block (```` ```math ````, or between `$$` in a book written
//!   in the standard form) under a mark that holds the equation
//!   as converted, `<!-- pdf2md:fix as converted -->`. Every block of the
//!   chapter that is converted to that LaTeX again is replaced. A block
//!   that was no equation of the book (a piece torn off a formula) is
//!   taken out: `<!-- pdf2md:gone as converted -->` stands for it. An alert
//!   that begins "**Edited by Claude.**" right under the block is part of
//!   the fix and goes wherever the fix goes.
//!
//! (Corrections of equations read from pictures are kept per picture by
//! [`crate::ocr`].)
//!
//! mdBun's mark of a changed equation (`<!-- mdBun:improved … -->` or
//! `<!-- mdBun:corrected … -->` on the line under the block: who changed
//! it, whether to improve on the original or to match it, and what it was;
//! see [`crate::ocr::mdbun_mark`]) is part of a corrected block here, and
//! a note under such an equation stands under the mark. A block taken out
//! may have the mark too, on the line under its own. (Under an equation
//! read from a picture the mark is kept per picture, like the correction.)

use crate::ocr::mdbun_mark;
#[cfg(test)]
use crate::ocr::IMPROVED;
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    /// chapter file it was in (without .md), if known
    pub slug: Option<String>,
    /// first words of the block before it
    pub after: String,
    /// nearest anchor id above it
    pub anchor: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fix {
    pub slug: Option<String>,
    /// first words of its paragraph as converted (with the fix undone)
    pub paragraph: String,
    /// the converted text it replaces, and the whole span
    pub was: String,
    pub span: String,
    /// which time `was` stands in the paragraph as converted it replaces
    /// (from 0): "t₂" changed twice in one sentence, or a word that a fix
    /// before it in the paragraph makes, is put back where it was
    pub nth: usize,
}

/// A marker the reader put inside a sentence (`<sup>[✎](#mine-3)</sup>`,
/// or any `<sup class="mine">…</sup>`), pointing to a note.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    pub slug: Option<String>,
    /// first words of its paragraph
    pub paragraph: String,
    /// the text right before it in the paragraph
    pub before: String,
    pub mark: String,
}

/// A displayed equation corrected by hand (one built from the PDF's
/// text: it has no picture to be kept by).
#[derive(Debug, Clone, PartialEq)]
pub struct EqFix {
    pub slug: Option<String>,
    /// the equation's LaTeX as converted (what stands between the fences)
    pub was: String,
    /// the mark, the corrected block, and the alert that belongs to it
    pub block: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct UserData {
    pub notes: Vec<Note>,
    pub fixes: Vec<Fix>,
    pub marks: Vec<Mark>,
    pub eqs: Vec<EqFix>,
}

impl UserData {
    pub fn is_empty(&self) -> bool {
        self.notes.is_empty() && self.fixes.is_empty() && self.marks.is_empty() && self.eqs.is_empty()
    }
}

const EQ_FIX: &str = "<!-- pdf2md:fix ";
/// How the number of a problem that hangs out begins (`emit::hung`).
const HUNG_NUMBER: &str = "<b style=\"display:inline-block;width:";
/// How a displayed equation's block opens and closes, in the two forms of
/// math (see [`crate::emit::MathForm`]).
const BLOCKS: [(&str, &str); 2] = [("```math\n", "\n```"), ("$$\n", "\n$$")];
const EQ_GONE: &str = "<!-- pdf2md:gone ";
const BY_CLAUDE: &str = "\n\n> [!NOTE]\n> **Edited by Claude.**";

/// The mark of a corrected equation for its LaTeX as converted (a comment
/// cannot hold two hyphens in a row).
pub fn eq_fix_mark(was: &str) -> String {
    format!("{EQ_FIX}{} -->", was.replace("--", "-&#45;"))
}

/// The mark that stands for a block taken out.
pub fn eq_gone_mark(was: &str) -> String {
    format!("{EQ_GONE}{} -->", was.replace("--", "-&#45;"))
}

/// The corrected equations of a text: (start, end, as converted).
fn eq_fix_ranges(text: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    let mut from = 0;
    loop {
        // (the next mark of either kind; "gone": a block that was no
        // equation of the book, taken out — its mark stands alone)
        let next = [EQ_FIX, EQ_GONE].into_iter().filter_map(|m| text[from..].find(m).map(|i| (from + i, m))).min_by_key(|x| x.0);
        let Some((i, kind)) = next else { break };
        from = i + kind.len();
        if i > 0 && !text[..i].ends_with('\n') {
            continue;
        }
        let Some(close) = text[from..].find(" -->").map(|c| from + c) else { continue };
        let was = unescape(&text[from..close]);
        let mut end = close + 4;
        if kind == EQ_FIX {
            // (the corrected block, in either form of math)
            let Some((open, close)) = BLOCKS.into_iter().find(|(open, _)| text[end..].strip_prefix("\n\n").is_some_and(|t| t.starts_with(open))) else { continue };
            let body = end + 2 + open.len();
            let Some(e) = text[body..].find(close).map(|e| body + e + close.len()) else { continue };
            end = e;
        }
        // (mdBun's mark of the change, on the line under the block or
        // under the mark of a block taken out: part of the fix)
        if let Some(m) = text[end..].strip_prefix('\n').and_then(mdbun_mark) {
            end += 1 + m.len();
        }
        if text[end..].starts_with(BY_CLAUDE) {
            end += 2;
            for line in text[end..].split_inclusive('\n') {
                if !line.starts_with('>') {
                    break;
                }
                end += line.len();
            }
            end = text[..end].trim_end().len();
        }
        out.push((i, end, was));
        from = end;
    }
    out
}

/// Byte ranges of the reader's markers in a text.
fn mark_ranges(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for open in ["<sup>[✎](", "<sup class=\"mine\">"] {
        let mut from = 0;
        while let Some(i) = text[from..].find(open).map(|i| from + i) {
            let Some(end) = text[i..].find("</sup>").map(|e| i + e + 6) else { break };
            out.push((i, end));
            from = end;
        }
    }
    out.sort();
    out
}

fn without_marks(t: &str) -> String {
    let mut out = String::new();
    let mut last = 0;
    for (a, b) in mark_ranges(t) {
        out.push_str(&t[last..a]);
        last = b;
    }
    out.push_str(&t[last..]);
    out
}

/// The first words of a block of Markdown, without markup: what finds the
/// block again in a new conversion.
pub fn fingerprint(block: &str) -> String {
    // (a problem's number that hangs out to the left of its text is
    // written as a piece of HTML right before the text's first word,
    // "<b …>1.33</b>In the main text" — see `emit::hung`; as converted it
    // is a word of its own, "**1.33** In the main text", and the fixes are
    // put back into the text as converted: without this a fix in a
    // problem's first paragraph lost its place at the next conversion)
    let hung = block.find(HUNG_NUMBER).and_then(|a| block[a..].find("</b>").map(|b| a + b + 4));
    let spaced;
    let block = match hung {
        Some(end) => {
            spaced = format!("{} {}", &block[..end], &block[end..]);
            spaced.as_str()
        }
        None => block,
    };
    let mut t = String::new();
    let mut rest = block;
    // drop tags, comments, link targets
    while let Some(i) = rest.find(['<', ']']) {
        t.push_str(&rest[..i]);
        let c = rest.as_bytes()[i];
        rest = &rest[i + 1..];
        if c == b'<' {
            rest = rest.find('>').map_or("", |j| &rest[j + 1..]);
        } else if rest.starts_with('(') {
            rest = rest.find(')').map_or("", |j| &rest[j + 1..]);
        }
    }
    t.push_str(rest);
    let words: Vec<String> = t
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .take(16)
        .map(str::to_lowercase)
        .collect();
    words.join(" ")
}

fn unescape(t: &str) -> String {
    // (a character by its number, "&#36;" for "$": so a formula in the
    // converted text can be kept in an attribute without a reader of
    // Markdown taking it for one)
    let mut out = String::with_capacity(t.len());
    let mut rest = t;
    while let Some(i) = rest.find("&#") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 2..];
        let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
        match (digits.parse::<u32>().ok().and_then(char::from_u32), after[digits.len()..].starts_with(';')) {
            (Some(c), true) if !digits.is_empty() => {
                out.push(c);
                rest = &after[digits.len() + 1..];
            }
            _ => {
                out.push_str("&#");
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out.replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

/// Byte ranges of the reader's notes in a file: <details class="mine">
/// blocks (nested <details> counted) and alert boxes.
fn note_ranges(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = text[from..].find("<details class=\"mine\"").map(|i| from + i) {
        let mut depth = 0;
        let mut k = i;
        let mut end = text.len();
        while k < text.len() {
            let open = text[k..].find("<details").map(|x| k + x);
            let close = text[k..].find("</details>").map(|x| k + x);
            match (open, close) {
                (Some(o), Some(c)) if o < c => {
                    depth += 1;
                    k = o + 8;
                }
                (_, Some(c)) => {
                    depth -= 1;
                    k = c + 10;
                    if depth == 0 {
                        end = k;
                        break;
                    }
                }
                _ => break,
            }
        }
        out.push((i, end));
        from = end;
    }
    // alert boxes: a run of "> " lines starting with "> [!"
    let mut pos = 0;
    let mut lines = text.split_inclusive('\n').peekable();
    while let Some(line) = lines.next() {
        let start = pos;
        pos += line.len();
        if line.starts_with("> [!") && !out.iter().any(|&(a, b)| start >= a && start < b) {
            while let Some(next) = lines.peek() {
                if next.starts_with('>') {
                    pos += next.len();
                    lines.next();
                } else {
                    break;
                }
            }
            out.push((start, pos));
        }
    }
    out.sort();
    out
}

/// The reader's notes and prose fixes in one Markdown file. `slug_at`
/// names the chapter at a byte position (book.md holds them all).
/// What `Note::after` begins with for a note under a displayed equation
/// read from a picture (no block's first words read like this), before
/// the picture's key.
const EQUATION: &str = "pdf2md:eq ";

/// The picture of the displayed equation that ends this text: its
/// ```` ```math ```` block under its mark (`<!-- pdf2md:eq KEY -->`), or
/// the mark alone (a note that came to stand between the two).
fn equation_above(before: &str) -> Option<&str> {
    let before = before.trim_end();
    // (mdBun's mark of a change stands under the block)
    let last = before.rfind('\n').map_or(0, |i| i + 1);
    let before = if mdbun_mark(&before[last..]).is_some_and(|m| last + m.len() == before.len()) { before[..last].trim_end() } else { before };
    fn mark(t: &str) -> Option<&str> {
        t.trim_end().rsplit('\n').next()?.strip_prefix("<!-- pdf2md:eq ")?.strip_suffix(" -->")
    }
    if let Some(k) = mark(before) {
        return Some(k);
    }
    let start = before.rfind("\n\n")?;
    (before[start + 2..].starts_with("```math") && before.ends_with("```")).then(|| mark(&before[..start]))?
}

/// What `Note::after` begins with for a note under a table that carries
/// a key, before the key.
const TABLE: &str = "pdf2md:table ";

/// The words of the box that shows a table's picture under it.
const TABLE_PICTURE: &str = "<summary>The table as printed</summary>";

/// The key of the table that ends this text: a table under its mark
/// (`<!-- pdf2md:table KEY -->`), with the box of its picture if it has
/// one. (By its first words the note was looked for behind "The table as
/// printed", which is the title of the box of the chapter's first table
/// with a picture: it came back inside that box, above the picture.)
fn table_above(before: &str) -> Option<&str> {
    const MARK: &str = "<!-- pdf2md:table ";
    let mut before = before.trim_end();
    if let Some(t) = before.strip_suffix("</details>") {
        let open = t.rfind("<details")?;
        if !t[open..].contains(TABLE_PICTURE) {
            return None;
        }
        before = t[..open].trim_end();
    }
    // (mdBun's mark of a table changed as a whole stands under it)
    let last = before.rfind('\n').map_or(0, |i| i + 1);
    if mdbun_mark(&before[last..]).is_some_and(|m| last + m.len() == before.len()) {
        before = before[..last].trim_end();
    }
    let table = before.strip_suffix("</table>")?;
    let at = table.rfind(MARK)?;
    let k = table[at + MARK.len()..].get(..16)?;
    (k.chars().all(|c| c.is_ascii_hexdigit()) && !table[at..].contains("</table>")).then_some(k)
}

/// Where a note under the table of this key stands: behind the table,
/// and behind the box of its picture if it has one.
fn under_table(text: &str, k: &str) -> Option<usize> {
    let i = text.find(&format!("<!-- pdf2md:table {k} -->"))?;
    let mut end = i + text[i..].find("</table>")? + 8;
    // (behind mdBun's mark of a table changed as a whole)
    if let Some(m) = text[end..].strip_prefix('\n').and_then(mdbun_mark) {
        end += 1 + m.len();
    }
    let rest = &text[end..];
    let lead = rest.len() - rest.trim_start().len();
    let boxed = rest[lead..].starts_with("<details").then(|| rest[lead..].find("</details>")).flatten().filter(|c| rest[lead..lead + c].contains(TABLE_PICTURE));
    Some(boxed.map_or(end, |c| end + lead + c + 10))
}

/// What `Note::after` begins with for a note under program code read
/// from a picture, before the picture's key.
const CODE: &str = "pdf2md:code ";

/// The picture of the program code that ends this text: its fenced block
/// under its mark (`<!-- pdf2md:code KEY -->`).
fn code_above(before: &str) -> Option<&str> {
    use crate::ocr::CODE_MARK;
    let before = before.trim_end();
    let at = before.rfind(CODE_MARK)?;
    let (k, rest) = before[at + CODE_MARK.len()..].split_once(" -->\n")?;
    let inner = rest.trim_start_matches('\n').strip_prefix("```\n")?.strip_suffix("```")?;
    // (the block that ends here is that mark's own: no fence between)
    (inner.is_empty() || (inner.ends_with('\n') && !inner.contains("\n```") && !inner.starts_with("```"))).then_some(k)
}

fn collect_file(text: &str, slug_at: &dyn Fn(usize) -> Option<String>) -> UserData {
    // What stands in a bulleted item is set in two spaces under its
    // bullet: read as if it stood at the margin (a note there, a
    // corrected equation), so it is found, and kept without the indent —
    // it is set in again with its item when the book is written.
    let mut margin = String::with_capacity(text.len());
    // (where each such line begins in the text read, and how much was
    // taken out before it: to name the chapter a place is in)
    let mut taken: Vec<(usize, usize)> = Vec::new();
    for l in text.split_inclusive('\n') {
        match l.strip_prefix("  ").filter(|r| !r.starts_with(' ')) {
            Some(r) => {
                taken.push((margin.len(), 2 * (taken.len() + 1)));
                margin.push_str(r);
            }
            None => margin.push_str(l),
        }
    }
    let slug_of = slug_at;
    let slug_at = &|p: usize| slug_of(p + taken.iter().rev().find(|(at, _)| *at <= p).map_or(0, |(_, n)| *n));
    let text = margin.as_str();
    let mut data = UserData::default();
    let eqs = eq_fix_ranges(text);
    for (a, b, was) in &eqs {
        data.eqs.push(EqFix { slug: slug_at(*a), was: was.clone(), block: text[*a..*b].to_string() });
    }
    // (the alert of a corrected equation is part of its fix, no note)
    let notes: Vec<(usize, usize)> = note_ranges(text).into_iter().filter(|&(a, _)| !eqs.iter().any(|(x, y, _)| a >= *x && a < *y)).collect();
    let inside = |p: usize| notes.iter().any(|&(a, b)| p >= a && p < b);
    for &(a, b) in &notes {
        // the block before it (skipping other notes)
        let mut end = a;
        let mut after = String::new();
        while end > 0 {
            let before = text[..end].trim_end();
            let start = before.rfind("\n\n").map_or(0, |i| i + 2);
            if inside(start) {
                end = start;
                continue;
            }
            // (under a displayed equation read from a picture: kept by the
            // picture, for the equation's LaTeX may be corrected since)
            if let Some(k) = equation_above(before) {
                after = format!("{EQUATION}{k}");
                break;
            }
            // (under program code read from a picture: kept by the picture too)
            if let Some(k) = code_above(before) {
                after = format!("{CODE}{k}");
                break;
            }
            // (under a table that carries a key: kept by the key)
            if let Some(k) = table_above(before) {
                after = format!("{TABLE}{k}");
                break;
            }
            // (as converted: fixes undone, so it is found with or without them)
            after = fingerprint(&undo_fixes(&before[start..]));
            if !after.is_empty() {
                break;
            }
            end = start;
        }
        let anchor = text[..a]
            .match_indices("id=\"")
            .filter(|(i, _)| !inside(*i))
            .last()
            .and_then(|(i, _)| text[i + 4..].split('"').next().map(str::to_string));
        data.notes.push(Note { slug: slug_at(a), after, anchor, text: text[a..b].trim_end().to_string() });
    }
    // prose fixes
    let mut from = 0;
    while let Some(i) = text[from..].find("<span class=\"fix\" data-was=\"").map(|i| from + i) {
        let Some(close) = text[i..].find("</span>").map(|c| i + c + 7) else { break };
        from = close;
        // (a fix in a cell of a table that carries a key is kept with its
        // cell, by table, row and column — see `ocr::marked_tables`; taken
        // for a fix of running text as well, it was looked for in a cell
        // that has it already, not found, and written a second time among
        // the notes that lost their place. The rows of a table's title
        // and of its note are no cells: a fix there is one of the text.)
        let before = &text[..i];
        let in_cell = before.rfind("<!-- pdf2md:table ").is_some_and(|t| !before[t..].contains("</table>") && before[t..].rfind("<tr").is_some_and(|r| before[t + r..].starts_with("<tr>")));
        if inside(i) || in_cell {
            continue;
        }
        let span = &text[i..close];
        let was = unescape(span[28..].split('"').next().unwrap_or(""));
        // its paragraph, as converted (all fixes undone)
        let p0 = text[..i].rfind("\n\n").map_or(0, |k| k + 2);
        let p1 = text[i..].find("\n\n").map_or(text.len(), |k| i + k);
        let para = undo_fixes(&text[p0..p1]);
        let head = undo_fixes(&text[p0..i]).len();
        let nth = occurrences(&para, &was).iter().filter(|&&k| k < head).count();
        data.fixes.push(Fix { slug: slug_at(i), paragraph: fingerprint(&para), was, span: span.to_string(), nth });
    }
    // markers inside sentences
    for (a, b) in mark_ranges(text) {
        if inside(a) {
            continue;
        }
        let p0 = text[..a].rfind("\n\n").map_or(0, |k| k + 2);
        let p1 = text[b..].find("\n\n").map_or(text.len(), |k| b + k);
        // the text right before it (other markers left out), up to 40 bytes
        let before = without_marks(&text[p0..a]);
        let mut cut = before.len().saturating_sub(40);
        while !before.is_char_boundary(cut) {
            cut += 1;
        }
        data.marks.push(Mark {
            slug: slug_at(a),
            paragraph: fingerprint(&undo_fixes(&text[p0..p1])),
            before: before[cut..].to_string(),
            mark: text[a..b].to_string(),
        });
    }
    data
}

fn undo_fixes(t: &str) -> String {
    let mut out = String::new();
    let mut rest = t;
    while let Some(i) = rest.find("<span class=\"fix\" data-was=\"") {
        out.push_str(&rest[..i]);
        let span = &rest[i..];
        let was = unescape(span[28..].split('"').next().unwrap_or(""));
        out.push_str(&was);
        rest = span.find("</span>").map_or("", |c| &span[c + 7..]);
    }
    out.push_str(rest);
    out
}

/// Where the chapters begin in the text of book.md, each with its file's
/// name: they start with `<a id="slug"></a>`; their title follows, under
/// the bar and marker of the page they open on.
// (not an anchor inside a chapter of a course, "28-recitation-3--eq-3.7":
// the last equation of a chapter has the next chapter's heading within
// a few lines of it, and its correction did not reach book.md)
fn chapter_starts(text: &str) -> Vec<(usize, String)> {
    text.match_indices("<a id=\"")
        .filter_map(|(i, _)| {
            let id = text[i + 7..].split('"').next()?;
            let line_end = text[i..].find('\n').map_or(text.len(), |k| i + k);
            (text[i..line_end].trim() == format!("<a id=\"{id}\"></a>") && text[line_end..].lines().filter(|l| !l.trim().is_empty()).take(8).any(|l| l.starts_with("# ")) && id.chars().next().is_some_and(|c| c.is_ascii_digit()) && !id.contains("--"))
                .then(|| (i, id.to_string()))
        })
        .collect()
}

/// The record of what a conversion put into each file of the book folder
/// (`.pdf2md-kept`: a file's name, a tab, and "@" with the file's date
/// then, in seconds; after it a line of the same kind for each note, fix,
/// marker and corrected equation that file was written with: its kind and
/// a print of it). A book has each of them twice, in its chapter's file
/// and in book.md, and the reader works in one of the two: what the
/// record has for a file and the file, changed since, has no more, the
/// reader took away there (a note read and deleted, a fix undone, a
/// note's words changed), and it is not brought back from the other file.
const KEPT: &str = ".pdf2md-kept";

fn print_of(kind: char, parts: &[&str]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in parts.iter().flat_map(|p| p.bytes().chain([0])) {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    format!("{kind}{h:016x}")
}

fn note_print(n: &Note) -> String {
    print_of('n', &[&link_free(&n.text)])
}

fn fix_print(f: &Fix) -> String {
    print_of('f', &[&f.paragraph, &link_free(&f.span)])
}

/// A note's or a fix's text with each link into the book reduced to the
/// id it leads to. The same link is written in more than one way — to
/// "#eq-1.5" within its chapter's file or with the file's name before it,
/// and in book.md always without ("#03-waves--eq-1.5" where two chapters
/// use the id; a chapter's file as a whole is "#03-waves" there) — and a
/// note is the same note in each of them: by this text it is told whether
/// two are one, and its print is made of it.
fn link_free(text: &str) -> String {
    if !text.contains("](") && !text.contains("href=\"") {
        return text.to_string();
    }
    crate::emit::retarget(text, |t| {
        let (file, id) = t.split_once('#').map_or((t, None), |(f, g)| (f, Some(g)));
        if file.is_empty() {
            return id.and_then(|id| id.split_once("--")).map(|(_, id)| format!("#{id}"));
        }
        let name = file.strip_suffix(".md").filter(|n| !n.contains(['/', ':']))?;
        Some(format!("#{}", id.unwrap_or(name)))
    })
}

fn same_text(a: &str, b: &str) -> bool {
    a == b || link_free(a) == link_free(b)
}

/// What was read from book.md, with its links as they are in the
/// chapters' files (see [`crate::emit::Joined`], which this undoes): a
/// link to another chapter names that chapter's file, so a note or a fix
/// made in book.md has links that work in its chapter's file too. `text`:
/// book.md, `starts`: where its chapters begin.
fn out_of_book(data: &mut UserData, text: &str, starts: &[(usize, String)]) {
    let chapter = |pos: usize| starts.iter().rposition(|(i, _)| *i <= pos);
    // (the chapters an id is in: one that the reader's notes use, "mine-3",
    // may be in several)
    let mut ids: std::collections::HashMap<&str, Vec<usize>> = std::collections::HashMap::new();
    for (a, b) in crate::emit::scan(text, "id=\"", '"') {
        if let Some(c) = chapter(a) {
            ids.entry(&text[a..b]).or_default().push(c);
        }
    }
    let file = |name: &str| starts.iter().position(|(_, s)| s == name);
    let target = |own: usize, t: &str| {
        let x = t.strip_prefix('#')?;
        if file(x).is_some() {
            return Some(format!("{x}.md"));
        }
        let (c, id) = match x.split_once("--").and_then(|(s, id)| Some((file(s)?, id))) {
            Some(named) => named,
            None => {
                let c = ids.get(x)?;
                (if c.contains(&own) { own } else { c[0] }, x)
            }
        };
        Some(if c == own { format!("#{id}") } else { format!("{}.md#{id}", starts[c].1) })
    };
    for n in data.notes.iter_mut() {
        if let Some(own) = n.slug.as_deref().and_then(file) {
            n.text = crate::emit::retarget(&n.text, |t| target(own, t));
        }
    }
    for f in data.fixes.iter_mut() {
        if let Some(own) = f.slug.as_deref().and_then(file) {
            f.was = crate::emit::retarget(&f.was, |t| target(own, t));
            f.span = crate::emit::retarget(&f.span, |t| target(own, t));
        }
    }
}

fn mark_print(m: &Mark) -> String {
    print_of('m', &[&m.paragraph, &m.mark])
}

fn eq_print(e: &EqFix) -> String {
    print_of('e', &[e.slug.as_deref().unwrap_or(""), &e.was, &e.block])
}

fn prints(data: &UserData) -> Vec<String> {
    let mut out: Vec<String> = data.notes.iter().map(note_print).collect();
    out.extend(data.fixes.iter().map(fix_print));
    out.extend(data.marks.iter().map(mark_print));
    out.extend(data.eqs.iter().map(eq_print));
    out
}

/// One of `list`'s entries equal to `p` is taken out of it, if it has one.
fn take(list: &mut Vec<String>, p: &str) -> bool {
    list.iter().position(|q| q == p).map(|i| list.swap_remove(i)).is_some()
}

/// The first line of a page that was added to a book's folder by hand
/// (lecture notes written for a course that has none). pdf2md never
/// writes such a file, and all it holds is its writer's: its alert boxes
/// are its text, not notes to carry from one conversion to the next. A
/// course lists the page in its contents and takes it into book.md (see
/// `course::write_course`).
pub const ADDED: &str = "<!-- pdf2md:added -->";

/// Whether a file's text is a page added by hand (see [`ADDED`]).
pub fn is_added(text: &str) -> bool {
    text.trim_start().starts_with(ADDED)
}

/// What book.md has in its copy of a page added by hand (`slug`, `text`)
/// is that page's own text: it is taken out of `data`, so that it is not
/// put into the copy a second time. What the reader wrote into book.md's
/// copy alone stays, and is put there again.
pub fn forget_added(data: &mut UserData, slug: &str, text: &str) {
    let own = collect_file(text, &|_| Some(slug.to_string()));
    let here = |s: &Option<String>| s.as_deref() == Some(slug);
    data.notes.retain(|n| !(here(&n.slug) && own.notes.iter().any(|o| same_text(&o.text, &n.text))));
    data.fixes.retain(|f| !(here(&f.slug) && own.fixes.iter().any(|o| same_text(&o.span, &f.span))));
    data.marks.retain(|m| !(here(&m.slug) && own.marks.iter().any(|o| o.mark == m.mark)));
    data.eqs.retain(|e| !(here(&e.slug) && own.eqs.iter().any(|o| o.was == e.was)));
}

/// The Markdown files of a book folder, each with its name (without .md),
/// what the reader added to it, and whether it is a page added by hand
/// (see [`ADDED`]): the chapter files first, book.md last.
fn files_data(dir: &Path) -> Vec<(String, std::path::PathBuf, UserData, bool)> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<_> = entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "md")).collect();
    files.sort_by_key(|p| p.file_name().is_some_and(|n| n == "book.md"));
    let mut out = Vec::new();
    for p in files {
        let Ok(text) = std::fs::read_to_string(&p) else { continue };
        let name = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let data = if name == "book" {
            let starts = chapter_starts(&text);
            let mut data = collect_file(&text, &|pos| starts.iter().rev().find(|(i, _)| *i <= pos).map(|(_, s)| s.clone()));
            out_of_book(&mut data, &text, &starts);
            data
        } else if name == "check-equations" {
            continue;
        } else {
            collect_file(&text, &|_| Some(name.clone()))
        };
        out.push((name, p, data, is_added(&text)));
    }
    out
}

/// A file's date, in seconds.
fn date_of(path: &Path) -> Option<u64> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()?.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs())
}

/// Write the record of what the book's files hold now (see [`KEPT`]):
/// called when a conversion has written them. A conversion that changes
/// no file leaves the record as it is too.
pub fn record(dir: &Path) {
    record_as_of(dir, 0);
}

/// (`later`: seconds added to each file's date, for tests.)
fn record_as_of(dir: &Path, later: i64) {
    let mut s = String::new();
    for (name, path, data, _) in files_data(dir) {
        let prints = prints(&data);
        if let Some(date) = date_of(&path).filter(|_| !prints.is_empty()) {
            s.push_str(&format!("{name}\t@{}\n", date.saturating_add_signed(later)));
            for p in prints {
                s.push_str(&format!("{name}\t{p}\n"));
            }
        }
    }
    let path = dir.join(KEPT);
    if s.is_empty() {
        let _ = std::fs::remove_file(path);
    } else {
        let _ = crate::emit::write_changed(&path, s);
    }
}

/// What the last conversion wrote and a file has no more: the prints of
/// what the reader took away in it. Only a file changed after it was
/// recorded counts: an older copy of the folder put back over the files
/// lacks the notes too, and nobody deleted them.
fn taken_away(dir: &Path, name: &str, path: &Path, data: &UserData) -> Vec<String> {
    let Ok(record) = std::fs::read_to_string(dir.join(KEPT)) else { return Vec::new() };
    let of_file = || record.lines().filter_map(|l| l.split_once('\t')).filter(|(n, _)| *n == name).map(|(_, p)| p);
    let Some(then) = of_file().find_map(|p| p.strip_prefix('@')).and_then(|t| t.parse::<u64>().ok()) else { return Vec::new() };
    if date_of(path).is_none_or(|now| now <= then) {
        return Vec::new();
    }
    let mut now = prints(data);
    of_file().filter(|p| !p.starts_with('@') && !take(&mut now, p)).map(str::to_string).collect()
}

/// A note that is to stand at `at` in a chapter's text (the end of a
/// block there), as it would be found had the reader written it there:
/// with the block it follows and the anchor above it, by which it is put
/// in when the book is written (see [`apply`]). `slug`: the chapter's file.
pub(crate) fn note_at(text: &str, at: usize, slug: &str, note: &str) -> Note {
    let probe = format!("{}\n\n{}{}", &text[..at], note.trim_end(), &text[at..]);
    let found = collect_file(&probe, &|_| Some(slug.to_string())).notes.into_iter().find(|n| n.text == note.trim_end());
    found.unwrap_or(Note { slug: Some(slug.to_string()), after: String::new(), anchor: None, text: note.trim_end().to_string() })
}

/// Notes and fixes in a converted book's folder (chapter files and
/// book.md; the same note found in both counts once, and one the reader
/// took away in either is gone, see [`KEPT`]).
pub fn collect(dir: &Path) -> UserData {
    let mut all = UserData::default();
    let files = files_data(dir);
    // (what the reader took away in a chapter's file, and in book.md)
    let mut gone: Vec<String> = files.iter().filter(|(name, ..)| name != "book").flat_map(|(name, p, data, _)| taken_away(dir, name, p, data)).collect();
    let mut gone_in_book: Vec<String> = files.iter().filter(|(name, ..)| name == "book").flat_map(|(name, p, data, _)| taken_away(dir, name, p, data)).collect();
    for (name, _, data, added) in files {
        // (a page added by hand: what it holds is its text. What was taken
        // away in it since is in `gone`, so that book.md's copy does not
        // bring it back.)
        if added {
            continue;
        }
        if name == "book" {
            // (taken away in book.md: not kept for standing in its chapter's
            // file still)
            all.fixes.retain(|f| !take(&mut gone_in_book, &fix_print(f)));
            all.marks.retain(|m| !take(&mut gone_in_book, &mark_print(m)));
            all.eqs.retain(|e| !take(&mut gone_in_book, &eq_print(e)));
            // (a note of book.md that a chapter's file has too is that note,
            // one for one: two notes of the same words are two notes. Those
            // at the same place first: the same words may stand under
            // several equations.)
            let chapters = all.notes.len();
            let mut taken = vec![false; chapters];
            let mut alone = Vec::new();
            for n in data.notes {
                match (0..chapters).find(|&i| !taken[i] && same_text(&all.notes[i].text, &n.text) && all.notes[i].after == n.after) {
                    Some(i) => taken[i] = true,
                    None => alone.push(n),
                }
            }
            for n in alone {
                match (0..chapters).find(|&i| !taken[i] && same_text(&all.notes[i].text, &n.text)) {
                    Some(i) => taken[i] = true,
                    // (in book.md alone: new there, or deleted in its
                    // chapter's file)
                    None if take(&mut gone, &note_print(&n)) => {}
                    None => all.notes.push(n),
                }
            }
            // (in a chapter's file alone, and deleted in book.md)
            for i in (0..chapters).rev() {
                if !taken[i] && take(&mut gone_in_book, &note_print(&all.notes[i])) {
                    all.notes.remove(i);
                }
            }
        } else {
            all.notes.extend(data.notes);
        }
        let book = name == "book";
        // (a fix of book.md that a chapter's file has too is that fix, one
        // for one, as with notes: the same fix in two paragraphs of the
        // same words is two fixes — a stray word taken out of a line of
        // its own, four times in one chapter of the solutions manual.
        // Chapters' files are read before book.md.)
        let mut matched = vec![false; all.fixes.len()];
        for f in data.fixes {
            if book && take(&mut gone, &fix_print(&f)) {
                continue;
            }
            let twin = (0..matched.len()).find(|&i| !matched[i] && same_text(&all.fixes[i].span, &f.span) && all.fixes[i].paragraph == f.paragraph);
            match twin {
                Some(i) if book => matched[i] = true,
                _ => all.fixes.push(f),
            }
        }
        for m in data.marks {
            if !(book && take(&mut gone, &mark_print(&m))) && !all.marks.iter().any(|n| n.mark == m.mark && n.paragraph == m.paragraph) {
                all.marks.push(m);
            }
        }
        for e in data.eqs {
            if !(book && take(&mut gone, &eq_print(&e))) && !all.eqs.iter().any(|g| g.slug == e.slug && g.was == e.was) {
                all.eqs.push(e);
            }
        }
    }
    all
}

/// The chapter files are named differently than when the notes were made
/// (the number in front changed, or prefaces became part of the front
/// matter): each note, fix and marker moves to the file that now has its
/// chapter's name, or else to the file that holds its paragraph. `files`:
/// name (without .md) and text of each chapter file as it is written now.
pub fn follow_renames(data: &mut UserData, files: &[(&str, &str)]) {
    let name = |slug: &str| slug.split_once('-').map_or(slug, |(_, n)| n).to_string();
    let prints: Vec<std::collections::HashSet<String>> =
        files.iter().map(|(_, text)| text.split("\n\n").map(fingerprint).filter(|f| !f.is_empty()).collect()).collect();
    let moved = |slug: &mut Option<String>, paragraph: &str| {
        let Some(old) = slug.as_deref() else { return };
        if files.iter().any(|(s, _)| *s == old) {
            return;
        }
        let by_name = files.iter().find(|(s, _)| name(s) == name(old)).map(|(s, _)| s.to_string());
        let by_text = || prints.iter().position(|p| !paragraph.is_empty() && p.contains(paragraph)).map(|i| files[i].0.to_string());
        if let Some(new) = by_name.or_else(by_text) {
            *slug = Some(new);
        }
    };
    for n in data.notes.iter_mut() {
        moved(&mut n.slug, &n.after);
    }
    for f in data.fixes.iter_mut() {
        moved(&mut f.slug, &f.paragraph);
    }
    for m in data.marks.iter_mut() {
        moved(&mut m.slug, &m.paragraph);
    }
    for e in data.eqs.iter_mut() {
        moved(&mut e.slug, "");
    }
}

/// Put notes and fixes into a newly written Markdown file (`slug`: the
/// chapter file it is; None for book.md). Returns the notes that found no
/// place (for the end of their chapter).
///
/// In book.md each chapter's notes and fixes go into that chapter's part
/// of the text: a sentence or an equation that two chapters share (a
/// summary repeats it) is corrected where the reader corrected it, not in
/// the first chapter that has it, nor in both. (Read again from book.md
/// it would be taken for a correction of the other chapter too.)
pub fn apply(text: &mut String, data: &UserData, slug: Option<&str>) -> Vec<Note> {
    if slug.is_some() {
        return apply_in(text, data, slug, false);
    }
    let starts = chapter_starts(text);
    if starts.is_empty() {
        return apply_in(text, data, None, true);
    }
    let mut lost = Vec::new();
    let mut out = String::with_capacity(text.len() + text.len() / 8);
    out.push_str(&text[..starts[0].0]);
    for (k, (from, name)) in starts.iter().enumerate() {
        let to = starts.get(k + 1).map_or(text.len(), |s| s.0);
        let mut part = text[*from..to].to_string();
        lost.extend(apply_in(&mut part, data, Some(name), true));
        out.push_str(&part);
    }
    // (what belongs to no chapter of the book as it is now: wherever it fits)
    let known = |s: &Option<String>| s.as_ref().is_some_and(|s| starts.iter().any(|(_, name)| name == s));
    let rest = UserData {
        notes: data.notes.iter().filter(|n| !known(&n.slug)).cloned().collect(),
        fixes: data.fixes.iter().filter(|f| !known(&f.slug)).cloned().collect(),
        marks: data.marks.iter().filter(|m| !known(&m.slug)).cloned().collect(),
        eqs: data.eqs.iter().filter(|e| !known(&e.slug)).cloned().collect(),
    };
    if !rest.is_empty() {
        lost.extend(apply_in(&mut out, &rest, None, true));
    }
    *text = out;
    lost
}

/// (`book`: the text is book.md's, or a part of it.)
/// Each place where the words a fix replaced stand in a paragraph: in its
/// text, not within a tag (the "1964" of `<a id="ref-feynman-hibbs-1964">`,
/// the words an earlier fix keeps in its `data-was`) or a link's address
/// (`](15-bibliography.md#ref-zee-2010)`).
fn occurrences(block: &str, was: &str) -> Vec<usize> {
    if was.is_empty() {
        return vec![0];
    }
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(k) = block[from..].find(was).map(|k| from + k) {
        let before = &block[..k];
        let in_tag = before.rfind('<').map(|i| &before[i..]).is_some_and(|t| {
            // (a tag with attributes, "<a id=…": not the "<" of a formula)
            let name = t[1..].trim_start_matches(|c: char| c.is_ascii_alphanumeric());
            !t.contains('>') && t.contains("=\"") && name.len() < t.len() - 1 && name.starts_with(' ')
        });
        let in_address = before.rfind("](").map(|i| &before[i..]).is_some_and(|t| !t.contains(')') && !t.contains(char::is_whitespace));
        if !in_tag && !in_address {
            out.push(k);
        }
        from = k + was.len();
    }
    out
}

/// Where the text of `block` as converted (its fixes undone) from `at`, of
/// `len` bytes, stands in `block`, if wholly outside the fixes put back.
fn outside_fixes(block: &str, at: usize, len: usize) -> Option<usize> {
    const OPEN: &str = "<span class=\"fix\" data-was=\"";
    let (mut plain, mut real) = (0usize, 0usize); // where we are: in the text undone, in the block
    let mut rest = block;
    loop {
        let next = rest.find(OPEN);
        let run = next.unwrap_or(rest.len());
        if at >= plain && at + len <= plain + run {
            return Some(real + at - plain);
        }
        let i = next?;
        let span = &rest[i..];
        let was = unescape(span[OPEN.len()..].split('"').next().unwrap_or(""));
        let end = span.find("</span>").map_or(span.len(), |c| c + 7);
        plain += run + was.len();
        real += i + end;
        rest = &span[end..];
        if at < plain {
            return None;
        }
    }
}

fn apply_in(text: &mut String, data: &UserData, slug: Option<&str>, book: bool) -> Vec<Note> {
    let ours = |s: &Option<String>| slug.is_none() || s.as_deref() == slug;
    let mut lost = Vec::new();
    // fixes: in the paragraph with the same first words
    for f in data.fixes.iter().filter(|f| ours(&f.slug)) {
        let mut pos = 0;
        let mut placed = false;
        for block in text.clone().split("\n\n") {
            // (the paragraph as converted: a fix put back before this one,
            // near the paragraph's start, changes its first words)
            let undone = undo_fixes(block);
            if fingerprint(&undone) == f.paragraph {
                // (the time it stood there, as converted, and not inside a
                // fix put back before it; else, a paragraph converted
                // otherwise now, the first time it stands outside them)
                let times = occurrences(&undone, &f.was);
                let here = times.get(f.nth).and_then(|&k| outside_fixes(block, k, f.was.len()));
                let first = || times.iter().find_map(|&k| outside_fixes(block, k, f.was.len()));
                if let Some(k) = here.or_else(first) {
                    let at = pos + k;
                    text.replace_range(at..at + f.was.len(), &f.span);
                    placed = true;
                    break;
                }
                // (a paragraph of the same first words whose words are
                // fixed already: the fix is of the next such paragraph)
            }
            pos += block.len() + 2;
        }
        // (a paragraph that is converted differently now, at its head or
        // where the fix stood: the fix is kept with the notes that lost
        // their place, not dropped without a word)
        if !placed && !book {
            lost.push(Note { slug: f.slug.clone(), after: String::new(), anchor: None, text: f.span.clone() });
        }
    }
    // corrected equations: every block converted to that LaTeX again
    // (one whose equation is converted differently now is kept with the
    // notes that lost their place)
    for e in data.eqs.iter().filter(|e| ours(&e.slug)) {
        // (the equation as converted, in the form of math the corrected
        // block is written in: a block of the other form is none of its
        // kind. A block taken out has no form: it is looked for in both.)
        let under = e.block.find(" -->").map_or("", |c| &e.block[c + 4..]);
        let form = BLOCKS.into_iter().find(|(open, _)| under.strip_prefix("\n\n").is_some_and(|t| t.starts_with(open)));
        let mut found = text.contains(&e.block);
        // (a text whose bulleted items are written already, a course's,
        // has the block of an item two spaces in: there it is looked for
        // so, and the corrected block is set in like it)
        let set_in = |t: &str| t.split('\n').map(|l| if l.is_empty() { String::new() } else { format!("  {l}") }).collect::<Vec<_>>().join("\n");
        for (open, close) in BLOCKS.into_iter().filter(|f| form.is_none_or(|g| g == *f)) {
            let at_margin = format!("{open}{}{close}", e.was);
            for (needle, block) in [(at_margin.clone(), e.block.clone()), (set_in(&at_margin), set_in(&e.block))] {
                let mut from = 0;
                while let Some(i) = text[from..].find(&needle).map(|i| from + i) {
                    // (not the corrected block of a fix put back before this
                    // one: such a block stands under a mark, which may be of
                    // several lines)
                    let fixed = text[..i].strip_suffix(" -->\n\n").and_then(|t| t.rfind("<!-- ").map(|k| &t[k..])).is_some_and(|m| m.starts_with(EQ_FIX));
                    let fresh = (i == 0 || text[..i].ends_with("\n\n")) && !fixed && text[i + needle.len()..].chars().next().is_none_or(|c| c == '\n');
                    if fresh {
                        text.replace_range(i..i + needle.len(), &block);
                        from = i + block.len();
                        found = true;
                    } else {
                        from = i + needle.len();
                    }
                }
            }
        }
        if !found && !book {
            lost.push(Note { slug: e.slug.clone(), after: String::new(), anchor: None, text: e.block.clone() });
        }
    }
    // markers: in their paragraph after the same text, else at its end
    for m in data.marks.iter().filter(|m| ours(&m.slug)) {
        let mut pos = 0;
        let mut placed = false;
        for block in text.clone().split("\n\n") {
            if fingerprint(&undo_fixes(block)) == m.paragraph {
                let at = if m.before.is_empty() {
                    None
                } else {
                    // find the context, skipping markers already put back
                    let plain = without_marks(block);
                    plain.find(&m.before).map(|k| {
                        let end_plain = k + m.before.len();
                        // map the position back into the block with markers
                        let mut seen = 0;
                        let mut last = 0;
                        let mut real = end_plain;
                        for (a, b) in mark_ranges(block) {
                            if seen + (a - last) >= end_plain {
                                break;
                            }
                            seen += a - last;
                            real += b - a;
                            last = b;
                        }
                        real
                    })
                };
                let at = pos + at.unwrap_or(block.len());
                text.insert_str(at, &m.mark);
                placed = true;
                break;
            }
            pos += block.len() + 2;
        }
        if !placed {
            lost.push(Note { slug: m.slug.clone(), after: m.paragraph.clone(), anchor: None, text: format!("A marker {} that followed “{}”", m.mark, m.before.trim()) });
        }
    }
    // notes: after their block, else after the block holding their anchor
    let mut inserts: Vec<(usize, &Note)> = Vec::new();
    for n in data.notes.iter().filter(|n| ours(&n.slug)) {
        let mut pos = 0;
        let mut at = None;
        // (under an equation read from a picture: under that picture's
        // equation, whatever its LaTeX is now)
        if let Some(k) = n.after.strip_prefix(EQUATION) {
            let open = format!("<!-- pdf2md:eq {k} -->\n\n```math\n");
            at = text.find(&open).and_then(|i| {
                let from = i + open.len();
                let end = text[from..].find("\n```").map(|j| from + j + 4)?;
                // (under mdBun's mark of a change, which has to stay on
                // the line right under the block)
                Some(end + text[end..].strip_prefix('\n').and_then(mdbun_mark).map_or(0, |m| 1 + m.len()))
            });
        }
        if let Some(k) = n.after.strip_prefix(CODE) {
            let open = format!("{}{k} -->\n\n```\n", crate::ocr::CODE_MARK);
            at = text.find(&open).and_then(|i| {
                let from = i + open.len() - 1;
                text[from..].find("\n```").map(|j| from + j + 4)
            });
        }
        if let Some(k) = n.after.strip_prefix(TABLE) {
            at = under_table(text, k);
        }
        for block in text.split("\n\n") {
            if at.is_some() || n.after.starts_with(EQUATION) || n.after.starts_with(CODE) || n.after.starts_with(TABLE) {
                break;
            }
            if !n.after.is_empty() && fingerprint(&undo_fixes(block)) == n.after {
                // after the block's text (before a final newline of the file)
                at = Some(pos + block.trim_end_matches('\n').len());
                break;
            }
            pos += block.len() + 2;
        }
        if at.is_none() {
            if let Some(a) = &n.anchor {
                if let Some(i) = text.find(&format!("id=\"{a}\"")) {
                    at = Some(text[i..].find("\n\n").map_or(text.len(), |k| i + k));
                }
            }
        }
        match at {
            Some(p) => inserts.push((p, n)),
            None => lost.push(n.clone()),
        }
    }
    // from the end, so earlier places stay valid; notes at one place keep
    // their order
    inserts.sort_by_key(|(p, _)| std::cmp::Reverse(*p));
    let mut i = 0;
    while i < inserts.len() {
        let p = inserts[i].0;
        let mut same: Vec<&Note> = inserts[i..].iter().take_while(|(q, _)| *q == p).map(|(_, n)| *n).collect();
        i += same.len();
        same.sort_by_key(|n| data.notes.iter().position(|m| m == *n));
        let block: String = same.iter().map(|n| format!("\n\n{}", n.text)).collect();
        text.insert_str(p, &block);
    }
    lost
}

/// Keep a copy of the notes and fixes outside the book folder:
/// ~/.local/share/pdf2md/notes/<book folder name>.md (overwritten each time).
pub fn backup(data: &UserData, book_dir: &Path) {
    if data.is_empty() {
        return;
    }
    let Some(base) = std::env::var_os("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share")))
    else {
        return;
    };
    let dir = base.join("pdf2md").join("notes");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let name = book_dir.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "book".into());
    let mut s = format!("# Notes and fixes in {name}\n\n");
    for n in &data.notes {
        s.push_str(&format!("<!-- in {} after: {} -->\n\n{}\n\n", n.slug.as_deref().unwrap_or("?"), n.after, n.text));
    }
    for f in &data.fixes {
        s.push_str(&format!("<!-- fix in {} -->\n{}\n\n", f.slug.as_deref().unwrap_or("?"), f.span));
    }
    for e in &data.eqs {
        s.push_str(&format!("<!-- equation fix in {} -->\n{}\n\n", e.slug.as_deref().unwrap_or("?"), e.block));
    }
    let _ = std::fs::write(dir.join(format!("{name}.md")), s);
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD: &str = "# Chapter\n\nFirst paragraph about spin.\n\n<a id=\"eq-1.1\"></a>\n\n$$\nx=1 \\tag{1.1}\n$$\n\n<details class=\"mine\">\n<summary>✎ My note</summary>\n\nWhy *x* is 1.\n\n</details>\n\nSecond paragraph with a <span class=\"fix\" data-was=\"rnistake\">mistake</span> in it.\n\n> [!WARNING]\n> I think this is wrong.\n\nThird paragraph.\n";

    #[test]
    fn a_note_under_an_equation_stays_under_it_when_the_equation_is_corrected() {
        let eq = |latex: &str, note: &str| format!("Before it.\n\n<a id=\"img-0123456789abcdef\"></a>\n<!-- pdf2md:eq 0123456789abcdef -->\n\n```math\n{latex} \\qquad \\text{{(1.1)}}\n```{note}\n\nAfter it.\n");
        let note = "\n\n> [!NOTE]\n> The index was read as I.";
        let d = collect_file(&eq("u_{EI} = A r", note), &|_| Some("c".into()));
        assert_eq!(d.notes[0].after, "pdf2md:eq 0123456789abcdef");
        // (the next conversion writes the corrected equation)
        let mut new = eq("u_{El} = A r", "");
        assert!(apply(&mut new, &d, Some("c")).is_empty());
        assert_eq!(new, eq("u_{El} = A r", note));
        assert_eq!(collect_file(&new, &|_| Some("c".into())), d);
        // (a note that came to stand between the mark and the equation)
        let between = eq("u_{El} = A r", "").replace(" -->\n\n```math", " -->\n\n> [!NOTE]\n> The index was read as I.\n\n```math");
        assert_eq!(collect_file(&between, &|_| Some("c".into())), d);
    }

    #[test]
    fn a_note_under_program_code_stays_under_it_when_the_code_is_corrected() {
        let code = |text: &str, note: &str| format!("Before it.\n\n<!-- pdf2md:code 0123456789abcdef -->\n\n```\n{text}\n```{note}\n\nAfter it.\n");
        let note = "\n\n> [!NOTE]\n> The letter l was read as 1.";
        // (a listing with an empty line in it: the note is under all of it)
        let d = collect_file(&code("f[1_] = 1\n\n  g[x]", note), &|_| Some("c".into()));
        assert_eq!(d.notes[0].after, "pdf2md:code 0123456789abcdef");
        let mut new = code("f[l_] = l\n\n  g[x]", "");
        assert!(apply(&mut new, &d, Some("c")).is_empty());
        assert_eq!(new, code("f[l_] = l\n\n  g[x]", note));
        assert_eq!(collect_file(&new, &|_| Some("c".into())), d);
        // (a block of code that has no mark, or another block's: by its words)
        let plain = "Before it.\n\n<!-- pdf2md:code 0123456789abcdef -->\n\n```\na\n```\n\nSo:\n\n```\nb\n```\n\n> [!NOTE]\n> Mine.\n";
        assert!(!collect_file(plain, &|_| Some("c".into())).notes[0].after.starts_with(CODE));
    }

    #[test]
    fn the_mark_of_an_improvement_stays_right_under_its_equation() {
        // read from a picture: the conversion writes the mark again (kept
        // by picture), and a note under the equation goes under the mark
        let eq = |note: &str| format!("Before it.\n\n<a id=\"img-0123456789abcdef\"></a>\n<!-- pdf2md:eq 0123456789abcdef -->\n\n```math\nu = A r\n```\n{IMPROVED}{note}\n\nAfter it.\n");
        let note = "\n\n> [!WARNING]\n> The book has B here.";
        let d = collect_file(&eq(note), &|_| Some("c".into()));
        assert_eq!(d.notes[0].after, "pdf2md:eq 0123456789abcdef");
        let mut new = eq("");
        assert!(apply(&mut new, &d, Some("c")).is_empty());
        assert_eq!(new, eq(note));
        // built from the PDF's text: the mark is part of the corrected
        // block, between the block and the alert that belongs to it
        let was = "x = {}_{2} y";
        let fixed = format!("{}\n\n```math\nx = y^{{2}}\n```\n{IMPROVED}\n\n> [!NOTE]\n> **Edited by Claude.** The square.", eq_fix_mark(was));
        let edited = format!("# Ch\n\nSo\n\n{fixed}\n\nEnd.\n");
        let d = collect_file(&edited, &|_| Some("c".into()));
        assert_eq!((d.eqs.len(), d.notes.len()), (1, 0), "{d:?}");
        assert_eq!(d.eqs[0].block, fixed);
        let mut new = format!("# Ch\n\nSo\n\n```math\n{was}\n```\n\nEnd.\n");
        assert!(apply(&mut new, &d, Some("c")).is_empty());
        assert_eq!(new, edited);
        // (in a list item, two spaces in)
        let item = edited.replace("So\n\n", "- So\n\n").replace(&fixed, &fixed.lines().map(|l| if l.is_empty() { String::new() } else { format!("  {l}") }).collect::<Vec<_>>().join("\n"));
        assert_eq!(collect_file(&item, &|_| Some("c".into())).eqs[0].block, fixed);
        // (and put back into a text whose items are written already)
        let mut new = format!("# Ch\n\n- So\n\n  ```math\n  {was}\n  ```\n\nEnd.\n");
        assert!(apply(&mut new, &d, Some("c")).is_empty());
        assert_eq!(new, item);
    }

    #[test]
    fn the_mark_that_says_who_changed_an_equation_goes_with_the_fix() {
        // under a corrected block, between it and the alert that belongs
        // to it; and under the mark of a block taken out
        let by = "<!-- mdBun:corrected by=\"Claude\" -->";
        let was = "x = {}_{2} y";
        let fixed = format!("{}\n\n```math\nx = y^{{2}}\n```\n{by}\n\n> [!NOTE]\n> **Edited by Claude.** The square.", eq_fix_mark(was));
        let gone = format!("{}\n{by}", eq_gone_mark("2"));
        let edited = format!("# Ch\n\nSo\n\n{fixed}\n\nand\n\n{gone}\n\nEnd.\n");
        let d = collect_file(&edited, &|_| Some("c".into()));
        assert_eq!((d.eqs.len(), d.notes.len()), (2, 0), "{d:?}");
        assert_eq!((d.eqs[0].block.as_str(), d.eqs[1].block.as_str()), (fixed.as_str(), gone.as_str()));
        let mut new = format!("# Ch\n\nSo\n\n```math\n{was}\n```\n\nand\n\n```math\n2\n```\n\nEnd.\n");
        assert!(apply(&mut new, &d, Some("c")).is_empty());
        assert_eq!(new, edited);
        // (a note under an equation read from a picture stands under the mark)
        let eq = |note: &str| format!("Before it.\n\n<!-- pdf2md:eq 0123456789abcdef -->\n\n```math\nu = A r\n```\n<!-- mdBun:improved by=\"Ann\" was=\"u = B r\" -->{note}\n\nAfter it.\n");
        let note = "\n\n> [!WARNING]\n> The book has B here.";
        let d = collect_file(&eq(note), &|_| Some("c".into()));
        assert_eq!(d.notes[0].after, "pdf2md:eq 0123456789abcdef");
        let mut new = eq("");
        assert!(apply(&mut new, &d, Some("c")).is_empty());
        assert_eq!(new, eq(note));
    }

    #[test]
    fn a_corrected_equation_between_dollars_is_kept_like_a_fenced_one() {
        // (a book written in the standard form; the mark of several lines)
        let was = "a & = & b -- c \\\\\nd & = & e \\tag{1.2}";
        let fixed = format!("{}\n\n$$\na & = & b - c \\\\\nd & = & e \\tag{{1.2}}\n$$\n{IMPROVED}", eq_fix_mark(was));
        let edited = format!("# Ch\n\nSo\n\n{fixed}\n\n> [!NOTE]\n> Mine.\n\nand\n\n$$\nx = 1\n$$\n\nEnd.\n");
        let d = collect_file(&edited, &|_| Some("c".into()));
        assert_eq!((d.eqs.len(), d.notes.len()), (1, 1), "{d:?}");
        assert_eq!((d.eqs[0].was.as_str(), d.eqs[0].block.as_str()), (was, fixed.as_str()));
        let fresh = |form: [&str; 2]| format!("# Ch\n\nSo\n\n{}{was}{}\n\nand\n\n$$\nx = 1\n$$\n\nEnd.\n", form[0], form[1]);
        let mut new = fresh(["$$\n", "\n$$"]);
        assert!(apply(&mut new, &d, Some("c")).is_empty());
        assert_eq!(new, edited);
        // (put back once: the corrected block is not taken for a block to correct)
        let mut again = new.clone();
        apply(&mut again, &UserData { eqs: d.eqs.clone(), ..Default::default() }, Some("c"));
        assert_eq!(again, new);
        // (the same LaTeX in the other form is another block: the fix
        // finds no place and is kept with the notes that lost theirs)
        let mut other = fresh(["```math\n", "\n```"]);
        let lost = apply(&mut other, &d, Some("c"));
        assert!(other.contains(&format!("```math\n{was}\n```")) && lost.iter().any(|n| n.text == fixed), "{other}");
        // (a block taken out is looked for in both forms)
        let gone = UserData { eqs: vec![EqFix { slug: Some("c".into()), was: "x = 1".into(), block: eq_gone_mark("x = 1") }], ..Default::default() };
        let mut new = fresh(["$$\n", "\n$$"]);
        assert!(apply(&mut new, &gone, Some("c")).is_empty());
        assert!(new.contains(&format!("and\n\n{}\n\nEnd.", eq_gone_mark("x = 1"))), "{new}");
    }

    #[test]
    fn a_corrected_equation_of_a_text_pdf_is_corrected_again_wherever_it_comes_back() {
        let was = "B_{2} = {}_{2} \\frac{a}{b}_{2} -- c";
        let fixed = format!("{}\n\n```math\nB_{{2}} = \\frac{{a}}{{b}} - c\n```\n\n> [!NOTE]\n> **Edited by Claude.** Two stray indices taken out.", eq_fix_mark(was));
        let edited = format!("# Ch\n\nSo\n\n{fixed}\n\n> [!NOTE]\n> My own note.\n\nand again\n\n{fixed}\n\nEnd.\n");
        let d = collect_file(&edited, &|_| Some("c".into()));
        assert_eq!(d.eqs.len(), 2);
        assert_eq!(d.eqs[0].was, was);
        assert_eq!(d.notes.len(), 1, "{:?}", d.notes);
        let mut d = d;
        d.eqs.truncate(1);
        let mut new = format!("# Ch\n\nSo\n\n```math\n{was}\n```\n\nand again\n\n```math\n{was}\n```\n\nEnd.\n");
        assert!(apply(&mut new, &d, Some("c")).is_empty());
        assert_eq!(new, edited);
        // (converted differently now: kept, at the chapter's end)
        let mut other = "# Ch\n\nSo\n\n```math\nB_{2} = \\frac{a}{b}\n```\n\nEnd.\n".to_string();
        let lost = apply(&mut other, &d, Some("c"));
        assert_eq!(lost.len(), 2);
        assert!(lost.iter().any(|n| n.text == fixed));
        // (a block taken out: its mark alone)
        // (… also right before another equation)
        let gone = format!("# Ch\n\nSo\n\n{}\n\n```math\nx = 1\n```\n\nEnd.\n", eq_gone_mark("{}_{y} \\quad 0"));
        let d = collect_file(&gone, &|_| Some("c".into()));
        assert_eq!((d.eqs.len(), d.eqs[0].was.as_str()), (1, "{}_{y} \\quad 0"));
        assert_eq!(d.eqs[0].block, eq_gone_mark("{}_{y} \\quad 0"));
        let mut new = "# Ch\n\nSo\n\n```math\n{}_{y} \\quad 0\n```\n\n```math\nx = 1\n```\n\nEnd.\n".to_string();
        assert!(apply(&mut new, &d, Some("c")).is_empty());
        assert_eq!(new, gone);
    }

    #[test]
    fn what_stands_in_a_bulleted_item_is_read_at_the_margin() {
        let item = "# Ch\n\n- First point, as we see in\n\n  <!-- pdf2md:fix x = {}_{2} y -->\n\n  ```math\n  x = y^{2}\n  ```\n\n  > [!NOTE]\n  > **Edited by Claude.** The square.\n\n  and so on.\n\n  > [!NOTE]\n  > Mine.\n\nAfter.\n";
        let d = collect_file(item, &|_| Some("c".into()));
        assert_eq!(d.eqs.len(), 1);
        assert_eq!(d.eqs[0].was, "x = {}_{2} y");
        assert_eq!(d.eqs[0].block, "<!-- pdf2md:fix x = {}_{2} y -->\n\n```math\nx = y^{2}\n```\n\n> [!NOTE]\n> **Edited by Claude.** The square.");
        assert_eq!(d.notes.len(), 1);
        assert_eq!((d.notes[0].text.as_str(), d.notes[0].after.as_str()), ("> [!NOTE]\n> Mine.", "and so on"));
        // (put back into the text as it is before its items are written)
        let mut new = "# Ch\n\n\u{1}First point, as we see in\n\n```math\nx = {}_{2} y\n```\n\nand so on.\n\n\u{2}After.\n".to_string();
        assert!(apply(&mut new, &d, Some("c")).is_empty());
        assert!(new.contains("```math\nx = y^{2}\n```\n\n> [!NOTE]\n> **Edited by Claude.** The square.\n\nand so on.\n\n> [!NOTE]\n> Mine.\n\n\u{2}After."), "{new}");
    }

    #[test]
    fn two_notes_of_the_same_words_are_two_notes() {
        let dir = std::env::temp_dir().join(format!("pdf2md-notes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let chapter = "# One\n\nFirst paragraph.\n\n> [!NOTE]\n> Bold in the book.\n\nSecond paragraph.\n\n> [!NOTE]\n> Bold in the book.\n";
        std::fs::write(dir.join("01-one.md"), chapter).unwrap();
        std::fs::write(dir.join("book.md"), format!("<a id=\"01-one\"></a>\n\n{chapter}")).unwrap();
        let d = collect(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(d.notes.len(), 2);
        assert_ne!(d.notes[0].after, d.notes[1].after);
    }

    /// A book folder of one chapter, as a conversion wrote it a minute ago
    /// (the chapter's file, book.md, and the record of what they hold).
    fn written_book(tag: &str, chapter: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("pdf2md-kept-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("01-one.md"), chapter).unwrap();
        std::fs::write(dir.join("book.md"), format!("<a id=\"01-one\"></a>\n\n{chapter}")).unwrap();
        record_as_of(&dir, -60);
        dir
    }

    const READ: &str = "# One\n\nFirst paragraph.\n\n> [!NOTE]\n> **Edited by Claude.** The index was k.\n\nSecond <span class=\"fix\" data-was=\"paragraf\">paragraph</span>.\n\n> [!NOTE]\n> Mine.\n";

    #[test]
    fn a_page_added_by_hand_keeps_its_boxes_to_itself() {
        // (the page's own alert box is its text: not a note of the reader's,
        // neither from its file nor from book.md's copy of it)
        let page = format!("{ADDED}\n# Notes\n\nBy hand.\n\n> [!NOTE]\n> **Note by Claude.** The board has no half.\n\nOn.\n");
        let copy = page.replacen(&format!("{ADDED}\n"), "", 1);
        let dir = std::env::temp_dir().join(format!("pdf2md-added-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("01-one.md"), READ).unwrap();
        std::fs::write(dir.join("01a-notes.md"), &page).unwrap();
        // (in book.md's copy the reader wrote a note of their own)
        let mine = copy.replace("On.\n", "On.\n\n> [!NOTE]\n> Mine, in the copy.\n");
        std::fs::write(dir.join("book.md"), format!("<a id=\"01-one\"></a>\n\n{READ}\n---\n\n<a id=\"01a-notes\"></a>\n\n{mine}")).unwrap();
        record_as_of(&dir, -60);
        let mut d = collect(&dir);
        assert_eq!(d.notes.iter().filter(|n| n.slug.as_deref() == Some("01a-notes")).count(), 2, "{:?}", d.notes);
        forget_added(&mut d, "01a-notes", &page);
        let of_page: Vec<&str> = d.notes.iter().filter(|n| n.slug.as_deref() == Some("01a-notes")).map(|n| n.text.as_str()).collect();
        assert_eq!(of_page, ["> [!NOTE]\n> Mine, in the copy."]);
        // (the box deleted in the page is not brought back from book.md)
        std::fs::write(dir.join("01a-notes.md"), page.replace("\n\n> [!NOTE]\n> **Note by Claude.** The board has no half.", "")).unwrap();
        let d = collect(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        let of_page: Vec<&str> = d.notes.iter().filter(|n| n.slug.as_deref() == Some("01a-notes")).map(|n| n.text.as_str()).collect();
        assert_eq!(of_page, ["> [!NOTE]\n> Mine, in the copy."]);
    }

    #[test]
    fn a_note_deleted_in_one_file_is_not_brought_back_from_the_other() {
        let deleted = READ.replace("\n\n> [!NOTE]\n> **Edited by Claude.** The index was k.", "");
        // in the chapter's file
        let dir = written_book("chapter", READ);
        assert_eq!(collect(&dir).notes.len(), 2);
        std::fs::write(dir.join("01-one.md"), &deleted).unwrap();
        let d = collect(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(d.notes.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(), ["> [!NOTE]\n> Mine."]);
        assert_eq!(d.fixes.len(), 1);
        // in book.md
        let dir = written_book("book", READ);
        std::fs::write(dir.join("book.md"), format!("<a id=\"01-one\"></a>\n\n{deleted}")).unwrap();
        let d = collect(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(d.notes.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(), ["> [!NOTE]\n> Mine."]);
    }

    #[test]
    fn of_notes_with_the_same_words_the_one_deleted_is_gone() {
        // (the same note under an equation of each chapter; the first
        // chapter's is deleted in its file)
        let dir = std::env::temp_dir().join(format!("pdf2md-kept-same-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let chapter = |n: u8| format!("# Chapter {n}\n\n<a id=\"img-k{n}\"></a>\n<!-- pdf2md:eq k{n} -->\n\n```math\nx_{n}\n```\n\n> [!NOTE]\n> Bold in the book.\n");
        std::fs::write(dir.join("01-one.md"), chapter(1)).unwrap();
        std::fs::write(dir.join("02-two.md"), chapter(2)).unwrap();
        std::fs::write(dir.join("book.md"), format!("<a id=\"01-one\"></a>\n\n{}\n<a id=\"02-two\"></a>\n\n{}", chapter(1), chapter(2))).unwrap();
        record_as_of(&dir, -60);
        assert_eq!(collect(&dir).notes.len(), 2);
        std::fs::write(dir.join("01-one.md"), chapter(1).replace("\n\n> [!NOTE]\n> Bold in the book.", "")).unwrap();
        let d = collect(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(d.notes.iter().map(|n| (n.slug.as_deref(), n.after.as_str())).collect::<Vec<_>>(), [(Some("02-two"), "pdf2md:eq k2")]);
    }

    #[test]
    fn the_same_fix_in_two_paragraphs_of_the_same_words_is_two_fixes() {
        // (a stray word under two integral signs, taken out twice)
        let fixed = "# One\n\nSo\n\n<span class=\"fix\" data-was=\"sphere\" data-by=\"Claude\"></span>\n\nThen\n\n<span class=\"fix\" data-was=\"sphere\" data-by=\"Claude\"></span>\n\nEnd.\n";
        let dir = written_book("twice", fixed);
        let d = collect(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(d.fixes.len(), 2);
        let mut fresh = "# One\n\nSo\n\nsphere\n\nThen\n\nsphere\n\nEnd.\n".to_string();
        assert!(apply(&mut fresh, &d, Some("01-one")).is_empty());
        assert_eq!(fresh, fixed);
    }

    #[test]
    fn a_note_written_in_one_file_is_kept_and_one_changed_there_stands_once() {
        let dir = written_book("new", READ);
        let now = READ.replace("> Mine.", "> Mine, said better.") + "\n> [!NOTE]\n> New.\n";
        std::fs::write(dir.join("01-one.md"), &now).unwrap();
        let d = collect(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        let mut notes: Vec<&str> = d.notes.iter().map(|n| n.text.lines().last().unwrap()).collect();
        notes.sort();
        assert_eq!(notes, ["> **Edited by Claude.** The index was k.", "> Mine, said better.", "> New."]);
    }

    #[test]
    fn a_fix_undone_or_changed_in_one_file_is_not_redone_from_the_other() {
        let dir = written_book("undone", READ);
        std::fs::write(dir.join("01-one.md"), READ.replace("<span class=\"fix\" data-was=\"paragraf\">paragraph</span>", "paragraf")).unwrap();
        let d = collect(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(d.fixes.is_empty() && d.notes.len() == 2);
        let dir = written_book("changed", READ);
        std::fs::write(dir.join("book.md"), format!("<a id=\"01-one\"></a>\n\n{}", READ.replace(">paragraph</span>", ">Paragraph</span>"))).unwrap();
        let d = collect(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(d.fixes.iter().map(|f| f.span.as_str()).collect::<Vec<_>>(), ["<span class=\"fix\" data-was=\"paragraf\">Paragraph</span>"]);
    }

    #[test]
    fn an_older_copy_of_a_file_put_back_deletes_nothing() {
        // (a file not changed since it was recorded: the record has it
        // dated a minute from now here)
        let dir = written_book("older", READ);
        record_as_of(&dir, 60);
        std::fs::write(dir.join("01-one.md"), "# One\n\nFirst paragraph.\n\nSecond paragraf.\n").unwrap();
        let d = collect(&dir);
        // and a folder without a record keeps what either file has
        std::fs::remove_file(dir.join(KEPT)).unwrap();
        let e = collect(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!((d.notes.len(), d.fixes.len()), (2, 1));
        assert_eq!((e.notes.len(), e.fixes.len()), (2, 1));
    }

    #[test]
    fn a_fix_whose_text_is_converted_differently_now_is_not_dropped() {
        let edited = "# Chapter\n\nThe operator <span class=\"fix\" data-was=\"_A_\">$`A`$</span> is real.\n";
        let d = collect_file(edited, &|_| Some("01-chapter".into()));
        // (a rule writes the letter as a formula now: the fix has no place)
        let mut new = "# Chapter\n\nThe operator $`A`$ is real.\n".to_string();
        let lost = apply(&mut new, &d, Some("01-chapter"));
        assert_eq!(new, "# Chapter\n\nThe operator $`A`$ is real.\n");
        assert_eq!(lost.len(), 1);
        assert_eq!(lost[0].text, "<span class=\"fix\" data-was=\"_A_\">$`A`$</span>");
        // (so does one whose paragraph begins with other words now)
        let mut other = "# Chapter\n\nAn operator _A_ is real.\n".to_string();
        assert_eq!(apply(&mut other, &d, Some("01-chapter")).len(), 1);
        // (in book.md it is not listed a second time)
        let mut book = "# Chapter\n\nThe operator $`A`$ is real.\n".to_string();
        assert!(apply(&mut book, &d, None).is_empty());
    }

    #[test]
    fn a_fix_in_a_problem_whose_number_hangs_out_is_redone() {
        // (the file holds the number as HTML right before the first word;
        // the text as converted has it as a word in bold)
        let written = "<a id=\"problem-1.33\"></a><b style=\"display:inline-block;width:2.6em;margin-left:-2.6em\">1.33</b>In the main text we discussed <span class=\"fix\" data-was=\"J\" data-to=\"improve\" data-by=\"Claude\">T</span> on kets.\n";
        let d = collect_file(written, &|_| None);
        assert_eq!(d.fixes.len(), 1);
        assert_eq!(fingerprint("<a id=\"problem-1.33\"></a>**1.33** In the main text we discussed J on kets."), d.fixes[0].paragraph);
        let mut text = "<a id=\"problem-1.33\"></a>**1.33** In the main text we discussed J on kets.\n".to_string();
        assert!(apply(&mut text, &d, None).is_empty());
        assert!(text.contains("discussed <span class=\"fix\" data-was=\"J\""));
        // (a name in bold behind the number)
        assert_eq!(fingerprint("<b style=\"display:inline-block;width:2.6em;margin-left:-2.6em\">2.1</b>**Measuring B** Let"), fingerprint("**2.1 Measuring B** Let"));
    }

    #[test]
    fn two_fixes_in_one_paragraph_are_both_redone() {
        let edited = "# Chapter\n\nThe <span class=\"fix\" data-was=\"frist\">first</span> word and the <span class=\"fix\" data-was=\"lsat\">last</span> one.\n";
        let d = collect_file(edited, &|_| Some("01-chapter".into()));
        assert_eq!(d.fixes.len(), 2);
        let mut new = "# Chapter\n\nThe frist word and the lsat one.\n".to_string();
        apply(&mut new, &d, Some("01-chapter"));
        assert_eq!(new, edited);
    }

    #[test]
    fn fixes_of_the_same_words_go_back_where_they_were() {
        // Sakurai's misprint after (2.12): "from t0 to t1, … from t1 to t2,
        // then from t1 to t2" made "from t0 to t2, … from t0 to t1, then
        // from t1 to t2". The third fix's "t2" is the one the first fix
        // makes: put back first, the third went inside it
        let fix = |was: &str, now: &str| format!("<span class=\"fix\" data-was=\"{}\" data-by=\"Colin\">{now}</span>", was.replace('$', "&#36;").replace('`', "&#96;"));
        let (t0, t1, t2) = ("$`t_{0}`$", "$`t_{1}`$", "$`t_{2}`$");
        let converted = format!("# Chapter\n\nEvolution from {t0} to {t1}, then from {t1} to {t2}, then from {t1} to {t2}, a reasonable requirement.\n");
        let edited = format!("# Chapter\n\nEvolution from {t0} to {}, then {} to {}, then from {t1} to {t2}, a reasonable requirement.\n", fix(t1, t2), fix(&format!("from {t1}"), &format!("from {t0}")), fix(t2, t1));
        let d = collect_file(&edited, &|_| Some("02-chapter".into()));
        assert_eq!(d.fixes.iter().map(|f| f.nth).collect::<Vec<_>>(), [0, 0, 0]);
        let mut new = converted.clone();
        apply(&mut new, &d, Some("02-chapter"));
        assert_eq!(new, edited);
        // (and again from what that wrote)
        let d = collect_file(&new, &|_| Some("02-chapter".into()));
        let mut again = converted;
        apply(&mut again, &d, Some("02-chapter"));
        assert_eq!(again, edited);
    }

    #[test]
    fn the_second_time_words_stand_is_fixed_there() {
        let edited = "# Chapter\n\nThe cat and the <span class=\"fix\" data-was=\"cat\">dog</span> met.\n";
        let d = collect_file(edited, &|_| Some("01-chapter".into()));
        assert_eq!(d.fixes[0].nth, 1);
        let mut new = "# Chapter\n\nThe cat and the cat met.\n".to_string();
        apply(&mut new, &d, Some("01-chapter"));
        assert_eq!(new, edited);
    }

    #[test]
    fn a_fix_is_redone_in_the_text_not_in_a_tag_or_an_address() {
        // the year of an entry whose anchor has the year too, behind a link
        // whose address has it, and a second fix of the same words
        let edited = "# Bibliography\n\n<a id=\"ref-feynman-hibbs-1964\"></a>Feynman and Hibbs (<span class=\"fix\" data-was=\"1964\" data-to=\"improve\">1965</span>), see [Sakurai (1964)](15-bibliography.md#ref-sakurai-1964); of <span class=\"fix\" data-was=\"1964 too\">1965 too</span>.\n";
        let d = collect_file(edited, &|_| Some("15-bibliography".into()));
        assert_eq!(d.fixes.len(), 2);
        let mut new = "# Bibliography\n\n<a id=\"ref-feynman-hibbs-1964\"></a>Feynman and Hibbs (1964), see [Sakurai (1964)](15-bibliography.md#ref-sakurai-1964); of 1964 too.\n".to_string();
        assert!(apply(&mut new, &d, Some("15-bibliography")).is_empty());
        assert_eq!(new, edited);
        assert_eq!(occurrences("<a id=\"x-1964\"></a>[in 1964](a.md#y-1964)", "1964").first(), Some(&23));
        assert_eq!(occurrences("if $`a<b`$ and $`c=\"1\"`$ then 1964", "1964").first(), Some(&30));
        assert!(occurrences("<a id=\"x-1964\"></a>none", "1964").is_empty());
        // (words that begin with a tag are found at it)
        assert_eq!(occurrences("so <a id=\"ix-1\">Dirac</a> said", "<a id=\"ix-1\">Dirac</a>").first(), Some(&3));
    }

    #[test]
    fn a_formula_kept_in_a_fix_by_its_characters_numbers() {
        let edited = "# Chapter\n\nSo <span class=\"fix\" data-was=\"&#36;&#96;e^{-Z}&#96;&#36;eff\">$`e^{-Z_{\\mathrm{eff}}}`$</span> it is.\n";
        let d = collect_file(edited, &|_| Some("01-chapter".into()));
        assert_eq!(d.fixes[0].was, "$`e^{-Z}`$eff");
        let mut new = "# Chapter\n\nSo $`e^{-Z}`$eff it is.\n".to_string();
        apply(&mut new, &d, Some("01-chapter"));
        assert_eq!(new, edited);
    }

    #[test]
    fn notes_follow_renamed_files() {
        let mut d = collect_file(OLD, &|_| Some("06-fundamental-concepts".into()));
        let mut e = collect_file(OLD, &|_| Some("02-preface".into()));
        let new = "# Chapter\n\nFirst paragraph about spin.\n\nSecond paragraph with a rnistake in it.\n";
        let files = [("00-front-matter", new), ("01-fundamental-concepts", "# Other\n\nNothing alike.\n")];
        // the chapter's new number
        follow_renames(&mut d, &files);
        assert!(d.notes.iter().all(|n| n.slug.as_deref() == Some("01-fundamental-concepts")));
        assert_eq!(d.fixes[0].slug.as_deref(), Some("01-fundamental-concepts"));
        // a preface that is part of the front matter now: by its paragraph
        follow_renames(&mut e, &files);
        assert_eq!(e.notes[1].slug.as_deref(), Some("00-front-matter"));
        assert_eq!(e.fixes[0].slug.as_deref(), Some("00-front-matter"));
    }

    #[test]
    fn finds_notes_and_fixes() {
        let d = collect_file(OLD, &|_| Some("01-ch".into()));
        assert_eq!(d.notes.len(), 2);
        assert_eq!(d.notes[0].anchor.as_deref(), Some("eq-1.1"));
        assert!(d.notes[0].text.starts_with("<details") && d.notes[0].text.ends_with("</details>"));
        assert_eq!(d.notes[1].after, "second paragraph with a rnistake in it");
        assert_eq!(d.fixes.len(), 1);
        assert_eq!(d.fixes[0].was, "rnistake");
    }

    #[test]
    fn a_fix_in_a_tables_cell_is_kept_with_the_cell_not_as_a_fix_of_the_text() {
        let fix = |was: &str, now: &str| format!("<span class=\"fix\" data-was=\"{was}\" data-by=\"Ann\">{now}</span>");
        let old = format!(
            "# Ch\n\nWords before.\n\n<!-- pdf2md:table 0123456789abcdef -->\n<table>\n<tr class=\"title\">\n<td colspan=\"2\" align=\"center\">\n\nSome {}\n\n</td>\n</tr>\n<tr>\n<td>\n\n{}\n\n</td>\n<td>\n\nb\n\n</td>\n</tr>\n</table>\n\nWords {} the table.\n",
            fix("observabels", "observables"),
            fix("ř", "$`\\vec{r}`$"),
            fix("aftre", "after")
        );
        let d = collect_file(&old, &|_| Some("c".into()));
        // (the title's and the text's; the cell's is in the cell)
        assert_eq!(d.fixes.iter().map(|f| f.was.as_str()).collect::<Vec<_>>(), ["observabels", "aftre"]);
        assert!(crate::ocr::marked_tables(&old).contains(&("0123456789abcdef.0.0".to_string(), fix("ř", "$`\\vec{r}`$"))));
    }

    #[test]
    fn a_note_under_a_table_is_kept_by_the_tables_key() {
        let table = |k: &str, boxed: bool| {
            let picture = if boxed { "<details open>\n<summary>The table as printed</summary>\n\n![the table as printed](images/t.png)\n\n</details>\n\n" } else { "" };
            format!("<!-- pdf2md:table {k} -->\n<table>\n<tr>\n<td>\n\na\n\n</td>\n</tr>\n</table>\n\n{picture}")
        };
        let note = "> [!NOTE]\n> Mine.\n\n";
        let (one, two, three) = ("0123456789abcdef", "fedcba9876543210", "00112233445566ff");
        let new = format!("# Ch\n\nWords.\n\n{}{}{}Words after.\n", table(one, true), table(two, true), table(three, false));
        // under the second table's picture, and under the third table, which has none
        let old = format!("# Ch\n\nWords.\n\n{}{}{note}{}{note}Words after.\n", table(one, true), table(two, true), table(three, false));
        let d = collect_file(&old, &|_| Some("c".into()));
        assert_eq!(d.notes.iter().map(|n| n.after.clone()).collect::<Vec<_>>(), [format!("{TABLE}{two}"), format!("{TABLE}{three}")]);
        let mut text = new.clone();
        assert!(apply(&mut text, &d, Some("c")).is_empty());
        assert_eq!(text, old);
        // a table read differently now (another key): by the anchor above, not dropped
        let mut text = new.replace(two, "aaaaaaaaaaaaaaaa");
        let lost = apply(&mut text, &d, Some("c"));
        assert_eq!(lost.len(), 1);
        // a box of the reader's own under a table is no picture of it
        let own = format!("# Ch\n\n{}<details>\n<summary>More</summary>\n\nWords.\n\n</details>\n\n{note}", table(three, false));
        assert!(!collect_file(&own, &|_| Some("c".into())).notes[0].after.starts_with(TABLE));
    }

    #[test]
    fn keeps_markers_in_sentences() {
        let old = "# Ch\n\nThe spin is one half,<sup>[✎](#mine-1)</sup> as Stern found.\n\n<details class=\"mine\" id=\"mine-1\">\n<summary>✎ note</summary>\n\nWhy.\n\n</details>\n";
        let d = collect_file(old, &|_| Some("c".into()));
        assert_eq!(d.marks.len(), 1);
        let mut new = "# Ch\n\nThe spin is one half, as Stern found.\n".to_string();
        let lost = apply(&mut new, &d, Some("c"));
        assert!(lost.is_empty(), "{lost:?}");
        assert_eq!(new, old.trim_end().to_string() + "\n");
        // context gone: at the end of its paragraph
        let mut changed = "# Ch\n\nThe spin is one half, as Stern found.\n".replace("one half,", "1/2,");
        let d2 = UserData { marks: vec![Mark { paragraph: fingerprint("The spin is 1/2, as Stern found."), ..d.marks[0].clone() }], ..Default::default() };
        apply(&mut changed, &d2, Some("c"));
        assert!(changed.contains("as Stern found.\n<sup>") || changed.contains("as Stern found.<sup>"), "{changed}");
    }

    #[test]
    fn puts_them_back() {
        let d = collect_file(OLD, &|_| Some("01-ch".into()));
        // a fresh conversion: no notes, the mistake back, a new paragraph before
        let mut new = "# Chapter\n\nA new first paragraph.\n\nFirst paragraph about spin.\n\n<a id=\"eq-1.1\"></a>\n\n$$\nx=1 \\tag{1.1}\n$$\n\nSecond paragraph with a rnistake in it.\n\nThird paragraph.\n".to_string();
        let lost = apply(&mut new, &d, Some("01-ch"));
        assert!(lost.is_empty());
        let want = OLD.replace("# Chapter\n\n", "# Chapter\n\nA new first paragraph.\n\n");
        assert_eq!(new, want);
        // applying again to the result changes nothing
        let d2 = collect_file(&new, &|_| Some("01-ch".into()));
        assert_eq!(d2, d);
    }

    #[test]
    fn a_correction_stays_in_its_chapter_of_the_whole_book() {
        // two chapters hold the same equation and the same sentence; the
        // reader corrected them in the second
        let chapter = |n: &str| format!("<a id=\"{n}\"></a>\n\n# Title {n}\n\nThe same words here.\n\n```math\na b\n```\n\n");
        let book = format!("# Book\n\n{}{}", chapter("01-one"), chapter("02-two"));
        let block = format!("{} a b -->\n\n```math\na + b\n```", EQ_FIX);
        let d = UserData {
            eqs: vec![EqFix { slug: Some("02-two".into()), was: "a b".into(), block: block.clone() }],
            fixes: vec![Fix { slug: Some("02-two".into()), paragraph: fingerprint("The same words here."), was: "same".into(), span: "<span class=\"fix\" data-was=\"same\">very</span>".into(), nth: 0 }],
            ..Default::default()
        };
        let mut new = book.clone();
        assert!(apply(&mut new, &d, None).is_empty());
        let two = new.find("<a id=\"02-two\"").unwrap();
        assert!(new[..two].contains("```math\na b\n```") && new[..two].contains("The same words here."), "{new}");
        assert!(new[two..].contains(&block) && !new[two..].contains("```math\na b\n```") && new[two..].contains("The <span class=\"fix\" data-was=\"same\">very</span> words here."), "{new}");
        // read again from the book, each is the second chapter's alone
        let read = collect_file(&new, &|pos| chapter_starts(&new).iter().rev().find(|(i, _)| *i <= pos).map(|(_, s)| s.clone()));
        assert_eq!(read.eqs.iter().map(|e| e.slug.as_deref()).collect::<Vec<_>>(), [Some("02-two")]);
        assert_eq!(read.fixes.iter().map(|f| f.slug.as_deref()).collect::<Vec<_>>(), [Some("02-two")]);
    }
    #[test]
    fn a_notes_links_stay_in_the_book_in_book_md() {
        // two chapters; the reader's note in the first links to an equation
        // of its own chapter in two ways, to one of the second chapter, to
        // that chapter and to the web, and a fix replaces a link
        let one = "# One\n\n<a id=\"eq-1\"></a>First paragraph, see [Problem 2](02-two.md#problem-2) there.\n";
        let two = "# Two\n\n<a id=\"problem-2\"></a>Second paragraph.\n\n<a id=\"eq-9\"></a>Third paragraph.\n";
        let note = "> [!NOTE]\n> See [(1)](01-one.md#eq-1), [(1)](#eq-1), [(9)](02-two.md#eq-9), [Two](02-two.md) and [the web](https://example.org/a.md#b).";
        let span = "<span class=\"fix\" data-was=\"see [Problem 2](02-two.md#problem-2)\" data-by=\"Claude\">do [Problem 2](02-two.md#problem-2)</span>";
        let d = UserData {
            notes: vec![Note { slug: Some("01-one".into()), after: fingerprint("First paragraph, see Problem 2 there."), anchor: None, text: note.into() }],
            fixes: vec![Fix { slug: Some("01-one".into()), paragraph: fingerprint("First paragraph, see Problem 2 there."), was: "see [Problem 2](02-two.md#problem-2)".into(), span: span.into(), nth: 0 }],
            ..Default::default()
        };
        let write = |dir: &Path, d: &UserData| {
            let names = ["01-one", "02-two"];
            let bodies = [one.to_string(), two.to_string()];
            for (name, body) in names.iter().zip(&bodies) {
                let mut s = body.clone();
                assert!(apply(&mut s, d, Some(name)).is_empty(), "{s}");
                std::fs::write(dir.join(format!("{name}.md")), s).unwrap();
            }
            let mut book = crate::emit::join_bodies("Book", &names, &bodies, true);
            assert!(apply(&mut book, &crate::emit::Joined::new(&names, &bodies).user(d), None).is_empty(), "{book}");
            std::fs::write(dir.join("book.md"), &book).unwrap();
            record_as_of(dir, -60);
            (std::fs::read_to_string(dir.join("01-one.md")).unwrap(), book)
        };
        let dir = std::env::temp_dir().join(format!("pdf2md-kept-links-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (chapter, book) = write(&dir, &d);
        // the chapter's file has them as written, book.md as links inside it
        assert!(chapter.contains(note) && chapter.contains(span), "{chapter}");
        assert!(book.contains("> See [(1)](#eq-1), [(1)](#eq-1), [(9)](#eq-9), [Two](#02-two) and [the web](https://example.org/a.md#b)."), "{book}");
        assert!(book.contains("<span class=\"fix\" data-was=\"see [Problem 2](#problem-2)\" data-by=\"Claude\">do [Problem 2](#problem-2)</span> there."), "{book}");
        assert!(!book.contains(".md#p") && !book.contains(".md#e") && !book.contains("two.md"), "{book}");
        // read again, each is there once, as the chapter's file has it,
        // and written again the files are the same
        let read = collect(&dir);
        assert_eq!((read.notes.len(), read.fixes.len()), (1, 1));
        assert_eq!((read.notes[0].text.as_str(), read.fixes[0].span.as_str(), read.fixes[0].was.as_str()), (note, span, "see [Problem 2](02-two.md#problem-2)"));
        assert_eq!(write(&dir, &read), (chapter.clone(), book.clone()));
        // deleted in the chapter's file, the note is not brought back from
        // book.md, where it reads differently
        std::fs::write(dir.join("01-one.md"), chapter.replace(&format!("\n\n{note}"), "")).unwrap();
        let read = collect(&dir);
        assert_eq!((read.notes.len(), read.fixes.len()), (0, 1));
        // and one written in book.md gets, in its chapter's file, the
        // other chapter's file named in its link
        write(&dir, &d);
        let new = "> [!NOTE]\n> Mine: by [(9)](#eq-9) and [(1)](#eq-1), in [Two](#02-two).";
        std::fs::write(dir.join("book.md"), book.replace("<a id=\"eq-1\"></a>First", &format!("{new}\n\n<a id=\"eq-1\"></a>First"))).unwrap();
        let read = collect(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(read.notes.len(), 2);
        assert_eq!(read.notes[1].text, "> [!NOTE]\n> Mine: by [(9)](02-two.md#eq-9) and [(1)](#eq-1), in [Two](02-two.md).");
    }

    #[test]
    fn an_id_of_two_chapters_is_linked_by_its_chapters_name_in_book_md() {
        let bodies = ["# One\n\n<a id=\"p1\"></a>First.\n".to_string(), "# Two\n\n<a id=\"p1\"></a>Second.\n".to_string()];
        let names = ["01-one", "02-two"];
        let note = |text: &str| Note { slug: Some("02-two".into()), after: fingerprint("Second."), anchor: None, text: text.into() };
        let d = UserData { notes: vec![note("> [!NOTE]\n> See [here](#p1) and [there](01-one.md#p1).")], ..Default::default() };
        let mut book = crate::emit::join_bodies("", &names, &bodies, true);
        assert!(apply(&mut book, &crate::emit::Joined::new(&names, &bodies).user(&d), None).is_empty());
        assert!(book.contains("> See [here](#02-two--p1) and [there](#01-one--p1)."), "{book}");
        let starts = chapter_starts(&book);
        let mut read = collect_file(&book, &|pos| starts.iter().rev().find(|(i, _)| *i <= pos).map(|(_, s)| s.clone()));
        out_of_book(&mut read, &book, &starts);
        assert_eq!(read.notes.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(), [d.notes[0].text.as_str()]);
    }

}

//! Equations that are pictures. Ebook-made PDFs (calibre, Kindle) carry
//! their math as small raster images instead of text. Each image is handed
//! to a local math-recognition model (`math_ocr.py`, run with the Python of
//! its own environment) that answers with LaTeX, or says the image is a
//! picture and no math (a diagram, a logo), or that it cannot read it
//! (such images stay pictures). Answers
//! are cached by image content in
//! `~/.cache/pdf2md/ocr/`, so converting a book again is instant.
//!
//! Without the recognizer the conversion still works: such images then
//! stay pictures.

use crate::progress::Step;
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;

/// What the recognizer made of one image.
#[derive(Debug, Clone, PartialEq)]
pub enum Reading {
    Latex(String),
    /// a plot, a diagram or lettering (a logo), not math
    Drawing,
    /// math the recognizer could not read plausibly
    Unreadable,
    /// program code (read as plain text), not math
    Code(String),
}

/// The recognizer script, written next to the cache when it is run.
pub(crate) const SCRIPT: &str = include_str!("math_ocr.py");
/// The version of `canonical()` in math_ocr.py: when it changes, the kept
/// second readings are compared again (see [`second_readings`]).
const COMPARISON: &str = "4: one sign under two names, systems and determinants as tables, the number written as text, a formula in a one-cell table, spacing before a number written as text\n";
/// The second opinion on each reading, from the page reader's recognizer.
pub(crate) const CHECK_SCRIPT: &str = include_str!("math_check.py");
/// The rules its choices are made by (RULES in math_check.py).
const CHECK_RULES: &str = "rules 8";
/// The rule for italic l's read as I or 1 (ELL_RULE in math_check.py), in
/// `KEY.ell`: applied once to whatever reading was chosen.
const ELL_RULE: &str = "ell 1";
/// The rule for bold letters by the strokes of the picture (STROKE_RULE in
/// math_check.py, `bold_by_strokes` in math_bold.py), on the first line of
/// `KEY.strokes`: applied once to whatever reading was chosen.
const STROKE_RULE: &str = "strokes 2";
/// Which letters of a reading are bold, by the picture: used by the script
/// above, and written beside it.
pub(crate) const BOLD_SCRIPT: &str = include_str!("math_bold.py");
/// The rules of the vote on the symbols of a scanned book's equations
/// (VOTE in math_check.py), on the first line of `KEY.vote`.
const VOTE_RULES: &str = "vote 1";
/// A third reader, of another family, that confirms doubtful equations
/// (see `math_confirm.py`).
pub(crate) const CONFIRM_SCRIPT: &str = include_str!("math_confirm.py");
/// The reader and comparison a confirmation was made by (CONFIRM in
/// math_confirm.py), on the first line of `KEY.confirm`.
const CONFIRM_RULES: &str = "paddle 3";

/// Stable name for an image: FNV-1a 64 of its data.
pub fn key(png_base64: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in png_base64.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

/// The folder in a book's folder that holds the reader's hand corrections
/// (equations by picture, table cells, program code, pictures under
/// tables): everything of a book is in its folder.
pub const CORRECTIONS: &str = ".pdf2md-corrections";

/// The book being converted: its corrections are used (one book at a time,
/// as the app and the command line convert them). Set by
/// [`collect_corrections`], or by [`use_book`] where nothing is collected.
static BOOK: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

/// Use the hand corrections in this book folder from now on.
pub fn use_book(dir: &std::path::Path) {
    *BOOK.lock().unwrap_or_else(|e| e.into_inner()) = Some(dir.to_path_buf());
}

/// The corrections of the book being converted: `<book>/.pdf2md-corrections/`.
fn corrections_dir() -> Option<PathBuf> {
    BOOK.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|d| d.join(CORRECTIONS))
}

/// Where all books' corrections were kept until 2026-12-03:
/// `~/.local/share/pdf2md/corrections/`.
fn shared_corrections_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(base.join("pdf2md").join("corrections"))
}

/// The file of a correction in the book's corrections (`name`: "KEY.tex",
/// "KEY.0.1.cell", …). A correction that is not there but still in the
/// folder all books shared once is copied into the book's folder first:
/// a book takes its own corrections along as it is converted again.
fn correction_file(name: &str) -> Option<PathBuf> {
    let dir = corrections_dir()?;
    let p = dir.join(name);
    if !p.exists() {
        if let Some(old) = shared_corrections_dir().map(|d| d.join(name)).filter(|o| o.exists()) {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::copy(&old, &p);
        }
    }
    Some(p)
}

/// The reader's correction of a table's cell (`row`, `column` from 0),
/// if there is one: the cell's Markdown as the reader left it (which may
/// be nothing: a cell emptied by hand).
pub(crate) fn read_cell_correction(table: &str, row: usize, column: usize) -> Option<String> {
    let t = std::fs::read_to_string(correction_file(&format!("{table}.{row}.{column}.cell"))?).ok()?;
    // (A table's caption is no cell: for two days its title cell was taken
    // for the first cell of the table, and its text in book.md, where the
    // links go elsewhere, for a correction of that cell.)
    if t.trim_start().starts_with("<a id=\"table-") {
        return None;
    }
    Some(t.trim().to_string())
}

/// The keys of the tables of the book being converted (all of them, set
/// before any is written: a kept table that is one of them is no earlier
/// reading of another table), and of those written so far.
static TABLES_IN_BOOK: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
static TABLES_WRITTEN: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// What the conversion has to tell about the reader's corrections of
/// table cells (carried over to a table read anew, or not used).
static NOTICES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// What there is to tell about the corrections of table cells, once.
pub fn take_notices() -> Vec<String> {
    std::mem::take(&mut *NOTICES.lock().unwrap_or_else(|e| e.into_inner()))
}

fn notice(n: String) {
    NOTICES.lock().unwrap_or_else(|e| e.into_inner()).push(n);
}

/// The tables of the book about to be written, by key.
pub(crate) fn tables_in_book(keys: Vec<String>) {
    *TABLES_IN_BOOK.lock().unwrap_or_else(|e| e.into_inner()) = keys;
    TABLES_WRITTEN.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// The cells of table `key` the reader corrected: (row, column, file).
/// (Ones still in the folder all books once shared are taken along.)
fn corrected_cells(key: &str) -> CorrectedCells {
    let mut out = Vec::new();
    let dirs = [corrections_dir(), shared_corrections_dir()];
    for d in dirs.iter().flatten() {
        let Ok(entries) = std::fs::read_dir(d) else { continue };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let Some(rc) = name.strip_prefix(key).and_then(|r| r.strip_prefix('.')).and_then(|r| r.strip_suffix(".cell")) else { continue };
            let Some((r, c)) = rc.split_once('.').and_then(|(r, c)| Some((r.parse().ok()?, c.parse().ok()?))) else { continue };
            if out.iter().any(|(r0, c0, _)| (*r0, *c0) == (r, c)) {
                continue;
            }
            if let Some(f) = correction_file(&name) {
                out.push((r, c, f));
            }
        }
    }
    out.sort();
    out
}

/// A table's cells as read, as kept beside the corrections of its cells
/// (`KEY.table`: "row.column", a tab, the cell's Markdown on one line).
fn table_text(cells: &[Vec<String>]) -> String {
    let mut s = String::new();
    for (r, row) in cells.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            s.push_str(&format!("{r}.{c}\t{}\n", norm(cell)));
        }
    }
    s
}

/// A table's cells by (row, column).
type Grid = HashMap<(usize, usize), String>;

/// The corrected cells of a table: (row, column, file).
type CorrectedCells = Vec<(usize, usize, PathBuf)>;

fn read_table_text(t: &str) -> Grid {
    t.lines()
        .filter_map(|l| {
            let (rc, cell) = l.split_once('\t')?;
            let (r, c) = rc.split_once('.')?;
            Some(((r.parse().ok()?, c.parse().ok()?), cell.to_string()))
        })
        .collect()
}

/// A table about to be written: `key`, and its cells as read (Markdown,
/// before the reader's corrections). A table with corrected cells keeps
/// its reading beside them (`KEY.table`). A table without any may be one
/// read differently from before, so that it has another key: the kept
/// table it is most like, of the tables not in the book any more (on the
/// same columns, its rows shifted by two at most, three in five of the
/// cells not corrected the same), gives it its corrected cells, and what is said about it is told
/// at the end of the conversion ([`take_notices`]). The old ones go to
/// `retired/` among the corrections.
pub(crate) fn table_written(key: &str, cells: &[Vec<String>]) {
    {
        let mut done = TABLES_WRITTEN.lock().unwrap_or_else(|e| e.into_inner());
        if done.iter().any(|k| k == key) {
            return;
        }
        done.push(key.to_string());
    }
    let Some(dir) = corrections_dir() else { return };
    let own = corrected_cells(key);
    let file = dir.join(format!("{key}.table"));
    if !own.is_empty() {
        if !file.exists() {
            let _ = std::fs::write(&file, table_text(cells));
        }
        return;
    }
    // the kept tables of this book that are not in it any more
    let in_book = TABLES_IN_BOOK.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let mut kept: Vec<(String, Grid)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let Some(k) = name.strip_suffix(".table") else { continue };
            if k == key || in_book.iter().any(|b| b == k) {
                continue;
            }
            if let Ok(t) = std::fs::read_to_string(e.path()) {
                kept.push((k.to_string(), read_table_text(&t)));
            }
        }
    }
    // (corrected before tables were kept: the record of what was written)
    if let Some(w) = BOOK.lock().unwrap_or_else(|e| e.into_inner()).as_deref().and_then(read_written) {
        let mut old: HashMap<String, Grid> = HashMap::new();
        for (id, cell) in &w {
            let mut parts = id.splitn(3, '.');
            let (Some(k), Some(r), Some(c)) = (parts.next(), parts.next(), parts.next()) else { continue };
            let (Ok(r), Ok(c)) = (r.parse(), c.parse()) else { continue };
            if k.len() == 16 && k != key && !in_book.iter().any(|b| b == k) && !kept.iter().any(|(kk, _)| kk == k) {
                old.entry(k.to_string()).or_default().insert((r, c), cell.clone());
            }
        }
        kept.extend(old);
    }
    let new: Grid = cells.iter().enumerate().flat_map(|(r, row)| row.iter().enumerate().map(move |(c, cell)| ((r, c), norm(cell)))).collect();
    let columns = |g: &Grid| g.keys().map(|(_, c)| c + 1).max().unwrap_or(0);
    // (kept table, its corrected cells, shift of the rows, share of cells the same)
    let mut best: Option<(String, CorrectedCells, isize, f64)> = None;
    let mut tie = false;
    for (k, old) in &kept {
        if columns(old) != columns(&new) {
            continue;
        }
        let fixed = corrected_cells(k);
        if fixed.is_empty() {
            continue;
        }
        for shift in -2isize..=2 {
            let same = old
                .iter()
                .filter(|((r, c), _)| !fixed.iter().any(|(fr, fc, _)| (fr, fc) == (r, c)))
                .filter(|((r, c), t)| (*r as isize + shift >= 0) && new.get(&((*r as isize + shift) as usize, *c)).is_some_and(|n| n == *t && !n.is_empty()))
                .count();
            // (of the cells not corrected: those may well differ)
            let share = same as f64 / old.len().max(new.len()).saturating_sub(fixed.len()).max(1) as f64;
            if same < 2 || share < 0.6 {
                continue;
            }
            match &best {
                Some((_, _, _, b)) if (share - b).abs() < 1e-9 => tie = true,
                Some((_, _, _, b)) if share < *b => {}
                _ => {
                    best = Some((k.clone(), fixed.clone(), shift, share));
                    tie = false;
                }
            }
        }
    }
    let Some((old_key, fixed, shift, _)) = best else { return };
    let what = cells.iter().flatten().map(|c| norm(c)).find(|c| !c.is_empty()).unwrap_or_default();
    let what: String = what.chars().take(40).collect();
    if tie {
        notice(format!("The table that begins \"{what}\" was read differently from before; two earlier readings are as like it: their corrected cells are not carried over (kept in {CORRECTIONS})."));
        return;
    }
    let (mut carried, mut right, mut lost) = (Vec::new(), 0, 0);
    for (r, c, f) in &fixed {
        let Ok(text) = std::fs::read_to_string(f) else { continue };
        let r2 = *r as isize + shift;
        match (r2 >= 0).then(|| new.get(&(r2 as usize, *c))).flatten() {
            Some(now) if *now == norm(&text) => right += 1,
            Some(_) => {
                if std::fs::write(dir.join(format!("{key}.{r2}.{c}.cell")), &text).is_ok() {
                    carried.push(format!("row {}, column {}", r2 + 1, c + 1));
                }
            }
            None => lost += 1,
        }
    }
    let _ = std::fs::write(&file, table_text(cells));
    // (how the picture under it was left goes with it)
    let picture = dir.join(format!("{old_key}.picture"));
    if picture.exists() && !dir.join(format!("{key}.picture")).exists() {
        let _ = std::fs::copy(&picture, dir.join(format!("{key}.picture")));
    }
    let retired = dir.join("retired");
    if lost == 0 && std::fs::create_dir_all(&retired).is_ok() {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.strip_prefix(&old_key).is_some_and(|r| r.starts_with('.')) {
                    let _ = std::fs::rename(e.path(), retired.join(&name));
                }
            }
        }
    }
    let mut n = format!("The table that begins \"{what}\" was read differently from before: {} corrected cell(s) carried over ({})", carried.len(), carried.join("; "));
    if right > 0 {
        n.push_str(&format!(", {right} now read as corrected"));
    }
    if lost > 0 {
        n.push_str(&format!(", {lost} with no cell to go to (the earlier corrections stay in {CORRECTIONS})"));
    }
    notice(format!("{n}. Look at them."));
}

/// After the book is written: the corrected cells of kept tables that
/// found no table in it, told once.
pub(crate) fn tables_done() {
    let Some(dir) = corrections_dir() else { return };
    let written = TABLES_WRITTEN.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let mut unused: HashMap<String, usize> = HashMap::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if let Some(k) = name.strip_suffix(".cell").and_then(|r| r.split('.').next()) {
                if !written.iter().any(|w| w == k) {
                    *unused.entry(k.to_string()).or_default() += 1;
                }
            }
        }
    }
    if !unused.is_empty() {
        let cells: usize = unused.values().sum();
        notice(format!("{cells} corrected cell(s) of {} table(s) found no table in this conversion: kept in {CORRECTIONS} ({}).", unused.len(), unused.keys().cloned().collect::<Vec<_>>().join(", ")));
    }
}

/// Are two pieces of Markdown the same but for the files their links go
/// to ("](chapter.md#eq-1)" and "](#eq-1)")?
fn same_but_links(a: &str, b: &str) -> bool {
    let bare = |t: &str| -> String {
        let mut out = String::new();
        let mut rest = t;
        while let Some(i) = rest.find("](") {
            out.push_str(&rest[..i + 2]);
            rest = &rest[i + 2..];
            // (up to the "#" of a link into a Markdown file)
            match (rest.find('#'), rest.find(')')) {
                (Some(h), Some(close)) if h < close && rest[..h].ends_with(".md") => rest = &rest[h..],
                _ => {}
            }
        }
        out.push_str(rest);
        out
    };
    a == b || bare(a) == bare(b)
}

/// The tables of a Markdown text that carry a key (`<!-- pdf2md:table KEY
/// -->` above `<table>`), cell by cell: "KEY.row.column" and the cell's
/// Markdown. The rows are the plain `<tr>` ones: the table's title and
/// the note at its foot stand in rows marked as such (`<tr class=…>`)
/// and are no cells.
pub fn marked_tables(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("<!-- pdf2md:table ") {
        rest = &rest[i + 18..];
        let Some(k) = rest.get(..16).filter(|k| k.chars().all(|c| c.is_ascii_hexdigit())) else { continue };
        let Some(end) = rest.find("</table>") else { break };
        // (a table changed as a whole is kept whole, not cell by cell)
        if table_mark(&rest[end + 8..]).is_some() {
            rest = &rest[end..];
            continue;
        }
        let table = &rest[..end];
        for (r, row) in table.split("<tr>").skip(1).enumerate() {
            let row = row.split("</tr>").next().unwrap_or("");
            for (c, cell) in row.split("<td").skip(1).enumerate() {
                let inside = cell.split_once('>').map_or("", |x| x.1);
                let inside = inside.split("</td>").next().unwrap_or("");
                out.push((format!("{k}.{r}.{c}"), inside.trim().to_string()));
            }
        }
        rest = &rest[end..];
    }
    out
}

/// mdBun's mark of a table changed as a whole, on the line under its
/// `</table>` (`text` begins right behind that): the same mark a changed
/// equation has (see [`mdbun_mark`]).
fn table_mark(text: &str) -> Option<&str> {
    text.strip_prefix("\r\n").or_else(|| text.strip_prefix('\n')).and_then(mdbun_mark)
}

/// The tables of a Markdown text that carry a key and were changed as a
/// whole (mdBun's mark under them): key, the table from `<table` to
/// `</table>`, and the mark. Such a table is kept whole: its rows and
/// cells may be more or fewer than the reading's.
pub fn marked_whole_tables(text: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for (k, html, mark) in keyed_tables(text) {
        if let Some(m) = mark {
            out.push((k, html, m));
        }
    }
    out
}

/// Every table of a Markdown text that carries a key: key, the table from
/// `<table` to `</table>`, and mdBun's mark under it, if it has one.
fn keyed_tables(text: &str) -> Vec<(String, String, Option<String>)> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("<!-- pdf2md:table ") {
        rest = &rest[i + 18..];
        let Some(k) = rest.get(..16).filter(|k| k.chars().all(|c| c.is_ascii_hexdigit())) else { continue };
        let (Some(open), Some(end)) = (rest.find("<table"), rest.find("</table>")) else { break };
        if open < end {
            out.push((k.to_string(), rest[open..end + 8].to_string(), table_mark(&rest[end + 8..]).map(str::to_string)));
        }
        rest = &rest[end..];
    }
    out
}

/// The style of each table that carries a key, as a Markdown text has it
/// on the line under the key (see [`crate::table_look`]): key, and the
/// style from `<!-- pdf2md:style` to `-->` where it is the reader's (it says
/// whose: `by="…"` on its first line), None where it is the conversion's.
pub fn marked_table_styles(text: &str) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("<!-- pdf2md:table ") {
        rest = &rest[i + 18..];
        let Some(k) = rest.get(..16).filter(|k| k.chars().all(|c| c.is_ascii_hexdigit())) else { continue };
        let after = rest[16..].strip_prefix(" -->").and_then(|r| r.strip_prefix("\r\n").or_else(|| r.strip_prefix('\n')));
        // (in a list item or a quotation, behind the blanks or ">" its lines are set in by)
        let Some(style) = after.map(|r| r.trim_start_matches([' ', '\t', '>'])).filter(|r| r.starts_with(crate::emit::STYLE_OPEN)) else { continue };
        let Some(end) = style.find("-->") else { break };
        let whole = &style[..end + 3];
        let first = whole.lines().next().unwrap_or("");
        // (its lines without what they are set in by: written in again with the table)
        let bare: Vec<&str> = whole.lines().map(|l| l.trim_start_matches([' ', '\t', '>'])).collect();
        out.push((k.to_string(), first.contains(" by=\"").then(|| bare.join("\n"))));
    }
    out
}

/// The reader's own style of a table (`KEY.style` among the corrections),
/// as it stands in the text.
pub(crate) fn read_table_style(k: &str) -> Option<String> {
    let t = std::fs::read_to_string(correction_file(&format!("{k}.style"))?).ok()?;
    let t = t.trim_end();
    (t.starts_with(crate::emit::STYLE_OPEN) && t.ends_with("-->") && t.lines().next().is_some_and(|l| l.contains(" by=\""))).then(|| t.to_string())
}

/// The reader's table, changed as a whole (`KEY.whole` among the
/// corrections: the table, and mdBun's mark on its last line).
pub(crate) fn read_whole_table(k: &str) -> Option<(String, String)> {
    let t = std::fs::read_to_string(correction_file(&format!("{k}.whole"))?).ok()?;
    let (html, mark) = t.trim_end().rsplit_once('\n')?;
    let html = html.trim_end();
    (html.starts_with("<table") && html.ends_with("</table>") && mdbun_mark(mark).is_some_and(|m| m.len() == mark.len())).then(|| (html.to_string(), mark.to_string()))
}

/// How the picture under each table that carries a key stands in a
/// Markdown text: "KEY.picture" and "open" (shown), "closed" (folded away:
/// `<details>` without `open`) or "removed".
pub fn marked_table_pictures(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("<!-- pdf2md:table ") {
        rest = &rest[i + 18..];
        let Some(k) = rest.get(..16).filter(|k| k.chars().all(|c| c.is_ascii_hexdigit())) else { continue };
        let Some(end) = rest.find("</table>") else { break };
        rest = &rest[end + 8..];
        // (behind mdBun's mark of a table changed as a whole)
        let after = match table_mark(rest) {
            Some(m) => &rest[rest.find(m).map_or(0, |i| i + m.len())..],
            None => rest,
        };
        let after = after.trim_start();
        let state = match after.strip_prefix("<details") {
            Some(tag) if tag.split('>').next().is_some_and(|t| t.contains("open")) => "open",
            Some(_) => "closed",
            None => "removed",
        };
        out.push((format!("{k}.picture"), state.to_string()));
    }
    out
}

/// How the reader left the picture under a table, if not shown: "closed"
/// or "removed".
pub(crate) fn read_picture_state(table: &str) -> Option<String> {
    let t = std::fs::read_to_string(correction_file(&format!("{table}.picture"))?).ok()?;
    let t = t.trim();
    matches!(t, "closed" | "removed").then(|| t.to_string())
}

pub(crate) fn read_correction(k: &str) -> Option<String> {
    let t = std::fs::read_to_string(correction_file(&format!("{k}.tex"))?).ok()?;
    let t = t.trim();
    (!t.is_empty()).then(|| t.to_string())
}

/// The reader's correction of program code read from a picture (`KEY.code`
/// among the corrections; the text as it stands between the fences).
pub(crate) fn read_code_correction(k: &str) -> Option<String> {
    let t = std::fs::read_to_string(correction_file(&format!("{k}.code"))?).ok()?;
    let t = t.trim_end();
    (!t.trim().is_empty()).then(|| t.to_string())
}

/// What stands above program code read from a picture, before the
/// picture's key: `<!-- pdf2md:code KEY -->`, an empty line, the fence.
pub const CODE_MARK: &str = "<!-- pdf2md:code ";

/// The marked code blocks of a Markdown text: picture key and the text
/// between the fences. (In a bulleted item the block is set in under its
/// bullet: read as if it stood at the margin.)
pub fn marked_code(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find(CODE_MARK).map(|i| from + i) {
        from = at + CODE_MARK.len();
        let Some(k) = text.get(from..from + 16).filter(|k| k.chars().all(|c| c.is_ascii_hexdigit())) else { continue };
        let indent = &text[text[..at].rfind('\n').map_or(0, |i| i + 1)..at];
        let Some(rest) = text[from + 16..].strip_prefix(" -->\n").filter(|_| indent.chars().all(|c| c == ' ')) else { continue };
        let mut lines = rest.split('\n').map(|l| l.strip_prefix(indent).unwrap_or(l)).skip_while(|l| l.trim().is_empty());
        if lines.next() != Some("```") {
            continue;
        }
        let mut body: Vec<&str> = Vec::new();
        let mut closed = false;
        for l in lines {
            if l == "```" {
                closed = true;
                break;
            }
            body.push(l);
        }
        if closed {
            out.push((k.to_string(), body.join("\n")));
        }
    }
    out
}

/// Program code on one line, as the record of what was written keeps it.
fn one_line(code: &str) -> String {
    code.trim_end().replace('\\', "\\\\").replace('\n', "\\n")
}

/// The mark mdBun puts behind an equation that the reader changed to
/// improve on the original, not to match it (mdBun shows such an equation
/// in a colour of its own): right behind a formula in a sentence, behind
/// its picture's mark; on the line under a displayed one.
pub const IMPROVED: &str = "<!-- mdBun:improved -->";

/// mdBun's mark at the start of this text, all of it. The mark says more
/// than that the equation was improved: who changed it and what it was
/// before (`<!-- mdBun:improved by="Ann" was="E = m c^{3}" -->`), and an
/// equation changed to match the original has one too
/// (`<!-- mdBun:corrected by="Ann" was="…" -->`). It is of one line, and
/// kept as it stands: what it says is mdBun's to read.
pub fn mdbun_mark(t: &str) -> Option<&str> {
    let rest = ["<!-- mdBun:improved", "<!-- mdBun:corrected"].iter().find_map(|p| t.strip_prefix(p))?;
    let line = rest.split('\n').next().unwrap_or("");
    let end = line.find(" -->")?;
    (end == 0 || line.starts_with(' ')).then(|| &t[..t.len() - rest.len() + end + 4])
}

/// mdBun's mark of the equation of this picture, if the reader's change
/// of it has one. Kept by picture like the correction itself, in a file
/// beside it (`KEY.mark`; an empty `KEY.improved`, as the mark was kept
/// when it said nothing more, is [`IMPROVED`]).
pub(crate) fn read_mark(k: &str) -> Option<String> {
    // (an empty `KEY.mark`: the reader took the mark away; it stays, so
    // that a copy in the folder all books once shared is not taken again)
    if let Ok(t) = std::fs::read_to_string(correction_file(&format!("{k}.mark"))?) {
        let t = t.trim();
        return mdbun_mark(t).is_some_and(|m| m.len() == t.len()).then(|| t.to_string());
    }
    correction_file(&format!("{k}.improved"))?.exists().then(|| IMPROVED.to_string())
}

/// Before a book is converted again: find the equations the reader has
/// corrected by hand in the old Markdown (each displayed equation read
/// from an image carries `<!-- pdf2md:eq KEY -->` above it) and keep each
/// correction for that image. Returns how many were kept. Where the
/// chapter files and book.md disagree, the most recently changed file wins.
pub fn collect_corrections(dir: &std::path::Path) -> usize {
    use_book(dir);
    let cdir = dir.join(CORRECTIONS);
    let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
    // what pdf2md wrote there for each equation (see `record_written`)
    let written_then = read_written(dir);
    // image -> (time of the file, LaTeX as it stands there)
    let mut found: HashMap<String, (std::time::SystemTime, String)> = HashMap::new();
    // image -> (time of the file, mdBun's mark of the change as it stands there)
    let mut improved: HashMap<String, (std::time::SystemTime, Option<String>)> = HashMap::new();
    // image -> (time of the file, program code as it stands there)
    let mut codes: HashMap<String, (std::time::SystemTime, String)> = HashMap::new();
    for e in entries.flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "md") {
            continue;
        }
        let (Ok(text), Ok(meta)) = (std::fs::read_to_string(&p), e.metadata()) else { continue };
        let time = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
        // (program code read from a picture: changed if it is not what the
        // conversion wrote; only with the record of that)
        if let Some(w) = &written_then {
            for (k, code) in marked_code(&text) {
                if w.get(&format!("{k}.code")).is_none_or(|was| *was == one_line(&code)) {
                    continue;
                }
                if codes.get(&k).is_none_or(|(t, _)| *t < time) {
                    codes.insert(k, (time, code));
                }
            }
        }
        for (k, latex, marked) in marked_and_improved(&text) {
            // (mdBun's mark of the change: put there, changed or taken
            // away since the conversion wrote the file)
            let was = match &written_then {
                Some(w) => w.get(&format!("{k}.mark")).cloned().or_else(|| w.contains_key(&format!("{k}.improved")).then(|| IMPROVED.to_string())),
                None => read_mark(&k),
            };
            if marked != was && improved.get(&k).is_none_or(|(t, _)| *t < time) {
                improved.insert(k.clone(), (time, marked));
            }
            let changed = match &written_then {
                // compared with exactly what was written
                Some(w) => w.get(&k).is_some_and(|w| *w != norm(&latex)),
                // a folder from before the record: compared with the current
                // reading, and only while the picture is still read as math
                // (a reading that became code or a drawing is no correction)
                None => {
                    let now = read_correction(&k).or_else(|| cache_dir().and_then(|d| read_cached(&d, &k)).and_then(|r| match r {
                        Reading::Latex(t) => Some(t),
                        _ => None,
                    }));
                    now.is_some_and(|w| norm(&w) != norm(&latex))
                }
            };
            if !changed {
                continue;
            }
            match found.get(&k) {
                Some((t, _)) if *t >= time => {}
                _ => {
                    found.insert(k, (time, latex));
                }
            }
        }
    }
    // The cells of tables the reader corrected: each cell that is not
    // what the conversion wrote there (only with the record of that: a
    // table has no reading to compare with).
    let mut cells: HashMap<String, (std::time::SystemTime, String)> = HashMap::new();
    let mut pictures: HashMap<String, (std::time::SystemTime, String)> = HashMap::new();
    // table -> (time of the file, the table changed as a whole and its mark; none: given back)
    let mut wholes: HashMap<String, (std::time::SystemTime, Option<(String, String)>)> = HashMap::new();
    // table -> (time of the file, the reader's style of it; none: the conversion's)
    let mut styles: HashMap<String, (std::time::SystemTime, Option<String>)> = HashMap::new();
    if let (Some(written), Ok(entries)) = (&written_then, std::fs::read_dir(dir)) {
        for e in entries.flatten() {
            let p = e.path();
            if p.extension().is_none_or(|x| x != "md") {
                continue;
            }
            let (Ok(text), Ok(meta)) = (std::fs::read_to_string(&p), e.metadata()) else { continue };
            let time = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
            for (id, cell) in marked_tables(&text) {
                // (the same but for where its links go: book.md links into
                // itself, a chapter's file to the chapters' files)
                if written.get(&id).is_none_or(|w| same_but_links(w, &norm(&cell))) {
                    continue;
                }
                match cells.get(&id) {
                    Some((t, _)) if *t >= time => {}
                    _ => {
                        cells.insert(id, (time, cell));
                    }
                }
            }
            // (and a table changed as a whole, or given back to the reading:
            // its mark taken away where the conversion wrote one)
            for (k, html, mark) in keyed_tables(&text) {
                let now = mark.map(|m| (html, m));
                let then = (written.get(&format!("{k}.whole")), written.get(&format!("{k}.wholemark")));
                let same = match (&now, then) {
                    (Some((h, m)), (Some(wh), Some(wm))) => same_but_links(wh, &norm(h)) && wm == m,
                    (None, (None, _)) => true,
                    _ => false,
                };
                if same {
                    continue;
                }
                match wholes.get(&k) {
                    Some((t, _)) if *t >= time => {}
                    _ => {
                        wholes.insert(k, (time, now));
                    }
                }
            }
            // (and the style of a table: the reader's, or the conversion's again)
            for (k, style) in marked_table_styles(&text) {
                match styles.get(&k) {
                    Some((t, _)) if *t >= time => {}
                    _ => {
                        styles.insert(k, (time, style));
                    }
                }
            }
            // (and the picture under a table: folded away, taken out, or shown again)
            for (id, state) in marked_table_pictures(&text) {
                if written.get(&id).is_none_or(|w| *w == state) {
                    continue;
                }
                match pictures.get(&id) {
                    Some((t, _)) if *t >= time => {}
                    _ => {
                        pictures.insert(id, (time, state));
                    }
                }
            }
        }
    }
    // (a style the reader gave back to the conversion: its file goes)
    for (k, (_, style)) in &styles {
        if style.is_none() {
            let _ = std::fs::remove_file(cdir.join(format!("{k}.style")));
        }
    }
    styles.retain(|_, (_, s)| s.is_some());
    if (found.is_empty() && cells.is_empty() && pictures.is_empty() && improved.is_empty() && codes.is_empty() && wholes.is_empty() && styles.is_empty()) || std::fs::create_dir_all(&cdir).is_err() {
        return 0;
    }
    let mut kept = 0;
    for (k, (_, style)) in &styles {
        if let Some(style) = style {
            kept += usize::from(std::fs::write(cdir.join(format!("{k}.style")), format!("{style}\n")).is_ok());
        }
    }
    for (k, (_, now)) in &wholes {
        let file = cdir.join(format!("{k}.whole"));
        kept += usize::from(match now {
            Some((html, mark)) => std::fs::write(&file, format!("{html}\n{mark}\n")).is_ok(),
            None => std::fs::remove_file(&file).is_ok(),
        });
    }
    for (k, (_, marked)) in &improved {
        // (as it was kept when it said nothing more)
        let _ = std::fs::remove_file(cdir.join(format!("{k}.improved")));
        // (no mark any more: an empty file says so, see `read_mark`)
        let file = cdir.join(format!("{k}.mark"));
        let done = std::fs::write(&file, marked.as_ref().map_or(String::new(), |m| format!("{m}\n"))).is_ok();
        kept += usize::from(done);
    }
    for (id, (_, state)) in &pictures {
        // (shown again: "open", which `read_picture_state` passes over)
        kept += usize::from(std::fs::write(cdir.join(id), format!("{state}\n")).is_ok());
    }
    found.iter().filter(|(k, (_, latex))| std::fs::write(cdir.join(format!("{k}.tex")), format!("{latex}\n")).is_ok()).count()
        + cells.iter().filter(|(id, (_, cell))| std::fs::write(cdir.join(format!("{id}.cell")), format!("{cell}\n")).is_ok()).count()
        + codes.iter().filter(|(k, (_, code))| std::fs::write(cdir.join(format!("{k}.code")), format!("{}\n", code.trim_end())).is_ok()).count()
        + kept
}

fn norm(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The marked equations of a Markdown text: picture key and LaTeX (without
/// its number), for displayed ones (`<!-- pdf2md:eq KEY -->` above the
/// ```` ```math ```` block) and ones inside sentences (the marker right
/// behind ``$`…`$``: in front, a marker that starts a paragraph would make
/// GitHub take the whole line for HTML and show it as it is).
///
/// A book written before formulas were put in GitHub's forms has them
/// between `$` and `$$`, the marker in front in sentences too: read as
/// well, the corrections made in it count.
pub fn marked_equations(text: &str) -> Vec<(String, String)> {
    marked_and_improved(text).into_iter().map(|(k, latex, _)| (k, latex)).collect()
}

/// The same, each with mdBun's mark of the reader's change behind it, if
/// it has one (see [`mdbun_mark`]).
fn marked_and_improved(text: &str) -> Vec<(String, String, Option<String>)> {
    use crate::emit::{DISPLAY_CLOSE, DISPLAY_OPEN, MATH_CLOSE, MATH_OPEN};
    // (What stands in a bulleted item is set in two spaces under its
    // bullet, the fences of an equation too: read as if it stood at the
    // margin, as the reader's notes are. Else such a block would not end
    // at its own fence.)
    let margin: String = text.split_inclusive('\n').map(|l| l.strip_prefix("  ").filter(|r| !r.starts_with(' ')).unwrap_or(l)).collect();
    let text = margin.as_str();
    const MARK: &str = "<!-- pdf2md:eq ";
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find(MARK).map(|i| from + i) {
        from = at + MARK.len();
        let Some(k) = text.get(from..from + 16).filter(|k| k.chars().all(|c| c.is_ascii_hexdigit())) else { continue };
        let after = text.get(from + 20..).unwrap_or("");
        let before = &text[..at];
        // (what follows the formula: the mark of an improvement, if any)
        let (latex, behind) = if let Some(inline) = before.strip_suffix(MATH_CLOSE) {
            let Some(start) = inline.rfind(MATH_OPEN) else { continue };
            (&inline[start + MATH_OPEN.len()..], after)
        } else if let Some(inline) = after.strip_prefix('$').filter(|i| !i.starts_with('$')) {
            let Some(end) = inline.find('$') else { break };
            from = text.len() - inline.len() + end;
            (&inline[..end], &inline[end + 1..])
        } else {
            let forms = [(DISPLAY_OPEN, DISPLAY_CLOSE), ("$$\n", "\n$$")];
            let Some((start, open, close)) = forms.iter().filter_map(|(o, c)| after.find(o).map(|i| (i, o, c))).min() else { break };
            let body = &after[start + open.len()..];
            let Some(end) = body.find(close) else { break };
            from = text.len() - body.len() + end;
            // (on the line under the block)
            let under = &body[end + close.len()..];
            (&body[..end], under.strip_prefix('\n').unwrap_or(under))
        };
        out.push((k.to_string(), strip_numbers(latex), mdbun_mark(behind).map(str::to_string)));
    }
    out
}

/// The record of what a conversion wrote for each marked equation, kept in
/// the book folder (`.pdf2md-written`: key, tab, LaTeX on one line), so the
/// next conversion can tell the reader's edits from improved readings.
const WRITTEN: &str = ".pdf2md-written";

pub fn record_written(dir: &std::path::Path, texts: &[&str]) -> std::io::Result<()> {
    let mut seen = std::collections::HashSet::new();
    let mut s = String::new();
    for t in texts {
        for (k, latex, improved) in marked_and_improved(t) {
            if seen.insert(k.clone()) {
                s.push_str(&format!("{k}\t{}\n", norm(&latex)));
                // (written with mdBun's mark: so the mark changed or
                // taken away later is known for the reader's doing)
                if let Some(m) = improved {
                    s.push_str(&format!("{k}.mark\t{m}\n"));
                }
            }
        }
    }
    // (and program code read from a picture: "KEY.code", on one line)
    for t in texts {
        for (k, code) in marked_code(t) {
            let id = format!("{k}.code");
            if seen.insert(id.clone()) {
                s.push_str(&format!("{id}\t{}\n", one_line(&code)));
            }
        }
    }
    // (and each cell of each table that has a key: "KEY.row.column")
    for t in texts {
        for (id, cell) in marked_tables(t) {
            if seen.insert(id.clone()) {
                s.push_str(&format!("{id}\t{}\n", norm(&cell)));
            }
        }
    }
    // (and each table changed as a whole: "KEY.whole", and its mark)
    for t in texts {
        for (k, html, mark) in marked_whole_tables(t) {
            if seen.insert(format!("{k}.whole")) {
                s.push_str(&format!("{k}.whole\t{}\n{k}.wholemark\t{mark}\n", norm(&html)));
            }
        }
    }
    // (and how the picture under each such table was written)
    for t in texts {
        for (id, state) in marked_table_pictures(t) {
            if state != "removed" && seen.insert(id.clone()) {
                s.push_str(&format!("{id}\t{state}\n"));
            }
        }
    }
    if s.is_empty() {
        // no equation pictures (a TeX book): nothing to record
        let _ = std::fs::remove_file(dir.join(WRITTEN));
        return Ok(());
    }
    crate::emit::write_changed(&dir.join(WRITTEN), s)
}

fn read_written(dir: &std::path::Path) -> Option<HashMap<String, String>> {
    let t = std::fs::read_to_string(dir.join(WRITTEN)).ok()?;
    Some(t.lines().filter_map(|l| l.split_once('\t')).map(|(k, v)| (k.to_string(), v.to_string())).collect())
}

fn cache_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))?;
    Some(base.join("pdf2md").join("ocr"))
}

/// The Python that has the model installed: `PDF2MD_OCR_PYTHON`, or the
/// environment set up as the README describes.
fn python() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("PDF2MD_OCR_PYTHON") {
        return Some(PathBuf::from(p));
    }
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let p = home.join(".local/share/pdf2md/ocr/.venv/bin/python");
    p.exists().then_some(p)
}

/// The Python that has the third reader installed: `PDF2MD_CONFIRM_PYTHON`
/// (set empty: no third reader), or the environment set up as the README
/// describes. Without it nothing is confirmed, and nothing else changes.
pub(crate) fn confirm_python() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("PDF2MD_CONFIRM_PYTHON") {
        return (!p.is_empty()).then(|| PathBuf::from(p));
    }
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let p = home.join(".local/share/pdf2md/confirm/.venv/bin/python");
    p.exists().then_some(p)
}

/// A reader's script, written where it is run from (a folder of the cache
/// that every conversion shares): only if it is not there as it should be,
/// and then under another name first and renamed, so that a script is
/// whole whenever it is read. Written in place at each run, a script was
/// read half written when several books were converted at once: Python
/// ran an empty file, said nothing, and the equations of one PDF stayed
/// unread without a word.
pub(crate) fn put_script(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(path).is_ok_and(|t| t == text) {
        return Ok(());
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}", std::process::id()));
    let part = path.with_file_name(name);
    std::fs::write(&part, text)?;
    std::fs::rename(&part, path)
}

/// The mark of a reading, by which a confirmation is known to be of it.
fn confirm_stamp(written: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in written.trim().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

/// The reading to write in place of `written`, where the third reader
/// shows another formula than it and an earlier reading of the equation's
/// picture shows that same formula (see `math_confirm.py`): that earlier
/// reading. Not for an equation the reader has corrected or marked.
pub fn taken_reading(k: &str, written: &str) -> Option<String> {
    if read_correction(k).is_some() || read_mark(k).is_some() {
        return None;
    }
    let t = std::fs::read_to_string(cache_dir()?.join(format!("{k}.confirm"))).ok()?;
    let mut lines = t.lines();
    if lines.next() != Some(CONFIRM_RULES) || lines.next() != Some("take") || lines.next() != Some(confirm_stamp(written).as_str()) {
        return None;
    }
    let reading = lines.collect::<Vec<_>>().join("\n");
    let reading = tidy_reading(reading.trim());
    (!reading.trim().is_empty()).then_some(reading)
}

/// The doubtful equations are shown to a third reader, of another family
/// than the two that read them (`math_confirm.py`): where it shows the
/// formula that is written, the equation is confirmed and leaves the list
/// of equations to check ([`needs_check`]). It changes nothing: where it
/// shows something else the equation stays on the list. `items` are the
/// equations as they are written, `(key, LaTeX)`; `picture` gives an
/// equation's picture. A confirmation is of one reading: of another
/// reading of the equation, or by older rules, it is dropped.
fn confirm(dir: &std::path::Path, items: &[(String, String)], picture: &dyn Fn(&str) -> Option<Vec<u8>>) {
    let stamp_of = confirm_stamp;
    let mut todo: Vec<(&str, &str, String)> = Vec::new();
    for (k, written) in items {
        let stamp = stamp_of(written);
        let file = dir.join(format!("{k}.confirm"));
        if let Ok(t) = std::fs::read_to_string(&file) {
            let mut lines = t.lines();
            if lines.next() == Some(CONFIRM_RULES) && lines.nth(1) == Some(stamp.as_str()) {
                continue;
            }
            let _ = std::fs::remove_file(&file);
        }
        if doubt(k).is_some() && !todo.iter().any(|(t, _, _)| t == k) {
            todo.push((k, written, stamp));
        }
    }
    if todo.is_empty() {
        return;
    }
    let Some(py) = confirm_python() else { return };
    let pending = dir.join("pending-confirm");
    if std::fs::create_dir_all(&pending).is_err() {
        return;
    }
    let mut sent = Vec::new();
    for (k, written, stamp) in &todo {
        let Some(png) = picture(k) else { continue };
        if std::fs::write(pending.join(format!("{k}.png")), png).is_ok() && std::fs::write(pending.join(format!("{k}.tex")), written).is_ok() && std::fs::write(pending.join(format!("{k}.stamp")), stamp).is_ok() {
            sent.push(*k);
        }
    }
    if sent.is_empty() {
        return;
    }
    let script = dir.join("math_confirm.py");
    let _ = put_script(&script, CONFIRM_SCRIPT);
    let _ = put_script(&dir.join("math_check.py"), CHECK_SCRIPT);
    let _ = put_script(&dir.join("math_ocr.py"), SCRIPT);
    let _ = put_script(&dir.join("math_bold.py"), BOLD_SCRIPT);
    eprintln!("Showing {} doubtful equations to a third reader…", sent.len());
    crate::progress::report(Step::Check, 0, sent.len());
    if !run_recognizer(Command::new(&py).arg(&script).arg(&pending).arg(dir)) {
        eprintln!("The third reader failed; the doubtful equations stay on the list to check.");
    }
    for k in sent {
        for ext in ["png", "tex", "stamp"] {
            let _ = std::fs::remove_file(pending.join(format!("{k}.{ext}")));
        }
    }
}

/// A recognizer's LaTeX as it is written: without the equation's number,
/// a table of one cell unwrapped, its rows lined up at their signs.
pub(crate) fn tidy_reading(t: &str) -> String {
    align_rows(&unglue(unwrap_cell(&strip_numbers(t))))
}

fn read_cached(dir: &std::path::Path, k: &str) -> Option<Reading> {
    let t = std::fs::read_to_string(dir.join(format!("{k}.tex"))).ok()?;
    if let Some(code) = t.strip_prefix("%CODE\n") {
        // (as the page reader's recognizer read it, where that is
        // installed: it reads program text better than the plain reader)
        let best = std::fs::read_to_string(dir.join(format!("{k}.best"))).unwrap_or_default();
        let code = best.strip_prefix("%CODE\n").filter(|b| !b.trim().is_empty()).unwrap_or(code);
        return Some(Reading::Code(code.trim_end().to_string()));
    }
    let t = t.trim();
    if t == "%DRAWING" {
        Some(Reading::Drawing)
    } else if t == "%UNREADABLE" {
        Some(Reading::Unreadable)
    } else if t.is_empty() {
        None
    } else if t.contains("\\includegraphics") {
        // (a "formula" that names a picture file: the recognizer saw a
        // drawing, one too faint for the test of drawings)
        Some(Reading::Drawing)
    } else {
        // (the reading chosen from the two recognizers', where it is not
        // the math recognizer's own)
        let best = std::fs::read_to_string(dir.join(format!("{k}.best"))).unwrap_or_default();
        // (not one kept from when the picture was taken for program code)
        let t = if best.trim().is_empty() || best.starts_with('%') { t } else { best.trim() };
        let latex = align_rows(&ellipses(&unglue(unwrap_cell(&strip_numbers(t)))));
        // words set small under parts of the equation, found in the image
        let labels: Vec<(f32, String)> = std::fs::read_to_string(dir.join(format!("{k}.labels")))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .filter_map(|(at, word)| Some((at.trim().parse().ok()?, word.trim().to_string())))
            .collect();
        Some(Reading::Latex(with_labels(&latex, &labels)))
    }
}

/// An equation with words set small under parts of it ("bra" and "ket"
/// under the two halves of a product), each word centred where it stands
/// in the image: `labels` gives the middle of each word as a fraction of
/// the equation's width. The words go in a second row, each moved to its
/// place from the left edge; how wide the equation comes out is estimated
/// (`measure`), so a word may stand a little off.
fn with_labels(latex: &str, labels: &[(f32, String)]) -> String {
    if labels.is_empty() {
        return latex.to_string();
    }
    // The page reader reads the whole picture and gives the small words
    // once more, as text beside the formula ("… \quad \text{bra ket}"):
    // they are these words, which stand under the equation, not beside it
    // (and would count into its width, moving every word to the right).
    let beside = |part: &&str| {
        let words = part.trim().strip_prefix("\\text{").and_then(|t| t.strip_suffix('}'));
        words.is_some_and(|w| !w.trim().is_empty() && w.split_whitespace().all(|w| labels.iter().any(|(_, l)| l == w)))
    };
    let parts: Vec<&str> = latex.split(" \\quad ").collect();
    let kept: Vec<&str> = parts.iter().filter(|p| !beside(p)).copied().collect();
    let latex = if kept.is_empty() || kept.len() == parts.len() { latex.to_string() } else { kept.join(" \\quad ").trim().to_string() };
    let latex = latex.as_str();
    // (an equation of several rows has no one width to measure along)
    if latex.contains("\\\\") || latex.contains("\\begin") {
        return latex.to_string();
    }
    let width = crate::measure::math_em(latex);
    let row: String = labels
        .iter()
        .map(|(at, word)| {
            let word: String = word.chars().filter(|c| !matches!(c, '\\' | '{' | '}' | '$' | '%' | '#' | '&' | '_' | '^' | '~')).collect();
            format!("\\mathrlap{{\\kern{:.2}em\\mathclap{{\\scriptsize\\text{{{word}}}}}}}", (at * width).max(0.0))
        })
        .collect();
    format!("\\begin{{array}}{{l}}\n{latex} \\\\[-0.2em]\n{row}\n\\end{{array}}")
}

/// An equation image never holds the equation's number (that is text
/// beside it); a \tag{…} or \label{…} in a reading is the model's
/// invention, and would clash with the real number.
fn strip_numbers(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut rest = t;
    // (the number as pdf2md writes it, and as it wrote it before)
    while let Some(i) = [crate::emit::NUMBER_OPEN, "\\tag*{", "\\tag{", "\\label{"].iter().filter_map(|p| rest.find(p).map(|i| (i, p.len()))).min() {
        let (i, len) = i;
        out.push_str(&rest[..i]);
        let after = &rest[i + len..];
        rest = after.find('}').map_or("", |j| &after[j + 1..]);
    }
    out.push_str(rest);
    out.trim().to_string()
}

/// A table of one cell ("\begin{array}{l}{{\frac{1}{2}}}\end{array}", as
/// the model sometimes writes a small fraction) is just what is in it.
fn unwrap_cell(t: &str) -> &str {
    let inner = t.strip_prefix("\\begin{array}{").and_then(|r| r.split_once('}')).and_then(|(cols, r)| {
        (cols.len() == 1).then_some(r)?.strip_suffix("\\end{array}")
    });
    match inner {
        Some(cell) if !cell.contains("\\\\") && !cell.contains('&') && !cell.contains("\\begin{") => cell.trim(),
        _ => t,
    }
}

/// Commands that stand between the two sides of an equation, like "=".
const RELATIONS: [&str; 16] = [
    "approx", "simeq", "equiv", "sim", "cong", "propto", "neq", "ne", "leq", "geq", "le", "ge", "to", "rightarrow",
    "Rightarrow", "longrightarrow",
];
/// Commands a continued right-hand side starts with, like "+".
const OPERATORS: [&str; 5] = ["times", "cdot", "pm", "mp", "cdots"];

/// Where the first "=" (or other relation) outside all brackets is.
fn top_relation(row: &str) -> Option<usize> {
    let b = row.as_bytes();
    let (mut depth, mut i) = (0i32, 0);
    while i < b.len() {
        match b[i] {
            b'\\' => {
                let n = b[i + 1..].iter().take_while(|c| c.is_ascii_alphabetic()).count();
                let name = &row[i + 1..i + 1 + n];
                match name {
                    "left" | "begin" => depth += 1,
                    "right" | "end" => depth = (depth - 1).max(0),
                    _ if depth == 0 && RELATIONS.contains(&name) => return Some(i),
                    _ => {}
                }
                if matches!(name, "left" | "right") {
                    // the bracket after it is counted by the command
                    i += 1 + n;
                    while i < b.len() && b[i] == b' ' {
                        i += 1;
                    }
                    i += if b.get(i) == Some(&b'\\') { 2 } else { 1 };
                    continue;
                }
                // "\\{", "\\,": two characters
                i += 1 + n.max(1);
                continue;
            }
            b'{' | b'(' | b'[' => depth += 1,
            b'}' | b')' | b']' => depth = (depth - 1).max(0),
            b'=' if depth == 0 => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

/// Does the row go on with the equation of the row above: with a relation
/// ("= …", 1) or inside its right-hand side ("+ …", "× …", 2)?
fn continues(row: &str) -> u8 {
    if top_relation(row) == Some(0) {
        return 1;
    }
    let name: String = row.strip_prefix('\\').unwrap_or("").chars().take_while(char::is_ascii_alphabetic).collect();
    if row.starts_with(['+', '-']) || OPERATORS.contains(&name.as_str()) {
        2
    } else {
        0
    }
}

/// The rows of an equation read line by line, without the full stops the
/// math recognizer added: it ends a line read by itself with one now and
/// then, as most equations it has seen end. A stop is the recognizer's
/// where the next row goes on with the equation ("= …", "+ …"), or where
/// it stands behind the row's own comma.
fn without_added_stops(rows: &[&str]) -> Vec<String> {
    const STOP: &str = "\\text{.}";
    (0..rows.len())
        .map(|i| {
            let row = rows[i].trim_end();
            let Some(head) = row.strip_suffix(STOP).map(str::trim_end) else { return rows[i].to_string() };
            let goes_on = rows.get(i + 1).is_some_and(|next| continues(next.trim_start()) != 0);
            if goes_on || head.ends_with(',') { head.to_string() } else { rows[i].to_string() }
        })
        .collect()
}

/// An equation read line by line (see `math_ocr.py`): its rows lined up
/// at the "=", as in the book. A row that goes on with "=" has it under
/// the "=" of the first row, a row that goes on with "+" or "×" starts to
/// the right of it, and a second equation has its own "=" there. When the
/// first row has no "=" (a long left-hand side), the rows that go on are
/// set in a little instead.
pub(crate) fn align_rows(t: &str) -> String {
    if let Some(body) = t.strip_prefix("\\begin{aligned}\n& ").and_then(|b| b.strip_suffix("\n\\end{aligned}")) {
        let rows: Vec<&str> = body.split(" \\\\\n& ").collect();
        return aligned(&rows);
    }
    // the model's own table of rows: see `array_rows`
    match array_rows(t) {
        Some(rows) => aligned(&rows.iter().map(String::as_str).collect::<Vec<_>>()),
        None => t.to_string(),
    }
}

fn aligned(rows: &[&str]) -> String {
    let rows = without_added_stops(rows);
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let rows = rows.as_slice();
    let lined_up = top_relation(rows[0]).is_some_and(|i| i > 0);
    let rows: Vec<String> = rows
        .iter()
        .map(|row| match (continues(row), top_relation(row)) {
            (1, _) if lined_up => format!("&{row}"),
            (2, _) if lined_up => format!("&\\quad {row}"),
            (0, Some(i)) if lined_up => format!("{}&{}", &row[..i], &row[i..]),
            (0, _) => format!("& {row}"),
            _ => format!("&\\quad {row}"),
        })
        .collect();
    // Words set apart at the end of every row ("SI", "Gaussian": what the
    // row is of) stand in a column of their own, as in the book.
    let label = |row: &str| -> Option<usize> {
        let at = row.rfind("\\qquad")?;
        let tail = row[at + 6..].trim().trim_end_matches(['.', ',']);
        let inner = ["\\mathrm{", "\\text{", "\\mathbf{", "\\textbf{"].iter().find_map(|w| tail.strip_prefix(w)?.strip_suffix('}'))?;
        (!inner.is_empty() && inner.chars().all(|c| c.is_alphabetic() || c == ' ' || c == '~')).then_some(at)
    };
    let rows: Vec<String> = if rows.len() >= 2 && rows.iter().all(|r| label(r).is_some()) {
        rows.iter().map(|r| label(r).map_or(r.clone(), |at| format!("{}&&{}", r[..at].trim_end(), r[at + 6..].trim_start()))).collect()
    } else {
        rows
    };
    format!("\\begin{{aligned}}\n{}\n\\end{{aligned}}", rows.join(" \\\\\n"))
}

/// The pieces of `t` between the separators (`\\` or `&`) that stand
/// outside all braces and inner environments.
fn split_top<'a>(t: &'a str, sep: &str) -> Vec<&'a str> {
    let b = t.as_bytes();
    let (mut depth, mut i, mut start) = (0i32, 0, 0);
    let mut out = Vec::new();
    while i < b.len() {
        if depth == 0 && t[i..].starts_with(sep) {
            out.push(&t[start..i]);
            i += sep.len();
            start = i;
            continue;
        }
        match b[i] {
            b'\\' => {
                if t[i..].starts_with("\\begin{") {
                    depth += 1;
                } else if t[i..].starts_with("\\end{") {
                    depth -= 1;
                }
                // "\\{", "\\&", "\\\\" are two characters
                i += 2;
                continue;
            }
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    out.push(&t[start.min(t.len())..]);
    out
}

/// What a cell holds, without the braces the model wraps it in ("{{x}}")
/// and without an empty group at its start ("{}=").
fn cell(t: &str) -> &str {
    let mut t = t.trim();
    loop {
        let wrapped = t.starts_with('{') && t.ends_with('}') && t.len() >= 2 && {
            // the first brace closes at the end, not before
            let (mut d, mut closes_at_end) = (0, true);
            let b = t.as_bytes();
            let mut i = 0;
            while i < b.len() {
                match b[i] {
                    b'\\' => i += 1,
                    b'{' => d += 1,
                    b'}' => {
                        d -= 1;
                        if d == 0 && i + 1 < b.len() {
                            closes_at_end = false;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            closes_at_end
        };
        if wrapped {
            t = t[1..t.len() - 1].trim();
        } else if let Some(r) = t.strip_prefix("{}") {
            t = r.trim();
        } else if t == "\\" || t == "\\ " {
            return "";
        } else {
            return t;
        }
    }
}

/// A reading that is one table of rows — the model writes a multi-line
/// equation as `\begin{array}{r l} … \end{array}`, often with the rows cut
/// into columns unevenly (the first row all in the left column, the second
/// in the right one), so that the "=" of the rows do not meet. The rows,
/// each as one piece, to be lined up at the "=" like rows read one by one.
/// None for a real table: columns that are not cut at the "=", or rows
/// that are no equations at all.
fn array_rows(t: &str) -> Option<Vec<String>> {
    let rest = t.trim().strip_prefix("\\begin{array}{")?;
    let (cols, rest) = rest.split_once('}')?;
    let cols: String = cols.chars().filter(|c| !c.is_whitespace()).collect();
    if !matches!(cols.as_str(), "c" | "l" | "r" | "rl" | "rcl") {
        return None;
    }
    // the table is the whole reading (but for a full stop after it)
    let end = rest.rfind("\\end{array}")?;
    let (body, after) = (&rest[..end], rest[end + "\\end{array}".len()..].trim());
    if !after.chars().all(|c| ".,;".contains(c)) || body.matches("\\begin{array}").count() != body.matches("\\end{array}").count() {
        return None;
    }
    let mut rows: Vec<String> = Vec::new();
    let mut at_relation = true;
    for row in split_top(body, "\\\\") {
        let cells: Vec<&str> = split_top(row, "&").into_iter().map(cell).collect();
        // columns cut somewhere else than before a "=": a table
        // (in "a & = & b" the "=" has a column of its own)
        let lone_relation = |c: &str| continues(c) == 1 && c.len() <= 8;
        if (1..cells.len()).any(|k| !cells[k].is_empty() && continues(cells[k]) == 0 && !lone_relation(cells[k - 1])) {
            at_relation = false;
        }
        let row = cells.into_iter().filter(|c| !c.is_empty()).collect::<Vec<_>>().join(" ");
        if !row.is_empty() {
            rows.push(row);
        }
    }
    if let Some(last) = rows.last_mut() {
        last.push_str(after);
    }
    let equations = rows.iter().any(|r| top_relation(r).is_some());
    (rows.len() >= 2 && at_relation && equations).then_some(rows)
}

/// Every command KaTeX knows (taken from its source), one per line.
const LATEX_COMMANDS: &str = include_str!("latex_commands.txt");

/// Three full stops in a formula are the ellipsis the page prints ("1, 2,
/// 3, …"): written `\\ldots`, as LaTeX sets it (three stops in math mode
/// stand apart like full stops). One recognizer writes the ellipsis one
/// way, the other the other way. Words in `\\text{…}` are left alone.
fn ellipses(t: &str) -> String {
    if !t.contains("...") {
        return t.to_string();
    }
    let b = t.as_bytes();
    let mut out = String::with_capacity(t.len() + 8);
    // (the depth of braces at which each \\text-like group opened)
    let mut text_groups: Vec<usize> = Vec::new();
    let mut depth = 0usize;
    let mut text_next = false;
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'\\' {
            let name: String = t[i + 1..].chars().take_while(|c| c.is_ascii_alphabetic()).collect();
            let len = if name.is_empty() { t[i + 1..].chars().next().map_or(0, |c| c.len_utf8()) } else { name.len() };
            text_next = matches!(name.as_str(), "text" | "textrm" | "textit" | "textbf" | "mbox" | "mathrm" | "operatorname");
            out.push_str(&t[i..i + 1 + len]);
            i += 1 + len;
            continue;
        }
        if c == b'{' {
            depth += 1;
            if text_next {
                text_groups.push(depth);
            }
        } else if c == b'}' {
            if text_groups.last() == Some(&depth) {
                text_groups.pop();
            }
            depth = depth.saturating_sub(1);
        }
        if !c.is_ascii_whitespace() {
            text_next = false;
        }
        // (four stops: the ellipsis and a full stop)
        if t[i..].starts_with("...") && !t[i + 3..].starts_with("..") && (i == 0 || b[i - 1] != b'.') && text_groups.is_empty() {
            out.push_str("\\ldots");
            i += 3;
            if t[i..].starts_with(|c: char| c.is_ascii_alphabetic()) {
                out.push(' ');
            }
            continue;
        }
        let ch = t[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// A command glued to the letters after it ("\\cdotb" for "\\cdot b"): the
/// model sometimes leaves out the space. When a command name is no command
/// but starts with one, followed by letters, a space goes between them.
fn unglue(t: &str) -> String {
    use std::sync::OnceLock;
    static KNOWN: OnceLock<std::collections::HashSet<&'static str>> = OnceLock::new();
    let known = KNOWN.get_or_init(|| LATEX_COMMANDS.lines().map(str::trim).filter(|l| !l.is_empty()).collect());
    let mut out = String::with_capacity(t.len() + 8);
    let mut rest = t;
    while let Some(i) = rest.find('\\') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let name_len = after.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(after.len());
        let name = &after[..name_len];
        if name_len == 0 {
            // "\\\\", "\\{", "\\,": not a name
            let c = after.chars().next().map_or(0, char::len_utf8);
            out.push_str(&rest[i..i + 1 + c]);
            rest = &after[c..];
            continue;
        }
        let fixed = if known.contains(name) {
            None
        } else {
            // the longest command it starts with
            (1..name.len()).rev().map(|k| &name[..k]).find(|p| known.contains(p))
        };
        match fixed {
            Some(p) => out.push_str(&format!("\\{p} {}", &name[p.len()..])),
            None => out.push_str(&format!("\\{name}")),
        }
        rest = &after[name_len..];
    }
    out.push_str(rest);
    out
}

/// An image narrower than this (pixels) is a single symbol; the
/// recognizer reads it with white space added around it (`math_ocr.py`).
const SMALL: u32 = 30;

/// Whether the recognizer has looked at image `k` for lines read as one
/// with its current rules: `KEY.lines` holds the number of the rules
/// (`LINES_RULE` in `math_ocr.py`), or "never" for an equation that is
/// only compared (see [`second_readings`]).
fn lines_looked_at(dir: &std::path::Path, k: &str) -> bool {
    std::fs::read_to_string(dir.join(format!("{k}.lines"))).is_ok_and(|t| matches!(t.trim(), "7" | "never"))
}

/// Read every image (given as base64 PNG), from the cache or by running
/// the recognizer once for all new ones. Images it could not read are
/// missing from the answer.
pub fn recognize(images: &[&str]) -> HashMap<String, Reading> {
    let mut out = read_images(images);
    second_opinion(images, &mut out);
    if let Some(dir) = cache_dir() {
        let by_key: HashMap<String, &str> = images.iter().map(|img| (key(img), *img)).collect();
        let mut items: Vec<(String, String)> = out.iter().filter_map(|(k, r)| if let Reading::Latex(t) = r { Some((k.clone(), t.clone())) } else { None }).collect();
        items.sort();
        confirm(&dir, &items, &|k| by_key.get(k).and_then(|img| base64_decode(img)));
        for (k, written) in &items {
            if let Some(taken) = taken_reading(k, written) {
                out.insert(k.clone(), Reading::Latex(taken));
            }
        }
    }
    // (set as the book sets its signs, where no hand corrected the reading)
    for (k, r) in out.iter_mut() {
        if let Reading::Latex(t) = r {
            if read_correction(k).is_none() {
                *t = house_style(t);
            }
        }
    }
    out
}

/// Each equation read by the math recognizer is read once more by the
/// recognizer of the page reader, where that is installed (the
/// environment of scanned books): the two err in different places. The
/// script keeps what it read (`KEY.surya`), writes the reading to use
/// where it is not the math recognizer's (`KEY.best`), and says whether
/// two readings agree (`KEY.agree`). Done once for each image.
fn second_opinion(images: &[&str], out: &mut HashMap<String, Reading>) {
    let Some(dir) = cache_dir() else { return };
    let mut todo: Vec<(String, &str)> = Vec::new();
    for &img in images {
        let k = key(img);
        let math = matches!(out.get(&k), Some(Reading::Latex(_))) && read_correction(&k).is_none();
        // (not chosen yet, or chosen by older rules)
        let chosen = std::fs::read_to_string(dir.join(format!("{k}.agree"))).is_ok_and(|t| t.lines().nth(1) == Some(CHECK_RULES));
        let ells = std::fs::read_to_string(dir.join(format!("{k}.ell"))).is_ok_and(|t| t.trim() == ELL_RULE);
        // (program code: read once more, by this recognizer)
        let code = matches!(out.get(&k), Some(Reading::Code(_))) && read_code_correction(&k).is_none() && !dir.join(format!("{k}.surya-code")).exists();
        let strokes = std::fs::read_to_string(dir.join(format!("{k}.strokes"))).is_ok_and(|t| t.lines().next() == Some(STROKE_RULE));
        if ((math && !(chosen && ells && strokes)) || code) && !todo.iter().any(|(t, _)| *t == k) {
            todo.push((k, img));
        }
    }
    if todo.is_empty() {
        return;
    }
    let Some(py) = crate::scan::python() else { return };
    let pending = dir.join("pending-check");
    if std::fs::create_dir_all(&pending).is_err() {
        return;
    }
    for (k, img) in &todo {
        if let Some(bytes) = base64_decode(img) {
            let _ = std::fs::write(pending.join(format!("{k}.png")), bytes);
        }
    }
    let script = dir.join("math_check.py");
    let _ = put_script(&script, CHECK_SCRIPT);
    let _ = put_script(&dir.join("math_ocr.py"), SCRIPT);
    let _ = put_script(&dir.join("math_bold.py"), BOLD_SCRIPT);
    eprintln!("Comparing {} equations with the page reader's recognizer…", todo.len());
    crate::progress::report(Step::Check, 0, todo.len());
    let ok = run_recognizer(Command::new(&py).arg(&script).arg(&pending).arg(&dir));
    if !ok {
        eprintln!("The page reader's recognizer failed; the equations are as the math recognizer read them.");
    }
    for (k, _) in &todo {
        let _ = std::fs::remove_file(pending.join(format!("{k}.png")));
        if let Some(r) = read_cached(&dir, k) {
            out.insert(k.clone(), r);
        }
    }
}

fn read_images(images: &[&str]) -> HashMap<String, Reading> {
    let mut out = HashMap::new();
    let Some(dir) = cache_dir() else { return out };
    let mut todo: Vec<(String, &str)> = Vec::new();
    let (mut second, mut untested) = (0, 0);
    for &img in images {
        let k = key(img);
        if out.contains_key(&k) || todo.iter().any(|(t, _)| *t == k) {
            continue;
        }
        // the reader's own correction comes first
        if let Some(c) = read_code_correction(&k) {
            out.insert(k, Reading::Code(c));
            continue;
        }
        if let Some(c) = read_correction(&k) {
            out.insert(k, Reading::Latex(c));
            continue;
        }
        match read_cached(&dir, &k) {
            Some(r) => {
                // math read before the second reading existed, before the
                // tests that tell pictures from math, before lines read as
                // one were taken apart, or (a very small image) before such
                // images were read with a margin: check it now
                let math = matches!(r, Reading::Latex(_));
                let unverified = math && !dir.join(format!("{k}.verify")).exists();
                let small = png_size(img).is_some_and(|(w, _)| w < SMALL);
                let unsorted = math
                    && ([".kind", ".labels"].iter().any(|e| !dir.join(format!("{k}{e}")).exists())
                        || !lines_looked_at(&dir, &k)
                        || (small && !dir.join(format!("{k}.small")).exists()));
                // (or program code read before a formula of several lines
                // could be told from it: looked at once more)
                let code = matches!(r, Reading::Code(_)) && !dir.join(format!("{k}.code")).exists();
                out.insert(k.clone(), r);
                if code {
                    untested += 1;
                    todo.push((k, img));
                } else if unverified || unsorted {
                    second += unverified as usize;
                    untested += (unsorted && !unverified) as usize;
                    todo.push((k, img));
                }
            }
            None => todo.push((k, img)),
        }
    }
    if todo.is_empty() {
        return out;
    }
    let Some(py) = python() else { return out };
    let pending = dir.join("pending");
    if std::fs::create_dir_all(&pending).is_err() {
        return out;
    }
    for (k, img) in &todo {
        if let Some(bytes) = base64_decode(img) {
            let _ = std::fs::write(pending.join(format!("{k}.png")), bytes);
        }
    }
    let script = dir.join("math_ocr.py");
    let _ = put_script(&script, SCRIPT);
    let new = todo.iter().filter(|(k, _)| !out.contains_key(k)).count();
    if new > 0 {
        eprintln!("Reading {new} equation images with the math recognizer…");
    }
    if second > 0 {
        eprintln!("Reading {second} equations a second time, to list the doubtful ones…");
    }
    if untested > 0 {
        eprintln!("Checking {untested} images read as math before: diagrams or logos? lines run together? single symbols misread?");
    }
    if new == 0 {
        // only checks of earlier readings: nothing is read for the first time
        for step in [Step::Words, Step::Formulas, Step::Again] {
            crate::progress::skip(step);
        }
    }
    // (the recognizer says how far it is from here on; it starts with this)
    crate::progress::report(Step::Sorting, 0, todo.len());
    let ok = run_recognizer(Command::new(&py).arg(&script).arg(&pending).arg(&dir));
    if !ok {
        eprintln!("The math recognizer failed; those equations stay pictures.");
    }
    for (k, _) in &todo {
        let _ = std::fs::remove_file(pending.join(format!("{k}.png")));
        if let Some(r) = read_cached(&dir, k) {
            out.insert(k.clone(), r);
        }
    }
    out
}

/// What the math recognizer read an equation as when it read it a second
/// time (see [`second_readings`]), if it did.
pub fn second_reading(k: &str) -> Option<String> {
    let t = std::fs::read_to_string(cache_dir()?.join(format!("{k}.second"))).ok()?;
    let t = t.trim();
    (!t.is_empty() && !t.starts_with('%')).then(|| t.to_string())
}

/// A second reading of equations that something else read (the page
/// reader of scanned books), to tell which are worth checking against the
/// book: each `(key, LaTeX as read, picture of the equation as PNG)` is
/// read by the math recognizer from its picture, and where that reading
/// is another formula, [`needs_check`] says so for the key from then on.
/// Without the recognizer nothing is said about any of them.
pub fn second_readings(equations: &[(String, String, Vec<u8>)]) {
    let (Some(dir), Some(py)) = (cache_dir(), python()) else { return };
    // (the comparison of two readings changed since they were compared:
    // compared again, from the readings kept)
    let stamp = dir.join("comparison");
    if std::fs::read_to_string(&stamp).ok().as_deref() != Some(COMPARISON) {
        let script = dir.join("math_ocr.py");
        let _ = put_script(&script, SCRIPT);
        if Command::new(&py).arg(&script).arg("--reverify").arg(&dir).status().is_ok_and(|s| s.success()) {
            let _ = std::fs::write(&stamp, COMPARISON);
        }
    }
    let pending = dir.join("pending");
    if std::fs::create_dir_all(&pending).is_err() {
        return;
    }
    let mut todo = Vec::new();
    for (k, latex, png) in equations {
        // (read a second time before, and the same formula as then)
        let before = std::fs::read_to_string(dir.join(format!("{k}.tex"))).unwrap_or_default();
        // (or one the recognizer took for a drawing: it has no reading to
        // compare, and would be sent and sorted out again every time)
        let same = before.trim() == latex.trim();
        if (same && dir.join(format!("{k}.verify")).exists()) || before.starts_with('%') {
            continue;
        }
        let _ = std::fs::write(dir.join(format!("{k}.tex")), format!("{latex}\n"));
        // (not to be read again in lines, or without words under it:
        // only compared)
        for mark in ["kind", "labels", "small"] {
            let _ = std::fs::write(dir.join(format!("{k}.{mark}")), "\n");
        }
        let _ = std::fs::write(dir.join(format!("{k}.lines")), "never\n");
        for old in ["verify", "second", "vote", "surya", "surya3"] {
            let _ = std::fs::remove_file(dir.join(format!("{k}.{old}")));
        }
        if std::fs::write(pending.join(format!("{k}.png")), png).is_ok() {
            todo.push(k);
        }
    }
    if !todo.is_empty() {
        let script = dir.join("math_ocr.py");
        let _ = put_script(&script, SCRIPT);
        eprintln!("Reading {} equations a second time, to list the doubtful ones…", todo.len());
        for step in [Step::Words, Step::Formulas, Step::Again, Step::Lines, Step::Labels] {
            crate::progress::skip(step);
        }
        crate::progress::report(Step::Sorting, 0, todo.len());
        if !run_recognizer(Command::new(&py).arg(&script).arg(&pending).arg(&dir)) {
            eprintln!("The math recognizer failed; the equations are not compared.");
        }
        for k in todo {
            let _ = std::fs::remove_file(pending.join(format!("{k}.png")));
        }
    }
    vote(&dir, equations);
    let items: Vec<(String, String)> = equations.iter().map(|(k, latex, _)| (k.clone(), voted_reading(k).unwrap_or_else(|| latex.clone()))).collect();
    confirm(&dir, &items, &|k| equations.iter().find(|(e, _, _)| e == k).map(|(_, _, png)| png.clone()));
}

/// Where the two readings of a scanned book's equation differ, the page
/// reader's recognizer reads the equation's picture by itself, twice, and
/// the three are heard symbol by symbol (`vote` in math_check.py, which
/// writes `KEY.vote`): once for each equation, by the rules in force. Not
/// for an equation the reader has corrected: that one stands as corrected.
fn vote(dir: &std::path::Path, equations: &[(String, String, Vec<u8>)]) {
    let Some(py) = crate::scan::python() else { return };
    let pending = dir.join("pending-vote");
    let mut todo = Vec::new();
    for (k, _, png) in equations {
        let differ = std::fs::read_to_string(dir.join(format!("{k}.verify"))).is_ok_and(|t| t.starts_with("check"));
        let voted = std::fs::read_to_string(dir.join(format!("{k}.vote"))).is_ok_and(|t| t.lines().next() == Some(VOTE_RULES));
        if !differ || voted || read_correction(k).is_some() {
            continue;
        }
        if std::fs::create_dir_all(&pending).is_ok() && std::fs::write(pending.join(format!("{k}.png")), png).is_ok() {
            todo.push(k);
        }
    }
    if todo.is_empty() {
        return;
    }
    let script = dir.join("math_check.py");
    let _ = put_script(&script, CHECK_SCRIPT);
    let _ = put_script(&dir.join("math_ocr.py"), SCRIPT);
    eprintln!("Reading {} equations the two readers differ in once more, each from its own picture…", todo.len());
    crate::progress::report(Step::Check, 0, todo.len());
    if !run_recognizer(Command::new(&py).arg(&script).arg("--vote").arg(&pending).arg(dir)) {
        eprintln!("The page reader's recognizer failed; the equations are as the page reader read them.");
    }
    for k in todo {
        let _ = std::fs::remove_file(pending.join(format!("{k}.png")));
    }
}

/// The reading of a scanned book's equation with the symbols taken that
/// the vote of three readings goes for (see [`vote`]), where it is not
/// the page reader's own.
pub fn voted_reading(k: &str) -> Option<String> {
    let t = std::fs::read_to_string(cache_dir()?.join(format!("{k}.vote"))).ok()?;
    let mut lines = t.lines();
    if lines.next() != Some(VOTE_RULES) {
        return None;
    }
    let reading = lines.skip(1).collect::<Vec<_>>().join("\n");
    let reading = reading.trim();
    (!reading.is_empty()).then(|| reading.to_string())
}

const TABLE_SCRIPT: &str = include_str!("table_ocr.py");

/// The script letters of equation pictures, in the alphabet the book's
/// text sets them in. A recognizer does not tell a script capital from a
/// calligraphic one (of one printed letter the one writes `\\mathcal`
/// nearly always, the other either), but the book's own text does: where
/// its letters, read from the page, are script capitals (`\\mathscr`, an
/// rsfs font) and next to never calligraphic ones, the `\\mathcal` of a
/// picture's reading is that same script letter. A reading the reader has
/// corrected stays as it was written.
pub fn script_letters(book: &mut crate::Book) {
    use crate::{Block, Inline};
    const CAL: &str = "\\mathcal{";
    const SCR: &str = "\\mathscr{";
    let (mut scr, mut cal) = (0usize, 0usize);
    let mut count = |t: &str| {
        scr += t.matches(SCR).count();
        cal += t.matches(CAL).count();
    };
    for b in book.chapters.iter().flat_map(|ch| &ch.blocks) {
        let inl = match &b.block {
            Block::Para(inl) | Block::Heading { text: inl, .. } | Block::Item { text: inl, .. } | Block::PageNote { text: inl, .. } => inl,
            // (only what was built from the page's letters alone)
            Block::Equation { latex, place: Some(_), .. } => {
                count(latex);
                continue;
            }
            _ => continue,
        };
        for (i, x) in inl.iter().enumerate() {
            if let Inline::Math(t) = x {
                if i == 0 || !matches!(inl[i - 1], Inline::Source(_)) {
                    count(t);
                }
            }
        }
    }
    // (a book without equation pictures has every letter from its fonts)
    let pictures = book.chapters.iter().flat_map(|ch| &ch.blocks).any(|b| matches!(b.block, Block::Equation { source: Some(_), .. }));
    if scr < 10 || cal * 10 > scr || !pictures {
        return;
    }
    // ("{\\mathcal J}" is the same letter written the older way)
    let script = |t: &str| t.replace(CAL, SCR).replace("\\mathcal ", "\\mathscr ");
    for b in book.chapters.iter_mut().flat_map(|ch| &mut ch.blocks) {
        let inl = match &mut b.block {
            Block::Para(inl) | Block::Heading { text: inl, .. } | Block::Item { text: inl, .. } | Block::PageNote { text: inl, .. } => inl,
            // (one picture, or pictures and letters in one equation)
            Block::Equation { latex, source, place: None, .. } => {
                if latex.contains(CAL.trim_end_matches('{')) && source.as_ref().is_none_or(|k| read_correction(k).is_none()) {
                    *latex = script(latex);
                }
                continue;
            }
            _ => continue,
        };
        for i in 1..inl.len() {
            let Inline::Source(k) = &inl[i - 1] else { continue };
            let corrected = read_correction(k).is_some();
            if let Inline::Math(t) = &mut inl[i] {
                if t.contains(CAL.trim_end_matches('{')) && !corrected {
                    *t = script(t);
                }
            }
        }
    }
}

/// Tables that the book holds as pictures, read cell by cell. Read whole,
/// as one formula, such a table comes out with cells in the wrong rows
/// and columns (see `table_ocr.py`); here each table that stands over its
/// picture is cut from the PDF once more, sharper, and its rows and
/// columns are found on the picture itself. A table that does not part
/// into rows and columns there, or cannot be read (no recognizer), stays
/// as it was read whole. A reading is kept, under the table's key.
///
/// A table needs no caption to be one: a large picture that was read as
/// a formula ([`crate::TABLE_MAYBE`] marks it) is a table if rules run
/// across it and it parts into rows and columns. Its key is the key of
/// the picture.
pub fn read_picture_tables(book: &mut crate::Book, pdf: &std::path::Path) {
    use crate::Block;
    read_tables(book, pdf);
    // (a picture that was to be looked at and is no table: only its formula stays)
    for ch in book.chapters.iter_mut() {
        ch.blocks.retain(|b| !matches!(&b.block, Block::Picture { alt, .. } if alt == crate::TABLE_MAYBE));
    }
}

fn read_tables(book: &mut crate::Book, pdf: &std::path::Path) {
    use crate::{Block, Inline};
    let (Some(dir), Some(py)) = (cache_dir(), python()) else { return };
    // (chapter, block, key, page, area) of each table over its picture,
    // and of each formula over a picture that may be a table
    let (mut tables, mut maybe) = (Vec::new(), Vec::new());
    for (c, ch) in book.chapters.iter().enumerate() {
        for (b, pair) in ch.blocks.windows(2).enumerate() {
            match (&pair[0].block, &pair[1].block) {
                (Block::Table { key, .. }, Block::Picture { page, area, alt }) if alt == crate::TABLE_READ && !key.is_empty() => {
                    tables.push((c, b, key.clone(), *page, *area));
                }
                (Block::Equation { source: Some(key), .. }, Block::Picture { page, area, alt }) if alt == crate::TABLE_MAYBE => {
                    maybe.push((c, b, key.clone(), *page, *area));
                }
                (Block::Para(inl), Block::Picture { page, area, alt }) if alt == crate::TABLE_MAYBE => {
                    if let [Inline::Source(key), Inline::Math(_)] = inl.as_slice() {
                        maybe.push((c, b, key.clone(), *page, *area));
                    }
                }
                _ => {}
            }
        }
    }
    // (read before, in the way cells are read now: the first line of such
    // a reading says "aligned 2", see `table_ocr.py`; an empty one is of
    // a picture that is no table of rows and columns)
    let read_before = |key: &str| std::fs::read_to_string(dir.join(format!("{key}.cells"))).is_ok_and(|t| t.is_empty() || t.starts_with("aligned 2\n"));
    type Found = Vec<(usize, usize, String, u32, crate::layout::Figure)>;
    // (on the page itself: see `layout::Page::shift`)
    let shifts = book.shifts.clone();
    let read = |found: &Found, ruled: bool| {
        let todo: Vec<_> = found.iter().filter(|t| !read_before(&t.2)).collect();
        if todo.is_empty() {
            return;
        }
        let pending = dir.join(if ruled { "tables-ruled" } else { "tables" });
        if std::fs::create_dir_all(&pending).is_err() {
            return;
        }
        for (_, _, key, page, area) in &todo {
            // pdftohtml pixels are 1.5 × points; 300 dpi is 300/72 px per point
            let px = |v: f32| (v / 1.5 * 300.0 / 72.0).round().max(0.0) as i64;
            let pad = 4.0;
            let _ = Command::new("pdftoppm")
                .args(["-png", "-singlefile", "-r", "300"])
                .args(["-f", &page.to_string(), "-l", &page.to_string()])
                .args(["-x", &px(area.left + shifts.get(page).copied().unwrap_or(0.0) - pad).to_string(), "-y", &px(area.top - pad).to_string()])
                .args(["-W", &px(area.right - area.left + 2.0 * pad).to_string(), "-H", &px(area.bottom - area.top + 2.0 * pad).to_string()])
                .arg(pdf)
                .arg(pending.join(key))
                .status();
        }
        // (the reader of cells uses the recognizer's own reading of one picture)
        let _ = put_script(&dir.join("math_ocr.py"), SCRIPT);
        let script = dir.join("table_ocr.py");
        let _ = put_script(&script, TABLE_SCRIPT);
        let mut cmd = Command::new(&py);
        cmd.arg(&script).arg(&pending).arg(&dir);
        if ruled {
            eprintln!("Looking at {} large pictures of formulas: tables?", todo.len());
            cmd.arg("--ruled");
        } else {
            eprintln!("Reading {} tables cell by cell…", todo.len());
        }
        if !run_recognizer(&mut cmd) {
            eprintln!("The tables could not be read cell by cell; they stay as read whole.");
        }
        for (_, _, key, _, _) in &todo {
            let _ = std::fs::remove_file(pending.join(format!("{key}.png")));
            // (not looked at again if it is no table of rows and columns)
            if !read_before(key) {
                let _ = std::fs::write(dir.join(format!("{key}.cells")), "");
            }
        }
    };
    read(&tables, false);
    read(&maybe, true);
    // the rows of a reading, if it is a table's
    let rows_of = |key: &str| -> Option<Vec<Vec<crate::Cell>>> {
        let text = std::fs::read_to_string(dir.join(format!("{key}.cells"))).ok()?;
        // a cell: how it is set in its column ("<", "^", ">"), and its LaTeX
        let cell = |t: &str| {
            let (align, tex) = match t.chars().next() {
                Some('<') => (crate::Align::Left, &t[1..]),
                Some('^') => (crate::Align::Center, &t[1..]),
                Some('>') => (crate::Align::Right, &t[1..]),
                _ => (crate::Align::Left, t),
            };
            crate::Cell { align, ..crate::blocks::table_cell(tex) }
        };
        let mut read: Vec<Vec<crate::Cell>> = text.lines().skip_while(|l| l.starts_with("aligned")).map(|l| l.split('\t').map(cell).collect()).collect();
        read.retain(|r: &Vec<crate::Cell>| r.iter().any(|cell| !cell.text.is_empty()));
        let columns = read.iter().map(Vec::len).max().unwrap_or(0);
        if read.len() < 2 || columns < 2 {
            return None;
        }
        for r in read.iter_mut() {
            r.resize_with(columns, || crate::Cell { span: 1, ..Default::default() });
        }
        Some(read)
    };
    for (c, b, key, _, _) in tables {
        if let (Some(read), Block::Table { rows, .. }) = (rows_of(&key), &mut book.chapters[c].blocks[b].block) {
            *rows = read;
        }
    }
    // a formula that is a table: the table, over its picture
    for (c, b, key, _, _) in maybe {
        let Some(rows) = rows_of(&key) else { continue };
        let blocks = &mut book.chapters[c].blocks;
        blocks[b].block = Block::Table { rows, widths: Vec::new(), key, title: Vec::new(), note: Vec::new() };
        blocks[b].centered = false;
        if let Block::Picture { alt, .. } = &mut blocks[b + 1].block {
            *alt = crate::TABLE_READ.into();
        }
    }
}

/// Run the recognizer, passing on what it says and reporting how far it
/// is: it prints lines like "  reading 16/420", with one word for each of
/// its steps.
pub(crate) fn run_recognizer(cmd: &mut Command) -> bool {
    use std::io::BufRead;
    let Ok(mut child) = cmd.stderr(std::process::Stdio::piped()).spawn() else { return false };
    if let Some(pipe) = child.stderr.take() {
        for line in std::io::BufReader::new(pipe).lines().map_while(Result::ok) {
            let count = [
                ("sorting ", Step::Sorting),
                ("text ", Step::Words),
                ("loading ", Step::Model),
                ("reading ", Step::Formulas),
                ("again ", Step::Again),
                ("lines ", Step::Lines),
                ("labels ", Step::Labels),
                ("checking ", Step::Check),
                ("comparing ", Step::Check),
            ]
            .iter()
            .find_map(|(word, step)| {
                let (done, total) = line.trim().strip_prefix(word)?.split_once('/')?;
                Some((*step, done.parse().ok()?, total.parse().ok()?))
            });
            eprintln!("{line}");
            if let Some((step, done, total)) = count {
                crate::progress::report(step, done, total);
            }
        }
    }
    child.wait().is_ok_and(|s| s.success())
}

/// Was the equation of this image read as a different formula a second
/// time (and not corrected by hand since)? Then it is worth checking
/// against the book: how many symbols the two readings differ in. One the
/// reader corrected, or confirmed with a mark, is not.
pub fn needs_check(k: &str) -> Option<usize> {
    let n = doubt(k)?;
    // (… nor one that a third reader, of another family, reads as it is
    // written: see [`confirm`])
    let confirmed = cache_dir().and_then(|dir| std::fs::read_to_string(dir.join(format!("{k}.confirm"))).ok()).is_some_and(|t| {
        let mut lines = t.lines();
        lines.next() == Some(CONFIRM_RULES) && matches!(lines.next(), Some("ok" | "take"))
    });
    (!confirmed).then_some(n)
}

/// How many symbols two readings of the equation differ in, where they
/// are different formulas and the reader has not settled it.
fn doubt(k: &str) -> Option<usize> {
    // (corrected, or marked as looked at against the book and right as it is)
    if read_correction(k).is_some() || read_mark(k).is_some() {
        return None;
    }
    // (what two recognizers say comes before what one says twice)
    let dir = cache_dir()?;
    // (… and, in a scanned book, what is left of their difference after
    // the vote of three readings)
    let voted = std::fs::read_to_string(dir.join(format!("{k}.vote"))).ok().filter(|t| t.lines().next() == Some(VOTE_RULES)).and_then(|t| t.lines().nth(1).map(str::to_string));
    let v = std::fs::read_to_string(dir.join(format!("{k}.agree"))).ok().or(voted).or_else(|| std::fs::read_to_string(dir.join(format!("{k}.verify"))).ok())?;
    let n = v.lines().next()?.trim().strip_prefix("check")?.trim();
    Some(n.parse().unwrap_or(1))
}

/// The letters a reading sets bold, in order: what stands in `\mathbf{…}`,
/// `\boldsymbol{…}`, `\pmb{…}`, `\mathbit{…}` and `{\bf …}`, without
/// spaces and braces.
pub(crate) fn bold_letters(tex: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = tex;
    while let Some(at) = rest.find('\\') {
        rest = &rest[at + 1..];
        let name: String = rest.chars().take_while(char::is_ascii_alphabetic).collect();
        if !["mathbf", "boldsymbol", "pmb", "mathbit", "bf"].contains(&name.as_str()) {
            continue;
        }
        let after = rest[name.len()..].trim_start();
        // (\mathbf{x}: the group behind it; {\bf x}: up to the brace that closes it)
        let body = after.strip_prefix('{').unwrap_or(after);
        let mut depth = 0;
        let mut inner = String::new();
        for c in body.chars() {
            match c {
                '{' => depth += 1,
                '}' if depth == 0 => break,
                '}' => depth -= 1,
                c if !c.is_whitespace() => inner.push(c),
                _ => {}
            }
        }
        if !inner.is_empty() {
            out.push(inner);
        }
    }
    out
}

/// Do the two readings of this image set other letters bold? (The
/// recognizer is unsure of bold; where upright bold and italic mean two
/// things, as vector and number, these are worth a look of their own.)
pub fn bold_differs(k: &str) -> bool {
    let Some(dir) = cache_dir() else { return false };
    let read = |ext: &str| std::fs::read_to_string(dir.join(format!("{k}.{ext}"))).ok();
    match (read("tex"), read("second")) {
        (Some(a), Some(b)) => {
            let (mut a, mut b) = (bold_letters(&a), bold_letters(&b));
            a.sort();
            b.sort();
            a != b
        }
        _ => false,
    }
}

/// Does the picture of this equation have strokes as thick as bold
/// letters have, while its reading sets no letter bold (see
/// `bold_by_picture` in `math_ocr.py`), and the reader has not corrected
/// it since?
pub fn lacks_bold(k: &str) -> bool {
    // (the reading written may be the other recognizer's, with bold letters)
    let bold_now = |d: &std::path::Path| std::fs::read_to_string(d.join(format!("{k}.best"))).is_ok_and(|t| !bold_letters(&t).is_empty());
    read_correction(k).is_none() && cache_dir().is_some_and(|d| d.join(format!("{k}.bold")).exists() && !bold_now(&d))
}

/// Width and height of a PNG, from its header.
pub fn png_size(png_base64: &str) -> Option<(u32, u32)> {
    let head = base64_decode(png_base64.get(..32)?)?;
    let be = |b: &[u8]| u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
    (head.get(12..16)? == b"IHDR").then(|| (be(&head[16..20]), be(&head[20..24])))
}

/// A horizontal line drawn as an image (a few pixels high, many wide): not
/// math. Given to the recognizer it is a gray smear, from which texify
/// invents text.
pub fn is_rule(png_base64: &str) -> bool {
    png_size(png_base64).is_some_and(|(w, h)| h <= 3 && w >= 40)
}

pub fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let val = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let bytes: Vec<u8> = s.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=').collect();
    let mut out = Vec::with_capacity(bytes.len() * 3 / 4);
    for chunk in bytes.chunks(4) {
        let mut n = 0u32;
        for (i, &c) in chunk.iter().enumerate() {
            n |= val(c)? << (18 - 6 * i);
        }
        let k = chunk.len();
        if k < 2 {
            return None;
        }
        out.push((n >> 16) as u8);
        if k > 2 {
            out.push((n >> 8) as u8);
        }
        if k > 3 {
            out.push(n as u8);
        }
    }
    Some(out)
}

/// A reading of an equation's picture set as books set these signs, which
/// the readers write otherwise (found from the hand corrections of the
/// scanned books and the picture ebook):
/// - "Tr" and "det" before their argument are upright, as names of
///   operations ("Tr(AB)" had come out as the italic letters T r);
/// - a conjugate's star is the asterisk ∗ ("ψ^{\star}" shows a
///   five-pointed star; the pages print ∗);
/// - Î, the unit operator, is not l̂: the readers take the capital I of
///   Palatino with its hat for a small l (an l̂ with an index or power
///   is left);
/// - "hv" is hν, Planck's constant and a frequency: the italic ν of the
///   scans is read as v;
/// - an equation set in a frame is no absolute value: where the whole
///   reading stands between \left| and \right| and holds a relation
///   (|a = b| means nothing), the bars are the frame's sides.
///
/// Not where a hand corrected the equation (its correction stands).
pub(crate) fn house_style(t: &str) -> String {
    let t = upright_names(t);
    let t = asterisk_stars(&t);
    let t = unit_operator(&t);
    let t = planck_nu(&t);
    unframed(&t)
}

/// Is the character before byte `i` one that makes a following word part
/// of something else (a command's name, a longer word, a group's start)?
fn joined_before(t: &str, i: usize) -> bool {
    t[..i].chars().next_back().is_some_and(|c| c.is_ascii_alphabetic() || c == '\\' || c == '{')
}

fn upright_names(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut i = 0;
    while i < t.len() {
        let rest = &t[i..];
        let mut done = false;
        for (word, upright, after) in [("Tr", "\\mathrm{Tr}", &['(', '[', '\\', ' '][..]), ("det", "\\det", &['(', '['][..])] {
            if rest.starts_with(word) && !joined_before(t, i) {
                let next = rest[word.len()..].trim_start_matches(' ');
                let ok = next.is_empty() && word == "Tr" || next.chars().next().is_some_and(|c| after.contains(&c)) || (rest[word.len()..].starts_with(' ') && word == "Tr");
                if ok && !rest[word.len()..].starts_with(|c: char| c.is_ascii_alphabetic()) {
                    out.push_str(upright);
                    i += word.len();
                    done = true;
                    break;
                }
            }
        }
        if !done {
            let c = rest.chars().next().unwrap_or(' ');
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

fn asterisk_stars(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut rest = t;
    while let Some(i) = rest.find('^') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let a = after.trim_start();
        if let Some(inner) = a.strip_prefix('{').map(str::trim_start).and_then(|x| x.strip_prefix("\\star")).map(str::trim_start).and_then(|x| x.strip_prefix('}')) {
            out.push_str("^{*}");
            rest = inner;
        } else if let Some(inner) = a.strip_prefix("\\star").filter(|x| !x.starts_with(|c: char| c.is_ascii_alphabetic())) {
            out.push_str("^{*}");
            rest = inner;
        } else {
            out.push('^');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

fn unit_operator(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut rest = t;
    while let Some(i) = rest.find("\\hat{l}") {
        out.push_str(&rest[..i]);
        let after = &rest[i + "\\hat{l}".len()..];
        if after.trim_start().starts_with(['_', '^']) {
            out.push_str("\\hat{l}");
        } else {
            out.push_str("\\hat{I}");
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

fn planck_nu(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut i = 0;
    while i < t.len() {
        let rest = &t[i..];
        if rest.starts_with('h') && !joined_before(t, i) {
            let gap = rest[1..].len() - rest[1..].trim_start_matches(' ').len();
            let v = &rest[1 + gap..];
            if v.starts_with('v') && !v[1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
                out.push_str("h\\nu");
                i += 1 + gap + 1;
                continue;
            }
        }
        let c = rest.chars().next().unwrap_or(' ');
        out.push(c);
        i += c.len_utf8();
    }
    out
}

fn unframed(t: &str) -> String {
    let s = t.trim();
    let Some(inner) = s.strip_prefix("\\left|") else { return t.to_string() };
    let end = inner.trim_end_matches(['.', ',', ';', ' ']);
    let Some(body) = end.strip_suffix("\\right|") else { return t.to_string() };
    let tail = &inner[end.len()..];
    // (the two bars are one pair: every \left in between is closed in between)
    let mut depth = 0i32;
    let mut flat = String::new();
    let mut k = 0;
    while k < body.len() {
        let r = &body[k..];
        if r.starts_with("\\left") && !r[5..].starts_with(|c: char| c.is_ascii_alphabetic()) {
            depth += 1;
            k += 5;
            continue;
        }
        if r.starts_with("\\right") && !r[6..].starts_with(|c: char| c.is_ascii_alphabetic()) {
            depth -= 1;
            if depth < 0 {
                return t.to_string();
            }
            k += 6;
            continue;
        }
        let c = r.chars().next().unwrap_or(' ');
        if depth == 0 {
            flat.push(c);
        }
        k += c.len_utf8();
    }
    if depth != 0 {
        return t.to_string();
    }
    // (a relation at the outer level, not inside a group)
    let mut level = 0i32;
    let mut outer = String::new();
    for c in flat.chars() {
        match c {
            '{' => level += 1,
            '}' => level -= 1,
            _ if level == 0 => outer.push(c),
            _ => {}
        }
    }
    let relation = outer.contains('=') || outer.contains('<') || outer.contains('>') || ["\\ll", "\\gg", "\\le", "\\ge", "\\approx", "\\simeq", "\\equiv"].iter().any(|r| outer.contains(r));
    if !relation {
        return t.to_string();
    }
    format!("{}{}", body.trim(), tail)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_readers_table_style() {
        let text = "<!-- pdf2md:table 0123456789abcdef -->\n<!-- pdf2md:style\ntd { border: none; }\n-->\n<table>\n</table>\n\n  <!-- pdf2md:table fedcba9876543210 -->\n  <!-- pdf2md:style by=\"Ann\" was=\"td { }\"\n  td { color: red; }\n  -->\n  <table>\n  </table>\n";
        assert_eq!(
            marked_table_styles(text),
            vec![("0123456789abcdef".to_string(), None), ("fedcba9876543210".to_string(), Some("<!-- pdf2md:style by=\"Ann\" was=\"td { }\"\ntd { color: red; }\n-->".to_string()))]
        );
    }

    #[test]
    fn readings_in_the_books_style() {
        assert_eq!(house_style("Tr(AB) = Tr (BA), \\quad det(A) = 2"), "\\mathrm{Tr}(AB) = \\mathrm{Tr} (BA), \\quad \\det(A) = 2");
        assert_eq!(house_style("\\mathrm{Tr}(A) + \\operatorname{Tr} B + Track(x) + \\det(A) + determinant"), "\\mathrm{Tr}(A) + \\operatorname{Tr} B + Track(x) + \\det(A) + determinant");
        assert_eq!(house_style("\\psi^{\\star}(x) + a^\\star b + c^{ \\star } + \\star"), "\\psi^{*}(x) + a^{*} b + c^{*} + \\star");
        assert_eq!(house_style("(\\hat{l} + i\\varepsilon\\hat{G}) + \\hat{l}_z + \\hat{l}^2"), "(\\hat{I} + i\\varepsilon\\hat{G}) + \\hat{l}_z + \\hat{l}^2");
        assert_eq!(house_style("E = hv, \\quad h v' = \\hbar v, \\quad \\phi v_x"), "E = h\\nu, \\quad h\\nu' = \\hbar v, \\quad \\phi v_x");
        assert_eq!(house_style("\\left| \\frac{\\mu}{\\hbar^2} \\left| \\int V \\right| \\ll 1. \\right|"), "\\frac{\\mu}{\\hbar^2} \\left| \\int V \\right| \\ll 1.");
        assert_eq!(house_style("\\left| a + b \\right|"), "\\left| a + b \\right|");
        assert_eq!(house_style("\\left| a \\right| = \\left| b \\right|"), "\\left| a \\right| = \\left| b \\right|");
    }

    #[test]
    fn three_stops_are_an_ellipsis() {
        assert_eq!(ellipses("a_i|n_1,...,n_i,...\\rangle"), "a_i|n_1,\\ldots,n_i,\\ldots\\rangle");
        assert_eq!(ellipses("l=0,1,2,...."), "l=0,1,2,\\ldots.");
        assert_eq!(ellipses("1,.....,2"), "1,.....,2");
        assert_eq!(ellipses("x=1, \\text{and so on...}"), "x=1, \\text{and so on...}");
        assert_eq!(ellipses("1,2,... \\quad n"), "1,2,\\ldots \\quad n");
        assert_eq!(ellipses("\\ldots"), "\\ldots");
    }

    use super::*;

    #[test]
    fn marked_equations_are_read_in_both_forms() {
        // as written now, and as written before (a book converted earlier)
        let k = "0123456789abcdef";
        let now = format!("<!-- pdf2md:eq {k} -->\n\n```math\na \\\\ \nb \\qquad \\text{{(1)}}\n```\n\nSee $`x^{{*}}`$<!-- pdf2md:eq {k} --> here, and $`y`$ too.");
        let before = format!("<!-- pdf2md:eq {k} -->\n$$\na \\\\\nb \\tag{{1}}\n$$\n\nSee <!-- pdf2md:eq {k} -->$x^{{*}}$ here.");
        for text in [now, before] {
            let found: Vec<String> = marked_equations(&text).into_iter().map(|(_, l)| norm(&l)).collect();
            assert_eq!(found, ["a \\\\ b", "x^{*}"], "{text}");
        }
    }

    #[test]
    fn the_mark_of_an_improvement_is_read_behind_each_kind_of_equation() {
        let (a, b, c, d) = ("0123456789abcdef", "1123456789abcdef", "2123456789abcdef", "3123456789abcdef");
        // displayed (also in a list item), in a sentence, and one of each without the mark
        let now = format!(
            "<!-- pdf2md:eq {a} -->\n\n```math\na\n```\n{IMPROVED}\n\n- Item\n\n  <!-- pdf2md:eq {b} -->\n\n  ```math\n  b\n  ```\n  {IMPROVED}\n\nSee $`c`$<!-- pdf2md:eq {c} -->{IMPROVED} and $`d`$<!-- pdf2md:eq {d} --> here.\n\n<!-- pdf2md:eq {d} -->\n\n```math\nd\n```\n\n{IMPROVED}"
        );
        let before = format!("<!-- pdf2md:eq {a} -->\n$$\na\n$$\n{IMPROVED}\n\nSee <!-- pdf2md:eq {c} -->$c${IMPROVED} and <!-- pdf2md:eq {d} -->$d$ here.");
        let read = |text: &str| -> Vec<(String, bool)> { marked_and_improved(text).into_iter().map(|(k, _, i)| (k, i.as_deref() == Some(IMPROVED))).collect() };
        let yes = |k: &str| (k.to_string(), true);
        let no = |k: &str| (k.to_string(), false);
        assert_eq!(read(&now), [yes(a), yes(b), yes(c), no(d), no(d)]);
        assert_eq!(read(&before), [yes(a), yes(c), no(d)]);
        // (the LaTeX is read as it was, without the mark)
        assert_eq!(marked_equations(&now).into_iter().map(|(_, l)| l).collect::<Vec<_>>(), ["a", "b", "c", "d", "d"]);
    }

    #[test]
    fn a_mark_that_says_who_changed_the_equation_and_what_it_was_is_read_whole() {
        let (a, c) = ("0123456789abcdef", "2123456789abcdef");
        let under = "<!-- mdBun:corrected by=\"Ann\" was=\"a -&#45; b &#10;c &gt; d\" -->";
        let behind = "<!-- mdBun:improved by=\"Claude\" was=\"c'\" -->";
        let text = format!("<!-- pdf2md:eq {a} -->\n\n```math\na\n```\n{under}\n\nSee $`c`$<!-- pdf2md:eq {c} -->{behind} here, <!-- mdBun:improvedly --> not this.");
        let marks: Vec<Option<String>> = marked_and_improved(&text).into_iter().map(|(_, _, m)| m).collect();
        assert_eq!(marks, [Some(under.to_string()), Some(behind.to_string())]);
        assert_eq!(mdbun_mark(IMPROVED), Some(IMPROVED));
        // (no mark of mdBun's: another word, one that does not end on its line)
        for t in ["<!-- mdBun:improvedly -->", "<!-- mdBun:corrected by=\"Ann\"\n -->", "<!-- pdf2md:eq 0123456789abcdef -->"] {
            assert_eq!(mdbun_mark(t), None, "{t}");
        }
    }

    #[test]
    fn how_the_picture_under_a_table_stands_is_found() {
        let table = |k: &str, after: &str| format!("<!-- pdf2md:table {k} -->\n<table>\n<tr>\n<td>\n\na\n\n</td>\n</tr>\n</table>\n\n{after}\n\n");
        let md = table("0123456789abcdef", "<details open>\n<summary>The table as printed</summary>\n\n![x](images/a.png)\n\n</details>")
            + &table("1123456789abcdef", "<details>\n<summary>The table as printed</summary>\n\n![x](images/b.png)\n\n</details>")
            + &table("2123456789abcdef", "Text goes on.");
        let states: Vec<(String, String)> = marked_table_pictures(&md);
        let want = [("0123456789abcdef.picture", "open"), ("1123456789abcdef.picture", "closed"), ("2123456789abcdef.picture", "removed")];
        assert_eq!(states, want.iter().map(|(k, s)| (k.to_string(), s.to_string())).collect::<Vec<_>>());
    }

    #[test]
    fn the_cells_of_a_marked_table_are_found() {
        let md = "Text.\n\n<!-- pdf2md:table 0123456789abcdef -->\n<table>\n<tr>\n<td></td>\n<td align=\"center\">\n\nWKB\n\n</td>\n</tr>\n<tr>\n<td>\n\n$n$\n\n</td>\n<td colspan=\"2\">\n\n2.320 and\nmore\n\n</td>\n</tr>\n</table>\n\n<table>\n<tr><td>\n\nno key\n\n</td></tr>\n</table>\n";
        let cells = marked_tables(md);
        assert_eq!(
            cells,
            [
                ("0123456789abcdef.0.0".to_string(), "".to_string()),
                ("0123456789abcdef.0.1".to_string(), "WKB".to_string()),
                ("0123456789abcdef.1.0".to_string(), "$n$".to_string()),
                ("0123456789abcdef.1.1".to_string(), "2.320 and\nmore".to_string()),
            ]
        );
    }

    #[test]
    fn a_table_changed_as_a_whole_is_kept_whole() {
        let mark = "<!-- mdBun:corrected by=\"Ann\" was=\"&lt;table&gt;&#10;&lt;/table&gt;\" -->";
        let whole = "<table>\n<tr>\n<td>\n\nn\n\n</td>\n</tr>\n</table>";
        let md = format!("<!-- pdf2md:table 0123456789abcdef -->\n{whole}\n{mark}\n\n<details open>\n<summary>The table as printed</summary>\n\n![x](p.png)\n\n</details>\n\n<!-- pdf2md:table fedcba9876543210 -->\n<table>\n<tr>\n<td>\n\nm\n\n</td>\n</tr>\n</table>\n");
        // (its cells are no corrections of their own; the other table's are)
        assert_eq!(marked_tables(&md), [("fedcba9876543210.0.0".to_string(), "m".to_string())]);
        assert_eq!(marked_whole_tables(&md), [("0123456789abcdef".to_string(), whole.to_string(), mark.to_string())]);
        // (the picture under it is found behind the mark)
        assert_eq!(marked_table_pictures(&md)[0], ("0123456789abcdef.picture".to_string(), "open".to_string()));
    }

    #[test]
    fn lines_rows_up_at_the_equals_sign() {
        let block = |rows: &[&str]| format!("\\begin{{aligned}}\n{}\n\\end{{aligned}}", rows.join(" \\\\\n"));
        let read = |rows: &[&str]| format!("\\begin{{aligned}}\n& {}\n\\end{{aligned}}", rows.join(" \\\\\n& "));
        // a continued equation
        assert_eq!(
            align_rows(&read(&["a=b+c", "=d", "+e", "\\approx f"])),
            block(&["a&=b+c", "&=d", "&\\quad +e", "&\\approx f"])
        );
        // two equations; an "=" inside brackets is not the place
        assert_eq!(
            align_rows(&read(&["f(x=0)=1,", "\\left(a=b\\right)g\\equiv 2."])),
            block(&["f(x=0)&=1,", "\\left(a=b\\right)g&\\equiv 2."])
        );
        // no "=" in the first row: left-aligned, what goes on set in
        assert_eq!(align_rows(&read(&["\\int f\\,dx", "=1."])), block(&["& \\int f\\,dx", "&\\quad =1."]));
        assert_eq!(unwrap_cell("\\begin{array}{l}{{\\frac{1}{2}}}\\end{array}"), "{{\\frac{1}{2}}}");
        assert_eq!(unwrap_cell("\\begin{array}{l}a\\\\ b\\end{array}"), "\\begin{array}{l}a\\\\ b\\end{array}");
        // the model's own table, its rows cut into columns unevenly
        assert_eq!(
            align_rows("\\begin{array}{r l}{{\\hbar}=1.05\\times10^{-27}\\,\\mathrm{erg}}\\\\ {\\ }&{{}=6.58\\times10^{-16}\\,\\mathrm{eV}.}\\end{array}"),
            block(&["{\\hbar}&=1.05\\times10^{-27}\\,\\mathrm{erg}", "&=6.58\\times10^{-16}\\,\\mathrm{eV}."])
        );
        // a real table stays
        let table = "\\begin{array}{r l}{V=\\infty}&{\\mathrm{for~}x<0,}\\\\ {V=0}&{\\mathrm{for~}x>0}\\end{array}";
        assert_eq!(align_rows(table), table);
        // not read line by line: untouched
        assert_eq!(align_rows("a=b"), "a=b");
        // a full stop the recognizer added to a row that goes on, or behind
        // a comma; the stop of a sentence and the last one stay
        assert_eq!(align_rows(&read(&["a=b \\text{.}", "=c \\text{.}", "+d, \\text{.}"])), block(&["a&=b", "&=c", "&\\quad +d,"]));
        assert_eq!(align_rows(&read(&["\\text{Set 1: } a \\text{.}", "\\text{Set 2: } b \\text{.}"])), block(&["& \\text{Set 1: } a \\text{.}", "& \\text{Set 2: } b \\text{.}"]));
    }

    #[test]
    fn unglues_commands() {
        assert_eq!(unglue("a\\cdotb"), "a\\cdot b");
        assert_eq!(unglue("a\\cdot\\!b"), "a\\cdot\\!b");
        assert_eq!(unglue("x\\leftarrow y"), "x\\leftarrow y");
        assert_eq!(unglue("\\left(\\alpha\\right)"), "\\left(\\alpha\\right)");
        assert_eq!(unglue("\\alphab+\\varepsilon"), "\\alpha b+\\varepsilon");
        assert_eq!(unglue("a \\\\ b \\, c"), "a \\\\ b \\, c");
        assert_eq!(unglue("\\frac{1}{2}"), "\\frac{1}{2}");
    }

    #[test]
    fn strips_invented_numbers() {
        assert_eq!(strip_numbers("a=b \\tag{1}"), "a=b");
        assert_eq!(strip_numbers("a=b \\qquad \\text{(1.2a)}"), "a=b");
        assert_eq!(strip_numbers("\\label{x} a \\\\ b \\tag*{2}"), "a \\\\ b");
        assert_eq!(strip_numbers("x^{2}"), "x^{2}");
    }

    #[test]
    fn tells_rules_from_math() {
        // PNG headers: 364×1 (a rule), 8×1 (a minus sign), 364×40 (an equation)
        assert_eq!(png_size("iVBORw0KGgoAAAANSUhEUgAAAWwAAAABCAAAAAAAAAAA"), Some((364, 1)));
        assert!(is_rule("iVBORw0KGgoAAAANSUhEUgAAAWwAAAABCAAAAAAAAAAA"));
        assert!(!is_rule("iVBORw0KGgoAAAANSUhEUgAAAAgAAAABCAAAAAAAAAAA"));
        assert!(!is_rule("iVBORw0KGgoAAAANSUhEUgAAAWwAAAAoCAAAAAAAAAAA"));
    }

    #[test]
    fn decodes_base64() {
        assert_eq!(base64_decode("aGVsbG8=").unwrap(), b"hello");
        // program code under its mark, at the margin and in a bulleted item
        let text = "So:\n\n<!-- pdf2md:code 0123456789abcdef -->\n\n```\nf[x_] = x\n\n  g[x]\n```\n\n- item\n\n  <!-- pdf2md:code 0123456789abcdee -->\n\n  ```\n  a\\b\n    c\n  ```\n\n```\nno mark\n```\n";
        assert_eq!(marked_code(text), vec![("0123456789abcdef".to_string(), "f[x_] = x\n\n  g[x]".to_string()), ("0123456789abcdee".to_string(), "a\\b\n  c".to_string())]);
        assert_eq!(one_line("a\\b\n  c\n"), "a\\\\b\\n  c");
        assert_eq!(base64_decode("aGVsbG8hIQ==").unwrap(), b"hello!!");
        assert_eq!(base64_decode("YWJj").unwrap(), b"abc");
    }

    #[test]
    fn words_under_an_equation_stand_where_they_stood() {
        // "x y" is about 1.1 em wide: a word under its middle is moved half of that
        let t = with_labels("x y", &[(0.5, "bra".into())]);
        assert!(t.starts_with("\\begin{array}{l}\nx y \\\\[-0.2em]\n\\mathrlap{\\kern0.5"), "{t}");
        assert!(t.contains("\\mathclap{\\scriptsize\\text{bra}}"));
        // none, or an equation of several rows: as it is
        assert_eq!(with_labels("x y", &[]), "x y");
        assert_eq!(with_labels("a \\\\ b", &[(0.5, "bra".into())]), "a \\\\ b");
        // the words read once more beside the formula are the ones under it
        let labels = [(0.2, "bra".to_string()), (0.8, "ket".to_string())];
        assert_eq!(with_labels("x y \\,. \\quad \\text{bra ket}", &labels), with_labels("x y \\,.", &labels));
        assert_eq!(with_labels("\\text{ket} \\quad x y", &labels), with_labels("x y", &labels));
        // (other words beside it are the equation's)
        assert!(with_labels("x y \\quad \\text{for all bra}", &labels).contains("\\text{for all bra}"));
        assert!(with_labels("\\text{bra ket}", &labels).contains("\\begin{array}{l}\n\\text{bra ket} "));
    }

    #[test]
    fn corrected_cells_go_to_the_table_read_anew() {
        let dir = std::env::temp_dir().join(format!("pdf2md-cells-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let c = dir.join(CORRECTIONS);
        std::fs::create_dir_all(&c).unwrap();
        let grid = |rows: &[&[&str]]| rows.iter().map(|r| r.iter().map(|x| x.to_string()).collect()).collect::<Vec<Vec<String>>>();
        let old = grid(&[&["n", "E"], &["1", "x"], &["2", "4"], &["3", "9"]]);
        std::fs::write(c.join("a0a0a0a0a0a0a0a0.table"), table_text(&old)).unwrap();
        std::fs::write(c.join("a0a0a0a0a0a0a0a0.1.1.cell"), "1\n").unwrap();
        std::fs::write(c.join("a0a0a0a0a0a0a0a0.3.1.cell"), "9\n").unwrap();
        use_book(&dir);
        // read again with a row more above, and the cell read as "l" now
        let new = grid(&[&["Table", ""], &["n", "E"], &["1", "l"], &["2", "4"], &["3", "9"]]);
        tables_in_book(vec!["b1b1b1b1b1b1b1b1".into()]);
        table_written("b1b1b1b1b1b1b1b1", &new);
        assert_eq!(std::fs::read_to_string(c.join("b1b1b1b1b1b1b1b1.2.1.cell")).unwrap().trim(), "1");
        // (the other was read right this time: nothing to carry)
        assert!(!c.join("b1b1b1b1b1b1b1b1.4.1.cell").exists());
        assert!(c.join("retired/a0a0a0a0a0a0a0a0.1.1.cell").exists());
        assert!(c.join("b1b1b1b1b1b1b1b1.table").exists());
        let said = take_notices().join("\n");
        assert!(said.contains("1 corrected cell(s) carried over (row 3, column 2), 1 now read as corrected"), "{said}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

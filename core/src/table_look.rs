//! How a table looks in the PDF, as a style for a reader to set it so: the
//! panel it stands on, the rules drawn over, under and between its rows,
//! the lines of its frame or grid, the size of its type, a header row in
//! bold, how wide it is and where it stands. Written above the table (see
//! `emit`), as rules of CSS whose selectors are the table's own:
//!
//! ```text
//! <!-- pdf2md:style
//! table { background: color-mix(in srgb, CanvasText 14%, transparent); }
//! tr:nth-child(2) td { border-bottom: 1px solid; }
//! -->
//! ```
//!
//! `table` is the table itself, and every other selector is of what is in it
//! (a reader sets them for this table only: mdBun). Greys are the colour of
//! the page's text, thinned (`color-mix` of `CanvasText`, not of the cell's
//! own colour, which light words on a dark band change), so that they are as
//! dark on a white page as the PDF's and stay readable on a dark one.
//!
//! Read from the PDF's own drawing (text PDFs): the table's picture marks
//! where it stands on its page (the picture under a table that carries a
//! key, see `ocr::read_picture_tables`), and the rows of the table are
//! found among the page's lines there by their words.

use crate::layout::{Doc, Line, Page, Rule};
use crate::{Block, Book, Cell, Inline};
use std::collections::HashMap;
use std::sync::Mutex;

/// The style of each table that carries a key, by its key, for the book
/// being written (see [`use_looks`]).
static LOOKS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

/// The styles of a book's tables, for the writing of its tables.
pub fn use_looks(looks: &HashMap<String, String>) {
    if let Ok(mut l) = LOOKS.lock() {
        *l = Some(looks.clone());
    }
}

/// The style of the table with key `key`, if it has one.
pub(crate) fn look_of(key: &str) -> Option<String> {
    LOOKS.lock().ok()?.as_ref()?.get(key).cloned()
}

/// The style of each table of the book that carries a key and stands over
/// its picture, by its key: as it looks on its page of `doc`.
pub fn looks(doc: &Doc, book: &Book) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for ch in &book.chapters {
        for pair in ch.blocks.windows(2) {
            let (Block::Table { rows, key, title, note, .. }, Block::Picture { page, area, alt }) = (&pair[0].block, &pair[1].block) else { continue };
            if key.is_empty() || (alt != crate::TABLE_READ && alt != crate::TABLE_SET) {
                continue;
            }
            let Some(p) = doc.pages.iter().find(|p| p.number == *page) else { continue };
            let area = Rule { left: area.left, right: area.right, top: area.top, bottom: area.bottom };
            if let Some(css) = look(doc, p, area, rows, !title.is_empty(), !note.is_empty()) {
                out.insert(key.clone(), css);
            }
        }
    }
    out
}

/// The words of some text, for finding it among the page's lines: runs of
/// letters and figures, in small letters.
fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect()
}

/// The words of a table's cells as the page sets them (a formula's TeX
/// has words the page does not show: `\frac`, `\mathrm`).
fn cell_words(c: &Cell) -> Vec<String> {
    c.text
        .iter()
        .flat_map(|i| match i {
            Inline::Math(_) => Vec::new(),
            other => words(&crate::plain(std::slice::from_ref(other))),
        })
        .collect()
}

/// A grey as dark as `light` (0 black, 1 white) on a white page: the colour
/// of the text, thinned.
fn grey(light: f32) -> String {
    let ink = ((1.0 - light) * 100.0).round().clamp(4.0, 100.0);
    if ink >= 96.0 { "CanvasText".to_string() } else { format!("color-mix(in srgb, CanvasText {ink}%, transparent)") }
}

/// How thick a rule `height` pixels high is drawn, beside type `size`
/// pixels high: one pixel for a hairline, else in ems.
fn thickness(height: f32, size: f32) -> String {
    let em = height / size;
    if em < 0.08 { "1px".to_string() } else { format!("{:.2}em", (em * 100.0).round() / 100.0) }
}

/// The lines of type on the page that stand in `area`, one under another:
/// each line of the page's text there (pieces at about the same height are
/// one line), with its top, its bottom and its words.
struct Seen<'a> {
    top: f32,
    bottom: f32,
    words: Vec<String>,
    lines: Vec<&'a Line>,
}

fn seen<'a>(page: &'a Page, area: Rule, size: f32) -> Vec<Seen<'a>> {
    let mut inside: Vec<&Line> = page
        .lines
        .iter()
        .filter(|l| l.top >= area.top - 0.3 * size && l.top < area.bottom && l.left >= area.left - 0.5 * size && l.right <= area.right + 0.5 * size && l.spans.iter().any(|s| !s.text.trim().is_empty()))
        .collect();
    inside.sort_by(|a, b| a.top.total_cmp(&b.top));
    let mut out: Vec<Seen> = Vec::new();
    for l in inside {
        let w: Vec<String> = l.spans.iter().flat_map(|s| words(&s.text)).collect();
        match out.last_mut() {
            Some(last) if (l.top - last.top).abs() < 0.5 * size => {
                last.bottom = last.bottom.max(l.top + l.size);
                last.words.extend(w);
                last.lines.push(l);
            }
            _ => out.push(Seen { top: l.top, bottom: l.top + l.size, words: w, lines: vec![l] }),
        }
    }
    out
}

/// Which of the lines `seen` each row of the table begins on: a line whose
/// words, most of them, are words of the row above not yet seen goes on
/// with that row (a cell of several lines); else it begins the next row.
/// None where that does not come to the table's rows (a table of formulas,
/// whose words the page does not show): then one row a line, if there are
/// as many lines as rows. Fewer rows than the table's are found where it
/// goes on overleaf: taken where each row found begins with words of its own.
fn row_starts(seen: &[Seen], rows: &[Vec<Cell>]) -> Option<Vec<usize>> {
    if seen.is_empty() || rows.is_empty() {
        return None;
    }
    let row_words: Vec<Vec<String>> = rows.iter().map(|r| r.iter().flat_map(cell_words).collect()).collect();
    let mut starts = vec![0];
    let mut left: Vec<String> = row_words[0].clone();
    let take = |left: &mut Vec<String>, w: &[String]| {
        let mut hits = 0;
        for x in w {
            if let Some(k) = left.iter().position(|y| y == x) {
                left.swap_remove(k);
                hits += 1;
            }
        }
        hits
    };
    take(&mut left, &seen[0].words);
    for (k, s) in seen.iter().enumerate().skip(1) {
        let fits = s.words.iter().filter(|w| left.contains(w)).count();
        let goes_on = if s.words.is_empty() { true } else { 2 * fits >= s.words.len() };
        if goes_on || starts.len() == rows.len() {
            take(&mut left, &s.words);
            continue;
        }
        starts.push(k);
        left = row_words[starts.len() - 1].clone();
        take(&mut left, &s.words);
    }
    // (each row begins with words of its own, most of them)
    let own = |r: usize| {
        let w = &seen[starts[r]].words;
        !w.is_empty() && 2 * w.iter().filter(|x| row_words[r].contains(x)).count() >= w.len()
    };
    if starts.len() == rows.len() || (starts.len() >= 2 && (0..starts.len()).all(own)) {
        return Some(starts);
    }
    (seen.len() == rows.len()).then(|| (0..rows.len()).collect())
}

/// The style of a table standing in `area` of `page` (see the module's
/// notes); None where nothing on the page sets it apart (no rule, frame or
/// panel: a reader's own way of setting tables is as near as any).
fn look(doc: &Doc, page: &Page, area: Rule, rows: &[Vec<Cell>], title: bool, note: bool) -> Option<String> {
    let size = doc.body_size;
    let seen = seen(page, area, size);
    if seen.is_empty() {
        return None;
    }
    let starts = row_starts(&seen, rows);
    // (the first row's <tr> is the second where the title stands in a row above)
    let nth = |r: usize| r + 1 + usize::from(title);
    let width = area.right - area.left;
    let mut table: Vec<String> = Vec::new();
    let mut css: Vec<String> = Vec::new();
    let mut drawn = false;
    // Its frame, or the grid of lines its cells stand in.
    let grid = page.grids.iter().find(|g| {
        let (l, r, t, b) = (g.xs[0], g.xs[g.xs.len() - 1], g.ys[0], g.ys[g.ys.len() - 1]);
        l <= area.left + size && r >= area.right - size && t <= area.top + size && b >= area.bottom - size && r - l <= width + 3.0 * size
    });
    let mut td = vec!["border: none".to_string(), "padding: 0.15em 0.4em".to_string()];
    let mut ruled_rows: Vec<f32> = Vec::new();
    // (a table of numbers between rules: only its rules are drawn)
    let mut ruled: Vec<Rule> = Vec::new();
    if let Some(g) = grid.filter(|g| !g.across.is_empty()) {
        ruled = g.across.clone();
    } else if let Some(g) = grid {
        drawn = true;
        table.push("border: 1px solid".into());
        match (g.xs.len() > 2, g.ys.len() > 2) {
            // (lines between all its rows and columns: every cell framed)
            (true, true) => td[0] = "border: 1px solid".into(),
            (true, false) => td.push("border-left: 1px solid".into()),
            // (its inner lines across: rules between rows)
            _ => ruled_rows.extend(g.ys[1..g.ys.len() - 1].iter().copied()),
        }
    }
    // Rules across it: drawn as lines, or as dark bars.
    let near = |r: &Rule| r.right.min(area.right) - r.left.max(area.left) >= 0.6 * width && r.top >= area.top - 1.2 * size && r.bottom <= area.bottom + 1.2 * size;
    let mut rules: Vec<(f32, f32, String)> = joined(&[page.rules.as_slice(), ruled.as_slice()].concat()).iter().filter(|r| near(r)).map(|r| ((r.top + r.bottom) / 2.0, (r.bottom - r.top).max(0.5), "CanvasText".to_string())).collect();
    rules.extend(page.shades.iter().filter(|(r, light)| *light < 0.7 && r.bottom - r.top <= 0.4 * size && near(r)).map(|(r, light)| ((r.top + r.bottom) / 2.0, r.bottom - r.top, grey(*light))));
    rules.extend(ruled_rows.iter().map(|y| (*y, 0.5, "CanvasText".to_string())));
    rules.sort_by(|a, b| a.0.total_cmp(&b.0));
    rules.dedup_by(|a, b| (a.0 - b.0).abs() < 2.0);
    let first_top = seen[0].top;
    let last_bottom = seen[seen.len() - 1].bottom;
    let mut under: HashMap<usize, String> = HashMap::new();
    for (y, h, colour) in &rules {
        let line = format!("{} solid {colour}", thickness(*h, size));
        if *y < first_top {
            // (over the title's row where it has one: under it in the PDF)
            if title {
                css.push(format!("tr.title td {{ border-bottom: {line}; }}"));
            } else {
                table.push(format!("border-top: {line}"));
            }
        } else if *y > last_bottom - 0.2 * size {
            if note {
                css.push(format!("tr.note td {{ border-top: {line}; }}"));
            } else {
                table.push(format!("border-bottom: {line}"));
            }
        } else if let Some(starts) = &starts {
            // (between two rows: under the last line of the one above)
            if let Some(r) = (1..starts.len()).find(|&r| seen[starts[r] - 1].bottom - 0.3 * size <= *y && *y <= seen[starts[r]].top + 0.3 * size) {
                under.insert(r - 1, line);
            }
        }
        drawn = true;
    }
    let mut under: Vec<(usize, String)> = under.into_iter().collect();
    under.sort();
    for (r, line) in under {
        css.push(format!("tr:nth-child({}) td {{ border-bottom: {line}; }}", nth(r)));
    }
    // The panel it stands on, and one its title stands on.
    // (a band drawn in pieces, one behind each cell, is one band)
    let mut panels: Vec<(Rule, f32)> = Vec::new();
    for (r, light) in page.shades.iter().filter(|(r, _)| r.bottom - r.top > 0.4 * size) {
        match panels.iter_mut().find(|(o, l)| (l - light).abs() < 0.02 && (o.top - r.top).abs() < 1.0 && (o.bottom - r.bottom).abs() < 1.0 && r.left <= o.right + 2.0 && r.right >= o.left - 2.0) {
            Some((o, _)) => {
                o.left = o.left.min(r.left);
                o.right = o.right.max(r.right);
            }
            None => panels.push((*r, *light)),
        }
    }
    let covered = |p: &Rule, top: f32, bottom: f32| (p.right.min(area.right) - p.left.max(area.left)).max(0.0) >= 0.8 * width && p.top <= top + 0.3 * size && p.bottom >= bottom - 0.3 * size;
    // (from its top over more than a row: a note under it may stand on a panel of its own)
    let most = |p: &Rule| covered(p, first_top, p.bottom.max(first_top)) && p.bottom - first_top >= 2.5 * size;
    let ground = panels.iter().filter(|(p, _)| covered(p, first_top, last_bottom) || most(p)).max_by(|a, b| a.1.total_cmp(&b.1)).map(|(_, light)| *light);
    if let Some(light) = ground {
        table.push(format!("background: {}", grey(light)));
        drawn = true;
    }
    // Bands of grey across it behind a row of its own (a head, a row that
    // begins a run: Lucid's Table A.1).
    if let Some(starts) = &starts {
        let table_height = last_bottom - first_top;
        let mut banded: Vec<(usize, String)> = Vec::new();
        // (not one in the table's own grey: a note's panel under it)
        for (p, light) in panels.iter().filter(|(p, l)| (p.right.min(area.right) - p.left.max(area.left)) >= 0.8 * width && p.bottom - p.top < 0.7 * table_height && ground.is_none_or(|g| (g - l).abs() >= 0.02)) {
            let mid = (p.top + p.bottom) / 2.0;
            let row = (0..starts.len()).find(|&r| {
                let end = starts.get(r + 1).map_or(seen.len(), |&e| e);
                seen[starts[r]].top - 0.3 * size <= mid && mid <= seen[end - 1].bottom + 0.3 * size
            });
            if let Some(r) = row {
                banded.push((r, grey(*light)));
                drawn = true;
            }
        }
        banded.sort();
        banded.dedup_by(|a, b| a.0 == b.0);
        for (r, g) in banded {
            css.push(format!("tr:nth-child({}) td {{ background: {g}; }}", nth(r)));
        }
    }
    if title {
        // (the title's lines stand right above the table's)
        let above: Vec<&Line> = page.lines.iter().filter(|l| l.top < area.top - 0.2 * size && l.top > area.top - 6.0 * size && l.left >= area.left - size && l.right <= area.right + size).collect();
        if let (Some(t), Some(b)) = (above.iter().map(|l| l.top).reduce(f32::min), above.iter().map(|l| l.top + l.size).reduce(f32::max)) {
            let mut of_title: Vec<String> = Vec::new();
            if let Some((_, light)) = panels.iter().find(|(p, _)| p.top <= t + 0.3 * size && p.bottom >= b - 0.3 * size && p.bottom <= first_top && (p.right.min(area.right) - p.left.max(area.left)) >= 0.5 * width) {
                of_title.push(format!("background: {}", grey(*light)));
                drawn = true;
            }
            // (light words on a dark band: in the colour of the page's ground)
            let light_words = above.iter().flat_map(|l| &l.spans).filter(|s| !s.text.trim().is_empty()).filter_map(|s| doc.fonts.get(s.font)).all(|f| f.color.iter().all(|c| *c >= 200));
            if light_words && !above.is_empty() {
                of_title.push("color: Canvas".into());
            }
            let title_size = above.iter().map(|l| l.size).fold(0.0, f32::max);
            if title_size > 0.0 && title_size < 0.92 * size {
                of_title.push(format!("font-size: {:.2}em", ((title_size / size) * 20.0).round() / 20.0));
            }
            if !of_title.is_empty() {
                css.insert(0, format!("tr.title td {{ {}; }}", of_title.join("; ")));
            }
        }
    }
    if !drawn {
        return None;
    }
    // How close its lines stand: the lines of a cell, one under another,
    // and the room above and below a row of one line.
    if let Some(starts) = &starts {
        let mut gaps: Vec<f32> = Vec::new();
        let mut pitches: Vec<f32> = Vec::new();
        for (r, &s0) in starts.iter().enumerate() {
            let end = starts.get(r + 1).copied().unwrap_or(seen.len());
            gaps.extend((s0 + 1..end).map(|k| seen[k].top - seen[k - 1].top));
            if end == s0 + 1 && r + 1 < starts.len() {
                pitches.push(seen[end].top - seen[s0].top);
            }
        }
        let mid = |v: &mut Vec<f32>| {
            v.sort_by(f32::total_cmp);
            v.get(v.len() / 2).copied()
        };
        let line = mid(&mut gaps).map(|g| g / size).filter(|l| (0.9..=1.6).contains(l));
        if let Some(l) = line {
            td.push(format!("line-height: {:.2}", (l * 20.0).round() / 20.0));
        }
        if let Some(p) = mid(&mut pitches) {
            let room = ((p / size - line.unwrap_or(1.2)) / 2.0).clamp(0.0, 0.8);
            td[1] = format!("padding: {:.2}em 0.4em", (room * 20.0).round() / 20.0);
        }
    }
    // The size of its type, where smaller than the text's.
    let mut sizes: Vec<f32> = seen.iter().flat_map(|s| s.lines.iter().flat_map(|l| l.spans.iter().filter(|s| !s.text.trim().is_empty()).map(|s| s.height))).collect();
    sizes.sort_by(f32::total_cmp);
    let line_sizes: Vec<f32> = seen.iter().flat_map(|s| s.lines.iter().map(|l| l.size)).collect();
    if let Some(&mid) = line_sizes.get(line_sizes.len() / 2).or(sizes.get(sizes.len() / 2)) {
        let mut all = line_sizes.clone();
        all.sort_by(f32::total_cmp);
        let mid = all.get(all.len() / 2).copied().unwrap_or(mid);
        if mid < 0.92 * size {
            table.push(format!("font-size: {:.2}em", ((mid / size) * 20.0).round() / 20.0));
        }
    }
    // A header row set in bold (not bold in the Markdown already).
    if let (Some(starts), true) = (&starts, rows.len() >= 2) {
        let head = &seen[starts[0]..starts[1]];
        let spans: Vec<&crate::layout::Span> = head.iter().flat_map(|s| s.lines.iter().flat_map(|l| l.spans.iter())).filter(|s| s.text.chars().any(char::is_alphanumeric)).collect();
        let marked = rows[0].iter().all(|c| c.text.iter().all(|i| matches!(i, Inline::Strong(_)) || crate::plain(std::slice::from_ref(i)).trim().is_empty()));
        if !spans.is_empty() && spans.iter().all(|s| s.bold) && !marked {
            css.push(format!("tr:nth-child({}) td {{ font-weight: bold; }}", nth(0)));
        }
    }
    // How wide it is, and where it stands: across the text, or in its middle.
    let book = text_edges(doc.pages.iter().flat_map(|p| &p.lines), size);
    // (the page's own left edge, by its lines of prose: as long as most of the book's)
    let long = |l: &&Line| book.is_some_and(|(bl, br)| l.right - l.left >= 0.7 * (br - bl));
    let own = text_edges(page.lines.iter().filter(long), size);
    if let Some((left, right)) = own.zip(book).map(|((l, _), (bl, br))| (l, l + br - bl)).or(book) {
        let text = right - left;
        if width >= 0.9 * text {
            table.push("width: 100%".into());
        } else {
            // (as wide a part of the text as in the PDF, so that its cells
            // break their lines as there)
            table.push(format!("width: {}%", ((width / text) * 100.0).round() as i32));
            if ((area.left + area.right) / 2.0 - (left + right) / 2.0).abs() < 0.1 * text {
                table.push("margin-left: auto".into());
                table.push("margin-right: auto".into());
            } else if area.left > left + 0.02 * text {
                // (set in from the text's left edge, as far: Sakurai sets
                // every table in by the same)
                table.push(format!("margin-left: {}%", (((area.left - left) / text) * 100.0).round() as i32));
            }
        }
    }
    let mut out = format!("table {{ {}; }}\ntd {{ {}; }}\n", table.join("; "), td.join("; "));
    if table.is_empty() {
        out = format!("td {{ {}; }}\n", td.join("; "));
    }
    for c in css {
        out.push_str(&c);
        out.push('\n');
    }
    Some(out)
}

/// Rules drawn in pieces end to end at one height (one under each column
/// of a table) as one rule.
fn joined(rules: &[Rule]) -> Vec<Rule> {
    let mut rs: Vec<Rule> = rules.to_vec();
    rs.sort_by(|a, b| a.top.total_cmp(&b.top).then(a.left.total_cmp(&b.left)));
    let mut out: Vec<Rule> = Vec::new();
    for r in rs {
        match out.iter_mut().find(|o| (o.top - r.top).abs() < 1.0 && (o.bottom - r.bottom).abs() < 1.0 && r.left <= o.right + 2.0 && r.right >= o.left - 2.0) {
            Some(o) => {
                o.left = o.left.min(r.left);
                o.right = o.right.max(r.right);
            }
            None => out.push(r),
        }
    }
    out
}

/// The left and right edges of some lines of text: where most of those of
/// the text's size begin and end. (The text's width is the book's:
/// a page that is mostly a table would give the table's; its left edge is
/// the page's own, which the pages on one side of the paper may have apart.)
fn text_edges<'a>(lines: impl Iterator<Item = &'a Line>, size: f32) -> Option<(f32, f32)> {
    let mut lefts: HashMap<i32, usize> = HashMap::new();
    let mut rights: HashMap<i32, usize> = HashMap::new();
    for l in lines.filter(|l| (l.size - size).abs() < 0.5) {
        *lefts.entry(l.left.round() as i32).or_default() += 1;
        *rights.entry(l.right.round() as i32).or_default() += 1;
    }
    let most = |m: &HashMap<i32, usize>| m.iter().max_by_key(|&(&v, &n)| (n, v)).map(|(&v, &n)| (v as f32, n));
    let ((l, n), (r, m)) = (most(&lefts)?, most(&rights)?);
    (n >= 3 && m >= 3 && r > l).then_some((l, r))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(t: &str) -> Cell {
        Cell { text: vec![Inline::Text(t.into())], align: crate::Align::Left, heading: 0, span: 1 }
    }

    fn line(top: f32, words: &[&str]) -> Seen<'static> {
        Seen { top, bottom: top + 20.0, words: words.iter().map(|w| w.to_string()).collect(), lines: Vec::new() }
    }

    #[test]
    fn greys_and_rules() {
        assert_eq!(grey(0.87), "color-mix(in srgb, CanvasText 13%, transparent)");
        assert_eq!(grey(0.0), "CanvasText");
        assert_eq!(thickness(1.0, 22.0), "1px");
        assert_eq!(thickness(4.4, 22.0), "0.20em");
        // (a rule drawn in pieces under the columns is one rule)
        let r = |l: f32, rt: f32| Rule { left: l, right: rt, top: 100.0, bottom: 101.0 };
        assert_eq!(joined(&[r(200.0, 300.0), r(100.0, 200.0), r(300.0, 400.0)]), vec![r(100.0, 400.0)]);
    }

    #[test]
    fn rows_found_by_their_words() {
        // Sakurai's Table 2.1: cells of several lines
        let rows = vec![
            vec![cell(""), cell("Schrödinger picture"), cell("Heisenberg picture")],
            vec![cell("State ket"), cell("Moving: (2.5), (2.27)"), cell("Stationary")],
            vec![cell("Observable"), cell("Stationary"), cell("Moving: (2.84), (2.93)")],
            vec![cell("Base ket"), cell("Stationary"), cell("Moving oppositely: (2.115), (2.116)")],
        ];
        let seen = vec![
            line(771.0, &["schrödinger", "heisenberg"]),
            line(797.0, &["picture", "picture"]),
            line(826.0, &["state", "ket", "moving", "stationary"]),
            line(852.0, &["2", "5", "2", "27"]),
            line(880.0, &["moving"]),
            line(906.0, &["observablestationary", "2", "84"]),
            line(932.0, &["2", "93"]),
            line(960.0, &["moving"]),
            line(986.0, &["base", "ket", "stationary", "oppositely"]),
            line(1012.0, &["2", "115"]),
            line(1037.0, &["2", "116"]),
        ];
        assert_eq!(row_starts(&seen, &rows), Some(vec![0, 2, 4, 7]));
        // (a table that goes on overleaf: the rows on this page)
        let numbers: Vec<Vec<Cell>> = std::iter::once(vec![cell("n"), cell("WKB"), cell("Exact")]).chain((1..=10).map(|k| vec![cell(&k.to_string()), cell("1.5"), cell("2.5")])).collect();
        let part = vec![line(955.0, &["n", "wkb", "exact"]), line(985.0, &["1", "1", "5", "2", "5"]), line(1013.0, &["2", "1", "5", "2", "5"])];
        assert_eq!(row_starts(&part, &numbers), Some(vec![0, 1, 2]));
        // (words the page does not show, and as many lines as rows: one row a line)
        let formulas = vec![vec![Cell { text: vec![Inline::Math("x".into())], ..cell("") }]; 2];
        assert_eq!(row_starts(&[line(1.0, &["x"]), line(30.0, &["y"])], &formulas), Some(vec![0, 1]));
    }
}

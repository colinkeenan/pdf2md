//! Split the block stream into chapters.
//!
//! A chapter starts at every heading set in the chapter-title font size
//! (the most common large size in the book, see `blocks::stats`). Everything
//! before the first one is the front matter (title page, table of contents).

use crate::{plain, Blk, Block, Chapter};
use std::collections::{HashMap, HashSet};

pub fn split_chapters(blks: Vec<Blk>, chapter_size: Option<f32>) -> Vec<Chapter> {
    let mut chapters = vec![Chapter {
        title: FRONT_MATTER.into(),
        ..Default::default()
    }];
    // In a book whose chapter titles carry their numbers ("3 Diffraction"),
    // a line of that size without one is a chapter's title only where it
    // opens a page ("Preface"): elsewhere it is something else in large
    // type, a label in a figure.
    let of_size = |b: &Blk| matches!(&b.block, Block::Heading { size, .. } if chapter_size.is_some_and(|c| (size - c).abs() < 0.6));
    let has_number = |b: &Blk| matches!(&b.block, Block::Heading { text, .. } if plain(text).trim_start().starts_with(|c: char| c.is_ascii_digit()) && plain(text).split_whitespace().next().is_some_and(|n| n.len() <= 3 && n.chars().all(|c| c.is_ascii_digit())));
    let titles = blks.iter().filter(|b| of_size(b)).count();
    let numbered_book = titles >= 4 && blks.iter().filter(|b| of_size(b) && has_number(b)).count() * 2 >= titles;
    // (and not between two numbered chapters)
    let first_numbered = blks.iter().position(|b| of_size(b) && has_number(b)).unwrap_or(0);
    let last_numbered = blks.iter().rposition(|b| of_size(b) && has_number(b)).unwrap_or(0);
    for (at, b) in blks.into_iter().enumerate() {
        // (the page's ornament may stand before the title, a picture: a
        // tab in the corner with the chapter's number or letter)
        // (… and the page's columns open before it, where the title heads
        // a page set in two: a list of symbols, the index)
        let opens_page = matches!(chapters.last().and_then(|c| c.blocks.iter().rev().find(|p| !((matches!(&p.block, Block::Figure { area, .. } if area.left <= 1.0 || area.top <= 1.0) || matches!(p.block, Block::Columns(_))) && p.page == b.page))), Some(Blk { block: Block::Anchor(_), .. }) | None);
        let outside = at < first_numbered || at > last_numbered;
        let is_title = of_size(&b) && (!numbered_book || has_number(&b) || (opens_page && outside));
        if !is_title {
            chapters.last_mut().unwrap().blocks.push(b);
            continue;
        }
        let Block::Heading { text, .. } = &b.block else { unreachable!() };
        // The page anchor written just before the title belongs to the new
        // chapter, not to the end of the previous one. (Only that one: the
        // anchors before it are of empty pages, which close the chapter
        // before, as the empty page after a part's title page does.)
        let prev = chapters.last_mut().unwrap();
        let mut moved = Vec::new();
        // (the title is the first thing in the columns of its page: they
        // open under it)
        // (a picture that stands on the title's page before the title and
        // runs off the page at its edge, a black tab in the corner with
        // the chapter's number, is the page's ornament and no picture of
        // the book: it is dropped, and the page's anchor found behind it)
        while let Some(Blk { block: Block::Figure { area, .. }, page, .. }) = prev.blocks.last() {
            if *page != b.page || !(area.left <= 1.0 || area.top <= 1.0) {
                break;
            }
            prev.blocks.pop();
        }
        if matches!(prev.blocks.last(), Some(Blk { block: Block::Columns(_), .. })) {
            moved.push(prev.blocks.pop().unwrap());
        }
        if matches!(prev.blocks.last(), Some(Blk { block: Block::Anchor(_), .. })) {
            moved.insert(0, prev.blocks.pop().unwrap());
        }
        // (a title set in lines of its own, as on the title page of a
        // part, is written as it is set: in its lines, centered if it is)
        let set = text.iter().any(|i| matches!(i, crate::Inline::Break));
        // (a title with a formula in it is written with the formula; its
        // name, for the links to it and for its file, is in plain letters)
        let math = text.iter().any(|i| matches!(i, crate::Inline::Math(_) | crate::Inline::Framed(_)));
        let title = if math { plain_letters(text) } else { plain(&text.iter().map(|i| if *i == crate::Inline::Break { crate::Inline::Text(" ".into()) } else { i.clone() }).collect::<Vec<_>>()) };
        // (an appendix's letter in large type before its title, and
        // "Appendix A" once more at the line's end: "A List of Important
        // Symbols Appendix A" is "Appendix A List of Important Symbols")
        let words: Vec<&str> = title.split_whitespace().collect();
        let title = match &words[..] {
            [letter, name @ .., kind, again] if name.len() >= 2 && kind.eq_ignore_ascii_case("appendix") && letter == again && letter.len() == 1 => format!("{kind} {letter} {}", name.join(" ")),
            _ => title,
        };
        chapters.push(Chapter {
            // (the words of a title's next line are other words: "Chapter
            // 3" and, under it, the chapter's name)
            title,
            heading: if set || math { text.clone() } else { Vec::new() },
            centered: set && b.centered,
            blocks: moved,
            ..Default::default()
        });
    }
    // Headings whose level was not decided are sections.
    for ch in chapters.iter_mut() {
        for b in ch.blocks.iter_mut() {
            if let Block::Heading { level, .. } = &mut b.block {
                if *level == 0 {
                    *level = 2;
                }
            }
        }
    }
    chapters
}

/// A title in plain letters: a formula in it without its LaTeX commands
/// ("Large $\\boldsymbol{N}$ Expansion" is "Large N Expansion").
fn plain_letters(text: &[crate::Inline]) -> String {
    // commands that say how a letter is set, not which letter it is
    const SET: [&str; 14] = ["boldsymbol", "text", "mathrm", "mathbf", "mathcal", "mathit", "mathsf", "vec", "hat", "tilde", "bar", "left", "right", "quad"];
    let mut out = String::new();
    for i in text {
        match i {
            crate::Inline::Math(m) => {
                let mut chars = m.chars().peekable();
                out.push(' ');
                while let Some(c) = chars.next() {
                    match c {
                        '\\' => {
                            let mut name = String::new();
                            while let Some(c) = chars.peek().filter(|c| c.is_ascii_alphabetic()) {
                                name.push(*c);
                                chars.next();
                            }
                            // (a Greek letter by its name: "sigma")
                            out.push(' ');
                            if !SET.contains(&name.as_str()) {
                                out.push_str(&name);
                            }
                        }
                        '{' | '}' => {}
                        c => out.push(c),
                    }
                }
                out.push(' ');
            }
            // (as they stand: the blank after a framed number, none after
            // a framed first letter)
            crate::Inline::Text(t) | crate::Inline::Framed(t) => out.push_str(t),
            other => out.push_str(&plain(std::slice::from_ref(other))),
        }
    }
    // ("SO (10)": a bracket closes up to the letters before it)
    out.split_whitespace().collect::<Vec<_>>().join(" ").replace(" (", "(").replace("( ", "(")
}

pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    for c in s.to_lowercase().chars() {
        // ("Schrödinger" is "schrodinger")
        let c = "àáâãäåçèéêëìíîïñòóôõöùúûüýÿčšžřć".chars().position(|a| a == c).and_then(|k| "aaaaaaceeeeiiiinooooouuuuyycszrc".chars().nth(k)).unwrap_or(c);
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// The number a chapter has in the book: its title starts with it
/// ("3 Theory of …", "Chapter 3"), or its sections do ("3.1 Rotations").
/// Appendices (sections "A.1") and unnumbered chapters have none.
/// "IV. THE UNISTOCHASTIC FORMULATION": 4 and the title after the numeral.
fn roman_number(title: &str) -> Option<(u32, &str)> {
    let (numeral, name) = title.trim_start().split_once(". ")?;
    let ok = !numeral.is_empty() && numeral.len() <= 5 && numeral.chars().all(|c| "IVXL".contains(c)) && name.starts_with(char::is_uppercase);
    ok.then(|| crate::blocks::roman(numeral).map(|n| (n, name)))?
}

pub fn chapter_number(ch: &Chapter) -> Option<u32> {
    let number = |t: &str| -> Option<u32> {
        let t = t.trim_start();
        let t = t.strip_prefix("Chapter ").or_else(|| t.strip_prefix("CHAPTER ")).unwrap_or(t);
        let digits: String = t.chars().take_while(char::is_ascii_digit).collect();
        let rest = &t[digits.len()..];
        (!digits.is_empty() && digits.len() <= 3 && (rest.is_empty() || rest.starts_with([' ', '.', ':']))).then(|| digits.parse().ok())?
    };
    if let Some(n) = number(&ch.title).filter(|_| ch.title.chars().any(char::is_alphabetic) || ch.title.trim().len() <= 3) {
        return Some(n);
    }
    // (the sections of an article: "IV. THE UNISTOCHASTIC FORMULATION")
    if let Some(n) = roman_number(&ch.title) {
        return Some(n.0);
    }
    ch.blocks.iter().find_map(|b| match &b.block {
        Block::Heading { text, .. } => {
            let t = plain(text);
            let first = t.split_whitespace().next()?;
            let (c, sub) = first.split_once('.')?;
            (sub.starts_with(|x: char| x.is_ascii_digit()) && c.bytes().all(|x| x.is_ascii_digit())).then(|| c.parse().ok())?
        }
        _ => None,
    })
}

/// In a book with numbered chapters, everything before chapter 1 (title
/// pages, contents, prefaces) is one chapter, the front matter: each part
/// keeps its title as a heading. Then the files can be numbered like the
/// chapters (see [`assign_slugs`]).
pub fn merge_front_matter(chapters: &mut Vec<Chapter>, chapter_size: Option<f32>) {
    let Some(first) = chapters.iter().position(|c| chapter_number(c).is_some()) else { return };
    if first < 2 || !numbers_in_order(&chapters[first..]) {
        return;
    }
    let rest = chapters.split_off(first);
    let mut front = chapters.remove(0);
    for ch in chapters.drain(..) {
        // (page anchors that lead a part stay in front of its title)
        let lead = ch.blocks.iter().take_while(|b| matches!(b.block, Block::Anchor(_))).count();
        let page = ch.blocks.first().map_or(front.blocks.last().map_or(0, |b| b.page), |b| b.page);
        let mut blocks = ch.blocks.into_iter();
        front.blocks.extend(blocks.by_ref().take(lead));
        front.blocks.push(Blk {
            block: Block::Heading { level: 1, size: chapter_size.unwrap_or(0.0), id: String::new(), text: vec![crate::Inline::Text(ch.title)] },
            page,
            centered: false,
            goes_on: false,
            hangs: false,
            indent: None,
        });
        front.blocks.extend(blocks);
    }
    chapters.push(front);
    chapters.extend(rest);
}

/// The table of contents is a file of its own: the "Contents" heading
/// and the entries under it leave the chapter they are in (the front
/// matter), and stand right after it.
pub fn split_contents(chapters: &mut Vec<Chapter>) {
    let found = chapters.iter().enumerate().find_map(|(ci, ch)| {
        let at = ch.blocks.iter().position(|b| matches!(&b.block, Block::Heading { text, .. } if crate::blocks::is_contents_title(&plain(text))))?;
        // the entries under it, with the page anchors between them
        let rest = &ch.blocks[at + 1..];
        let last = rest.iter().take_while(|b| matches!(b.block, Block::Toc(_) | Block::Anchor(_))).enumerate().filter(|(_, b)| matches!(b.block, Block::Toc(_))).map(|(k, _)| k).last()?;
        Some((ci, at, at + 1 + last))
    });
    let Some((ci, at, last)) = found else { return };
    // (the anchor of the page the heading stands on goes with it)
    let from = if at > 0 && matches!(chapters[ci].blocks[at - 1].block, Block::Anchor(_)) { at - 1 } else { at };
    let mut blocks: Vec<Blk> = chapters[ci].blocks.drain(from..=last).collect();
    let heading = blocks.remove(at - from);
    let title = match &heading.block {
        Block::Heading { text, .. } => plain(text),
        _ => "Contents".into(),
    };
    // (a title the book sets in a frame keeps it)
    let framed = match &heading.block {
        Block::Heading { text, .. } if text.iter().any(|i| matches!(i, crate::Inline::Framed(_))) => text.clone(),
        _ => Vec::new(),
    };
    if chapters[ci].blocks.iter().all(|b| matches!(b.block, Block::Anchor(_))) && ci > 0 {
        // the chapter held nothing else: it is the contents
        chapters[ci].title = title;
        chapters[ci].heading = framed;
        chapters[ci].blocks.splice(0..0, blocks);
        return;
    }
    // What is printed after the contents and before the first chapter
    // (prefaces, a foreword) does not stay in the file in front of the
    // contents: the front matter is then two files around them, the title
    // pages and the rest. (A page that holds only a title goes to the top
    // of the next file instead, see `title_page_after_contents`.)
    let says = |b: &Blk| !matches!(b.block, Block::Heading { .. } | Block::Anchor(_));
    let mut rest = Vec::new();
    if ci == 0 && chapters[0].title == FRONT_MATTER && chapters[0].blocks[from..].iter().any(says) && chapters[0].blocks[..from].iter().any(|b| !matches!(b.block, Block::Anchor(_))) {
        rest = chapters[0].blocks.split_off(from);
        chapters[0].title = TITLE_PAGES.into();
    }
    // (the footnotes of a page that goes to the rest go with it: a preface's
    // notes stood at the end of the title pages, and led back to nothing there)
    let mut notes = Vec::new();
    if let Some(first) = rest.iter().map(|b| b.page).min() {
        let all = std::mem::take(&mut chapters[0].notes);
        let (after, before): (Vec<_>, Vec<_>) = all.into_iter().partition(|n| n.page.is_some_and(|p| p >= first));
        chapters[0].notes = before;
        notes = after;
    }
    chapters.insert(ci + 1, Chapter { title, heading: framed, blocks, ..Default::default() });
    if !rest.is_empty() {
        chapters.insert(ci + 2, Chapter { title: MORE_FRONT_MATTER.into(), blocks: rest, notes, ..Default::default() });
    }
}

/// The name of the file of everything before the first chapter, and the
/// names of its two parts where the contents stand between them.
pub const FRONT_MATTER: &str = "Front Matter";
pub const TITLE_PAGES: &str = "Title Pages";
pub const MORE_FRONT_MATTER: &str = "Additional Front Matter";

/// The book's title printed once more on a page of its own (a half-title:
/// before the contents, before the first part) stands at the top of the
/// file that follows it, above that file's title, never at the bottom of
/// the file before. The page it stood on keeps its marker where it was.
pub fn half_titles_lead(chapters: &mut [Chapter], title: &str) {
    title_page_after_contents(chapters);
    let wanted = crate::key(title);
    let heading = |b: &Blk| match &b.block {
        Block::Heading { text, .. } => Some(crate::key(&plain(text))),
        _ => None,
    };
    for i in 0..chapters.len().saturating_sub(1) {
        // the last thing written in the file, if it is the title again
        // (the title page has it first, or the PDF names the book so)
        let blocks = &chapters[i].blocks;
        let Some(at) = blocks.iter().rposition(|b| !matches!(b.block, Block::Anchor(_))) else { continue };
        let Some(last) = heading(&blocks[at]) else { continue };
        let before = if i == 0 { &blocks[..at] } else { &chapters[0].blocks[..] };
        if last.is_empty() || !(before.iter().any(|b| heading(b).as_ref() == Some(&last)) || (i > 0 && last == wanted)) {
            continue;
        }
        let half = chapters[i].blocks.remove(at);
        chapters[i + 1].lead.push(half);
    }
    part_pages_lead(chapters);
}

/// The title page of a part ("PART I" and the part's name under it, a
/// page of its own between two chapters) likewise heads the file of the
/// chapter the part begins with: it is not the end of the chapter before.
/// The links the contents have to it follow it there.
fn part_pages_lead(chapters: &mut [Chapter]) {
    for i in 1..chapters.len().saturating_sub(1) {
        let blocks = &chapters[i].blocks;
        // the headings the file ends with, the first of them "Part …"
        let Some(last_text) = blocks.iter().rposition(|b| !matches!(b.block, Block::Anchor(_) | Block::Heading { .. })) else { continue };
        let Some(from) = (last_text + 1..blocks.len()).find(|&k| matches!(blocks[k].block, Block::Heading { .. })) else { continue };
        let Block::Heading { text, .. } = &blocks[from].block else { continue };
        let words: Vec<String> = plain(text).split_whitespace().map(str::to_lowercase).collect();
        let numbered = words.get(1).is_some_and(|w| w.trim_end_matches(['.', ':']).chars().all(|c| "ivxlc".contains(c) || c.is_ascii_digit()) || ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"].contains(&w.as_str()));
        let headings = blocks[from..].iter().filter(|b| matches!(b.block, Block::Heading { .. })).count();
        // (on a page of their own)
        let page = blocks[from].page;
        if words.first().map(String::as_str) != Some("part") || !numbered || headings > 3 || blocks[..from].iter().any(|b| b.page == page && !matches!(b.block, Block::Anchor(_))) {
            continue;
        }
        let mut moved: Vec<Blk> = Vec::new();
        let mut k = from;
        while k < chapters[i].blocks.len() {
            if matches!(chapters[i].blocks[k].block, Block::Heading { .. }) {
                moved.push(chapters[i].blocks.remove(k));
            } else {
                k += 1;
            }
        }
        let (old, new) = (format!("{}.md#", chapters[i].slug), format!("{}.md#", chapters[i + 1].slug));
        let ids: Vec<String> = moved.iter().filter_map(|b| match &b.block {
            Block::Heading { id, .. } if !id.is_empty() => Some(id.clone()),
            _ => None,
        }).collect();
        for b in moved.iter_mut() {
            if let Block::Heading { level, .. } = &mut b.block {
                *level = 1;
            }
        }
        chapters[i + 1].lead.extend(moved);
        if old != new {
            for ch in chapters.iter_mut() {
                for b in ch.blocks.iter_mut() {
                    if let Block::Item { text, .. } | Block::Para(text) = &mut b.block {
                        for x in text.iter_mut() {
                            if let crate::Inline::Link { href, .. } = x {
                                if let Some(id) = href.strip_prefix(&old).filter(|id| ids.iter().any(|m| m == id)) {
                                    *href = format!("{new}{id}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The contents are a file of their own after the front matter. A page
/// printed after them that holds only a title (the title of the lectures,
/// before their first chapter) does not stay behind in the front matter,
/// in front of the pages of the contents: it heads the file that follows
/// the contents, with its page marker, above that file's own first page.
fn title_page_after_contents(chapters: &mut [Chapter]) {
    if chapters.len() < 3 || !crate::blocks::is_contents_title(&chapters[1].title) {
        return;
    }
    let Some(contents_end) = chapters[1].blocks.iter().map(|b| b.page).max() else { return };
    let front = &chapters[0].blocks;
    let from = front.iter().position(|b| b.page > contents_end).unwrap_or(front.len());
    let after = &front[from..];
    let headings = after.iter().filter(|b| matches!(b.block, Block::Heading { .. })).count();
    if headings == 0 || headings > 3 || !after.iter().all(|b| matches!(b.block, Block::Heading { .. } | Block::Anchor(_))) {
        return;
    }
    let page: Vec<Blk> = chapters[0].blocks.drain(from..).collect();
    chapters[2].lead.splice(0..0, page);
}

/// The numbered chapters come in rising order (else the numbers were
/// misread, and they are not used).
fn numbers_in_order(chapters: &[Chapter]) -> bool {
    let n: Vec<u32> = chapters.iter().filter_map(chapter_number).collect();
    n.first().is_some_and(|f| *f <= 1) && n.windows(2).all(|w| w[1] > w[0])
}

/// File names: the number in front is the chapter's number in the book
/// ("03-theory-of-angular-momentum" is chapter 3), 00 is the front matter.
/// What follows the last numbered chapter (appendices, index) counts on
/// from it; an unnumbered part between two chapters takes the number
/// before it with a letter ("03b-…"). A book without numbered chapters is
/// numbered in order.
pub fn assign_slugs(chapters: &mut [Chapter]) {
    let numbers: Vec<Option<u32>> = chapters.iter().map(chapter_number).collect();
    let first = numbers.iter().position(Option::is_some);
    // (chapter 1 comes first, after the front matter and its contents)
    let contents = |c: &Chapter| crate::blocks::is_contents_title(&c.title);
    let usable = first.is_some_and(|f| {
        // (or after the contents and a preface or two, each a file of its own)
        let prefaces = (2..=5).contains(&f) && numbers[f] == Some(1) && contents(&chapters[1]);
        numbers_in_order(&chapters[f..]) && (prefaces || (f <= 1 && numbers[f] == Some(f as u32)) || (f == 2 && numbers[f] == Some(1) && contents(&chapters[1])) || (f == 3 && numbers[f] == Some(1) && contents(&chapters[1]) && chapters[2].title == MORE_FRONT_MATTER))
    });
    if !usable {
        // (the contents, a file of their own after the front matter, are
        // "00b": the chapters keep the numbers they have without them)
        let mut n = 0;
        for (i, ch) in chapters.iter_mut().enumerate() {
            if i == 1 && crate::blocks::is_contents_title(&ch.title) {
                ch.slug = format!("00b-{}", slugify(&ch.title));
                continue;
            }
            // (the front matter in two files around the contents)
            if (i == 0 && ch.title == TITLE_PAGES) || (i == 2 && ch.title == MORE_FRONT_MATTER) {
                ch.slug = format!("00{}-{}", if i == 0 { 'a' } else { 'c' }, slugify(&ch.title));
                n += usize::from(i == 0);
                continue;
            }
            ch.slug = format!("{:02}-{}", n, slugify(&ch.title));
            n += 1;
        }
        return;
    }
    let last = numbers.iter().rposition(Option::is_some).unwrap_or(0);
    let (mut current, mut letter) = (0u32, b'a');
    for (i, ch) in chapters.iter_mut().enumerate() {
        let prefix = match numbers[i] {
            Some(n) => {
                (current, letter) = (n, b'a');
                format!("{n:02}")
            }
            // ("00a-title-pages", "00b-contents", "00c-additional-front-matter")
            None if i == 0 && ch.title == TITLE_PAGES => "00a".to_string(),
            None if i == 0 => "00".to_string(),
            // after the last chapter: counting on
            None if i > last => {
                current += 1;
                format!("{current:02}")
            }
            None => {
                letter += 1;
                format!("{current:02}{}", letter as char)
            }
        };
        // (the number is the file's prefix: "3 Diffraction" is "03-diffraction")
        // (so is "Chapter 3" over the chapter's name)
        let named = |t: &str| -> String { t.trim_start().strip_prefix("Chapter ").or_else(|| t.trim_start().strip_prefix("CHAPTER ")).unwrap_or(t).to_string() };
        let title = match numbers[i] {
            Some(n) => {
                let t = named(&ch.title);
                // ("IV. THE UNISTOCHASTIC FORMULATION" is "04-the-unistochastic-formulation")
                if let Some((_, name)) = roman_number(&t) {
                    name.to_string()
                } else {
                    // ("Chapter 3: Electrostatics" likewise)
                    t.trim_start().strip_prefix(&n.to_string()).filter(|rest| rest.starts_with([' ', ':', '.'])).map(|rest| rest.trim_start_matches([':', '.']).to_string()).unwrap_or(t)
                }
            }
            None => ch.title.clone(),
        };
        ch.slug = format!("{prefix}-{}", slugify(&title));
    }
}

/// The headings of a book read from pictures of its pages all come in
/// one size (the height of a heading's box says too little). Where the
/// book numbers its sections, the numbers say how they lie: "2.4
/// Operators" is a section of its chapter, "2.4.1 General Definitions" a
/// part of that section, and a heading without a number ("Remark",
/// "Example 2.8", "Solution", "(a) Addition rule") belongs to the numbered
/// one it stands under, a level below it. In a book whose sections have
/// no numbers the headings stay as they are.
pub fn levels_by_numbers(chapters: &mut [Chapter]) {
    let numbered = |b: &Blk| matches!(&b.block, Block::Heading { text, .. } if section_depth(&plain(text)).is_some());
    let all = chapters.iter().skip(1).flat_map(|c| &c.blocks).filter(|b| matches!(b.block, Block::Heading { .. })).count();
    let with_number = chapters.iter().skip(1).flat_map(|c| &c.blocks).filter(|b| numbered(b)).count();
    if with_number < 10 || with_number * 8 < all {
        return;
    }
    for ch in chapters.iter_mut().skip(1) {
        if !ch.blocks.iter().any(numbered) {
            continue;
        }
        let mut under = 1;
        for b in ch.blocks.iter_mut() {
            let Block::Heading { level, text, .. } = &mut b.block else { continue };
            match section_depth(&plain(text)) {
                Some(depth) => {
                    under = (1 + depth).min(4);
                    *level = under;
                }
                None => *level = (under + 1).min(5),
            }
        }
    }
}

/// How deep a numbered section title is: "1.3 Base Kets" 1, "1.3.1
/// Eigenkets" 2, "A.2 Units" 1; a title without such a number, none (nor
/// a chapter's "2 Quantum Dynamics", a year, or a decimal like "1.5 times").
/// The title may begin with a figure, if words follow it: "6.2 3D Problems
/// in Cartesian Coordinates", "1.1.1 1859-1900: Failure of Classical Physics".
pub fn section_depth(title: &str) -> Option<usize> {
    let t = title.trim_start();
    let number: &str = t.split_whitespace().next()?;
    let rest = t[number.len()..].trim_start();
    let mut parts = number.trim_end_matches('.').split('.');
    let first = parts.next()?;
    let chapter = (!first.is_empty() && first.len() <= 2 && first.chars().all(|c| c.is_ascii_digit())) || (first.len() == 1 && first.chars().all(|c| c.is_ascii_uppercase()));
    let parts: Vec<&str> = parts.collect();
    let numbered = chapter && !parts.is_empty() && parts.iter().all(|p| !p.is_empty() && p.len() <= 2 && p.chars().all(|c| c.is_ascii_digit()));
    // a title follows the number
    let word = rest.split(|c: char| !c.is_alphabetic()).any(|w| w.chars().count() >= 3);
    (numbered && (rest.starts_with(|c: char| c.is_alphabetic()) || (rest.starts_with(|c: char| c.is_ascii_digit()) && word))).then_some(parts.len())
}

/// The level of every section heading (chapter titles keep theirs).
///
/// A book that numbers its sections says the level itself: "1.3 …" is
/// `#`, "1.3.1 …" is `##`. A heading without a number in such a book
/// stands at the level of the numbered headings of its type size; larger
/// than all of them it is `#`, smaller it comes below the deepest.
///
/// Where the chapter titles are set clearly larger than the "1.3 …"
/// headings (a quarter or more), the sections come a level below the
/// chapter: "1.3 …" is `##`. Where they are about the same size, as in a
/// book whose chapter title is hardly larger than its sections, both are `#`.
///
/// A book that does not number its sections keeps the nesting of its
/// table of contents (set by `links::link_toc`); a heading the contents do
/// not list goes by type size, like a listed heading of its size.
pub fn heading_levels(chapters: &mut [Chapter], chapter_size: Option<f32>) {
    // (level, size) of the headings that say their level
    let mut known: Vec<(usize, f32)> = Vec::new();
    let mut numbered = 0;
    for ch in chapters.iter() {
        for (i, b) in ch.blocks.iter().enumerate() {
            if let Block::Heading { size, text, .. } = &b.block {
                if let Some(d) = section_depth(&crate::plain(text)).filter(|_| i > 0) {
                    numbered += 1;
                    if *size > 0.0 {
                        known.push((d, *size));
                    }
                }
            }
        }
    }
    let by_number = numbered >= 5;
    if !by_number {
        known.clear();
        for ch in chapters.iter() {
            for (i, b) in ch.blocks.iter().enumerate() {
                if let Block::Heading { level, size, id, .. } = &b.block {
                    if i > 0 && !id.is_empty() && *size > 0.0 && *level >= 2 {
                        known.push((*level, *size));
                    }
                }
            }
        }
    }
    // the usual type size of each level
    let mut sizes: Vec<(usize, f32)> = Vec::new();
    let deepest = known.iter().map(|k| k.0).max().unwrap_or(0);
    for level in 1..=deepest {
        let mut of: Vec<f32> = known.iter().filter(|k| k.0 == level).map(|k| k.1).collect();
        if !of.is_empty() {
            of.sort_by(f32::total_cmp);
            sizes.push((level, of[of.len() / 2]));
        }
    }
    let by_size = |size: f32| -> Option<usize> {
        if size <= 0.0 || sizes.is_empty() {
            return None;
        }
        if let Some(&(level, _)) = sizes.iter().find(|(_, s)| (s - size).abs() <= 0.6) {
            return Some(level);
        }
        let (top, largest) = sizes.iter().copied().fold((1, 0.0f32), |a, s| if s.1 > a.1 { s } else { a });
        Some(if size > largest { top } else { sizes.iter().filter(|(_, s)| *s > size).map(|(l, _)| *l).max().unwrap_or(deepest) + 1 })
    };
    // sections clearly smaller than the chapter titles: a level below them
    let section = sizes.iter().find(|(l, _)| *l == 1).map(|(_, s)| *s);
    let below = match (by_number, chapter_size, section) {
        (true, Some(c), Some(s)) if c >= 1.25 * s => 1,
        _ => 0,
    };
    for ch in chapters.iter_mut() {
        for (i, b) in ch.blocks.iter_mut().enumerate() {
            let Block::Heading { level, size, id, text } = &mut b.block else { continue };
            // the chapter's own title
            if i == 0 && *level == 1 {
                continue;
            }
            if by_number {
                // (a title in the type of the chapter titles is one of them)
                let like_chapter = below == 1 && chapter_size.is_some_and(|c| *size >= c - 0.6);
                *level = if like_chapter { 1 } else { section_depth(&crate::plain(text)).or_else(|| by_size(*size)).unwrap_or(deepest + 1) + below };
            } else if id.is_empty() {
                if let Some(l) = by_size(*size) {
                    *level = l;
                }
            }
        }
    }
}


/// The number of a chapter that its first page sets large over its title
/// ("2", then "Quantum Dynamics"), read as a formula of its own: it stood
/// as the last block of the file before, "𝟐". The file's own name has the
/// number; the block goes (the page marks with it stay).
pub fn drop_chapter_numerals(chapters: &mut [Chapter]) {
    for i in 0..chapters.len().saturating_sub(1) {
        let next: String = chapters[i + 1].slug.chars().take_while(char::is_ascii_digit).collect();
        let Ok(next) = next.parse::<u32>() else { continue };
        let Some(last) = chapters[i].blocks.iter().rposition(|b| !matches!(b.block, Block::Anchor(_))) else { continue };
        let number = match &chapters[i].blocks[last].block {
            Block::Equation { latex, tag: None, .. } => {
                let t = latex.trim();
                t.strip_prefix("\\mathbf{").and_then(|t| t.strip_suffix('}')).unwrap_or(t).trim().parse::<u32>().ok()
            }
            _ => None,
        };
        if number == Some(next) {
            chapters[i].blocks.remove(last);
        }
    }
}

/// The label of the next part after `label`, in its form: "(a)" → "(b)",
/// "a." → "b.", "a)" → "b)", "a" → "b". None past "z" or for a number.
fn next_letter(label: &str) -> Option<String> {
    let at = label.find(|c: char| c.is_ascii_lowercase())?;
    let c = label[at..].chars().next()?;
    if c == 'z' || label.chars().filter(char::is_ascii_alphanumeric).count() != 1 {
        return None;
    }
    Some(format!("{}{}{}", &label[..at], (c as u8 + 1) as char, &label[at + 1..]))
}

/// A displayed formula that begins with the label of a part, read into
/// it ("( b ) \bar{\psi} …", "\text{(c)} \quad …", "\text{b} \quad …",
/// "c \psi …"): the formula after it, if it begins with the letter `l`.
fn part_in_display(latex: &str, l: char) -> Option<&str> {
    let t = latex.trim_start();
    let forms = [format!("\\text{{({l})}}"), format!("\\mathrm{{({l})}}"), format!("\\text{{{l}}}"), format!("\\mathrm{{{l}}}"), format!("( {l} )"), format!("({l})"), format!("{l} ")];
    let rest = forms.iter().find_map(|f| t.strip_prefix(f.as_str()))?;
    let rest = rest.trim_start();
    let rest = ["\\qquad", "\\quad", "\\,", "~"].iter().find_map(|q| rest.strip_prefix(q)).unwrap_or(rest).trim_start();
    (!rest.is_empty() && !rest.contains('&') && !rest.contains("\\tag") && !rest.contains("\\begin")).then_some(rest)
}

/// The parts of a list, "a"/"(a)"/"a." and on, of which the first is a
/// paragraph and the next were read into displayed formulas of their own
/// ("a ψ(x) = … for …" over displays "b ψ(x) = …", "c ψ(x) = …"): each
/// such display is a line of the list again, its label in the text, the
/// formula after it, set where the first part is set. Only displays that
/// follow one another, each with the next letter, and without a number.
/// Gives the paragraphs of the runs of parts labelled by a letter alone,
/// two at least ("a" is a word too: alone it is no label).
fn parts_from_displays(blocks: &mut [Blk]) -> HashSet<usize> {
    use crate::Inline;
    let mut bare = HashSet::new();
    let mut k = 0;
    while k < blocks.len() {
        let head = match &blocks[k].block {
            Block::Para(inl) => inl.iter().find(|x| !matches!(x, Inline::Anchor(_))).and_then(|x| match x {
                Inline::Text(t) => t.split_whitespace().next().map(str::to_string),
                _ => None,
            }),
            _ => None,
        };
        let Some(first) = head.filter(|w| matches!(w.as_str(), "a" | "(a)" | "a." | "a)")) else {
            k += 1;
            continue;
        };
        let indent = blocks[k].indent;
        let mut label = first;
        let mut j = k + 1;
        while j < blocks.len() {
            let Some(next) = next_letter(&label) else { break };
            let l = next.chars().find(char::is_ascii_lowercase).unwrap();
            // (a part that is a paragraph: the run goes on)
            if let Block::Para(inl) = &blocks[j].block {
                if matches!(inl.iter().find(|x| !matches!(x, Inline::Anchor(_))), Some(Inline::Text(t)) if t.split_whitespace().next() == Some(next.as_str())) {
                    label = next;
                    j += 1;
                    continue;
                }
                break;
            }
            let Block::Equation { latex, tag: None, .. } = &blocks[j].block else { break };
            let Some(rest) = part_in_display(latex, l) else { break };
            let text = vec![Inline::Text(format!("{next} ")), Inline::Math(rest.trim_end_matches(['.', ',', ' ']).to_string()), Inline::Text(rest.trim_end().chars().rev().take_while(|c| matches!(c, '.' | ',')).collect())];
            let text: Vec<Inline> = text.into_iter().filter(|x| !matches!(x, Inline::Text(t) if t.is_empty())).collect();
            blocks[j].block = Block::Para(text);
            blocks[j].indent = indent.map(|i| crate::Indent { rest: None, ..i });
            label = next;
            j += 1;
        }
        if label.len() == 1 && j >= k + 2 {
            bare.extend(k..j);
        }
        k = j.max(k + 1);
    }
    bare
}

/// The first label of the list a label is the second of: "(ii)" → "(i)",
/// "(b)" → "(a)", "b." → "a.", "2." → "1.".
fn first_label(label: &str) -> Option<String> {
    let open = if label.starts_with('(') { "(" } else { "" };
    let core = label.trim_start_matches('(');
    let (core, close) = match core.strip_suffix(')') {
        Some(c) => (c, ")"),
        None => (core.strip_suffix('.')?, "."),
    };
    let first = match core {
        "ii" => "i",
        "b" => "a",
        "2" => "1",
        _ => return None,
    };
    Some(format!("{open}{first}{close}"))
}

/// The first item of a list read as the last line of the paragraph before
/// it, after a line break ("… The two most important errors were<br>(i)
/// using …"), where the second item is a paragraph of its own: a
/// paragraph of its own again, set as the second is.
fn split_first_items(blocks: &mut Vec<Blk>) {
    use crate::Inline;
    let mut k = 1;
    while k < blocks.len() {
        let second = match &blocks[k].block {
            Block::Para(inl) => match inl.iter().find(|x| !matches!(x, Inline::Anchor(_))) {
                Some(Inline::Text(t)) => t.split_whitespace().next().and_then(first_label),
                _ => None,
            },
            _ => None,
        };
        let Some(first) = second else {
            k += 1;
            continue;
        };
        let cut = match &blocks[k - 1].block {
            Block::Para(inl) => inl.iter().rposition(|x| *x == Inline::Break).filter(|&b| matches!(inl.get(b + 1), Some(Inline::Text(t)) if t.split_whitespace().next() == Some(first.as_str()))),
            _ => None,
        };
        if let Some(b) = cut {
            let Block::Para(inl) = &mut blocks[k - 1].block else { unreachable!() };
            let mut rest = inl.split_off(b + 1);
            inl.pop();
            if let Some(Inline::Text(t)) = rest.first_mut() {
                *t = t.trim_start().to_string();
            }
            let new = Blk { block: Block::Para(rest), indent: blocks[k].indent.map(|i| crate::Indent { rest: None, ..i }), ..blocks[k - 1].clone() };
            blocks.insert(k, new);
            k += 1;
        }
        k += 1;
    }
}

/// Does label `b` come right after label `a` in a list: "(a)" "(b)",
/// "2." "3.", "1.4" "1.5", "(iii)" "(iv)"?
fn follows(a: &str, b: &str) -> bool {
    if next_letter(a).as_deref() == Some(b) {
        return true;
    }
    let core = |l: &str| l.trim_start_matches('(').trim_end_matches([')', '.']).to_string();
    let (a, b) = (core(a), core(b));
    const ROMAN: [&str; 12] = ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x", "xi", "xii"];
    if let (Some(x), Some(y)) = (ROMAN.iter().position(|r| *r == a), ROMAN.iter().position(|r| *r == b)) {
        return y == x + 1;
    }
    let (ah, at) = a.rsplit_once('.').map_or(("", a.as_str()), |(h, t)| (h, t));
    let (bh, bt) = b.rsplit_once('.').map_or(("", b.as_str()), |(h, t)| (h, t));
    ah == bh && matches!((at.parse::<u32>(), bt.parse::<u32>()), (Ok(x), Ok(y)) if y == x + 1)
}

/// Items of a list run into one paragraph ("1. Draw a diagram … . 2. Label
/// each line … . 3. Associate …"), where the list goes on after it with
/// the next label at the head of a paragraph (within a few blocks: "4.
/// Momenta …", its lines hanging): each a paragraph of its own, set as
/// that one is. A label
/// is taken only where a sentence has ended before it and the labels come
/// in turn.
fn split_run_in_items(blocks: &mut Vec<Blk>) {
    use crate::Inline;
    let head = |b: &Blk| match &b.block {
        Block::Para(inl) => match inl.iter().find(|x| !matches!(x, Inline::Anchor(_))) {
            Some(Inline::Text(t) | Inline::Strong(t)) => t.split_whitespace().next().filter(|w| crate::is_label(w)).map(str::to_string),
            _ => None,
        },
        _ => None,
    };
    let mut k = 0;
    while k < blocks.len() {
        let Some(first) = head(&blocks[k]) else {
            k += 1;
            continue;
        };
        // (where the labels in turn stand in the paragraph: inline, byte)
        let Block::Para(inl) = &blocks[k].block else { unreachable!() };
        let mut label = first;
        let mut cuts: Vec<(usize, usize)> = Vec::new();
        let mut ended = false;
        for (i, x) in inl.iter().enumerate() {
            let Inline::Text(t) = x else {
                ended = false;
                continue;
            };
            let mut from = 0;
            while let Some(next) = next_in_turn(&label) {
                let found = t[from..].match_indices(next.as_str()).map(|(at, _)| from + at).find(|&at| {
                    let before = t[..at].trim_end();
                    // (a sentence ended before it: in this piece of text, or
                    // at the end of the piece before)
                    let ends = if before.is_empty() { ended } else { before.ends_with(['.', ':', ';', '?', '!', ')']) && t[..at].ends_with(' ') };
                    ends && t[at + next.len()..].starts_with(' ') && !(i == 0 && at == 0)
                });
                match found {
                    Some(at) => {
                        cuts.push((i, at));
                        label = next;
                        from = at + label.len();
                    }
                    None => break,
                }
            }
            ended = t.trim_end().ends_with(['.', ':', ';', '?', '!', ')']);
        }
        // (the list goes on after it: the next label heads a paragraph soon)
        let after = next_in_turn(&label);
        // (and hangs there, as the page shows: parts printed side by side
        // on one line, "(b) … (c) …", stay as they are)
        let hangs = |b: &Blk| b.indent.is_some_and(|i| matches!((i.rest, i.words), (Some(r), Some(w)) if r - i.first >= 0.6 && (r - w).abs() <= 0.5));
        let goes_on = (k + 1..(k + 6).min(blocks.len())).find(|&j| head(&blocks[j]).is_some_and(|h| Some(h) == after) && hangs(&blocks[j]));
        let (Some(j), false) = (goes_on, cuts.is_empty()) else {
            k += 1;
            continue;
        };
        let indent = blocks[j].indent.map(|i| crate::Indent { rest: None, ..i });
        let Block::Para(inl) = std::mem::replace(&mut blocks[k].block, Block::Para(Vec::new())) else { unreachable!() };
        // (cut from the last, so the earlier places stay where they are)
        let mut pieces: Vec<Vec<Inline>> = Vec::new();
        let mut rest = inl;
        for &(i, at) in cuts.iter().rev() {
            let mut tail = rest.split_off(i);
            let Inline::Text(t) = &mut tail[0] else { unreachable!() };
            let (a, b) = t.split_at(at);
            let (a, b) = (a.trim_end().to_string(), b.to_string());
            tail[0] = Inline::Text(b);
            if !a.is_empty() {
                rest.push(Inline::Text(a));
            }
            pieces.push(tail);
        }
        pieces.push(rest);
        pieces.reverse();
        let n = pieces.len();
        let template = blocks[k].clone();
        let made: Vec<Blk> = pieces
            .into_iter()
            .enumerate()
            .map(|(m, p)| Blk { block: Block::Para(p), indent: if m == 0 { template.indent } else { indent }, ..template.clone() })
            .collect();
        blocks.splice(k..k + 1, made);
        k += n;
    }
}

/// The label after `label` in a list, in its form: "2." → "3.", "(b)" →
/// "(c)", "b." → "c.". (Numbers and letters only.)
fn next_in_turn(label: &str) -> Option<String> {
    if let Some(n) = next_letter(label) {
        return Some(n);
    }
    let at = label.find(|c: char| c.is_ascii_digit())?;
    let end = at + label[at..].find(|c: char| !c.is_ascii_digit()).unwrap_or(label.len() - at);
    let n: u32 = label[at..end].parse().ok()?;
    (!label[end..].starts_with(|c: char| c.is_ascii_digit()) && !label[..at].contains(|c: char| c.is_ascii_digit())).then(|| format!("{}{}{}", &label[..at], n + 1, &label[end..]))
}

/// Items whose label hangs out to the left of their text, as the book sets
/// them: a paragraph headed by a label ("5.", "1.4", "(a)", "b.", "(iv)")
/// whose lines after the first begin where the words after the label do
/// (see `crate::Indent`). A paragraph of one line shows nothing of it: it
/// is taken as the paragraphs of several lines with a label of its kind
/// that begin where it begins, in its chapter or else in the book, most of
/// them. Two at least of a kind in a chapter, or none is. Then each such
/// paragraph opens an item, and what follows is in it — the paragraphs set
/// in to its words, displays, pictures — up to a paragraph that begins
/// out to the left of its words, another item that begins there or further
/// left, a heading, or a box. An item whose label begins at or past the
/// words of the item open before it is in that item: one level deeper
/// (the parts "(a)", "(b)" of a problem "5."). Nothing changes in the
/// problems the outline rule has set (`links::link_problems`, `Blk::hangs`,
/// their parts by `emit::lettered`), nor in a box.
pub fn hanging_items(chapters: &mut [Chapter]) {
    use crate::Inline;
    for ch in chapters.iter_mut() {
        split_first_items(&mut ch.blocks);
        split_run_in_items(&mut ch.blocks);
    }
    let bare: Vec<HashSet<usize>> = chapters.iter_mut().map(|ch| parts_from_displays(&mut ch.blocks)).collect();
    fn label(inl: &[Inline], bare: bool) -> Option<&str> {
        let first = inl.iter().find(|x| !matches!(x, Inline::Anchor(_)))?;
        let (Inline::Text(t) | Inline::Strong(t)) = first else { return None };
        let w = t.split_whitespace().next()?;
        (crate::is_label(w) || (bare && w.len() == 1)).then_some(w)
    }
    // (a label's kind: in brackets, closed by one, a number or a letter,
    // with a stop)
    type Kind = (bool, bool, bool, bool);
    // (chapter, block, kind, first, words, what its lines show)
    type Head = (usize, usize, Kind, f32, f32, Option<bool>);
    fn kind(l: &str) -> Kind {
        (l.starts_with('('), l.ends_with(')'), l.trim_start_matches('(').starts_with(|c: char| c.is_ascii_digit()), l.ends_with('.'))
    }
    // (chapter, block, kind, first, words, what its lines show)
    let mut heads: Vec<Head> = Vec::new();
    // (each head's label, to see which follow one another)
    let mut labels: Vec<String> = Vec::new();
    for (ci, ch) in chapters.iter().enumerate() {
        for (bi, b) in ch.blocks.iter().enumerate() {
            let (Block::Para(inl), Some(ind)) = (&b.block, &b.indent) else { continue };
            let (Some(l), Some(words)) = (label(inl, bare[ci].contains(&bi)), ind.words) else { continue };
            // (a second line that begins neither near the first nor near
            // the words after the label shows nothing: a formula, a line
            // misread)
            let shows = ind.rest.and_then(|rest| {
                if rest - ind.first >= 0.6 && (rest - words).abs() <= 0.5 {
                    Some(true)
                } else if (rest - ind.first).abs() <= 0.4 || rest < ind.first {
                    Some(false)
                } else {
                    None
                }
            });
            heads.push((ci, bi, kind(l), ind.first, words, shows));
            labels.push(l.to_string());
        }
    }
    let like = |h: &Head, chapter: bool| {
        heads
            .iter()
            .filter(|g| g.5.is_some() && g.2 == h.2 && (!chapter || g.0 == h.0) && (g.3 - h.3).abs() <= 0.5 && (g.4 - h.4).abs() <= 0.8)
            .fold((0, 0), |(y, n), g| if g.5 == Some(true) { (y + 1, n) } else { (y, n + 1) })
    };
    let hanging: Vec<bool> = heads
        .iter()
        .map(|h| {
            h.5.unwrap_or_else(|| {
                let (y, n) = like(h, true);
                let (y, n) = if y + n > 0 { (y, n) } else { like(h, false) };
                // (nothing in the book shows how such a label is set: the
                // parts of a list by letters or numerals, their labels
                // hanging — not a number, which may begin a line of text)
                y > n || (y + n == 0 && !h.2 .2)
            })
        })
        .collect();
    // (the items of one list are set alike: the labels of a kind that
    // follow one another in a chapter, "(a)", "(b)", "(c)" — each as most
    // of them are, and none where as many show the one as the other)
    let mut hanging = hanging;
    let mut start = 0;
    for k in 1..=heads.len() {
        let goes_on = k < heads.len() && heads[k].0 == heads[k - 1].0 && heads[k].2 == heads[k - 1].2 && follows(&labels[k - 1], &labels[k]);
        if goes_on {
            continue;
        }
        if k - start >= 2 {
            let yes = hanging[start..k].iter().filter(|v| **v).count();
            let all = 2 * yes > k - start;
            hanging[start..k].iter_mut().for_each(|v| *v = all);
        }
        start = k;
    }
    if std::env::var_os("PDF2MD_HANGDEBUG").is_some() {
        for (k, h) in heads.iter().enumerate() {
            let ind = chapters[h.0].blocks[h.1].indent.unwrap();
            eprintln!("HANG ch{} b{} {:6} first {:5.2} rest {:>5} words {:5.2} shows {:?} like {:?}/{:?} -> {}", h.0, h.1, labels[k], h.3, ind.rest.map_or("-".into(), |r| format!("{r:.2}")), h.4, h.5, like(h, true), like(h, false), hanging[k]);
        }
    }
    let mut count: HashMap<(usize, Kind), usize> = HashMap::new();
    for (h, &v) in heads.iter().zip(&hanging) {
        if v {
            *count.entry((h.0, h.2)).or_default() += 1;
        }
    }
    let mut items: HashSet<(usize, usize)> = heads.iter().zip(&hanging).filter(|(h, &v)| v && count[&(h.0, h.2)] >= 2).map(|(h, _)| (h.0, h.1)).collect();
    // (an item stands with others: the label of its kind before it or
    // after it in its chapter hangs too — one alone among labels that do
    // not is misread)
    let alone: Vec<(usize, usize)> = heads
        .iter()
        .enumerate()
        .filter(|(_, h)| items.contains(&(h.0, h.1)))
        .filter(|(k, h)| {
            let before = heads[..*k].iter().rev().find(|g| g.0 == h.0 && g.2 == h.2);
            let after = heads[k + 1..].iter().find(|g| g.0 == h.0 && g.2 == h.2);
            ![before, after].into_iter().flatten().any(|g| items.contains(&(g.0, g.1)))
        })
        .map(|(_, h)| (h.0, h.1))
        .collect();
    for a in alone {
        items.remove(&a);
    }
    // (how far the labels of a kind hang out: one measure for those whose
    // text begins at one place in a chapter — the second line where there
    // is one, else the words after the label — from where the leftmost of
    // them begins. Labels that begin at different places, "9." and "10.",
    // end at one: set to the right in their room)
    let col = |h: &Head| chapters[h.0].blocks[h.1].indent.and_then(|i| i.rest).filter(|_| h.5 == Some(true)).unwrap_or(h.4);
    let chosen: Vec<&Head> = heads.iter().filter(|h| items.contains(&(h.0, h.1))).collect();
    let hang_of: HashMap<(usize, usize), (f32, bool)> = chosen
        .iter()
        .map(|h| {
            let c = col(h);
            let group: Vec<&&Head> = chosen.iter().filter(|g| g.0 == h.0 && g.2 == h.2 && (col(g) - c).abs() <= 0.4).collect();
            let mut cols: Vec<f32> = group.iter().map(|g| col(g)).collect();
            cols.sort_by(f32::total_cmp);
            let least = group.iter().map(|g| g.3).fold(f32::MAX, f32::min);
            let most = group.iter().map(|g| g.3).fold(f32::MIN, f32::max);
            ((h.0, h.1), (((cols[cols.len() / 2] - least) * 10.0).round() / 10.0, most - least >= 0.3))
        })
        .collect();
    // (a label set in bold among labels of its kind that are not, as a
    // scan's reader may give one: in the type of the others)
    let bold = |h: &Head| {
        let Block::Para(inl) = &chapters[h.0].blocks[h.1].block else { return false };
        matches!(inl.iter().find(|x| !matches!(x, Inline::Anchor(_))), Some(Inline::Strong(t)) if crate::is_label(t.trim()) || t.trim().len() == 1)
    };
    let mut plain_labels: Vec<(usize, usize)> = Vec::new();
    for h in heads.iter().filter(|h| items.contains(&(h.0, h.1)) && bold(h)) {
        let kin: Vec<_> = heads.iter().filter(|g| g.0 == h.0 && g.2 == h.2 && items.contains(&(g.0, g.1))).collect();
        if 2 * kin.iter().filter(|g| bold(g)).count() < kin.len() {
            plain_labels.push((h.0, h.1));
        }
    }
    for (ci, bi) in plain_labels {
        if let Block::Para(inl) = &mut chapters[ci].blocks[bi].block {
            if let Some(k) = inl.iter().position(|x| !matches!(x, Inline::Anchor(_))) {
                if let Inline::Strong(t) = &inl[k] {
                    inl[k] = Inline::Text(t.clone());
                    // (the space after it, if the text goes on without one)
                    if let Some(Inline::Text(n)) = inl.get_mut(k + 1) {
                        if !n.starts_with(' ') {
                            n.insert(0, ' ');
                        }
                    }
                }
            }
        }
    }
    for (ci, ch) in chapters.iter_mut().enumerate() {
        // (the items open: where their words begin)
        let mut open: Vec<f32> = Vec::new();
        let (mut in_problem, mut in_box) = (false, false);
        for (bi, b) in ch.blocks.iter_mut().enumerate() {
            match &b.block {
                Block::Heading { .. } | Block::Rule => {
                    open.clear();
                    in_problem = false;
                }
                Block::Panel | Block::BarPanel => {
                    open.clear();
                    in_box = true;
                }
                Block::PanelEnd => in_box = false,
                Block::Para(_) if b.hangs => {
                    open.clear();
                    in_problem = true;
                }
                Block::Para(_) if !in_problem && !in_box => {
                    let Some(ind) = b.indent.as_mut() else { continue };
                    let mut closes = 0;
                    if items.contains(&(ci, bi)) {
                        while open.last().is_some_and(|&w| ind.first < w - 0.4) {
                            open.pop();
                            closes += 1;
                        }
                        let (hang, right) = hang_of[&(ci, bi)];
                        // (its text begins where the labels of its kind end
                        // at the latest)
                        open.push(ind.words.map_or(ind.first + hang, |w| w.max(ind.first + 0.5)));
                        ind.opens = open.len() as u8;
                        ind.hang = hang;
                        ind.right = right;
                    } else {
                        let left = ind.rest.map_or(ind.first, |r| r.min(ind.first));
                        while open.last().is_some_and(|&w| left < w - 0.5) {
                            open.pop();
                            closes += 1;
                        }
                    }
                    ind.closes = closes;
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sections_of_an_article_are_files_by_their_numbers() {
        let mut chapters: Vec<Chapter> = ["Front Matter", "I. INTRODUCTION", "II. EINSTEIN, PODOLSKY, ROSEN, AND BELL", "III. CONCLUSION", "ACKNOWLEDGMENTS", "References"].iter().map(|t| Chapter { title: t.to_string(), ..Default::default() }).collect();
        assign_slugs(&mut chapters);
        let slugs: Vec<&str> = chapters.iter().map(|c| c.slug.as_str()).collect();
        assert_eq!(slugs, ["00-front-matter", "01-introduction", "02-einstein-podolsky-rosen-and-bell", "03-conclusion", "04-acknowledgments", "05-references"]);
        // (a chapter's "I.1 Who Needs It?" is no such numeral)
        assert_eq!(roman_number("I.1 Who Needs It?"), None);
    }

    #[test]
    fn items_whose_labels_hang_out_are_found_on_the_page() {
        use crate::{Indent, Inline};
        let at = |first: f32, rest: Option<f32>, words: Option<f32>| Some(Indent { first, rest, words, opens: 0, hang: 0.0, right: false, closes: 0 });
        let para = |t: &str, indent: Option<Indent>| Blk { block: Block::Para(vec![Inline::Text(t.into())]), page: 0, centered: false, goes_on: false, hangs: false, indent };
        let eq = |latex: &str| Blk { block: Block::Equation { latex: latex.into(), tag: None, source: None, place: None }, page: 0, centered: false, goes_on: false, hangs: false, indent: None };
        let blocks = vec![
            para("Text at the margin of the chapter, of several lines.", at(0.0, Some(0.0), None)),
            // (problems: the lines after the first set in to the words)
            para("9. A beam of photons of momentum p is incident.", at(1.2, Some(2.5), Some(2.5))),
            para("10. The wave-function of a particle is given.", at(0.7, Some(2.5), Some(2.5))),
            para("Answer", at(2.5, None, None)),
            // (parts of one line, then two read into displays)
            para("a ψ(x) = 1/√(2a) for −a < x < a.", at(3.7, None, Some(4.9))),
            eq("\\text{b} \\quad \\psi(x) = e^{-x^2}"),
            eq("c \\psi ( x ) = \\delta ( x - x_{0} )."),
            para("11. A particle is in the state ψ.", at(0.7, None, Some(2.5))),
            para("Back at the margin, the chapter's text goes on.", at(0.0, Some(0.0), None)),
            // (a list whose lines run back to the margin: no hanging)
            para("(a) Estimate the wavelength shifts of the rays.", at(1.0, Some(0.0), Some(2.0))),
            para("(b) Find the energy of the electron.", at(1.0, Some(0.0), Some(2.0))),
        ];
        let mut chs = vec![Chapter { blocks, ..Default::default() }];
        hanging_items(&mut chs);
        let b = &chs[0].blocks;
        let ind = |k: usize| b[k].indent.unwrap();
        assert_eq!(ind(0).opens, 0);
        assert_eq!((ind(1).opens, ind(2).opens), (1, 1));
        // (one measure for the numbers, from the leftmost, set to the right)
        assert_eq!((ind(1).hang, ind(1).right), (1.8, true));
        assert_eq!((ind(3).opens, ind(3).closes), (0, 0));
        assert_eq!(ind(4).opens, 2);
        assert!(matches!(&b[5].block, Block::Para(t) if matches!(t.as_slice(), [Inline::Text(l), Inline::Math(m)] if l == "b " && m == "\\psi(x) = e^{-x^2}")));
        assert!(matches!(&b[6].block, Block::Para(t) if matches!(t.as_slice(), [Inline::Text(l), Inline::Math(m), Inline::Text(e)] if l == "c " && m == "\\psi ( x ) = \\delta ( x - x_{0} )" && e == ".")));
        assert_eq!((ind(5).opens, ind(6).opens), (2, 2));
        // (the next problem ends the parts and the problem before)
        assert_eq!((ind(7).opens, ind(7).closes), (1, 2));
        assert_eq!((ind(8).opens, ind(8).closes), (0, 1));
        assert_eq!((ind(9).opens, ind(10).opens), (0, 0));
    }

    #[test]
    fn items_run_into_one_paragraph_are_their_own() {
        use crate::{Indent, Inline};
        let at = |first: f32, rest: Option<f32>, words: Option<f32>| Some(Indent { first, rest, words, opens: 0, hang: 0.0, right: false, closes: 0 });
        let blk = |inl: Vec<Inline>, indent: Option<Indent>| Blk { block: Block::Para(inl), page: 0, centered: false, goes_on: false, hangs: false, indent };
        let eq = Blk { block: Block::Equation { latex: "x".into(), tag: None, source: None, place: None }, page: 0, centered: false, goes_on: false, hangs: false, indent: None };
        let blocks = vec![
            blk(vec![Inline::Text("1. Draw a diagram of the process (fig. 7). 2. Label each line with a momentum ".into()), Inline::Math("k".into()), Inline::Text(". 3. Associate with each vertex".into())], at(0.0, Some(1.2), Some(1.2))),
            eq,
            blk(vec![Inline::Text("forcing the sum to be equal.".into())], at(1.2, Some(1.2), None)),
            blk(vec![Inline::Text("4. Momenta of internal lines are integrated over, as a long line.".into())], at(0.0, Some(1.2), Some(1.2))),
            blk(vec![Inline::Text("Not 1. a list: 2. no.".into())], at(0.0, Some(0.0), None)),
        ];
        let mut chs = vec![Chapter { blocks, ..Default::default() }];
        hanging_items(&mut chs);
        let b = &chs[0].blocks;
        let text = |k: usize| if let Block::Para(t) = &b[k].block { crate::plain(t) } else { String::new() };
        assert_eq!(text(0), "1. Draw a diagram of the process (fig. 7).");
        assert_eq!(text(1), "2. Label each line with a momentum k.");
        assert_eq!(text(2), "3. Associate with each vertex");
        assert_eq!([0, 1, 2, 5].map(|k| b[k].indent.unwrap().opens), [1, 1, 1, 1]);
        assert_eq!(text(6), "Not 1. a list: 2. no.");
    }

    #[test]
    fn a_lists_first_item_read_into_the_paragraph_before_is_its_own() {
        use crate::{Indent, Inline};
        let at = |first: f32, rest: Option<f32>, words: Option<f32>| Some(Indent { first, rest, words, opens: 0, hang: 0.0, right: false, closes: 0 });
        let blk = |inl: Vec<Inline>, indent: Option<Indent>| Blk { block: Block::Para(inl), page: 0, centered: false, goes_on: false, hangs: false, indent };
        let blocks = vec![
            blk(vec![Inline::Text("The two most important errors were".into()), Inline::Break, Inline::Text("(i) using non-relativistic wave-functions;".into())], at(0.0, Some(0.0), None)),
            blk(vec![Inline::Text("(ii) neglecting the finite mass of the proton, which is a long line.".into())], at(0.0, Some(2.0), Some(2.0))),
            blk(vec![Inline::Text("(iii) effects of fourth order in the radiation interaction, a long line.".into())], at(0.0, Some(2.0), Some(2.0))),
        ];
        let mut chs = vec![Chapter { blocks, ..Default::default() }];
        hanging_items(&mut chs);
        let b = &chs[0].blocks;
        assert_eq!(b.len(), 4);
        assert!(matches!(&b[0].block, Block::Para(t) if t.len() == 1));
        assert!(matches!(&b[1].block, Block::Para(t) if matches!(t.as_slice(), [Inline::Text(x)] if x.starts_with("(i) using"))));
        assert_eq!([1, 2, 3].map(|k| b[k].indent.unwrap().opens), [1, 1, 1]);
    }

    fn chapter(title: &str, section: Option<&str>) -> Chapter {
        let blocks = section
            .map(|s| Blk { block: Block::Heading { level: 2, size: 0.0, id: String::new(), text: vec![crate::Inline::Text(s.into())] }, page: 0, centered: false, goes_on: false, hangs: false, indent: None })
            .into_iter()
            .collect();
        Chapter { title: title.into(), blocks, ..Default::default() }
    }

    #[test]
    fn files_are_numbered_like_the_chapters() {
        let mut chs = vec![
            chapter("Front Matter", None),
            chapter("Contents", None),
            chapter("Preface", None),
            chapter("Fundamental Concepts", Some("1.1 The Stern–Gerlach Experiment")),
            chapter("Quantum Dynamics", Some("2.1 Time Evolution")),
            chapter("Appendix A Units", Some("A.1 Coulomb's Law")),
            chapter("Index", None),
        ];
        merge_front_matter(&mut chs, None);
        assign_slugs(&mut chs);
        let slugs: Vec<&str> = chs.iter().map(|c| c.slug.as_str()).collect();
        assert_eq!(slugs, ["00-front-matter", "01-fundamental-concepts", "02-quantum-dynamics", "03-appendix-a-units", "04-index"]);
        // the merged parts keep their titles as headings
        assert_eq!(chs[0].blocks.len(), 2);

        // no numbered chapters: in order, nothing merged
        let mut chs = vec![chapter("Front Matter", None), chapter("Introduction", None), chapter("The Dirac Theory", None)];
        merge_front_matter(&mut chs, None);
        assign_slugs(&mut chs);
        assert_eq!(chs[2].slug, "02-the-dirac-theory");
    }

    #[test]
    fn a_chapter_named_under_its_number_is_one_title() {
        assert!(crate::blocks::is_chapter_label("Chapter 3"));
        assert!(crate::blocks::is_chapter_label("Appendix B"));
        assert!(crate::blocks::is_chapter_label("CHAPTER IV"));
        assert!(!crate::blocks::is_chapter_label("Chapter 3 Waves"));
        assert!(!crate::blocks::is_chapter_label("Chapter summary"));
        let mut chs = vec![chapter("Title Pages", None), chapter("Contents", None), chapter("Chapter 1 Coordinate Systems", None), chapter("Chapter 2 Vector Algebra", None), chapter("Appendix A Numerical Methods", None)];
        assign_slugs(&mut chs);
        let slugs: Vec<&str> = chs.iter().map(|c| c.slug.as_str()).collect();
        assert_eq!(slugs[2..], ["01-coordinate-systems", "02-vector-algebra", "03-appendix-a-numerical-methods"]);
    }

    #[test]
    fn section_numbers_say_the_level() {
        assert_eq!(super::section_depth("1.3 Base Kets and Matrix Representations"), Some(1));
        assert_eq!(super::section_depth("1.3.1 Eigenkets of an Observable"), Some(2));
        assert_eq!(super::section_depth("A.2 The SI System"), Some(1));
        assert_eq!(super::section_depth("2 Quantum Dynamics"), None);
        assert_eq!(super::section_depth("Problems"), None);
        assert_eq!(super::section_depth("1.5 times the width"), Some(1)); // a title all the same, if it is a heading
        assert_eq!(super::section_depth("1925 Heisenberg"), None);
        assert_eq!(super::section_depth("3.14"), None);
        assert_eq!(super::section_depth("6.2 3D Problems in Cartesian Coordinates"), Some(1));
        assert_eq!(super::section_depth("1.1.1 1859-1900: Failure of Classical Physics"), Some(2));
        assert_eq!(super::section_depth("3.14 2.72"), None);
    }

    #[test]
    fn sections_come_below_a_clearly_larger_chapter_title() {
        let book = || {
            let h = |t: &str, size: f32| Blk { block: Block::Heading { level: 2, size, id: String::new(), text: vec![crate::Inline::Text(t.into())] }, page: 0, centered: false, goes_on: false, hangs: false, indent: None };
            let mut blocks = vec![Blk { block: Block::Para(vec![crate::Inline::Text("Words.".into())]), page: 0, centered: false, goes_on: false, hangs: false, indent: None }];
            for n in 1..=3 {
                blocks.push(h(&format!("1.{n} A Section"), 32.0));
                blocks.push(h(&format!("1.{n}.1 A Subsection"), 25.0));
            }
            blocks.push(h("Problems", 32.0));
            vec![Chapter { title: "One".into(), blocks, ..Default::default() }]
        };
        let levels = |chapters: &[Chapter]| -> Vec<usize> {
            chapters[0].blocks.iter().filter_map(|b| if let Block::Heading { level, .. } = &b.block { Some(*level) } else { None }).collect()
        };
        // chapter titles hardly larger than the sections: the same level
        let mut same = book();
        super::heading_levels(&mut same, Some(37.0));
        assert_eq!(levels(&same), [1, 2, 1, 2, 1, 2, 1]);
        // clearly larger: sections a level below
        let mut below = book();
        super::heading_levels(&mut below, Some(45.0));
        assert_eq!(levels(&below), [2, 3, 2, 3, 2, 3, 2]);
    }

    #[test]
    fn a_chapter_s_big_number_left_at_the_end_of_the_file_before_goes() {
        let eq = |latex: &str| Blk { block: Block::Equation { latex: latex.into(), tag: None, source: None, place: None }, page: 0, centered: false, goes_on: false, hangs: false, indent: None };
        let anchor = || Blk { block: Block::Anchor("p62".into()), page: 0, centered: false, goes_on: false, hangs: false, indent: None };
        let chapter = |slug: &str, blocks: Vec<Blk>| Chapter { slug: slug.into(), blocks, ..Default::default() };
        let mut chapters = vec![chapter("01-a", vec![eq("x = 1"), anchor(), eq("\\mathbf{2}")]), chapter("02-b", vec![eq("\\mathbf{4}")]), chapter("03-c", vec![])];
        drop_chapter_numerals(&mut chapters);
        // (the number of the next file goes, its page mark stays; another number stays)
        assert_eq!(chapters[0].blocks.len(), 2);
        assert!(matches!(chapters[0].blocks[1].block, Block::Anchor(_)));
        assert_eq!(chapters[1].blocks.len(), 1);
    }
}

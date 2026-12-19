//! Split the block stream into chapters.
//!
//! A chapter starts at every heading set in the chapter-title font size
//! (the most common large size in the book, see `blocks::stats`). Everything
//! before the first one is the front matter (title page, table of contents).

use crate::{plain, Blk, Block, Chapter};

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

    fn chapter(title: &str, section: Option<&str>) -> Chapter {
        let blocks = section
            .map(|s| Blk { block: Block::Heading { level: 2, size: 0.0, id: String::new(), text: vec![crate::Inline::Text(s.into())] }, page: 0, centered: false, goes_on: false, hangs: false })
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
            let h = |t: &str, size: f32| Blk { block: Block::Heading { level: 2, size, id: String::new(), text: vec![crate::Inline::Text(t.into())] }, page: 0, centered: false, goes_on: false, hangs: false };
            let mut blocks = vec![Blk { block: Block::Para(vec![crate::Inline::Text("Words.".into())]), page: 0, centered: false, goes_on: false, hangs: false }];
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
        let eq = |latex: &str| Blk { block: Block::Equation { latex: latex.into(), tag: None, source: None, place: None }, page: 0, centered: false, goes_on: false, hangs: false };
        let anchor = || Blk { block: Block::Anchor("p62".into()), page: 0, centered: false, goes_on: false, hangs: false };
        let chapter = |slug: &str, blocks: Vec<Blk>| Chapter { slug: slug.into(), blocks, ..Default::default() };
        let mut chapters = vec![chapter("01-a", vec![eq("x = 1"), anchor(), eq("\\mathbf{2}")]), chapter("02-b", vec![eq("\\mathbf{4}")]), chapter("03-c", vec![])];
        drop_chapter_numerals(&mut chapters);
        // (the number of the next file goes, its page mark stays; another number stays)
        assert_eq!(chapters[0].blocks.len(), 2);
        assert!(matches!(chapters[0].blocks[1].block, Block::Anchor(_)));
        assert_eq!(chapters[1].blocks.len(), 1);
    }
}

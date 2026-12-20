//! Link the table of contents and the index.
//!
//! * Each TOC entry names a printed page, so a section entry is matched to a
//!   heading *on that page* (or the page before/after) with the same words.
//!   Matched headings get the TOC's nesting level (## or ###) and an anchor.
//!   If the section title is not a separate heading line in the text (a
//!   "run-in" heading), an anchor is put at the start of the paragraph on
//!   that page that begins with the title.
//! * Index page numbers link to the place on that page where the entry's
//!   term appears (an anchor `#ix-7` put in front of the word), or to the
//!   page start (`#p32`) if the term is not found in the text.

use crate::emit::render_inlines;
use crate::structure::slugify;
use crate::{key, page_label, plain, Block, Chapter, Inline};
use std::collections::{HashMap, HashSet};

/// The body heading may be a shortened form of the TOC entry or vice versa.
fn fuzzy_eq(a: &str, b: &str) -> bool {
    let (s, l) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    s.len() >= 8 && l.starts_with(s) && s.len() * 10 >= l.len() * 6
}

/// How much two titles share their words (0 = nothing, 1 = same words).
/// "Positron States" vs "Positron States – charge conjugation" = 0.67.
fn similarity(a: &str, b: &str) -> f32 {
    let words = |s: &str| -> HashSet<String> {
        s.split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.chars().count() >= 2)
            .map(|w| w.to_lowercase())
            .collect()
    };
    let (wa, wb) = (words(a), words(b));
    if wa.is_empty() || wb.is_empty() {
        return 0.0;
    }
    2.0 * wa.intersection(&wb).count() as f32 / (wa.len() + wb.len()) as f32
}

/// Is page `page` (an index into the book's pages) the one a TOC entry
/// names: near its printed number, or exactly the PDF page "@N" it links to?
fn page_near(labels: &[Option<String>], pdf: &[u32], page: usize, target: &str) -> bool {
    if let Some(n) = target.strip_prefix('@') {
        return n.parse::<u32>().ok().is_some_and(|n| pdf.get(page) == Some(&n));
    }
    let Some(label) = labels.get(page).and_then(|l| l.as_ref()) else { return false };
    match (label.parse::<i64>(), target.parse::<i64>()) {
        (Ok(a), Ok(b)) => (a - b).abs() <= 1,
        _ => label == target,
    }
}

fn unique_id(used: &mut HashSet<String>, text: &str) -> String {
    let base = format!("s-{}", slugify(text));
    let mut id = base.clone();
    let mut n = 2;
    while used.contains(&id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    used.insert(id.clone());
    id
}

pub fn link_toc(
    chapters: &mut [Chapter],
    labels: &[Option<String>],
    pdf: &[u32],
    removed: &[String],
    warnings: &mut Vec<String>,
) {
    let mut used_ids: Vec<HashSet<String>> = vec![HashSet::new(); chapters.len()];
    // Take the TOC entries out of the chapter that holds them: the front
    // matter, or a "Contents" chapter of its own.
    if let Some(tc) = chapters.iter().position(|c| c.blocks.iter().any(|b| matches!(b.block, Block::Toc(_)))) {
        // (all of them are linked together, and each stays on its page)
        let mut entries = Vec::new();
        let mut tocs: Vec<(usize, usize)> = Vec::new();
        for (bi, b) in chapters[tc].blocks.iter_mut().enumerate() {
            if let Block::Toc(e) = &mut b.block {
                // (entries of chapters taken out of the book make no item)
                let kept: Vec<crate::TocEntry> = e.drain(..).filter(|e| !removed.contains(&key(&plain(&e.title)))).collect();
                tocs.push((bi, kept.len()));
                entries.extend(kept);
            }
        }
        if !tocs.is_empty() {
            let shown = entries.clone();
            let mut items = link_entries(chapters, labels, pdf, removed, warnings, &mut used_ids, entries);
            debug_assert_eq!(items.len(), shown.len());
            let mut end = items.len();
            for &(bi, n) in tocs.iter().rev() {
                let page = chapters[tc].blocks[bi].page;
                let from = end.saturating_sub(n);
                let of_page: Vec<Block> = items.drain(from..end.min(items.len())).collect();
                let entries = &shown[from..end.min(shown.len())];
                end = from;
                // contents set in columns: a table; else a list
                let blocks = if entries.iter().any(|e| e.columns) { vec![contents_table(entries, of_page)] } else { of_page };
                chapters[tc].blocks.splice(bi..=bi, blocks.into_iter().map(|block| crate::Blk { block, page, centered: false, goes_on: false, hangs: false, indent: None }));
            }
        }
    }
    // Every remaining heading gets an id too.
    for (ci, ch) in chapters.iter_mut().enumerate() {
        for b in ch.blocks.iter_mut() {
            if let Block::Heading { id, text, .. } = &mut b.block {
                if id.is_empty() {
                    *id = unique_id(&mut used_ids[ci], &plain(text));
                }
            }
        }
    }
}

/// The entries of a table of contents set in columns, as a table: the
/// chapter's number, its title, its pages. A title that starts in the
/// first column (a preface, an index) takes the first two; the name of a
/// part is a heading, centered in the middle column.
fn contents_table(entries: &[crate::TocEntry], items: Vec<Block>) -> Block {
    use crate::{Align, Cell};
    let cell = |text: Vec<Inline>| Cell { text, span: 1, ..Default::default() };
    let rows = entries
        .iter()
        .zip(items)
        .map(|(e, item)| {
            let Block::Item { text, .. } = item else { return Vec::new() };
            // (the item: the title, " — ", the pages)
            let at = text.iter().position(|i| matches!(i, Inline::Text(t) if t.starts_with(" — "))).unwrap_or(text.len());
            let (title, mut pages) = (text[..at].to_vec(), text[at..].to_vec());
            if let Some(Inline::Text(t)) = pages.first_mut() {
                *t = t.trim_start_matches(" — ").to_string();
            }
            if e.part {
                return vec![cell(Vec::new()), Cell { text: title, align: Align::Center, heading: 2, span: 1 }, cell(Vec::new())];
            }
            let pages = Cell { text: pages, align: Align::Right, heading: 0, span: 1 };
            if e.number.is_empty() {
                vec![Cell { text: title, span: 2, ..Default::default() }, pages]
            } else {
                vec![cell(vec![Inline::Text(e.number.clone())]), cell(title), pages]
            }
        })
        .filter(|row| !row.is_empty())
        .collect();
    // (a narrow column for the numbers, one for the pages)
    Block::Table { rows, widths: vec![10, 0, 20], key: String::new(), title: Vec::new(), note: Vec::new() }
}

fn link_entries(
    chapters: &mut [Chapter],
    labels: &[Option<String>],
    pdf: &[u32],
    removed: &[String],
    warnings: &mut Vec<String>,
    used_ids: &mut [HashSet<String>],
    entries: Vec<crate::TocEntry>,
) -> Vec<Block> {
    // Nesting: bigger type = level 1; otherwise by indentation.
    let min_size = entries.iter().map(|e| e.size).fold(f32::MAX, f32::min);
    let mut lefts: Vec<f32> = entries.iter().filter(|e| e.size <= min_size + 1.0).map(|e| e.left).collect();
    lefts.sort_by(f32::total_cmp);
    lefts.dedup_by(|a, b| (*a - *b).abs() < 4.0);
    let has_big = entries.iter().any(|e| e.size > min_size + 1.0);
    let level_of = |e: &crate::TocEntry| -> usize {
        if e.size > min_size + 1.0 {
            return 1;
        }
        let rank = lefts.iter().position(|&l| (l - e.left).abs() < 4.0).unwrap_or(0);
        rank + if has_big { 2 } else { 1 }
    };

    // Page numbers after each entry, so you can see which file holds a
    // page: a chapter's range ("pp. 4–30"), a section's page ("p. 15"),
    // each linked to its page marker.
    let pages = page_map(chapters);
    let ranges: Vec<Option<(String, String)>> = chapters.iter().map(page_range).collect();
    let page_link = |label: &str| -> Vec<Inline> {
        match pages.get(label) {
            Some(href) => vec![
                Inline::Text(" — ".into()),
                Inline::Link { text: format!("p. {label}"), href: href.clone() },
            ],
            // ("@N" is a link target, not a page number to show)
            None if !label.is_empty() && !label.starts_with('@') => vec![Inline::Text(format!(" — p. {label}"))],
            None => Vec::new(),
        }
    };
    let chapter_pages = |ci: usize| -> Vec<Inline> {
        match &ranges[ci] {
            Some((a, b)) if a != b => vec![
                Inline::Text(" — ".into()),
                Inline::Link { text: format!("pp. {a}–{b}"), href: pages.get(a).cloned().unwrap_or_else(|| format!("{}.md#p{a}", chapters[ci].slug)) },
            ],
            Some((a, _)) => vec![
                Inline::Text(" — ".into()),
                Inline::Link { text: format!("p. {a}"), href: pages.get(a).cloned().unwrap_or_else(|| format!("{}.md#p{a}", chapters[ci].slug)) },
            ],
            None => Vec::new(),
        }
    };
    let chapter_pages: Vec<Vec<Inline>> = (0..chapters.len()).map(chapter_pages).collect();

    let mut items = Vec::new();
    let mut cursor = (1usize, 0usize); // search forward from the last match
    for e in &entries {
        let level = level_of(e);
        let title = plain(&e.title);
        let k = key(&title);
        if removed.contains(&k) {
            continue;
        }
        // (as the contents show it: in columns, without its number)
        let text = render_inlines(if e.label.is_empty() { &e.title } else { &e.label }).replace("<br>\n", "<br>");
        // 1. a whole chapter? (a linked entry: also a chapter that starts on
        //    the page it links to, with some words in common)
        let starts_there = |c: usize| {
            chapters[c].blocks.iter().find(|b| !matches!(b.block, Block::Anchor(_))).is_some_and(|b| page_near(labels, pdf, b.page, &e.page))
                && e.page.starts_with('@')
                && similarity(&chapters[c].title, &title) >= 0.3
        };
        if let Some(ci) = (1..chapters.len()).find(|&c| {
            let ck = key(&chapters[c].title);
            // ("Chapter 3 Waves" is "3 Waves" in the contents, "Appendix B
            // Units" is "B Units")
            let labelled = crate::blocks::is_chapter_label(&chapters[c].title.split_whitespace().take(2).collect::<Vec<_>>().join(" "));
            if labelled && ck.strip_prefix("chapter").or_else(|| ck.strip_prefix("appendix")) == Some(k.as_str()) {
                return true;
            }
            // (and the other way round: the contents' "Appendix A Elements
            // of General Relativity" is the chapter headed "A Elements …")
            if ck.len() >= 8 && k.strip_prefix("appendix").or_else(|| k.strip_prefix("chapter")) == Some(ck.as_str()) {
                return true;
            }
            ck == k || fuzzy_eq(&ck, &k) || (k.len() >= 8 && ck.starts_with(&k)) || starts_there(c)
        }) {
            let mut t = vec![Inline::Link { text, href: format!("{}.md", chapters[ci].slug) }];
            t.extend(chapter_pages[ci].iter().cloned());
            items.push(Block::Item { level: level.saturating_sub(1), text: t });
            cursor = (ci, 0);
            continue;
        }
        // 1b. a part of the front matter (a preface: a chapter of its own
        //     before the front matter became one file)
        let part = chapters[0].blocks.iter().position(|b| match &b.block {
            Block::Heading { level: 1, id, text, .. } if id.is_empty() => {
                let hk = key(&plain(text));
                hk == k || fuzzy_eq(&hk, &k)
            }
            _ => false,
        });
        if let Some(bi) = part {
            let new_id = unique_id(&mut used_ids[0], &title);
            if let Block::Heading { id, .. } = &mut chapters[0].blocks[bi].block {
                *id = new_id.clone();
            }
            let mut t = vec![Inline::Link { text, href: format!("{}.md#{}", chapters[0].slug, new_id) }];
            let shown = if e.page.starts_with('@') { page_at(chapters, 0, bi).unwrap_or_default() } else { e.page.trim().to_string() };
            match pdf_page_at(chapters, pdf, 0, bi).filter(|_| e.page.starts_with('@')) {
                Some(n) => t.extend(pdf_page_link(&chapters[0].slug, n)),
                None => t.extend(page_link(&shown)),
            }
            items.push(Block::Item { level: level.saturating_sub(1), text: t });
            continue;
        }
        // 2. a heading near the printed page: same words, or mostly the
        //    same words (the TOC is often worded a little differently)
        let mut best: Option<(f32, usize, usize)> = None;
        for (ci, ch) in chapters.iter().enumerate().skip(1) {
            for (bi, b) in ch.blocks.iter().enumerate() {
                let Block::Heading { text, id, .. } = &b.block else { continue };
                if !id.is_empty() || !page_near(labels, pdf, b.page, &e.page) {
                    continue;
                }
                let ht = plain(text);
                let hk = key(&ht);
                let score = if hk == k {
                    2.0
                } else if fuzzy_eq(&hk, &k) {
                    1.5
                } else {
                    similarity(&ht, &title)
                };
                if score >= 0.5 && best.is_none_or(|(s, _, _)| score > s) {
                    best = Some((score, ci, bi));
                }
            }
        }
        // 3. the same words anywhere after the previous match
        let hit = best.map(|(_, ci, bi)| (ci, bi)).or_else(|| {
            (1..chapters.len()).find_map(|ci| {
                chapters[ci].blocks.iter().enumerate().find_map(|(bi, b)| match &b.block {
                    Block::Heading { text, id, .. }
                        if id.is_empty() && (ci, bi) >= cursor && key(&plain(text)) == k =>
                    {
                        Some((ci, bi))
                    }
                    // (a part's title page: "PART I" and its name under it,
                    // two headings, are the contents' "Part I The …")
                    Block::Heading { text, id, .. } if id.is_empty() && (ci, bi) >= cursor && key(&plain(text)).starts_with("part") && k.starts_with(&key(&plain(text))) => match chapters[ci].blocks.get(bi + 1).map(|n| &n.block) {
                        Some(Block::Heading { text: second, .. }) if format!("{}{}", key(&plain(text)), key(&plain(second))) == k => Some((ci, bi)),
                        _ => None,
                    },
                    _ => None,
                })
            })
        });
        if let Some((ci, bi)) = hit {
            let new_id = unique_id(&mut used_ids[ci], &title);
            if let Block::Heading { level: l, id, .. } = &mut chapters[ci].blocks[bi].block {
                *l = level.clamp(2, 4);
                *id = new_id.clone();
            }
            let mut t = vec![Inline::Link { text, href: format!("{}.md#{}", chapters[ci].slug, new_id) }];
            // (an entry found by its link: the printed page it lands on)
            let shown = if e.page.starts_with('@') { page_at(chapters, ci, bi).unwrap_or_default() } else { e.page.trim().to_string() };
            match pdf_page_at(chapters, pdf, ci, bi).filter(|_| e.page.starts_with('@')) {
                Some(n) => t.extend(pdf_page_link(&chapters[ci].slug, n)),
                None => t.extend(page_link(&shown)),
            }
            items.push(Block::Item { level: level.saturating_sub(1), text: t });
            cursor = (ci, bi + 1);
            continue;
        }
        // 4. a paragraph on that page: a short one with mostly the same
        //    words is really an unstyled heading; a long one that starts
        //    with the title has a "run-in" heading and gets an anchor.
        let mut para_hit = None;
        'outer: for (ci, ch) in chapters.iter().enumerate().skip(1) {
            for (bi, b) in ch.blocks.iter().enumerate() {
                if !page_near(labels, pdf, b.page, &e.page) {
                    continue;
                }
                if let Block::Para(inl) = &b.block {
                    let pt = plain(inl);
                    let short = pt.split_whitespace().count() <= title.split_whitespace().count() + 3;
                    if short && similarity(&pt, &title) >= 0.6 {
                        para_hit = Some((ci, bi, true));
                        break 'outer;
                    }
                    if k.len() >= 6 && key(&pt).starts_with(&k) {
                        para_hit = Some((ci, bi, false));
                        break 'outer;
                    }
                }
            }
        }
        if let Some((ci, bi, is_heading)) = para_hit {
            let new_id = unique_id(&mut used_ids[ci], &title);
            let block = &mut chapters[ci].blocks[bi].block;
            if let Block::Para(inl) = block {
                if is_heading {
                    let text = std::mem::take(inl);
                    *block = Block::Heading { level: level.clamp(2, 4), size: 0.0, id: new_id.clone(), text };
                } else {
                    inl.insert(0, Inline::Anchor(new_id.clone()));
                }
            }
            let mut t = vec![Inline::Link { text, href: format!("{}.md#{}", chapters[ci].slug, new_id) }];
            // (an entry found by its link: the printed page it lands on)
            let shown = if e.page.starts_with('@') { page_at(chapters, ci, bi).unwrap_or_default() } else { e.page.trim().to_string() };
            match pdf_page_at(chapters, pdf, ci, bi).filter(|_| e.page.starts_with('@')) {
                Some(n) => t.extend(pdf_page_link(&chapters[ci].slug, n)),
                None => t.extend(page_link(&shown)),
            }
            items.push(Block::Item { level: level.saturating_sub(1), text: t });
            cursor = (ci, bi + 1);
            continue;
        }
        // 5. a linked entry whose heading is not in the text (an image, or
        //    dropped by the ebook converter): an anchor where its page starts
        if e.page.starts_with('@') {
            let spot = (1..chapters.len()).find_map(|ci| {
                chapters[ci]
                    .blocks
                    .iter()
                    .position(|b| !matches!(b.block, Block::Anchor(_)) && page_near(labels, pdf, b.page, &e.page))
                    .map(|bi| (ci, bi))
            });
            if let Some((ci, bi)) = spot {
                let new_id = unique_id(&mut used_ids[ci], &title);
                let page = chapters[ci].blocks[bi].page;
                match &mut chapters[ci].blocks[bi].block {
                    Block::Para(inl) => inl.insert(0, Inline::Anchor(new_id.clone())),
                    _ => chapters[ci].blocks.insert(bi, crate::Blk { block: Block::Anchor(new_id.clone()), page, centered: false, goes_on: false, hangs: false, indent: None }),
                }
                let mut t = vec![Inline::Link { text, href: format!("{}.md#{}", chapters[ci].slug, new_id) }];
                t.extend(page_link(&page_at(chapters, ci, bi + 1).unwrap_or_default()));
                items.push(Block::Item { level: level.saturating_sub(1), text: t });
                cursor = (ci, bi + 1);
                continue;
            }
        }
        warnings.push(format!("table of contents entry not found in text: {title} (page {})", e.page));
        let mut t = e.title.clone();
        t.extend(page_link(e.page.trim()));
        items.push(Block::Item { level: level.saturating_sub(1), text: t });
    }
    items
}

/// First and last printed page of a chapter (from its page markers).
fn page_range(ch: &Chapter) -> Option<(String, String)> {
    let mut labels: Vec<String> = Vec::new();
    for b in &ch.blocks {
        match &b.block {
            Block::Anchor(id) => labels.extend(page_label(id).map(str::to_string)),
            Block::Para(inl) => {
                for i in inl {
                    if let Inline::Anchor(id) = i {
                        labels.extend(page_label(id).map(str::to_string));
                    }
                }
            }
            _ => {}
        }
    }
    Some((labels.first()?.clone(), labels.last()?.clone()))
}

/// The printed page at a place in the book: the last page marker before
/// block `bi` of chapter `ci`, or, before the chapter's first marker, the
/// chapter's first page (a chapter starts on a new page; its marker can sit
/// a line below the chapter's opening headings).
fn page_at(chapters: &[Chapter], ci: usize, bi: usize) -> Option<String> {
    let label_in = |b: &crate::Blk| -> Option<String> {
        match &b.block {
            Block::Anchor(id) => page_label(id).map(str::to_string),
            Block::Para(inl) => inl.iter().rev().find_map(|i| match i {
                Inline::Anchor(id) => page_label(id).map(str::to_string),
                _ => None,
            }),
            _ => None,
        }
    };
    let here = chapters.get(ci)?.blocks[..bi.min(chapters[ci].blocks.len())].iter().rev().find_map(label_in);
    here.or_else(|| page_range(&chapters[ci]).map(|(first, _)| first))
        .or_else(|| chapters[..ci].iter().rev().find_map(|c| c.blocks.iter().rev().find_map(label_in)))
}

/// A place in the book before its first printed page number (a preface
/// in a book whose markers start at page 1): the page of the PDF it is
/// on. Its marker there is "[PDF p. N]" (see `emit`), and the contents
/// name it the same way, not by the first printed page that comes later.
fn pdf_page_at(chapters: &[Chapter], pdf: &[u32], ci: usize, bi: usize) -> Option<u32> {
    let marked = |b: &crate::Blk| match &b.block {
        Block::Anchor(id) => page_label(id).is_some(),
        Block::Para(inl) => inl.iter().any(|i| matches!(i, Inline::Anchor(id) if page_label(id).is_some())),
        _ => false,
    };
    let mut before = chapters[..ci].iter().flat_map(|c| c.blocks.iter()).chain(chapters[ci].blocks[..bi].iter());
    if before.any(marked) {
        return None;
    }
    pdf.get(chapters[ci].blocks.get(bi)?.page).copied()
}

fn pdf_page_link(slug: &str, n: u32) -> Vec<Inline> {
    vec![Inline::Text(" — ".into()), Inline::Link { text: format!("PDF p. {n}"), href: format!("{slug}.md#pdf-p{n}") }]
}

/// Printed page label -> slug of the chapter file that contains it.
fn page_map(chapters: &[Chapter]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for ch in chapters {
        for b in &ch.blocks {
            // label -> "file.md#id" of its marker
            let mut add = |id: &str| {
                if let Some(l) = page_label(id) {
                    map.entry(l.to_string()).or_insert_with(|| format!("{}.md#{id}", ch.slug));
                }
            };
            match &b.block {
                Block::Anchor(id) => add(id),
                Block::Para(inl) => {
                    for i in inl {
                        if let Inline::Anchor(id) = i {
                            add(id);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    map
}

/// "amplitude, 4, 29, 55–58" -> the numbers become links; `target` gives
/// the link for a page label (None: leave the number as text).
fn link_numbers(t: &str, target: &mut dyn FnMut(&str) -> Option<String>, out: &mut Vec<Inline>) {
    let mut buf = String::new();
    let chars: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let starts = chars[i].is_ascii_digit()
            && (i == 0 || chars[i - 1].is_whitespace() || chars[i - 1] == ',');
        if !starts {
            buf.push(chars[i]);
            i += 1;
            continue;
        }
        let mut j = i;
        while j < chars.len() && (chars[j].is_ascii_digit() || chars[j] == '–' || chars[j] == '-') {
            j += 1;
        }
        let tok: String = chars[i..j].iter().collect();
        let ends = j == chars.len() || matches!(chars[j], ',' | ';' | ' ' | '.');
        let first: String = tok.chars().take_while(|c| c.is_ascii_digit()).collect();
        match ends.then(|| target(&first)).flatten() {
            Some(href) => {
                if !buf.is_empty() {
                    out.push(Inline::Text(std::mem::take(&mut buf)));
                }
                out.push(Inline::Link { text: tok, href });
            }
            None => buf.push_str(&tok),
        }
        i = j;
    }
    if !buf.is_empty() {
        out.push(Inline::Text(buf));
    }
}

/// A place in the text: chapter, block, inline, byte offset in the inline.
type Spot = (usize, usize, usize, usize);

/// Text pieces of every printed page: label -> (chapter, block, inline).
fn page_texts(chapters: &[Chapter], skip: usize) -> HashMap<String, Vec<(usize, usize, usize)>> {
    let mut map: HashMap<String, Vec<(usize, usize, usize)>> = HashMap::new();
    for (ci, ch) in chapters.iter().enumerate() {
        if ci == skip {
            continue;
        }
        let mut page: Option<String> = None;
        for (bi, b) in ch.blocks.iter().enumerate() {
            let inl = match &b.block {
                Block::Anchor(id) => {
                    if let Some(l) = page_label(id) {
                        page = Some(l.to_string());
                    }
                    continue;
                }
                Block::Para(inl) | Block::Heading { text: inl, .. } | Block::Item { text: inl, .. } => inl,
                Block::PageNote { text, .. } => text,
                _ => continue,
            };
            for (ii, x) in inl.iter().enumerate() {
                match x {
                    Inline::Anchor(id) => {
                        if let Some(l) = page_label(id) {
                            page = Some(l.to_string());
                        }
                    }
                    Inline::Text(_) | Inline::Emph(_) => {
                        if let Some(p) = &page {
                            map.entry(p.clone()).or_default().push((ci, bi, ii));
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    map
}

fn inline_text(chapters: &[Chapter], (ci, bi, ii): (usize, usize, usize)) -> &str {
    let inl = match &chapters[ci].blocks[bi].block {
        Block::Para(inl) | Block::Heading { text: inl, .. } | Block::Item { text: inl, .. } => inl,
        Block::PageNote { text, .. } => text,
        _ => return "",
    };
    match &inl[ii] {
        Inline::Text(t) | Inline::Emph(t) | Inline::Strong(t) => t,
        _ => "",
    }
}

/// Byte offset of `needle` (lowercase words) in `hay` at a word start,
/// ignoring case and treating hyphens as spaces.
fn find_term(hay: &str, needle: &str) -> Option<(usize, usize)> {
    find_term_with(hay, needle, false)
}

/// Like [`find_term`], but the last word only has to share its stem
/// ("anticommute" finds "anticommuting", "renormalization" "renormalized").
fn find_stem(hay: &str, needle: &str) -> Option<(usize, usize)> {
    let last = needle.rsplit(' ').next().unwrap_or(needle);
    let n = last.chars().count();
    if n < 5 {
        return None;
    }
    let keep = n - (n / 4).clamp(1, 3);
    let cut: String = needle.chars().take(needle.chars().count() - (n - keep)).collect();
    find_term_with(hay, &cut, true)
}

/// (byte offset, byte length) of the match; with `open_end` the match runs
/// on to the end of the word.
fn find_term_with(hay: &str, needle: &str, open_end: bool) -> Option<(usize, usize)> {
    let norm: Vec<(usize, char)> = hay
        .char_indices()
        .map(|(i, c)| (i, if c == '-' || c == '‐' || c.is_whitespace() { ' ' } else { c.to_lowercase().next().unwrap_or(c) }))
        .collect();
    let nd: Vec<char> = needle.chars().collect();
    if nd.is_empty() {
        return None;
    }
    (0..norm.len()).find_map(|k| {
        let word_start = k == 0 || !norm[k - 1].1.is_alphanumeric();
        let fits = k + nd.len() <= norm.len() && nd.iter().enumerate().all(|(m, &c)| norm[k + m].1 == c);
        let word_end = fits && (open_end || k + nd.len() == norm.len() || !norm[k + nd.len()].1.is_alphanumeric());
        (word_start && fits && word_end).then(|| {
            let mut e = k + nd.len();
            while open_end && e < norm.len() && norm[e].1.is_alphanumeric() {
                e += 1;
            }
            let end = norm.get(e).map_or(hay.len(), |x| x.0);
            (norm[k].0, end - norm[k].0)
        })
    })
}

/// What to look for on the page, best first: "Lamb shift"; for "Lamb,
/// Willis E." also "Lamb"; for a sub-entry "and Lamb shift" under "Lamb"
/// also "Lamb shift", then the main entry.
fn term_candidates(term: &str, parent: Option<&str>) -> Vec<String> {
    const SMALL: [&str; 12] = ["and", "of", "in", "for", "the", "by", "with", "on", "to", "from", "a", "an"];
    let clean = |t: &str| -> String {
        let t: String = t.chars().map(|c| if c == '-' || c == '‐' { ' ' } else { c }).collect();
        let words: Vec<String> = t
            .split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | '“' | '”' | '"'))
            .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
            .filter(|w| !w.is_empty())
            .collect();
        words.join(" ")
    };
    let mut v: Vec<String> = Vec::new();
    let mut add = |t: String| {
        if t.chars().count() >= 2 && !v.contains(&t) {
            v.push(t);
        }
    };
    let strip = |t: &str| -> String {
        let mut w: Vec<&str> = t.split(' ').collect();
        while w.len() > 1 && SMALL.contains(&w[0]) {
            w.remove(0);
        }
        w.join(" ")
    };
    add(clean(term));
    add(strip(&clean(term)));
    if let Some((a, b)) = term.split_once(',') {
        // "scattering, Compton": "Compton scattering"; "Lamb, Willis E.": "Lamb"
        add(clean(&format!("{b} {a}")));
        add(clean(a));
    }
    if let Some(p) = parent {
        let main = clean(p.split(',').next().unwrap_or(p));
        let sub = strip(&clean(term));
        add(format!("{sub} {main}"));
        add(format!("{main} {sub}"));
        add(main);
    }
    v
}

pub fn link_index(chapters: &mut [Chapter], pdf: &[u32]) {
    let pages = page_map(chapters);
    let Some(ix) = chapters.iter().position(|c| key(&c.title) == "index") else { return };
    let texts = page_texts(chapters, ix);
    // For a linked index (each number links to a PDF page): the text pieces
    // of every PDF page, and where each page's text starts.
    let mut pdf_texts: HashMap<u32, Vec<(usize, usize, usize)>> = HashMap::new();
    let mut pdf_start: HashMap<u32, (usize, usize)> = HashMap::new();
    for (ci, ch) in chapters.iter().enumerate() {
        if ci == ix {
            continue;
        }
        for (bi, b) in ch.blocks.iter().enumerate() {
            let Some(&n) = pdf.get(b.page) else { continue };
            if !matches!(b.block, Block::Anchor(_)) {
                pdf_start.entry(n).or_insert((ci, bi));
            }
            let inl = match &b.block {
                Block::Para(inl) | Block::Heading { text: inl, .. } | Block::Item { text: inl, .. } => inl,
                Block::PageNote { text, .. } => text,
                _ => continue,
            };
            for (ii, x) in inl.iter().enumerate() {
                if matches!(x, Inline::Text(_) | Inline::Emph(_)) {
                    pdf_texts.entry(n).or_default().push((ci, bi, ii));
                }
            }
        }
    }
    // pages a number links to where its term was not found: anchor ids
    let mut page_anchors: HashMap<u32, String> = HashMap::new();
    // anchors to put into the text: spot -> id
    let mut spots: HashMap<Spot, (String, usize)> = HashMap::new();
    let mut blocks = std::mem::take(&mut chapters[ix].blocks);
    let mut parent: Option<String> = None;
    for b in blocks.iter_mut() {
        let level = match &b.block {
            Block::Item { level, .. } => *level,
            Block::Para(_) => 0,
            _ => continue,
        };
        let (Block::Item { text, .. } | Block::Para(text)) = &mut b.block else { continue };
        // the entry's term: its text up to the first page number
        let all = plain(text);
        let cut = all
            .char_indices()
            .find(|&(i, c)| c == ',' && all[i + 1..].trim_start().starts_with(|d: char| d.is_ascii_digit()))
            .map_or(all.len(), |(i, _)| i);
        let term = all[..cut].trim().to_string();
        let cands = term_candidates(&term, if level > 0 { parent.as_deref() } else { None });
        if level == 0 {
            parent = Some(term.clone());
        }
        let chs: &[Chapter] = chapters;
        // A page number's target: for a number that links to a PDF page, the
        // term on exactly that page, else the start of that page; otherwise
        // the term on the printed page, else that page's marker.
        let mut resolve = |label: &str, linked: Option<u32>| -> Option<String> {
            if let Some(n) = linked {
                // (a printed page that began on PDF page n can run onto n + 1)
                let pieces: Vec<(usize, usize, usize)> =
                    [n, n + 1].iter().flat_map(|m| pdf_texts.get(m).into_iter().flatten().copied()).collect();
                let search = |f: fn(&str, &str) -> Option<(usize, usize)>| {
                    cands.iter().find_map(|c| {
                        pieces.iter().find_map(|&p| f(inline_text(chs, p), c).map(|(off, len)| ((p.0, p.1, p.2, off), len)))
                    })
                };
                let found = search(find_term).or_else(|| search(find_stem));
                return Some(match found {
                    Some((spot, len)) => {
                        let k = spots.len();
                        let id = spots.entry(spot).or_insert_with(|| (format!("ix-{k}"), len)).0.clone();
                        format!("{}.md#{id}", chs[spot.0].slug)
                    }
                    None => {
                        let &(ci, _) = pdf_start.get(&n)?;
                        let id = page_anchors.entry(n).or_insert_with(|| format!("pdf-page-{n}")).clone();
                        format!("{}.md#{id}", chs[ci].slug)
                    }
                });
            }
            let page_href = pages.get(label)?;
            let found = texts.get(label).and_then(|pieces| {
                let search = |f: fn(&str, &str) -> Option<(usize, usize)>| {
                    cands.iter().find_map(|c| {
                        pieces.iter().find_map(|&p| f(inline_text(chs, p), c).map(|(off, len)| ((p.0, p.1, p.2, off), len)))
                    })
                };
                search(find_term).or_else(|| search(find_stem))
            });
            Some(match found {
                Some((spot, len)) => {
                    let n = spots.len();
                    let id = spots.entry(spot).or_insert_with(|| (format!("ix-{n}"), len)).0.clone();
                    format!("{}.md#{id}", chs[spot.0].slug)
                }
                None => page_href.clone(),
            })
        };
        let old = std::mem::take(text);
        let mut k = 0;
        while k < old.len() {
            match (&old[k], old.get(k + 1)) {
                // "…, 214" + PageLink: the last number goes to that PDF page
                (Inline::Text(t), Some(Inline::PageLink(n))) => {
                    let cut = t.trim_end_matches([',', ';', '.', ' ']).trim_end_matches(|c: char| c.is_ascii_digit() || c == '–' || c == '-').len();
                    link_numbers(&t[..cut], &mut |l: &str| resolve(l, None), text);
                    let n = *n;
                    link_numbers(&t[cut..], &mut |l: &str| resolve(l, Some(n)), text);
                    k += 2;
                }
                (Inline::Text(t), _) => {
                    link_numbers(t, &mut |l: &str| resolve(l, None), text);
                    k += 1;
                }
                (Inline::PageLink(_), _) => k += 1,
                (other, _) => {
                    text.push(other.clone());
                    k += 1;
                }
            }
        }
    }
    chapters[ix].blocks = blocks;

    // Wrap the found words in their targets, splitting the text around
    // them (last offsets first, so earlier ones stay valid).
    let mut todo: Vec<(Spot, (String, usize))> = spots.into_iter().collect();
    todo.sort_by_key(|t| std::cmp::Reverse(t.0));
    for ((ci, bi, ii, off), (id, len)) in todo {
        let inl = match &mut chapters[ci].blocks[bi].block {
            Block::Para(inl) | Block::Heading { text: inl, .. } | Block::Item { text: inl, .. } => inl,
            Block::PageNote { text, .. } => text,
            _ => continue,
        };
        let (t, emph) = match &inl[ii] {
            Inline::Text(t) => (t.clone(), false),
            Inline::Emph(t) => (t.clone(), true),
            _ => continue,
        };
        // a later (overlapping) match may have shortened this piece
        let end = (off + len).min(t.len());
        let wrap = |t: &str| if emph { Inline::Emph(t.to_string()) } else { Inline::Text(t.to_string()) };
        let mut repl = Vec::new();
        if off > 0 {
            repl.push(wrap(&t[..off]));
        }
        repl.push(Inline::Target { id, text: t[off..end].to_string(), emph });
        if end < t.len() {
            repl.push(wrap(&t[end..]));
        }
        inl.splice(ii..ii + 1, repl);
    }

    // Anchors where linked pages start, for numbers whose term was not found
    // on their page (last blocks first, so earlier positions stay valid).
    let mut starts: Vec<((usize, usize), String)> = page_anchors.into_iter().filter_map(|(n, id)| Some((*pdf_start.get(&n)?, id))).collect();
    starts.sort_by_key(|s| std::cmp::Reverse(s.0));
    for ((ci, bi), id) in starts {
        let page = chapters[ci].blocks[bi].page;
        match &mut chapters[ci].blocks[bi].block {
            Block::Para(inl) => inl.insert(0, Inline::Anchor(id)),
            _ => chapters[ci].blocks.insert(bi, crate::Blk { block: Block::Anchor(id), page, centered: false, goes_on: false, hangs: false, indent: None }),
        }
    }
}

/// Every run of text in a chapter that references can sit in: paragraphs,
/// list items, page notes, and the chapter's notes and references.
fn text_runs(ch: &mut Chapter) -> Vec<&mut Vec<Inline>> {
    let blocks = ch.blocks.iter_mut().map(|b| &mut b.block);
    let notes = ch.notes.iter_mut().chain(ch.refs.iter_mut()).flat_map(|n| n.blocks.iter_mut());
    blocks
        .chain(notes)
        .flat_map(|b| match b {
            Block::Para(inl) | Block::Item { text: inl, .. } | Block::PageNote { text: inl, .. } => vec![inl],
            // (a table's title and the note at its foot)
            Block::Table { title, note, .. } => [title, note].into_iter().filter(|i| !i.is_empty()).collect(),
            _ => Vec::new(),
        })
        .collect()
}

/// The runs of text of a chapter, and the cells of its tables: where a
/// reference to an equation may stand (Sakurai's Table 2.1, "Moving: (2.5),
/// (2.27)").
fn text_runs_and_cells(ch: &mut Chapter) -> Vec<&mut Vec<Inline>> {
    let blocks = ch.blocks.iter_mut().map(|b| &mut b.block);
    let notes = ch.notes.iter_mut().chain(ch.refs.iter_mut()).flat_map(|n| n.blocks.iter_mut());
    blocks
        .chain(notes)
        .flat_map(|b| match b {
            Block::Para(inl) | Block::Item { text: inl, .. } | Block::PageNote { text: inl, .. } => vec![inl],
            Block::Table { title, note, rows, .. } => [title, note].into_iter().filter(|i| !i.is_empty()).chain(rows.iter_mut().flat_map(|r| r.iter_mut().map(|c| &mut c.text))).collect(),
            _ => Vec::new(),
        })
        .collect()
}

/// A problem number: "6.8", "B.2", "6.8a" (chapter or appendix, dot, number).
fn problem_number(t: &str) -> Option<&str> {
    let t = t.trim().trim_end_matches([',', ';', ':', '.', ')']);
    let (a, b) = t.split_once('.')?;
    let b = b.trim_end_matches(|c: char| c.is_ascii_lowercase());
    (!a.is_empty() && a.len() <= 2 && a.chars().all(|c| c.is_ascii_alphanumeric()) && !b.is_empty() && b.chars().all(|c| c.is_ascii_digit()))
        .then_some(t)
}

/// "Problem 6.8" links to problem 6.8 in the "Problems" section at the end
/// of its chapter. Each problem there (a paragraph starting with its number)
/// gets an anchor problem-6.8. Runs before the equation references, so a
/// problem number is not taken for an equation number.
pub fn link_problems(chapters: &mut [Chapter]) {
    let mut target: HashMap<String, String> = HashMap::new();
    for ch in chapters.iter_mut() {
        // A line of a problem taken for a heading: a short line on its own
        // with space around it, "What is the magnetic moment associated
        // with this current distribution?" under problem 11.1's formula. A
        // heading under "Problems", a level deeper, with problems after it,
        // ended the section there, and the problems after it were none. It
        // is a paragraph of the problem.
        let mut within: Option<usize> = None;
        for k in 0..ch.blocks.len() {
            let Block::Heading { level, text, .. } = &ch.blocks[k].block else { continue };
            let (level, problems) = (*level, key(&plain(text)) == "problems");
            if problems {
                within = Some(level);
                continue;
            }
            if within.is_none_or(|top| level <= top) {
                within = None;
                continue;
            }
            let next = ch.blocks[k + 1..].iter().find(|b| !matches!(b.block, Block::Anchor(_)));
            let more = next.is_some_and(|b| match &b.block {
                Block::Para(inl) => matches!(inl.iter().find(|x| !matches!(x, Inline::Anchor(_))), Some(Inline::Strong(t)) if t.split_whitespace().next().and_then(problem_number).is_some()),
                _ => false,
            });
            if more {
                let Block::Heading { text, .. } = std::mem::replace(&mut ch.blocks[k].block, Block::Anchor(String::new())) else { unreachable!() };
                ch.blocks[k].block = Block::Para(text);
            }
        }
        // Problems that ran into the paragraph of the one before: a bold
        // problem number inside a paragraph of the Problems section starts
        // a new paragraph.
        let mut in_problems = false;
        let old = std::mem::take(&mut ch.blocks);
        for b in old {
            match &b.block {
                Block::Heading { text, .. } => in_problems = key(&plain(text)) == "problems",
                Block::Para(inl) if in_problems => {
                    let starts = |x: &Inline| matches!(x, Inline::Strong(t) if problem_number(t).is_some());
                    let mut parts: Vec<Vec<Inline>> = vec![Vec::new()];
                    for x in inl {
                        if starts(x) && parts.last().is_some_and(|p| p.iter().any(|y| !matches!(y, Inline::Anchor(_)))) {
                            parts.push(Vec::new());
                        }
                        parts.last_mut().unwrap().push(x.clone());
                    }
                    for p in parts {
                        let mut p = p;
                        if let Some(Inline::Text(t)) = p.last_mut() {
                            *t = t.trim_end().to_string();
                        }
                        if let Some(Inline::Text(t)) = p.first_mut() {
                            *t = t.trim_start().to_string();
                        }
                        ch.blocks.push(crate::Blk { block: Block::Para(p), page: b.page, centered: b.centered, goes_on: false, hangs: b.hangs, indent: b.indent });
                    }
                    continue;
                }
                _ => {}
            }
            ch.blocks.push(b);
        }
        // A chapter of a book of solutions is its problems throughout, each
        // headed by its number and name in bold ("8.25 Practice with
        // Complex Potentials"), with no heading "Problems" over them: at
        // least three such paragraphs, all of one chapter's number.
        let headed: Vec<&str> = ch
            .blocks
            .iter()
            .filter_map(|b| match &b.block {
                Block::Para(inl) => match inl.iter().find(|x| !matches!(x, Inline::Anchor(_))) {
                    Some(Inline::Strong(t)) if t.split_whitespace().count() >= 2 => t.split_whitespace().next().and_then(problem_number),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        let no_heading = !ch.blocks.iter().any(|b| matches!(&b.block, Block::Heading { text, .. } if key(&plain(text)) == "problems"));
        let throughout = no_heading && headed.len() >= 3 && headed.iter().all(|n| n.split('.').next() == headed[0].split('.').next());
        let mut in_problems = throughout;
        // (the paragraphs that begin a problem, and of them those whose
        // lines after the first are set in: the number hangs out)
        let mut heads: Vec<usize> = Vec::new();
        for (bi, b) in ch.blocks.iter_mut().enumerate() {
            match &mut b.block {
                Block::Heading { text, .. } if !throughout => in_problems = key(&plain(text)) == "problems",
                Block::Para(inl) if in_problems => {
                    let first = inl.iter().position(|x| !matches!(x, Inline::Anchor(_)));
                    let Some(k) = first else { continue };
                    let (Inline::Strong(t) | Inline::Text(t)) = &inl[k] else { continue };
                    if throughout && !matches!(&inl[k], Inline::Strong(_)) {
                        continue;
                    }
                    let Some(word) = t.split_whitespace().next() else { continue };
                    let Some(n) = problem_number(word) else { continue };
                    let n = n.trim_end_matches(|c: char| c.is_ascii_lowercase()).to_string();
                    let id = format!("problem-{n}");
                    if let std::collections::hash_map::Entry::Vacant(e) = target.entry(n) {
                        e.insert(format!("{}.md#{id}", ch.slug));
                        inl.insert(k, Inline::Anchor(id));
                    }
                    if matches!(&inl[k..], [Inline::Anchor(_), Inline::Strong(_), ..] | [Inline::Strong(_), ..]) {
                        heads.push(bi);
                    }
                }
                _ => {}
            }
        }
        // A chapter's problems set with their numbers hanging out to the
        // left of their text, as an outline: a third of their first
        // paragraphs at least show it (one of one line cannot), two at
        // least. Each of them is then written so (see `emit::hung`); no
        // other paragraph is.
        let hanging = heads.iter().filter(|&&bi| ch.blocks[bi].hangs).count();
        let outline = hanging >= 2 && 3 * hanging >= heads.len();
        for b in ch.blocks.iter_mut() {
            b.hangs = false;
        }
        if outline {
            for &bi in &heads {
                ch.blocks[bi].hangs = true;
            }
        }
    }
    if target.is_empty() {
        return;
    }
    for ch in chapters.iter_mut() {
        for inl in text_runs(ch) {
            if !inl.iter().any(|x| matches!(x, Inline::Text(t) if t.contains("Problem"))) {
                continue;
            }
            // "Problem" and its number can be separate links: join the text
            let mut old: Vec<Inline> = Vec::new();
            for x in std::mem::take(inl) {
                if let (Inline::Text(b), Some(Inline::PageLink(_))) = (&x, old.last()) {
                    let n = old.len();
                    if n >= 2 {
                        if let Inline::Text(a) = &old[n - 2] {
                            if a.trim_end().ends_with("Problem") || a.trim_end().ends_with("Problems") {
                                let joined = format!("{a}{b}");
                                old.truncate(n - 2);
                                old.push(Inline::Text(joined));
                                continue;
                            }
                        }
                    }
                }
                old.push(x);
            }
            for x in old {
                match x {
                    Inline::Text(t) if t.contains("Problem") => link_problem_refs(&t, &target, inl),
                    other => inl.push(other),
                }
            }
        }
    }
}

/// Split text at "Problem 6.8" / "Problems 6.8, 6.9 and 6.10": each number
/// becomes a link to its problem.
fn link_problem_refs(t: &str, target: &HashMap<String, String>, out: &mut Vec<Inline>) {
    let mut rest = t;
    let mut buf = String::new();
    while let Some(at) = rest.find("Problem") {
        let after_word = at + "Problem".len() + if rest[at + 7..].starts_with('s') { 1 } else { 0 };
        buf.push_str(&rest[..at]);
        // the word itself goes into the first link ("Problem 6.8")
        let mut problem_word = Some(&rest[at..after_word]);
        rest = &rest[after_word..];
        // the numbers after it, separated by spaces, commas, "and", "–"
        loop {
            let lead = rest.len() - rest.trim_start_matches([' ', ',', '–', '-']).len();
            let lead = if rest[lead..].starts_with("and ") { lead + 4 } else { lead };
            let lead = lead + (rest[lead..].len() - rest[lead..].trim_start().len());
            let word: String = rest[lead..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '.').collect();
            let Some(n) = problem_number(&word) else { break };
            let base = n.trim_end_matches(|c: char| c.is_ascii_lowercase());
            let Some(href) = target.get(base) else { break };
            if lead == 0 {
                break; // "Problem6.8": not a reference
            }
            let text = match problem_word.take() {
                Some(w) => format!("{w}{}{n}", &rest[..lead]),
                None => {
                    buf.push_str(&rest[..lead]);
                    n.to_string()
                }
            };
            if !buf.is_empty() {
                out.push(Inline::Text(std::mem::take(&mut buf)));
            }
            out.push(Inline::Link { text, href: href.clone() });
            rest = &rest[lead + n.len()..];
        }
        // no number after the word: it stays plain text
        if let Some(w) = problem_word {
            buf.push_str(w);
        }
    }
    buf.push_str(rest);
    if !buf.is_empty() {
        out.push(Inline::Text(buf));
    }
}

/// The words that name a block of text set apart from the book's prose,
/// as a head: a few words ("Theorem 2", "The Wigner–Eckart Theorem") that
/// begin with a capital letter; without the full stop or colon behind them.
fn statement_name(head: &str) -> Option<String> {
    let name = head.split_whitespace().collect::<Vec<_>>().join(" ");
    let name = name.trim_end_matches(['.', ':']).trim_end().to_string();
    let words = name.split(' ').count();
    (name.starts_with(char::is_uppercase)
        && words <= 4
        && name.chars().count() <= 40
        && name.chars().filter(|c| c.is_alphabetic()).count() >= 3
        && !starts_like_caption(head))
    .then_some(name)
}

/// Words that make a few words a part of a sentence, not a heading over
/// what follows: "We may ask:", "This makes sense:", "Recall the rule:",
/// "Few problems in quantum mechanics —".
const SENTENCE_WORDS: &[&str] = &[
    "we", "i", "you", "it", "he", "she", "they", "one", "us", "our", "its", "this", "that", "these", "those", "there", "here", "is", "are", "was", "were", "be", "been", "am", "has", "have", "had", "do", "does", "did", "can", "could",
    "may", "might", "must", "shall", "should", "will", "would", "let", "now", "so", "also", "thus", "then", "hence", "therefore", "next", "if", "when", "since", "because", "where", "which", "what", "why", "how", "and", "or", "but", "not",
    "to", "as", "once", "few", "many", "some", "most", "all", "each", "every", "any", "no", "says", "say", "said", "ask", "asks", "begs", "makes", "agrees", "understand", "generalize", "recall", "prove", "show", "shows", "consider",
    "suppose", "assume", "find", "found", "get", "obtain", "gives", "yields", "follows", "write", "wrote", "define", "use", "using", "express", "see", "compare", "substitute", "multiply", "introduce", "moving", "talking", "nodding",
    "observe", "becomes", "become", "transforms", "proposed", "reads", "takes", "holds", "satisfies", "implies", "means", "states", "noted", "leads", "requires", "remains",
];
/// … and words such a part of a sentence begins with ("In the United
/// Kingdom:", "At low energies –").
const SENTENCE_STARTS: &[&str] = &["in", "at", "for", "on", "by", "with", "from", "under", "after", "before", "first", "second", "finally"];

/// A few words that make sense only as a heading over what follows them
/// ("Proof", "Example 1", "A word on notation"): at most five words, the
/// first with a capital letter, one of them a word in small letters; no
/// comma or bracket; none of the words that make a clause of them.
fn heading_words(head: &str) -> Option<String> {
    let name = head.split_whitespace().collect::<Vec<_>>().join(" ");
    let name = name.trim_end_matches(['.', ':', '—', '–', '-']).trim_end().to_string();
    let words: Vec<String> = name.split(' ').map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()).collect();
    let a_word = name.split(' ').any(|w| w.chars().filter(|c| c.is_lowercase()).count() >= 2 && w.chars().filter(|c| c.is_alphabetic()).count() >= 3 && !["the", "another"].contains(&w.to_lowercase().as_str()));
    (name.starts_with(char::is_uppercase)
        && words.len() <= 5
        && name.chars().count() <= 40
        && a_word
        && !name.contains([',', ';', '(', ')', '[', ']', '=', '/', '@'])
        && !name.contains(". ")
        && !words.iter().any(|w| SENTENCE_WORDS.contains(&w.as_str()))
        && !SENTENCE_STARTS.contains(&words[0].as_str())
        && !(words.len() == 1 && words[0].ends_with("ly"))
        && !starts_like_caption(head)
        && !["figure", "fig", "table"].contains(&words[0].as_str()))
    .then_some(name)
}

/// A number or a letter that counts a heading: "1", "2a", "3.", "B:".
fn counts(w: &str) -> bool {
    let w = w.trim_end_matches(['.', ':', ')']);
    !w.is_empty() && w.len() <= 4 && (w.starts_with(|c: char| c.is_ascii_digit()) || (w.len() == 1 && w.starts_with(|c: char| c.is_ascii_uppercase())))
}

/// The number of an exercise where a book counts by chapters named in
/// letters, set in bold or italics at the head of its text: "IV.3.2",
/// "N.2.1", "E.1" (a number that begins with a figure is a problem's or
/// a section's, see `link_problems`).
fn number_label(h: &str) -> Option<String> {
    let t = h.trim().trim_end_matches('.');
    let (a, b) = t.split_once('.')?;
    (!a.is_empty() && a.len() <= 4 && a.chars().all(|c| c.is_ascii_uppercase()) && b.split('.').all(|p| !p.is_empty() && p.len() <= 3 && p.bytes().all(|c| c.is_ascii_digit()))).then(|| t.to_string())
}

/// The signs that set a heading off from the text behind it.
const HEAD_SIGNS: [&str; 6] = [":", "—", "–", "→", "⇒", " - "];

/// How a heading stands to the text it is the heading of.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stands {
    /// a paragraph of its own: a heading if text follows it
    Above,
    /// a line of its own at the head of the paragraph
    OwnLine,
    /// at the head of the paragraph's first line
    RunIn,
}

/// What a paragraph's first words are, if they are a heading over the
/// text that follows them, though that text is ordinary prose: the name,
/// how it was seen, how it stands to the text.
///
/// The words are set apart — in bold or italics, "**Proof** The proof
/// of …", or by a colon, a dash or an arrow behind them, "Note: …" — and
/// make sense only as a heading (see [`heading_words`]). Bold or italic
/// words at the head of a line that goes on are a heading if such a sign
/// follows them, or they end in a number or a letter that counts them
/// ("**Example 1**", "_Case_ 1."), or a new sentence begins behind them (a
/// capital letter); "**Water waves** are …" is a sentence that begins in
/// bold. A long bold title that begins with a counted name is called by
/// that ("**Question 1: Some Identities (10 points)**" is "Question 1").
fn run_in_head(inl: &[Inline]) -> Option<(String, &'static str, Stands)> {
    let k = inl.iter().position(|x| !matches!(x, Inline::Anchor(_) | Inline::PageLink(_) | Inline::Source(_)))?;
    let rest = &inl[k + 1..];
    let empty = |x: &Inline| match x {
        Inline::Anchor(_) | Inline::PageLink(_) | Inline::Source(_) => true,
        Inline::Text(t) => t.trim().is_empty(),
        _ => false,
    };
    // (what stands behind the heading: nothing, a new line, or text — with
    // a word of prose or a formula in it)
    let stands = |behind: &str, rest: &[Inline]| -> Option<Stands> {
        let rest = &rest[rest.iter().position(|x| !empty(x)).unwrap_or(rest.len())..];
        let words = |t: &str| t.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 2).count();
        let prose = |rest: &[Inline]| rest.iter().any(|x| matches!(x, Inline::Math(_)) || matches!(x, Inline::Text(t) | Inline::Emph(t) | Inline::Strong(t) if words(t) >= 1));
        if !behind.trim().is_empty() {
            return (words(behind) >= 1 || prose(rest)).then_some(Stands::RunIn);
        }
        match rest.first() {
            None => Some(Stands::Above),
            Some(Inline::Break) => prose(&rest[1..]).then_some(Stands::OwnLine),
            Some(_) => prose(rest).then_some(Stands::RunIn),
        }
    };
    match &inl[k] {
        Inline::Strong(h) | Inline::Emph(h) => {
            let h = h.trim();
            let (behind, rest) = match rest.first() {
                Some(Inline::Text(t)) => (t.as_str(), &rest[1..]),
                _ => ("", rest),
            };
            if let Some(n) = number_label(h) {
                return stands(behind, rest).filter(|how| *how != Stands::Above).map(|how| (n, "a number in bold or italics", how));
            }
            // a title behind a counted name, in the same type
            if let Some((before, _)) = h.split_once(": ") {
                let named = before.contains(' ') && before.rsplit(' ').next().is_some_and(counts);
                if named || heading_words(h).is_none() {
                    let how = stands(behind, rest)?;
                    return heading_words(before).map(|n| (n, "bold or italic, with a sign", how));
                }
            }
            // a number that counts it, behind the words: "_Case_ 1."
            // (not behind words that end in a sign or a number of their own)
            let own = h.contains(' ') && h.trim_end_matches(['.', ':']).rsplit(' ').next().is_some_and(counts);
            let number = behind.strip_prefix([' ', '\u{a0}']).and_then(|b| b.split_whitespace().next()).filter(|w| !own && !h.ends_with([':', '.']) && counts(w) && w.starts_with(|c: char| c.is_ascii_digit()));
            let counted = number.is_some() || own;
            let (name, behind) = match number {
                Some(w) => (format!("{h} {}", w.trim_end_matches(['.', ':', ')'])), &behind[1 + w.len()..]),
                None => (h.to_string(), behind),
            };
            let name = heading_words(&name)?;
            let b = behind.trim_start();
            let sign = HEAD_SIGNS.iter().map(|m| m.trim()).find(|m| b.starts_with(m)).or_else(|| (b == "." || b.starts_with(". ")).then_some("."));
            let signed = h.ends_with([':', '.']) || number.is_some_and(|w| w.ends_with(['.', ':'])) || sign.is_some();
            let how = stands(sign.map_or(behind, |m| &b[m.len()..]), rest)?;
            match how {
                // (a number behind the words and nothing more: a sum, "**Total** 2")
                Stands::Above | Stands::OwnLine if number.is_some() && !signed => None,
                Stands::Above | Stands::OwnLine => Some((name, "bold or italic, above", how)),
                Stands::RunIn if counted => Some((name, "bold or italic, counted", how)),
                Stands::RunIn if signed => Some((name, "bold or italic, with a sign", how)),
                Stands::RunIn if b.starts_with(char::is_uppercase) && behind.starts_with([' ', '\u{a0}']) => Some((name, "bold or italic, a sentence follows", how)),
                Stands::RunIn => None,
            }
        }
        Inline::Text(t) => {
            let t = t.trim_start();
            let (at, mark) = HEAD_SIGNS.iter().filter_map(|m| t.find(m).map(|at| (at, *m))).min()?;
            let (head, behind) = (&t[..at], &t[at + mark.len()..]);
            if at > 44 || !(behind.is_empty() || behind.starts_with([' ', '\u{a0}'])) {
                return None;
            }
            // (a dash or an arrow stands between words in a sentence too: it
            // needs a blank before it, and three words at most)
            let colon = mark == ":";
            if !colon && (!head.ends_with([' ', '\u{a0}']) && mark != " - " || head.split_whitespace().count() > 3) {
                return None;
            }
            let how = stands(behind, rest)?;
            if how != Stands::RunIn && !colon {
                return None;
            }
            heading_words(head).map(|n| (n, if how == Stands::RunIn { "plain, with a sign" } else { "plain with a colon, above" }, how))
        }
        _ => None,
    }
}

/// A statement: a block of text the book sets apart from its prose by the
/// type it is set in, with a few words at its head set differently again,
/// which name it ("**Theorem 2** _Suppose that A and B are …_"): the name.
///
/// The block is in italics under a bold name, or bold under an italic
/// one: three fifths of its letters at least (a term in bold, a number, a
/// reference stand in ordinary type in such a block; a name in brackets
/// behind the head, "(Spectral Theorem)", does not count). Or it is set
/// in another typeface than the book's text: `blocks` has seen that, and
/// left the name as a [`Inline::Label`].
fn statement(inl: &[Inline]) -> Option<String> {
    if let Some(head) = inl.iter().find_map(|x| if let Inline::Label(h) = x { Some(h) } else { None }) {
        return statement_name(head);
    }
    let k = inl.iter().position(|x| !matches!(x, Inline::Anchor(_) | Inline::PageLink(_) | Inline::Source(_)))?;
    let (head, bold) = match &inl[k] {
        Inline::Strong(t) => (t, true),
        Inline::Emph(t) => (t, false),
        _ => return None,
    };
    let name = statement_name(head)?;
    let letters = |t: &str| t.chars().filter(|c| c.is_alphabetic()).count();
    // (how many letters of the block are in italics, in bold, in neither)
    let (mut italic, mut strong, mut plain) = (0, 0, 0);
    let mut rest = inl[k + 1..].iter().peekable();
    // (the theorem's own name, in brackets behind the head)
    let mut in_brackets = matches!(rest.peek(), Some(Inline::Text(t)) if t.trim_start().starts_with('('));
    for x in rest {
        match x {
            Inline::Text(t) if in_brackets => {
                if let Some((_, after)) = t.split_once(')') {
                    in_brackets = false;
                    plain += letters(after);
                }
            }
            Inline::Text(t) => plain += letters(t),
            Inline::Emph(t) | Inline::Target { text: t, emph: true, .. } => italic += letters(t),
            Inline::Strong(t) => strong += letters(t),
            Inline::Target { text: t, emph: false, .. } => plain += letters(t),
            _ => {}
        }
    }
    let other = if bold { italic } else { strong };
    (other > 0 && 5 * other >= 3 * (italic + strong + plain)).then_some(name)
}

/// "Theorem 2" in the text, where the book has a heading of that name:
/// (start, end, name in small letters) of each such reference in `t`.
/// `words`: what the numbered headings are called ("Theorem", "Lemma").
/// And "exercise IV.3.2", "exercises I.7.2 and I.7.3", where the book has
/// exercises of those numbers (`labels`): the reference with its word,
/// and each further number, under the number as it is.
fn statement_refs(t: &str, words: &HashSet<String>, labels: &HashSet<String>) -> Vec<(usize, usize, String)> {
    let mut found = Vec::new();
    let mut at = 0;
    let label_at = |from: usize| -> Option<usize> {
        let token: String = t[from..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '.').collect();
        let token = token.trim_end_matches('.');
        labels.contains(token).then_some(from + token.len())
    };
    while at < t.len() {
        let rest = &t[at..];
        let word: String = rest.chars().take_while(|c| c.is_alphabetic()).collect();
        if word.is_empty() {
            at += rest.chars().next().map_or(1, char::len_utf8);
            continue;
        }
        let after = &rest[word.len()..];
        let gap = after.len() - after.trim_start_matches([' ', '\u{a0}']).len();
        let number: String = after[gap..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '.').collect();
        let number = number.trim_end_matches('.');
        let from = at + word.len() + gap;
        if gap > 0 && words.contains(&word) && number.starts_with(|c: char| c.is_ascii_digit()) {
            let end = from + number.len();
            found.push((at, end, format!("{} {number}", word.to_lowercase())));
            at = end;
        } else if let Some(mut end) = label_at(from).filter(|_| gap > 0 && ["exercise", "exercises", "problem", "problems"].contains(&word.to_lowercase().as_str())) {
            found.push((at, end, t[from..end].to_string()));
            // the further numbers of a list
            while let Some((next, stop)) = [", and ", " and ", ", ", " or "].iter().find_map(|j| t[end..].strip_prefix(j).and_then(|_| label_at(end + j.len()).map(|stop| (end + j.len(), stop)))) {
                found.push((next, stop, t[next..stop].to_string()));
                end = stop;
            }
            at = end;
        } else {
            at += word.len();
        }
    }
    found
}

/// The headings a book sets within its text are places a link can go
/// to, like a section: each gets an anchor made of its name.
///
/// * Its statements — theorems, lemmas, definitions: blocks of text set
///   apart by their type, under a name of a few words (see [`statement`]):
///   "theorem-2", "lemma-1", "the-wigner-eckart-theorem".
/// * A few words set in bold or italics, or set off by a colon, a dash or
///   an arrow, over the text or at its head, that make sense only as its
///   heading (see [`run_in_head`]): "example-1", "case-2", "note".
/// * The number of an exercise in bold at the head of it, in a book that
///   counts by chapters named in letters: "iv-3-2".
///
/// A proof is called by what it proves — the heading above it in the same
/// section, "theorem-2-proof" — where there is one that has no proof yet.
/// A name that is used again in the same file is counted on ("note",
/// "note-2"). And where the text speaks of a numbered heading by its name
/// ("see Lemma 3", "exercise IV.3.2"), that is a link to it: to the one in
/// the same chapter, or to the only one the book has.
pub fn link_statements(chapters: &mut [Chapter]) {
    // name in small letters -> (chapter, link) of each statement so named
    let mut target: HashMap<String, Vec<(usize, String)>> = HashMap::new();
    let mut words: HashSet<String> = HashSet::new();
    let mut labels: HashSet<String> = HashSet::new();
    for (ci, ch) in chapters.iter_mut().enumerate() {
        let slug = ch.slug.clone();
        // (the ids the file has already)
        let mut used: HashSet<String> = HashSet::new();
        for b in &ch.blocks {
            match &b.block {
                Block::Heading { id, .. } | Block::Anchor(id) => {
                    used.insert(id.clone());
                }
                Block::Para(inl) | Block::Item { text: inl, .. } => used.extend(inl.iter().filter_map(|x| match x {
                    Inline::Anchor(id) | Inline::Target { id, .. } => Some(id.clone()),
                    _ => None,
                })),
                _ => {}
            }
        }
        // (what stands under each block: a heading above a paragraph is one
        // only if text follows it)
        let follows: Vec<bool> = (0..ch.blocks.len())
            .map(|bi| {
                let next = ch.blocks[bi + 1..].iter().find(|b| !matches!(b.block, Block::Anchor(_) | Block::Panel | Block::BarPanel | Block::PanelEnd));
                next.is_some_and(|b| match &b.block {
                    // (ordinary text: not a line all in bold or italics, a name under a name)
                    Block::Para(inl) => {
                        !b.centered
                            && caption(inl).is_none()
                            && run_in_head(inl).is_none_or(|(_, _, how)| how != Stands::Above)
                            && inl.iter().any(|x| matches!(x, Inline::Math(_)) || matches!(x, Inline::Text(t) if t.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 2).count() >= 2))
                    }
                    Block::Item { .. } | Block::Bullet | Block::Equation { .. } | Block::Quote | Block::Table { .. } | Block::Code { .. } => true,
                    _ => false,
                })
            })
            .collect();
        let debug = std::env::var_os("PDF2MD_HEADDEBUG").is_some();
        // (the heading a proof would be the proof of: the last one of this
        // section, while it has none)
        let mut proves: Option<String> = None;
        for (bi, b) in ch.blocks.iter_mut().enumerate() {
            if matches!(b.block, Block::Heading { .. }) {
                proves = None;
            }
            let Block::Para(inl) = &mut b.block else { continue };
            // (a paragraph that is a place of its own already: a problem)
            let placed = inl.iter().take_while(|x| matches!(x, Inline::Anchor(_))).any(|x| matches!(x, Inline::Anchor(id) if page_label(id).is_none()));
            let found = if b.centered || placed || caption(inl).is_some() {
                None
            } else {
                statement(inl).map(|n| (n, "block set apart")).or_else(|| run_in_head(inl).filter(|(_, _, how)| *how != Stands::Above || follows[bi]).map(|(n, how, _)| (n, how)))
            };
            inl.retain(|x| !matches!(x, Inline::Label(_)));
            let Some((name, how)) = found else { continue };
            let proof = name.eq_ignore_ascii_case("proof");
            let base = match proves.take().filter(|_| proof) {
                Some(of) => format!("{of}-proof"),
                None => slugify(&name),
            };
            if base.is_empty() {
                continue;
            }
            // (an id like "proof" would be read as the mark of a printed
            // page, "p" and its number: such a name is counted from the first)
            let mut n = if page_label(&base).is_some() { 1 } else { 0 };
            let mut id = if n == 1 { format!("{base}-1") } else { base.clone() };
            while used.contains(&id) {
                n = (n + 1).max(2);
                id = format!("{base}-{n}");
            }
            used.insert(id.clone());
            if !proof {
                proves = Some(id.clone());
            }
            if debug {
                eprintln!("HEAD\t{how}\t{slug}\t{name}\t{id}");
            }
            // (a numbered one can be spoken of in the text)
            if number_label(&name).is_some() {
                labels.insert(name.clone());
                target.entry(name.clone()).or_default().push((ci, format!("{slug}.md#{id}")));
            } else if let Some((word, number)) = name.rsplit_once(' ') {
                // (a part of the book is no statement: "Section 2.6" at the
                // head of an entry of a list of further reading is not what
                // "see Section 2.6" in the text speaks of)
                let part_of_book = ["Section", "Sections", "Chapter", "Chapters", "Appendix", "Part", "Figure", "Table", "Equation"].contains(&word);
                if !part_of_book && number.starts_with(|c: char| c.is_ascii_digit()) && !word.contains(' ') && word.chars().all(char::is_alphabetic) {
                    words.insert(word.to_string());
                    target.entry(name.to_lowercase()).or_default().push((ci, format!("{slug}.md#{id}")));
                }
            }
            // (behind the mark of a page that begins here)
            let k = inl.iter().position(|x| !matches!(x, Inline::Anchor(_) | Inline::PageLink(_) | Inline::Source(_))).unwrap_or(0);
            inl.insert(k, Inline::Anchor(id));
        }
    }
    if target.is_empty() {
        return;
    }
    for (ci, ch) in chapters.iter_mut().enumerate() {
        for inl in text_runs(ch) {
            let speaks = |t: &str| words.iter().any(|w| t.contains(w.as_str())) || (!labels.is_empty() && (t.contains("xercise") || t.contains("roblem")));
            if !inl.iter().any(|x| matches!(x, Inline::Text(t) if speaks(t))) {
                continue;
            }
            // (the statement itself is no reference to it)
            let own: Vec<String> = inl.iter().filter_map(|x| if let Inline::Anchor(id) = x { Some(format!("#{id}")) } else { None }).collect();
            for x in std::mem::take(inl) {
                let Inline::Text(t) = &x else {
                    inl.push(x);
                    continue;
                };
                let mut last = 0;
                for (start, end, name) in statement_refs(t, &words, &labels) {
                    let Some(places) = target.get(&name) else { continue };
                    let here: Vec<&(usize, String)> = places.iter().filter(|(c, _)| *c == ci).collect();
                    let href = match (here.as_slice(), places.as_slice()) {
                        ([one], _) => &one.1,
                        ([], [one]) => &one.1,
                        _ => continue,
                    };
                    if own.iter().any(|id| href.ends_with(id.as_str())) {
                        continue;
                    }
                    if start > last {
                        inl.push(Inline::Text(t[last..start].to_string()));
                    }
                    inl.push(Inline::Link { text: crate::emit::escape_text(&t[start..end]), href: href.clone() });
                    last = end;
                }
                if last == 0 {
                    inl.push(x);
                } else if last < t.len() {
                    inl.push(Inline::Text(t[last..].to_string()));
                }
            }
        }
    }
}

/// An article: its citations ("[9]", "[1, 2]", "[10–16]") link to the
/// entries of its list of references, which is a file of its own, and
/// "Section IV" to that section's file.
pub fn link_article(chapters: &mut [Chapter]) {
    let mut refs: HashMap<String, String> = HashMap::new();
    if let Some(ch) = chapters.iter_mut().find(|c| key(&c.title) == "references") {
        let slug = ch.slug.clone();
        for b in ch.blocks.iter_mut() {
            let Block::Para(inl) = &mut b.block else { continue };
            let Some(k) = inl.iter().position(|x| !matches!(x, Inline::Anchor(_))) else { continue };
            let Inline::Text(t) = &inl[k] else { continue };
            let Some(n) = t.trim_start().strip_prefix('[').and_then(|r| r.split_once(']')).map(|(n, _)| n.to_string()).filter(|n| !n.is_empty() && n.len() <= 3 && n.bytes().all(|c| c.is_ascii_digit())) else { continue };
            inl.insert(k, Inline::Anchor(format!("ref-{n}")));
            refs.insert(n.clone(), format!("{slug}.md#ref-{n}"));
        }
    }
    let sections: HashMap<String, String> = chapters
        .iter()
        .filter_map(|c| {
            let (n, _) = c.title.split_once(". ")?;
            (!n.is_empty() && n.chars().all(|c| "IVXL".contains(c))).then(|| (n.to_string(), format!("{}.md", c.slug)))
        })
        .collect();
    for ch in chapters.iter_mut() {
        if key(&ch.title) == "references" {
            continue;
        }
        for inl in text_runs(ch) {
            let old = std::mem::take(inl);
            for x in old {
                let Inline::Text(t) = x else {
                    inl.push(x);
                    continue;
                };
                let mut cited = Vec::new();
                cite(&t, &refs, &mut cited);
                for y in cited {
                    match y {
                        Inline::Text(t) => to_sections(&t, &sections, inl),
                        y => inl.push(y),
                    }
                }
            }
        }
    }
}

/// The citations in a piece of text, each number a link to its reference.
fn cite(t: &str, refs: &HashMap<String, String>, out: &mut Vec<Inline>) {
    let mut rest = t;
    let mut buf = String::new();
    while let Some(p) = rest.find('[') {
        let inner = rest[p + 1..].split_once(']').map(|(i, _)| i).filter(|i| {
            let numbers: Vec<&str> = i.split(|c: char| !c.is_ascii_digit()).filter(|n| !n.is_empty()).collect();
            i.len() <= 40 && !numbers.is_empty() && i.chars().all(|c| c.is_ascii_digit() || ", –-".contains(c)) && numbers.iter().all(|n| refs.contains_key(*n))
        });
        let Some(inner) = inner else {
            buf.push_str(&rest[..=p]);
            rest = &rest[p + 1..];
            continue;
        };
        buf.push_str(&rest[..=p]);
        let mut number = String::new();
        for c in inner.chars().chain(std::iter::once(']')) {
            if c.is_ascii_digit() {
                number.push(c);
                continue;
            }
            if !number.is_empty() {
                if !buf.is_empty() {
                    out.push(Inline::Text(std::mem::take(&mut buf)));
                }
                out.push(Inline::Link { text: number.clone(), href: refs[&number].clone() });
                number.clear();
            }
            buf.push(c);
        }
        rest = &rest[p + 1 + inner.len() + 1..];
    }
    buf.push_str(rest);
    if !buf.is_empty() {
        out.push(Inline::Text(buf));
    }
}

/// "Section IV" in a piece of text, as a link to that section.
fn to_sections(t: &str, sections: &HashMap<String, String>, out: &mut Vec<Inline>) {
    let mut rest = t;
    let mut buf = String::new();
    while let Some(p) = rest.find("Section ") {
        let after = &rest[p + 8..];
        let numeral: String = after.chars().take_while(|c| "IVXL".contains(*c)).collect();
        match sections.get(&numeral).filter(|_| !after[numeral.len()..].starts_with(char::is_alphanumeric)) {
            Some(href) => {
                buf.push_str(&rest[..p]);
                if !buf.is_empty() {
                    out.push(Inline::Text(std::mem::take(&mut buf)));
                }
                out.push(Inline::Link { text: format!("Section {numeral}"), href: href.clone() });
                rest = &after[numeral.len()..];
            }
            None => {
                buf.push_str(&rest[..p + 8]);
                rest = after;
            }
        }
    }
    buf.push_str(rest);
    if !buf.is_empty() {
        out.push(Inline::Text(buf));
    }
}

/// A work in a list by author and year ("Fetter, A. L., and J. D. Walecka
/// (2003) …"): the surnames, the year, and where its entry is.
struct Work {
    surnames: Vec<String>,
    year: String,
    href: String,
}

/// A year as a list of works gives it: "2003", "1975a".
fn is_year(t: &str) -> bool {
    let digits = t.trim_end_matches(|c: char| c.is_ascii_lowercase());
    digits.len() == 4 && t.len() <= 5 && digits.bytes().all(|c| c.is_ascii_digit()) && matches!(&digits[..2], "16" | "17" | "18" | "19" | "20")
}

/// The surnames and the year at the head of an entry: "Arfken, G. B., H. J.
/// Weber, and F. E. Harris (2013)" is Arfken, Weber, Harris, 2013; "Sargent
/// III, M., …" is Sargent, "H. Van Dam (editors)" is Van Dam.
fn work_head(t: &str) -> Option<(Vec<String>, String)> {
    let (at, year) = t.match_indices('(').take_while(|(i, _)| *i <= 200).find_map(|(i, _)| {
        let inner = t[i + 1..].split_once(')')?.0;
        is_year(inner).then_some((i, inner))
    })?;
    // (what else stands in brackets is no name: "(editor)")
    let mut names = String::new();
    let mut depth = 0;
    for c in t[..at].chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            c if depth == 0 => names.push(c),
            _ => {}
        }
    }
    let mut surnames = Vec::new();
    for part in names.replace(" and ", ", ").split(',') {
        let initial = |w: &str| w.ends_with('.') && w.chars().all(|c| c.is_uppercase() || c == '.' || c == '-');
        let words: Vec<&str> = part.split_whitespace().filter(|w| !initial(w) && !["Jr.", "Jr", "Sr.", "II", "III", "IV"].contains(w)).collect();
        if words.is_empty() {
            continue;
        }
        let name = |w: &&str| w.chars().all(|c| c.is_alphabetic() || c == '-' || c == '\'' || c == '’');
        if !words.iter().all(name) || !words.last()?.starts_with(char::is_uppercase) || words.len() > 4 {
            return None;
        }
        surnames.push(words.join(" "));
    }
    (!surnames.is_empty() && surnames.len() <= 8 && t.starts_with(char::is_uppercase)).then(|| (surnames, year.to_string()))
}

/// The text without the name it ends with ("van der Waerden" is the "Van
/// der Waerden" of the list).
fn before_name<'a>(p: &'a str, name: &str) -> Option<&'a str> {
    let cut = p.len().checked_sub(name.len()).filter(|c| p.is_char_boundary(*c))?;
    let (rest, tail) = p.split_at(cut);
    let last = name.rsplit(' ').next()?;
    (tail.eq_ignore_ascii_case(name) && tail.ends_with(last) && !rest.ends_with(|c: char| c.is_alphanumeric() || c == '-' || c == '\'' || c == '’')).then_some(rest)
}

/// Where the names of a work begin in the text that ends with them: "Fetter
/// and Walecka", "Arfken, Weber, and Harris", "Arfken et al.", a given
/// name before a surname that is not the first ("Fetter and John Dirk
/// Walecka").
fn names_start(p: &str, surnames: &[String]) -> Option<usize> {
    let p = p.trim_end();
    let full = || -> Option<usize> {
        let mut rest = p;
        for (k, s) in surnames.iter().enumerate().rev() {
            rest = before_name(rest, s)?;
            if k == 0 {
                break;
            }
            for _ in 0..3 {
                let t = rest.trim_end();
                let at = t.rfind(char::is_whitespace).map_or(0, |i| i + 1);
                let w = &t[at..];
                if t.len() == rest.len() || !w.starts_with(char::is_uppercase) || !w.chars().all(|c| c.is_alphabetic() || c == '.' || c == '-') {
                    break;
                }
                rest = &t[..at];
            }
            let t = rest.trim_end();
            rest = if k + 1 == surnames.len() {
                let t = t.strip_suffix("and").or_else(|| t.strip_suffix('&')).filter(|r| r.ends_with(char::is_whitespace) || r.ends_with(','))?;
                t.trim_end().trim_end_matches(',')
            } else {
                t.strip_suffix(',')?
            };
        }
        Some(rest.len())
    };
    let others = || -> Option<usize> {
        let t = p.strip_suffix("et al.").or_else(|| p.strip_suffix("et al")).filter(|_| surnames.len() >= 3)?;
        before_name(t.trim_end().trim_end_matches(',').trim_end(), &surnames[0]).map(str::len)
    };
    full().or_else(others)
}

/// The citations by year in a piece of text: where each begins and ends,
/// and which work it names. "Fetter and Walecka (2003)"; within brackets
/// also "(Gottfried, 1966)" and "(Merzbacher 1970, Problem 17-1)". The
/// year is that of the work, and the names before it are the work's, all
/// of them: a "Taylor (2005)" behind "French and" is another work.
fn citations(t: &str, works: &[Work]) -> Vec<(usize, usize, usize)> {
    let mut found: Vec<(usize, usize, usize)> = Vec::new();
    let bytes = t.as_bytes();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        if !bytes[i].is_ascii_digit() || (i > 0 && bytes[i - 1].is_ascii_alphanumeric()) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j < bytes.len() && bytes[j].is_ascii_lowercase() && !bytes.get(j + 1).is_some_and(|c| c.is_ascii_alphanumeric()) {
            j += 1;
        }
        let year = &t[i..j];
        let (before, after) = (&t[..i], &t[j..]);
        let next = j;
        i = next;
        if !is_year(year) || after.starts_with(|c: char| c.is_alphanumeric()) || !works.iter().any(|w| w.year == year) {
            continue;
        }
        let (names, end) = match before.strip_suffix('(') {
            Some(names) if after.starts_with(')') => (names, j + 1),
            Some(_) => continue,
            // (no brackets of its own: within those of a remark)
            None => {
                let open = before.matches('(').count() > before.matches(')').count();
                let names = before.strip_suffix(' ').map(|n| n.strip_suffix(',').unwrap_or(n));
                match names.filter(|n| open && n.ends_with(char::is_alphabetic)) {
                    Some(names) => (names, j),
                    None => continue,
                }
            }
        };
        let mut starts: Vec<(usize, usize)> = works.iter().enumerate().filter(|(_, w)| w.year == year).filter_map(|(k, w)| Some((names_start(names, &w.surnames)?, k))).collect();
        starts.sort();
        let Some(&(start, work)) = starts.first() else { continue };
        if starts.get(1).is_some_and(|(s, _)| *s == start) || found.last().is_some_and(|(_, e, _)| *e > start) {
            continue;
        }
        // more names before these: the work of other authors
        let lead = t[..start].trim_end();
        let joined = lead.strip_suffix("and").or_else(|| lead.strip_suffix('&')).filter(|r| r.ends_with(char::is_whitespace));
        if let Some(r) = joined {
            let word = r.trim_end().trim_end_matches(',').rsplit(char::is_whitespace).next().unwrap_or("");
            if word.starts_with(char::is_uppercase) && word.chars().all(|c| c.is_alphabetic() || c == '-') {
                continue;
            }
        }
        found.push((start, end, work));
    }
    found
}

/// Markdown of a link's text back to the text it was.
fn link_plain(t: &str) -> String {
    let mut out = String::new();
    let mut chars = t.replace("&lt;", "<").replace("&gt;", ">").chars().collect::<Vec<_>>().into_iter().peekable();
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('\\', Some(n)) if "\\*_`$".contains(*n) => {}
            _ => out.push(c),
        }
    }
    out
}

/// A list of works by author and year that is a chapter of the book
/// ("Bibliography", "References"): each entry gets an anchor
/// (`ref-fetter-walecka-2003`), and each citation of it in the text
/// ("Fetter and Walecka (2003)") is a link to it. A chapter, section or
/// problem named with the citation ("Section 7.1 of …", "…, Chapter 7") is
/// the cited work's: a link the PDF has there to the book's own is dropped.
pub fn link_bibliography(chapters: &mut [Chapter]) {
    let mut works: Vec<Work> = Vec::new();
    let mut lists: Vec<usize> = Vec::new();
    let mut used: HashSet<String> = HashSet::new();
    for (ci, ch) in chapters.iter_mut().enumerate() {
        if !matches!(key(&ch.title).as_str(), "bibliography" | "references") {
            continue;
        }
        let heads: Vec<(usize, Vec<String>, String)> = ch
            .blocks
            .iter()
            .enumerate()
            .filter_map(|(bi, b)| match &b.block {
                Block::Para(inl) => work_head(&plain(inl)).map(|(s, y)| (bi, s, y)),
                _ => None,
            })
            .collect();
        if heads.len() < 3 {
            continue;
        }
        lists.push(ci);
        for (bi, surnames, year) in heads {
            let base = format!("ref-{}", slugify(&format!("{} {year}", surnames.join(" "))));
            let mut id = base.clone();
            let mut n = 2;
            while !used.insert(id.clone()) {
                id = format!("{base}-{n}");
                n += 1;
            }
            if let Block::Para(inl) = &mut ch.blocks[bi].block {
                let k = inl.iter().position(|x| !matches!(x, Inline::Anchor(_))).unwrap_or(inl.len());
                inl.insert(k, Inline::Anchor(id.clone()));
            }
            works.push(Work { surnames, year, href: format!("{}.md#{id}", ch.slug) });
        }
    }
    if works.is_empty() {
        return;
    }
    for (ci, ch) in chapters.iter_mut().enumerate() {
        if lists.contains(&ci) || key(&ch.title) == "index" {
            continue;
        }
        for inl in text_runs(ch) {
            cite_works(inl, &works);
        }
    }
}

/// The citations by year in a run of text, as links to their works.
fn cite_works(inl: &mut Vec<Inline>, works: &[Work]) {
    // the text as one piece: an indexed name ("Dirac" in "Dirac (1958)")
    // and a page's mark do not part a citation, anything else does
    let mut flat = String::new();
    let mut at: Vec<(usize, usize)> = Vec::new();
    for x in inl.iter() {
        let a = flat.len();
        match x {
            Inline::Text(t) => flat.push_str(t),
            Inline::Target { text, emph: false, .. } => flat.push_str(text),
            Inline::Anchor(_) | Inline::PageLink(_) => {}
            _ => flat.push('\u{fffc}'),
        }
        at.push((a, flat.len()));
    }
    let found = citations(&flat, works);
    if found.is_empty() {
        return;
    }
    let cited = |href: &str| works.iter().any(|w| w.href == href);
    let mut out: Vec<Inline> = Vec::new();
    // (pieces of one citation side by side are one link)
    let link = |out: &mut Vec<Inline>, text: &str, href: &str| match out.last_mut() {
        Some(Inline::Link { text: a, href: h }) if h == href => a.push_str(&crate::emit::escape_text(text)),
        _ => out.push(Inline::Link { text: crate::emit::escape_text(text), href: href.to_string() }),
    };
    for (x, (a, b)) in std::mem::take(inl).into_iter().zip(at) {
        match x {
            Inline::Text(t) => {
                let mut pos = a;
                for &(s, e, w) in found.iter().filter(|(s, e, _)| *s < b && *e > a) {
                    let (s, e) = (s.max(a), e.min(b));
                    if s > pos {
                        out.push(Inline::Text(t[pos - a..s - a].to_string()));
                    }
                    link(&mut out, &t[s - a..e - a], &works[w].href);
                    pos = e;
                }
                if pos < b {
                    out.push(Inline::Text(t[pos - a..].to_string()));
                }
            }
            // (the index's link lands in front of the citation)
            Inline::Target { id, text, emph: false } if a < b && found.iter().any(|(s, e, _)| *s <= a && b <= *e) => {
                let w = found.iter().find(|(s, e, _)| *s <= a && b <= *e).map(|(_, _, w)| *w).unwrap_or(0);
                match out.last() {
                    Some(Inline::Link { href, .. }) if *href == works[w].href => {
                        let last = out.pop();
                        out.push(Inline::Anchor(id));
                        out.extend(last);
                    }
                    _ => out.push(Inline::Anchor(id)),
                }
                link(&mut out, &text, &works[w].href);
            }
            // (the PDF's own link on the year, to the list's page)
            Inline::PageLink(_) if found.iter().any(|(s, e, _)| *s < a && a <= *e) => {}
            x => out.push(x),
        }
    }
    // blanks at a link's ends stand outside it
    for x in out {
        match x {
            Inline::Link { text, href } if cited(&href) && text.trim() != text => {
                let lead = text.len() - text.trim_start().len();
                let tail = text.trim_end().len();
                if lead > 0 {
                    inl.push(Inline::Text(text[..lead].to_string()));
                }
                inl.push(Inline::Link { text: text[lead..tail].to_string(), href });
                if tail < text.len() {
                    inl.push(Inline::Text(text[tail..].to_string()));
                }
            }
            x => inl.push(x),
        }
    }
    // "Section 7.1 of Gottfried and Yan (2003)", "Merzbacher (1998),
    // Chapter 7 and 8": that work's, not the book's own
    const PARTS: [&str; 13] = ["Chapter", "Chapters", "Section", "Sections", "Problem", "Problems", "Appendix", "Figure", "Figures", "Fig.", "Table", "Tables", "Example"];
    let part = |x: &Inline| matches!(x, Inline::Link { text, href } if !cited(href) && PARTS.iter().any(|w| text.strip_prefix(w).is_some_and(|r| r.starts_with(' '))));
    let member = |x: &Inline| matches!(x, Inline::Link { text, href } if !cited(href) && text.starts_with(|c: char| c.is_ascii_alphanumeric()) && text.chars().any(|c| c.is_ascii_digit()) && !text.contains(' '));
    let unseen = |x: &Inline| matches!(x, Inline::Anchor(_) | Inline::PageLink(_));
    // the link next to this place, and the text that stands between
    let beside = |from: usize, back: bool| -> Option<(String, usize)> {
        let mut between: Vec<&str> = Vec::new();
        let mut j = from;
        loop {
            j = if back { j.checked_sub(1)? } else { j + 1 };
            match inl.get(j)? {
                Inline::Text(t) => between.push(t),
                Inline::Link { .. } => break,
                x if unseen(x) => {}
                _ => return None,
            }
        }
        if back {
            between.reverse();
        }
        Some((between.concat().trim().to_string(), j))
    };
    let mut plain_again: Vec<usize> = Vec::new();
    for k in 0..inl.len() {
        if !matches!(&inl[k], Inline::Link { href, .. } if cited(href)) {
            continue;
        }
        // before: the part (the last of a list of them), "of" or "in", the citation
        if let Some((_, mut m)) = beside(k, true).filter(|(t, _)| matches!(t.as_str(), "of" | "in")) {
            let mut run = Vec::new();
            loop {
                run.push(m);
                if part(&inl[m]) {
                    plain_again.append(&mut run);
                    break;
                }
                match beside(m, true).filter(|(t, _)| member(&inl[m]) && !t.is_empty() && list_joint(t)) {
                    Some((_, n)) => m = n,
                    None => break,
                }
            }
        }
        // behind: the citation, a comma, the part and what is listed with it
        if let Some((_, mut m)) = beside(k, false).filter(|(t, m)| t == "," && part(&inl[*m])) {
            plain_again.push(m);
            while let Some((_, n)) = beside(m, false).filter(|(t, n)| !t.is_empty() && list_joint(t) && member(&inl[*n])) {
                plain_again.push(n);
                m = n;
            }
        }
    }
    for k in plain_again {
        if let Inline::Link { text, .. } = &inl[k] {
            inl[k] = Inline::Text(link_plain(text));
        }
    }
}

/// Linked references to equations ("(3.422)" that is a link in the PDF)
/// become links to the equation's anchor, in whichever chapter it is.
pub fn link_equations(chapters: &mut [Chapter]) {
    // equation number -> (chapter file, number of the anchor to link to)
    let mut home: HashMap<String, (String, String)> = HashMap::new();
    for ch in chapters.iter() {
        for b in &ch.blocks {
            if let Block::Equation { latex, tag, .. } = &b.block {
                for t in crate::equation_numbers(latex, tag.as_deref()) {
                    home.entry(t.clone()).or_insert_with(|| (ch.slug.clone(), t));
                }
            }
            // (… and an equation that stands as a line of text, under the
            // anchor of its number: see `scan::own_number`)
            if let Block::Anchor(id) = &b.block {
                if let Some(t) = id.strip_prefix("eq-") {
                    home.entry(t.to_string()).or_insert_with(|| (ch.slug.clone(), t.to_string()));
                }
            }
        }
    }
    // "(3.425)" for the group (3.425a), (3.425b) …: its first member
    let groups: Vec<(String, (String, String))> = home
        .iter()
        .filter_map(|(t, v)| Some((t.strip_suffix('a')?.to_string(), v.clone())))
        .filter(|(base, _)| !base.is_empty() && base.ends_with(|c: char| c.is_ascii_digit()))
        .collect();
    for (base, v) in groups {
        home.entry(base).or_insert(v);
    }
    if home.is_empty() {
        return;
    }
    for ch in chapters.iter_mut() {
        for inl in text_runs_and_cells(ch) {
            if !inl.iter().any(|x| matches!(x, Inline::PageLink(_))) {
                continue;
            }
            let old = std::mem::take(inl);
            let mut k = 0;
            while k < old.len() {
                if let (Inline::Text(t), Some(Inline::PageLink(_))) = (&old[k], old.get(k + 1)) {
                    // the reference is the text's last word
                    let cut = t.trim_end().rfind(char::is_whitespace).map_or(0, |i| i + 1);
                    let word = &t[cut..];
                    // (a number after "Problem", "Section", "Figure" … is
                    // that, not an equation with the same number)
                    let before = t[..cut].trim_end();
                    // (the number may be a piece of its own, in the colour
                    // of a link: the word is at the end of the piece before)
                    let before = match (before.is_empty(), old[..k].iter().rev().find(|x| !matches!(x, Inline::Anchor(_)))) {
                        (true, Some(Inline::Text(p) | Inline::Emph(p) | Inline::Strong(p))) => p.trim_end(),
                        _ => before,
                    };
                    let problem = ["Problem", "Problems", "Section", "Sections", "Figure", "Figures", "Fig.", "Figs.", "Table", "Tables", "Chapter", "Chapters", "Appendix", "Example", "Examples"]
                        .iter()
                        .any(|w| before.ends_with(w));
                    // (… or, where equations are numbered through, "(4)")
                    let whole = word.strip_prefix('(').map(|w| w.trim_end_matches([')', ',', ';', '.', ':'])).filter(|w| !w.is_empty() && w.len() <= 3 && w.bytes().all(|c| c.is_ascii_digit()));
                    if let Some(n) = crate::blocks::equation_ref(word).or(whole).filter(|n| home.contains_key(*n) && !problem) {
                        let (slug, anchor) = &home[n];
                        // keep the parentheses and punctuation around the link
                        let start = cut + word.find(n).unwrap_or(0);
                        let end = start + n.len();
                        if start > 0 {
                            inl.push(Inline::Text(t[..start].to_string()));
                        }
                        inl.push(Inline::Link { text: n.to_string(), href: format!("{slug}.md#{}", crate::equation_id(anchor)) });
                        if end < t.len() {
                            inl.push(Inline::Text(t[end..].to_string()));
                        }
                        k += 2;
                        continue;
                    }
                }
                inl.push(old[k].clone());
                k += 1;
            }
        }
    }
    // References the PDF does not link: "(3.422)" in the text, where that
    // equation exists (a dotted number in parentheses is an equation
    // reference in such books; headings are left alone)
    for ch in chapters.iter_mut() {
        for inl in text_runs_and_cells(ch) {
            if !inl.iter().any(|x| matches!(x, Inline::Text(t) | Inline::Emph(t) if t.contains('('))) {
                continue;
            }
            let old = std::mem::take(inl);
            for x in old {
                // (in italic text too: the number links, the words stay italic)
                let (t, emph) = match x {
                    Inline::Text(t) => (t, false),
                    Inline::Emph(t) => (t, true),
                    other => {
                        inl.push(other);
                        continue;
                    }
                };
                let piece = |s: String| if emph { Inline::Emph(s) } else { Inline::Text(s) };
                let mut rest = t.as_str();
                let mut buf = String::new();
                while let Some(open) = rest.find('(') {
                    let after = &rest[open + 1..];
                    let close = after.find(')');
                    let n = close.map(|c| &after[..c]).filter(|n| crate::blocks::equation_ref(n) == Some(*n) && home.contains_key(*n));
                    match n {
                        Some(n) => {
                            buf.push_str(&rest[..=open]);
                            if !buf.is_empty() {
                                inl.push(piece(std::mem::take(&mut buf)));
                            }
                            let (slug, anchor) = &home[n];
                            inl.push(Inline::Link { text: n.to_string(), href: format!("{slug}.md#{}", crate::equation_id(anchor)) });
                            rest = &after[n.len()..];
                        }
                        None => {
                            buf.push_str(&rest[..=open]);
                            rest = after;
                        }
                    }
                }
                buf.push_str(rest);
                if !buf.is_empty() {
                    inl.push(piece(buf));
                }
            }
        }
    }
}

/// The number of a figure caption: "Fig. 1.1 The Stern–Gerlach …" -> "1.1".
pub fn figure_caption_number(t: &str) -> Option<String> {
    let rest = t.trim_start().strip_prefix("Fig.")?.trim_start();
    let n: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '.').collect();
    let n = n.trim_end_matches('.');
    (n.contains('.') && n.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())).then(|| n.to_string())
}

/// The caption a paragraph starts with: ("figure", "1.1") for "Fig. 1.1 …",
/// and for a bold "Figure 4.1" or "Table 2.1" (bold, because prose can
/// start with "Figure 4.1 shows …").
pub fn caption(inl: &[Inline]) -> Option<(&'static str, String)> {
    if let Some(n) = figure_caption_number(&crate::plain(inl)) {
        return Some(("figure", n));
    }
    let first = inl.iter().find(|x| !matches!(x, Inline::Anchor(_) | Inline::PageLink(_) | Inline::Source(_)))?;
    // (or, in ordinary type, with a colon after the number, as LaTeX sets
    // a caption: "Figure 4.1: The levels of …")
    // (… or a whole number and a full stop, as an article's: "Figure 2. A
    // spacetime diagram …")
    let whole = |n: &str| n.strip_suffix('.').is_some_and(|d| !d.is_empty() && d.len() <= 3 && d.bytes().all(|c| c.is_ascii_digit()));
    let colon = |t: &str| t.split_whitespace().nth(1).is_some_and(|n| (n.ends_with(':') && n.len() > 1) || (whole(n) && t.split_whitespace().nth(2).is_some_and(|w| w.starts_with(char::is_uppercase))));
    // (… or the word in capitals, as some books set it over a caption:
    // "FIGURE 1.7 A Lorentz transformation …" — no sentence begins so)
    let capitals = |t: &str| ["FIGURE ", "TABLE "].iter().any(|w| t.trim_start().strip_prefix(w).is_some_and(|r| r.trim_start().starts_with(|c: char| c.is_ascii_digit() || (c.is_ascii_uppercase() && r.trim_start()[1..].starts_with('.')))));
    let t = match first {
        Inline::Strong(t) => t,
        Inline::Text(t) if colon(t) || capitals(t) => t,
        _ => return None,
    };
    let (kind, rest) = match t.trim_start() {
        t if t.starts_with("Figure ") || t.starts_with("FIGURE ") => ("figure", &t[7..]),
        t if t.starts_with("Table ") || t.starts_with("TABLE ") => ("table", &t[6..]),
        _ => return None,
    };
    let n: String = rest.trim_start().chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '.').collect();
    // (in capitals a whole number is enough: "TABLE 3 Units")
    let numbered = whole(&n) || (capitals(t) && n.trim_end_matches('.').bytes().all(|c| c.is_ascii_digit()) && !n.is_empty());
    let n = n.trim_end_matches('.');
    ((n.contains('.') || numbered) && n.starts_with(|c: char| c.is_ascii_alphanumeric())).then(|| (kind, n.to_string()))
}

/// Does a line start like a caption ("Fig. 1.1", "Figure 4.1", "Table 2.1",
/// "FIGURE 4.1")? Such a line is no heading, however short and bold.
pub fn starts_like_caption(t: &str) -> bool {
    let t = t.trim_start();
    ["Fig. ", "Figure ", "Table ", "FIGURE ", "TABLE "].iter().any(|w| {
        t.strip_prefix(w).is_some_and(|r| {
            let n: String = r.trim_start().chars().take_while(|c| !c.is_whitespace()).collect();
            n.starts_with(|c: char| c.is_ascii_alphanumeric()) && n.contains('.') && n.chars().any(|c| c.is_ascii_digit())
        })
    })
}

/// What stands between the members of a list of references: "and", ",".
fn list_joint(t: &str) -> bool {
    ["", "and", "or", "to", "through", "–", "—", "-"].contains(&t.trim().trim_start_matches(',').trim())
}

/// "and 1.3" / ", 1.3" / "– 1.3" right after a linked "Figures 1.2": the
/// connecting words and the number (the next member of the list).
fn list_member(body: &str) -> Option<(&str, &str)> {
    let cut = body.rfind(char::is_whitespace).map_or(0, |i| i + 1);
    let (lead, num) = body.split_at(cut);
    (list_joint(lead)
        && num.starts_with(|c: char| c.is_ascii_alphanumeric())
        && num.chars().any(|c| c.is_ascii_digit()))
    .then_some((lead, num))
}

/// Linked references to sections, chapters, appendices, figures and tables
/// ("Section 3.5", "Chapter 3", "Appendix B", "Figure 1.1", "Table 2.1")
/// become links to the heading, chapter file or caption. Captions
/// ("Fig. 1.1 …", "Table 2.1 …") get an anchor fig-1.1 / table-2.1 for
/// that. Runs before the equation references, so "Section 3.5" is not
/// taken for equation (3.5).
pub fn link_cross_refs(chapters: &mut [Chapter]) {
    // targets: "section 3.5" -> file#id, "chapter 3" -> file, "figure 1.1" -> file#fig-1.1
    let mut target: HashMap<String, String> = HashMap::new();
    // (the captions: the chapter of the one that has the anchor, and how
    // many the book has of that number)
    let mut captions: HashMap<String, (usize, usize)> = HashMap::new();
    for (ci, ch) in chapters.iter_mut().enumerate() {
        let slug = ch.slug.clone();
        if let Some(rest) = ch.title.strip_prefix("Appendix ") {
            if let Some(letter) = rest.split_whitespace().next() {
                target.entry(format!("appendix {}", letter.trim_end_matches([':', '.']))).or_insert(format!("{slug}.md"));
            }
        }
        for b in ch.blocks.iter_mut() {
            match &mut b.block {
                Block::Heading { text, id, .. } => {
                    let t = plain(text);
                    // (a worked example under a title of its own: "Example 9.4.3")
                    if let Some(n) = t.strip_prefix("Example ").and_then(|r| r.split_whitespace().next()).map(|n| n.trim_end_matches([':', '.'])).filter(|n| n.starts_with(|c: char| c.is_ascii_digit())) {
                        target.entry(format!("example {n}")).or_insert(format!("{slug}.md#{id}"));
                        continue;
                    }
                    let Some(num) = t.split_whitespace().next() else { continue };
                    if num.contains('.') && num.chars().all(|c| c.is_ascii_alphanumeric() || c == '.') {
                        target.entry(format!("section {num}")).or_insert(format!("{slug}.md#{id}"));
                        // the chapter number of a numbered section
                        if let Some(c) = num.split('.').next() {
                            target.entry(format!("chapter {c}")).or_insert(format!("{slug}.md"));
                        }
                    }
                }
                // (a caption, also one that is the title of its table)
                Block::Para(inl) | Block::Table { title: inl, .. } => {
                    if let Some((kind, n)) = caption(inl) {
                        let id = format!("{}-{n}", if kind == "figure" { "fig" } else { kind });
                        captions.entry(format!("{kind} {n}")).or_insert((ci, 0)).1 += 1;
                        if let std::collections::hash_map::Entry::Vacant(e) = target.entry(format!("{kind} {n}")) {
                            e.insert(format!("{slug}.md#{id}"));
                            inl.insert(0, Inline::Anchor(id));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    // problems (anchored by `link_problems`), for "Problems 5.25 and 5.26"
    // where each number is a link of its own in the PDF
    for ch in chapters.iter_mut() {
        let slug = ch.slug.clone();
        for inl in text_runs(ch) {
            for x in inl.iter() {
                if let Some(n) = match x {
                    Inline::Anchor(id) => id.strip_prefix("problem-"),
                    _ => None,
                } {
                    target.entry(format!("problem {n}")).or_insert(format!("{slug}.md#problem-{n}"));
                }
            }
        }
    }
    if target.is_empty() {
        return;
    }
    let kinds: [(&str, &str); 12] = [
        ("Examples ", "example"),
        ("Example ", "example"),
        ("Sections ", "section"),
        ("Section ", "section"),
        ("Chapter ", "chapter"),
        ("Appendix ", "appendix"),
        ("Figures ", "figure"),
        ("Figure ", "figure"),
        ("Figs. ", "figure"),
        ("Fig. ", "figure"),
        ("Tables ", "table"),
        ("Table ", "table"),
    ];
    // "Figure 1.2a": part (a) of figure 1.2
    let lookup = |target: &HashMap<String, String>, kind: &str, num: &str| {
        target.get(&format!("{kind} {num}")).or_else(|| target.get(&format!("{kind} {}", num.trim_end_matches(|c: char| c.is_ascii_lowercase())))).cloned()
    };
    for ch in chapters.iter_mut() {
        for inl in text_runs(ch) {
            if !inl.iter().any(|x| matches!(x, Inline::PageLink(_))) {
                continue;
            }
            // "Figure" and "4.5" in separate pieces (each under the link,
            // or only the number): one piece
            let mut old: Vec<Inline> = Vec::new();
            for x in std::mem::take(inl) {
                if let Inline::Text(b) = &x {
                    let at = match old.as_slice() {
                        [.., Inline::Text(_), Inline::PageLink(_)] => Some(old.len() - 2),
                        [.., Inline::Text(_)] => Some(old.len() - 1),
                        _ => None,
                    };
                    if let Some(Inline::Text(a)) = at.map(|i| &mut old[i]) {
                        let word = kinds.iter().any(|(w, _)| a.trim_end().strip_suffix(w.trim_end()).is_some_and(|r| !r.ends_with(char::is_alphabetic)));
                        let number = b.trim_start().starts_with(|c: char| c.is_ascii_digit());
                        if word && number {
                            *a = format!("{} {}", a.trim_end(), b.trim_start());
                            old.truncate(at.unwrap() + 1);
                            continue;
                        }
                    }
                }
                old.push(x);
            }
            let mut k = 0;
            // the kind of the reference linked just before this text
            // ("Figures 1.2" before " and 1.3")
            let mut list: Option<&str> = None;
            while k < old.len() {
                let in_list = list.take();
                // (kept over a link's marker and over the joining word alone)
                match &old[k] {
                    Inline::Link { href, .. } if href.contains("#problem-") => list = Some("problem"),
                    Inline::PageLink(_) => list = in_list,
                    Inline::Text(t) if matches!(old.get(k + 1), Some(Inline::PageLink(_))) && list_joint(t.trim_end()) => list = in_list,
                    _ => {}
                }
                if let (Inline::Text(t), Some(Inline::PageLink(_))) = (&old[k], old.get(k + 1)) {
                    // the reference is the end of the text: "… in Figure 1.1,"
                    let body = t.trim_end().trim_end_matches([',', ';', ':', '.', ')']);
                    let mut found = kinds.iter().find_map(|(word, kind)| {
                        let at = body.rfind(word)?;
                        if body[..at].ends_with(char::is_alphabetic) {
                            return None;
                        }
                        let href = lookup(&target, kind, body[at + word.len()..].trim())?;
                        Some((at, body.len(), href, *kind))
                    });
                    if found.is_none() {
                        if let (Some(kind), Some((lead, num))) = (in_list, list_member(body)) {
                            found = lookup(&target, kind, num).map(|href| (lead.len(), body.len(), href, kind));
                        }
                    }
                    if let Some((start, end, href, kind)) = found {
                        list = Some(kind);
                        if start > 0 {
                            inl.push(Inline::Text(t[..start].to_string()));
                        }
                        inl.push(Inline::Link { text: crate::emit::escape_text(&t[start..end]), href });
                        if end < t.len() {
                            inl.push(Inline::Text(t[end..].to_string()));
                        }
                        k += 2;
                        continue;
                    }
                }
                inl.push(old[k].clone());
                k += 1;
            }
        }
    }
    // Where the PDF has no link under such a reference — a scan has none
    // at all, and not every book made for print has them — the words are
    // the reference: "Figure 1.7", "Table 3.1", "Figs. 4.1 and 4.2" in the
    // text, where the book has a caption of that number: the one in the
    // same chapter, or the only one the book has. (A caption is no
    // reference to itself.)
    if captions.is_empty() {
        return;
    }
    for (ci, ch) in chapters.iter_mut().enumerate() {
        for inl in text_runs(ch) {
            if !inl.iter().any(|x| matches!(x, Inline::Text(t) if ["Fig", "fig", "Table", "table"].iter().any(|w| t.contains(w)))) {
                continue;
            }
            let own: Vec<String> = inl.iter().filter_map(|x| if let Inline::Anchor(id) = x { Some(format!("#{id}")) } else { None }).collect();
            let is_caption = caption(inl).is_some();
            let mut first = true;
            for x in std::mem::take(inl) {
                let Inline::Text(t) = &x else {
                    inl.push(x);
                    continue;
                };
                let label = is_caption && std::mem::take(&mut first);
                let mut last = 0;
                for (start, end, kind, number) in caption_refs(t) {
                    // (the words a caption begins with are its own name)
                    if label && t[..start].trim().is_empty() {
                        continue;
                    }
                    let key = [number.as_str(), number.trim_end_matches(|c: char| c.is_ascii_lowercase())].iter().map(|n| format!("{kind} {n}")).find(|k| captions.contains_key(k));
                    let Some((href, (home, count))) = key.and_then(|k| Some((target.get(&k)?, captions.get(&k)?))) else { continue };
                    if (*home != ci && *count != 1) || own.iter().any(|id| href.ends_with(id.as_str())) {
                        continue;
                    }
                    if start > last {
                        inl.push(Inline::Text(t[last..start].to_string()));
                    }
                    inl.push(Inline::Link { text: crate::emit::escape_text(&t[start..end]), href: href.clone() });
                    last = end;
                }
                if last == 0 {
                    inl.push(x);
                } else if last < t.len() {
                    inl.push(Inline::Text(t[last..].to_string()));
                }
            }
        }
    }
}

/// "Figure 1.7", "Fig. 3.2a", "Table B.1" in a text, and the further
/// numbers of "Figures 4.1, 4.2 and 4.5" or "Tables 6.1–6.3": (start,
/// end, "figure" or "table", the number) of each — the first with its
/// word, the others the number alone.
fn caption_refs(t: &str) -> Vec<(usize, usize, &'static str, String)> {
    // (… and in small letters, as some books write them in a sentence:
    // "as shown in figure III.7.3")
    const WORDS: [(&str, &str, bool); 12] = [
        ("Figures", "figure", true),
        ("Figure", "figure", false),
        ("Figs.", "figure", true),
        ("Fig.", "figure", false),
        ("Tables", "table", true),
        ("Table", "table", false),
        ("figures", "figure", true),
        ("figure", "figure", false),
        ("figs.", "figure", true),
        ("fig.", "figure", false),
        ("tables", "table", true),
        ("table", "table", false),
    ];
    const JOINTS: [&str; 10] = [", and ", " and ", ", ", " or ", " to ", " through ", " – ", "–", "—", "-"];
    let number_at = |from: usize| -> Option<usize> {
        let token: String = t[from..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '.').collect();
        let token = token.trim_end_matches('.');
        (token.starts_with(|c: char| c.is_ascii_digit() || c.is_ascii_uppercase()) && token.chars().any(|c| c.is_ascii_digit())).then_some(from + token.len())
    };
    let mut found = Vec::new();
    let mut at = 0;
    while at < t.len() {
        let rest = &t[at..];
        let step = rest.chars().next().map_or(1, char::len_utf8);
        let word = WORDS.iter().find(|(w, ..)| rest.starts_with(w)).filter(|_| !t[..at].ends_with(char::is_alphabetic));
        let Some((word, kind, several)) = word else {
            at += step;
            continue;
        };
        let after = &rest[word.len()..];
        let gap = after.len() - after.trim_start_matches([' ', '\u{a0}']).len();
        let from = at + word.len() + gap;
        let Some(mut end) = number_at(from).filter(|_| gap > 0) else {
            at += word.len();
            continue;
        };
        found.push((at, end, *kind, t[from..end].to_string()));
        // (the further numbers of a list, behind a word for several)
        while let Some((next, stop)) = JOINTS.iter().filter(|_| *several).find_map(|j| t[end..].strip_prefix(j).and_then(|_| number_at(end + j.len()).map(|stop| (end + j.len(), stop)))) {
            found.push((next, stop, *kind, t[next..stop].to_string()));
            end = stop;
        }
        at = end;
    }
    found
}

#[cfg(test)]
mod problem_tests {
    use super::*;

    fn run(t: &str) -> String {
        let target: HashMap<String, String> =
            ["6.8", "6.9", "6.10", "B.2"].iter().map(|n| (n.to_string(), format!("p.md#problem-{n}"))).collect();
        let mut out = Vec::new();
        link_problem_refs(t, &target, &mut out);
        crate::emit::render_inlines(&out)
    }

    #[test]
    fn a_line_of_a_problem_taken_for_a_heading_is_a_paragraph_of_it() {
        let blk = |block: Block| crate::Blk { block, page: 0, centered: false, goes_on: false, hangs: false, indent: None };
        let heading = |level: usize, t: &str| blk(Block::Heading { level, size: 10.0, id: String::new(), text: vec![Inline::Text(t.into())] });
        let problem = |n: &str| blk(Block::Para(vec![Inline::Strong(format!("{n} Name")), Inline::Text(" Text.".into())]));
        let mut chapters = vec![Chapter {
            slug: "11-m".into(),
            blocks: vec![heading(2, "Problems"), problem("11.1"), heading(4, "What is the moment?"), problem("11.2"), problem("11.3"), heading(2, "Notes"), heading(4, "A real one")],
            ..Default::default()
        }];
        link_problems(&mut chapters);
        let b = &chapters[0].blocks;
        assert!(matches!(&b[2].block, Block::Para(t) if plain(t) == "What is the moment?"));
        // (the problems after it are problems: each has its anchor)
        let anchored = b.iter().filter(|x| matches!(&x.block, Block::Para(t) if matches!(t.first(), Some(Inline::Anchor(id)) if id.starts_with("problem-")))).count();
        assert_eq!(anchored, 3);
        // (a heading after the problems' section has ended stays one)
        assert!(matches!(&b[6].block, Block::Heading { .. }));
    }

    #[test]
    fn links_problem_numbers() {
        assert_eq!(run("see Problem 6.8."), "see [Problem 6.8](p.md#problem-6.8).");
        assert_eq!(
            run("Problems 6.8, 6.9 and 6.10 show"),
            "[Problems 6.8](p.md#problem-6.8), [6.9](p.md#problem-6.9) and [6.10](p.md#problem-6.10) show"
        );
        assert_eq!(run("in Problem 6.8a"), "in [Problem 6.8a](p.md#problem-6.8)");
        assert_eq!(run("Problem B.2"), "[Problem B.2](p.md#problem-B.2)");
        // not a problem we have, not a number, not a reference
        assert_eq!(run("Problem 7.1 and (6.8)"), "Problem 7.1 and (6.8)");
        assert_eq!(run("a Problematic 6.8"), "a Problematic 6.8");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn equations_linked_in_table_cells() {
        let blk = |block: Block| crate::Blk { block, page: 0, centered: false, goes_on: false, hangs: false, indent: None };
        let cell = |t: &str| crate::Cell { text: vec![Inline::Text(t.into())], align: crate::Align::Left, heading: 0, span: 1 };
        let mut chapters = vec![Chapter {
            slug: "02-dynamics".into(),
            blocks: vec![
                blk(Block::Equation { latex: "x".into(), tag: Some("2.5".into()), source: None, place: None }),
                blk(Block::Table { rows: vec![vec![cell("State ket"), cell("Moving: (2.5), (2.6)")]], widths: Vec::new(), key: "k".into(), title: Vec::new(), note: Vec::new() }),
            ],
            ..Default::default()
        }];
        link_equations(&mut chapters);
        let Block::Table { rows, .. } = &chapters[0].blocks[1].block else { panic!() };
        // (2.5) is an equation of the book, (2.6) is not
        assert_eq!(rows[0][1].text, vec![Inline::Text("Moving: (".into()), Inline::Link { text: "2.5".into(), href: "02-dynamics.md#eq-2.5".into() }, Inline::Text("), (2.6)".into())]);
        assert_eq!(rows[0][0].text, vec![Inline::Text("State ket".into())]);
    }

    use super::*;

    #[test]
    fn an_article_links_its_citations_and_sections() {
        let para = |t: &str| crate::Blk { block: Block::Para(vec![Inline::Text(t.into())]), page: 0, centered: false, goes_on: false, hangs: false, indent: None };
        let mut chapters = vec![
            Chapter { title: "I. INTRODUCTION".into(), slug: "01-introduction".into(), blocks: vec![para("As shown in [1, 2] and [3–4], see Section II; x[5] is an entry, [sic] a word.")], ..Default::default() },
            Chapter { title: "II. METHOD".into(), slug: "02-method".into(), ..Default::default() },
            Chapter { title: "References".into(), slug: "03-references".into(), blocks: (1..=4).map(|n| para(&format!("[{n}] A. Author. Title."))).collect(), ..Default::default() },
        ];
        link_article(&mut chapters);
        let Block::Para(inl) = &chapters[0].blocks[0].block else { panic!() };
        let links: Vec<(&str, &str)> = inl.iter().filter_map(|x| if let Inline::Link { text, href } = x { Some((text.as_str(), href.as_str())) } else { None }).collect();
        assert_eq!(links, [("1", "03-references.md#ref-1"), ("2", "03-references.md#ref-2"), ("3", "03-references.md#ref-3"), ("4", "03-references.md#ref-4"), ("Section II", "02-method.md")]);
        // (nothing is lost: what is no citation stays as it was)
        assert_eq!(plain(inl), "As shown in [1, 2] and [3–4], see Section II; x[5] is an entry, [sic] a word.");
        let Block::Para(entry) = &chapters[2].blocks[1].block else { panic!() };
        assert_eq!(entry[0], Inline::Anchor("ref-2".into()));
    }

    #[test]
    fn citations_by_year_link_to_the_bibliography() {
        let para = |inl: Vec<Inline>| crate::Blk { block: Block::Para(inl), page: 0, centered: false, goes_on: false, hangs: false, indent: None };
        let t = |t: &str| Inline::Text(t.into());
        let own = |text: &str| Inline::Link { text: text.into(), href: "02-b.md#s-7-1".into() };
        let entries = [
            "Arfken, G. B., H. J. Weber, and F. E. Harris (2013) Mathematical Methods, 7th ed.",
            "Biedenharn, L. C., and H. Van Dam (editors) (1965) Quantum Theory.",
            "Fetter, A. L., and J. D. Walecka (2003) Quantum Theory of Systems.",
            "Gottfried, K. (1966) Quantum Mechanics, vol. I.",
            "Jackson, J. D. (1975) Classical Electrodynamics, 2nd ed.",
            "Jackson, J. D. (1998) Classical Electrodynamics, 3rd ed.",
            "Sargent III, M., M. O. Scully, and W. E. Lamb, Jr. (1974) Laser Physics.",
            "Taylor, J. R. (2005) Classical Mechanics.",
            "Van der Waerden, B. L. (editor) (1967) Sources.",
        ];
        let text = vec![
            para(vec![t("See Fetter and John Dirk Walecka (2003), Arfken, Weber, and Harris (2013) or Arfken et al. (2013); Sargent, et al. (1974) and van der Waerden (1967).")]),
            para(vec![t("In brackets (Gottfried, "), t("1966"), Inline::PageLink(757), t(") and (Jackson 1975, Problem 3); not Gottfried, 1966 without them.")]),
            para(vec![t("Another year, Jackson (1962); other authors, French and Taylor (2005); a journal, "), Inline::Emph("Phys. Rev.".into()), t(" (1975) 77; no entry, Rabi (1944).")]),
            para(vec![t("By P. A. M. "), Inline::Target { id: "ix-1".into(), text: "Jackson".into(), emph: false }, t(" (1998) and Biedenharn and Van Dam (1965).")]),
            para(vec![own("Section 7.1"), t(" of Taylor (2005); Gottfried (1966),"), Inline::PageLink(758), t(" "), own("Sections 7.1"), t(" and "), own("7.2"), t("; "), own("Section 7.1"), t(" above and Gottfried (1966).")]),
        ];
        let mut chapters = vec![
            Chapter { title: "1 Text".into(), slug: "01-text".into(), blocks: text, ..Default::default() },
            Chapter { title: "Bibliography".into(), slug: "02-bibliography".into(), blocks: std::iter::once("The following list includes textbooks (and more).").chain(entries).map(|e| para(vec![t(e)])).collect(), ..Default::default() },
        ];
        let before: Vec<String> = chapters[0].blocks.iter().map(|b| if let Block::Para(inl) = &b.block { plain(inl) } else { String::new() }).collect();
        link_bibliography(&mut chapters);
        let links = |k: usize| -> Vec<(String, String)> {
            let Block::Para(inl) = &chapters[0].blocks[k].block else { panic!() };
            // (nothing is lost)
            assert_eq!(plain(inl), before[k]);
            inl.iter().filter_map(|x| if let Inline::Link { text, href } = x { Some((text.clone(), href.replace("02-bibliography.md#ref-", "#"))) } else { None }).collect()
        };
        let l = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(
            links(0),
            [
                l("Fetter and John Dirk Walecka (2003)", "#fetter-walecka-2003"),
                l("Arfken, Weber, and Harris (2013)", "#arfken-weber-harris-2013"),
                l("Arfken et al. (2013)", "#arfken-weber-harris-2013"),
                l("Sargent, et al. (1974)", "#sargent-scully-lamb-1974"),
                l("van der Waerden (1967)", "#van-der-waerden-1967"),
            ]
        );
        assert_eq!(links(1), [l("Gottfried, 1966", "#gottfried-1966"), l("Jackson 1975", "#jackson-1975")]);
        assert_eq!(links(2), []);
        assert_eq!(links(3), [l("Jackson (1998)", "#jackson-1998"), l("Biedenharn and Van Dam (1965)", "#biedenharn-van-dam-1965")]);
        // the index's link lands in front of the citation it was in
        let Block::Para(inl) = &chapters[0].blocks[3].block else { panic!() };
        assert_eq!(inl[1], Inline::Anchor("ix-1".into()));
        // a part of the cited work is no link to the book's own
        assert_eq!(links(4), [l("Taylor (2005)", "#taylor-2005"), l("Gottfried (1966)", "#gottfried-1966"), l("Section 7.1", "02-b.md#s-7-1"), l("Gottfried (1966)", "#gottfried-1966")]);
        let Block::Para(entry) = &chapters[1].blocks[3].block else { panic!() };
        assert_eq!(entry[0], Inline::Anchor("ref-fetter-walecka-2003".into()));
        let Block::Para(intro) = &chapters[1].blocks[0].block else { panic!() };
        assert_eq!(intro.len(), 1);
    }

    #[test]
    fn statements_by_their_type() {
        let (b, i, t) = (|t: &str| Inline::Strong(t.into()), |t: &str| Inline::Emph(t.into()), |t: &str| Inline::Text(t.into()));
        let m = |t: &str| Inline::Math(t.into());
        // a bold name over italics (double blanks of a justified line)
        assert_eq!(statement(&[b("Theorem  2"), t(" "), i("Suppose that"), t(" "), m("A"), t(" "), i("and"), t(" "), m("B"), t(" "), i("are compatible.")]), Some("Theorem 2".into()));
        // … at the top of a page, with a term in bold and a reference in it
        assert_eq!(statement(&[Inline::Anchor("p37".into()), b("Lemma 1"), t(" "), i("The"), t(" "), b("Schwarz"), t(" "), i("inequality of"), t(" (1.160) "), i("holds for any two kets")]), Some("Lemma 1".into()));
        // the theorem's own name in brackets, and a bold full stop
        assert_eq!(statement(&[b("Theorem 1"), t(" (Spectral Theorem)"), b("."), t(" "), i("If"), t(" "), m("A"), t(" "), i("is Hermitian")]), Some("Theorem 1".into()));
        assert_eq!(statement(&[b("The Wigner–Eckart Theorem"), t(" "), i("The matrix elements")]), Some("The Wigner–Eckart Theorem".into()));
        // an italic name over bold
        assert_eq!(statement(&[i("Rule 1."), t(" "), b("Never divide by the operator")]), Some("Rule 1".into()));
        // an indexed word in italics counts as italics
        assert_eq!(statement(&[b("Definition 1"), t(" "), Inline::Target { id: "ix-1".into(), text: "Parity".into(), emph: true }]), Some("Definition 1".into()));
        // prose under a bold or italic name, a proof, an example: no
        // statement (a heading over ordinary text, see `run_in_head`)
        assert_eq!(statement(&[b("Proof"), t(" The proof of this theorem is simple.")]), None);
        assert_eq!(statement(&[i("Problem 3:"), t(" Given a potential, find the levels.")]), None);
        // prose with a word in italics
        assert_eq!(statement(&[b("Example 1"), t(" A filter for the "), i("up"), t(" state of the atoms in the beam")]), None);
        // no name: a number, a sentence in italics that goes on, too many words
        assert_eq!(statement(&[b("1.5"), t(" "), i("Show that the operator is Hermitian")]), None);
        assert_eq!(statement(&[i("is said to be"), t(" "), b("antiunitary")]), None);
        assert_eq!(statement(&[b("This is a whole sentence in bold"), t(" "), i("and one in italics")]), None);
        assert_eq!(statement(&[b("Fig. 1.2"), t(" "), i("The beam in the field")]), None);
        // what `blocks` saw by the typeface
        assert_eq!(statement(&[Inline::Label("Theorem 3.".into()), b("Theorem 3."), t(" Given two sets")]), Some("Theorem 3".into()));
        assert_eq!(statement(&[Inline::Label("see".into()), t("see the remark above")]), None);
    }

    #[test]
    fn headings_over_ordinary_text() {
        let (b, i, t) = (|t: &str| Inline::Strong(t.into()), |t: &str| Inline::Emph(t.into()), |t: &str| Inline::Text(t.into()));
        let head = |inl: &[Inline]| run_in_head(inl).map(|(name, _, how)| (name, how));
        let (above, line, run) = (Stands::Above, Stands::OwnLine, Stands::RunIn);
        // bold or italic words: a sign behind them, a number, a new sentence
        assert_eq!(head(&[i("Proof."), t(" Define the operator")]), Some(("Proof".into(), run)));
        assert_eq!(head(&[b("Answer"), t(": the levels are equally spaced")]), Some(("Answer".into(), run)));
        assert_eq!(head(&[b("Example 1"), t(" A filter for the atoms")]), Some(("Example 1".into(), run)));
        assert_eq!(head(&[i("Case"), t(" 1. The Hamiltonian is independent of time")]), Some(("Case 1".into(), run)));
        assert_eq!(head(&[i("Option A:"), t(" Start with the state")]), Some(("Option A".into(), run)));
        assert_eq!(head(&[b("The Projection Theorem"), t(" This theorem says")]), Some(("The Projection Theorem".into(), run)));
        assert_eq!(head(&[i("Case 1"), t(" Then"), Inline::Math("x = 0".into())]), Some(("Case 1".into(), run)));
        // … on a line or in a paragraph of their own
        assert_eq!(head(&[b("Answer"), Inline::Break, t("The levels are equally spaced")]), Some(("Answer".into(), line)));
        assert_eq!(head(&[i("Approach"), t(" 1:")]), Some(("Approach 1".into(), above)));
        assert_eq!(head(&[b("Readings")]), Some(("Readings".into(), above)));
        // a long title is called by the counted name it begins with
        assert_eq!(head(&[b("Question 1: Some Identities (10 points)"), Inline::Break, t("Show that the trace vanishes")]), Some(("Question 1".into(), line)));
        // the number of an exercise
        assert_eq!(head(&[b("IV.3.2"), t(" Show that the two are equal")]), Some(("IV.3.2".into(), run)));
        assert_eq!(head(&[b("1.5"), t(" Show that the two are equal")]), None);
        // a sentence that begins in bold or italics; a sum; a journal
        assert_eq!(head(&[b("Water waves"), t(" are the example")]), None);
        assert_eq!(head(&[b("Operators are associative"), t(". This means")]), None);
        assert_eq!(head(&[i("Classically"), t(", the field is")]), None);
        assert_eq!(head(&[b("Total"), t(" 2")]), None);
        assert_eq!(head(&[i("Phys. Rev."), t(" "), b("80"), t(" (1950) 440")]), None);
        // plain words set off by a sign
        assert_eq!(head(&[t("Note: the operators are Hermitian")]), Some(("Note".into(), run)));
        assert_eq!(head(&[t("A word on notation: we write the trace as tr")]), Some(("A word on notation".into(), run)));
        assert_eq!(head(&[t("Same equation — with the sign changed")]), Some(("Same equation".into(), run)));
        assert_eq!(head(&[t("Remarks:")]), Some(("Remarks".into(), above)));
        // … or part of a sentence
        assert_eq!(head(&[t("We may logically ask: what is the spin?")]), None);
        assert_eq!(head(&[t("The cesium example says: the clock is exact")]), None);
        assert_eq!(head(&[t("To summarize: nothing changes")]), None);
        assert_eq!(head(&[t("In the United Kingdom: Princeton University Press")]), None);
        assert_eq!(head(&[t("Few problems in quantum mechanics — with either sign — are solved")]), None);
        assert_eq!(head(&[t("Stern–Gerlach experiments show the spin")]), None);
        assert_eq!(head(&[t("DOI: 10.1017 and more")]), None);
        assert_eq!(head(&[t("at 10:30 the lecture begins")]), None);
    }

    #[test]
    fn a_proof_is_called_by_what_it_proves() {
        let para = |inl: Vec<Inline>| crate::Blk { block: Block::Para(inl), page: 0, centered: false, goes_on: false, hangs: false, indent: None };
        let theorem = |n: u32| para(vec![Inline::Strong(format!("Theorem {n}")), Inline::Text(" ".into()), Inline::Emph("The eigenvalues are real.".into())]);
        let proof = || para(vec![Inline::Strong("Proof".into()), Inline::Text(" The proof is simple.".into())]);
        let exercise = |n: &str, t: &str| para(vec![Inline::Strong(n.into()), Inline::Text(format!(" {t}"))]);
        let heading = || crate::Blk { block: Block::Heading { level: 1, size: 0.0, id: "s-next".into(), text: vec![Inline::Text("Next".into())] }, page: 0, centered: false, goes_on: false, hangs: false, indent: None };
        let mut chapters = vec![Chapter {
            slug: "01-a".into(),
            blocks: vec![theorem(1), proof(), proof(), theorem(2), heading(), proof(), exercise("I.2.1", "Show it; then do exercises I.2.2 and I.2.3, not exercise I.9.9."), exercise("I.2.2", "Go on."), exercise("I.2.3", "End.")],
            ..Default::default()
        }];
        link_statements(&mut chapters);
        let ids: Vec<String> = chapters[0].blocks.iter().filter_map(|b| if let Block::Para(inl) = &b.block { inl.iter().find_map(|x| if let Inline::Anchor(id) = x { Some(id.clone()) } else { None }) } else { None }).collect();
        // (one proof to a theorem; none across a section's heading)
        assert_eq!(ids, ["theorem-1", "theorem-1-proof", "proof-1", "theorem-2", "proof-2", "i-2-1", "i-2-2", "i-2-3"]);
        let Block::Para(inl) = &chapters[0].blocks[6].block else { panic!() };
        assert_eq!(render_inlines(inl), "<a id=\"i-2-1\"></a>**I.2.1** Show it; then do [exercises I.2.2](01-a.md#i-2-2) and [I.2.3](01-a.md#i-2-3), not exercise I.9.9.");
    }

    #[test]
    fn references_to_statements() {
        let words: HashSet<String> = ["Theorem", "Lemma"].iter().map(|w| w.to_string()).collect();
        let found = |t: &str| statement_refs(t, &words, &HashSet::new()).into_iter().map(|(a, b, n)| format!("{}={n}", &t[a..b])).collect::<Vec<_>>().join("|");
        assert_eq!(found("see Lemma 3 of Section 1.4, and Theorem 7."), "Lemma 3=lemma 3|Theorem 7=theorem 7");
        assert_eq!(found("the theorem 2 times; Theorems 1; a Lemma; Lemma3; Definition 1"), "");
        let para = |inl: Vec<Inline>| crate::Blk { block: Block::Para(inl), page: 0, centered: false, goes_on: false, hangs: false, indent: None };
        let theorem = |n: u32| para(vec![Inline::Strong(format!("Theorem {n}")), Inline::Text(" ".into()), Inline::Emph("The eigenvalues are real.".into())]);
        let text = |t: &str| para(vec![Inline::Text(t.into())]);
        let mut chapters = vec![
            Chapter { slug: "01-a".into(), blocks: vec![theorem(1), theorem(2), text("By Theorem 1 and Theorem 2; Theorem 3 comes later.")], ..Default::default() },
            Chapter { slug: "02-b".into(), blocks: vec![theorem(1), theorem(3), text("By Theorem 1, Theorem 2 and Theorem 4.")], ..Default::default() },
            Chapter { slug: "03-c".into(), blocks: vec![text("Theorem 1 is two theorems; Theorem 3 is one.")], ..Default::default() },
        ];
        link_statements(&mut chapters);
        let shown = |c: usize, b: usize| match &chapters[c].blocks[b].block {
            Block::Para(inl) => render_inlines(inl),
            _ => String::new(),
        };
        assert_eq!(shown(0, 1), "<a id=\"theorem-2\"></a>**Theorem 2** _The eigenvalues are real._");
        // the one of the same chapter, or the only one of the book
        assert_eq!(shown(0, 2), "By [Theorem 1](01-a.md#theorem-1) and [Theorem 2](01-a.md#theorem-2); [Theorem 3](02-b.md#theorem-3) comes later.");
        assert_eq!(shown(1, 2), "By [Theorem 1](02-b.md#theorem-1), [Theorem 2](01-a.md#theorem-2) and Theorem 4.");
        assert_eq!(shown(2, 0), "Theorem 1 is two theorems; [Theorem 3](02-b.md#theorem-3) is one.");
    }

    #[test]
    fn captions_and_reference_lists() {
        // (an article's: a whole number and a full stop)
        assert_eq!(caption(&[Inline::Text("Figure 2. A spacetime diagram".into())]), Some(("figure", "2".into())));
        assert_eq!(caption(&[Inline::Text("Figure 2. shows the levels".into())]), None);
        assert_eq!(caption(&[Inline::Strong("Fig. 1.1".into()), Inline::Text(" The apparatus".into())]), Some(("figure", "1.1".into())));
        assert_eq!(caption(&[Inline::Anchor("p9".into()), Inline::Strong("Figure 4.1".into())]), Some(("figure", "4.1".into())));
        assert_eq!(caption(&[Inline::Strong("Table 2.1".into())]), Some(("table", "2.1".into())));
        // prose, not a caption
        assert_eq!(caption(&[Inline::Text("Figure 4.1 shows the levels".into())]), None);
        assert_eq!(caption(&[Inline::Text("Figure 4.1: The levels".into())]), Some(("figure", "4.1".into())));
        assert_eq!(caption(&[Inline::Text("Table B.2: Constants".into())]), Some(("table", "B.2".into())));
        // the word in capitals, bold or not: a caption (a number follows it)
        assert_eq!(caption(&[Inline::Text("FIGURE 1.1 In Newtonian spacetime there is".into())]), Some(("figure", "1.1".into())));
        assert_eq!(caption(&[Inline::Strong("FIGURE 1.7".into()), Inline::Text(" A Lorentz transformation".into())]), Some(("figure", "1.7".into())));
        assert_eq!(caption(&[Inline::Text("TABLE 3 Units of the fields".into())]), Some(("table", "3".into())));
        assert_eq!(caption(&[Inline::Text("FIGURE B.2 The exponential map".into())]), Some(("figure", "B.2".into())));
        assert_eq!(caption(&[Inline::Text("FIGURE SKATING is a sport".into())]), None);
        assert_eq!(caption(&[Inline::Text("TABLE OF CONTENTS".into())]), None);
        assert!(starts_like_caption("FIGURE 2.21 The line element"));
        assert!(starts_like_caption("Fig. 3.12 Energy levels"));
        assert!(starts_like_caption("Table 2.1 Solutions"));
        assert!(!starts_like_caption("Figures of merit"));
        assert!(!starts_like_caption("Table of Contents"));
        assert_eq!(list_member(" and 1.3"), Some((" and ", "1.3")));
        assert_eq!(list_member(", 1.3b"), Some((", ", "1.3b")));
        assert_eq!(list_member(" shows that 1.3"), None);
    }

    #[test]
    fn figures_and_tables_named_in_the_text_are_links_to_their_captions() {
        let para = |t: &str| crate::Blk { block: Block::Para(vec![Inline::Text(t.into())]), page: 0, centered: false, goes_on: false, hangs: false, indent: None };
        let chapter = |slug: &str, texts: &[&str]| Chapter { title: slug.into(), slug: slug.into(), blocks: texts.iter().map(|t| para(t)).collect(), ..Default::default() };
        let shown = |chapters: &[Chapter], c: usize, b: usize| match &chapters[c].blocks[b].block {
            Block::Para(inl) => render_inlines(inl),
            _ => String::new(),
        };
        let mut chapters = vec![
            chapter("01-a", &["Figure 1.7: The experiment of Davisson and Germer, see Table 1.1.", "Table 1.1: Series of hydrogen.", "As Figure 1.7 shows (see also Fig. 1.7b and Table 1.1), nothing in Figure 9.9 or Configure 1.7.", "Figure 1. A sketch.", "See Figure 1 here."]),
            chapter("02-b", &["Figure 2.1: One.", "Figure 2.2: Two.", "Figure 2.4: Four.", "Compare Figures 2.1, 2.2 and 2.4 with Figure 1.7, and Tables 1.1–1.3.", "Figure 1. Another sketch.", "See Figure 1 there. In Figure 2.1, 2.2 is a number."]),
        ];
        link_cross_refs(&mut chapters);
        // a caption has its anchor and is no reference to itself; what it names besides is one
        assert_eq!(shown(&chapters, 0, 0), "<a id=\"fig-1.7\"></a>Figure 1.7: The experiment of Davisson and Germer, see [Table 1.1](01-a.md#table-1.1).");
        assert_eq!(shown(&chapters, 0, 2), "As [Figure 1.7](01-a.md#fig-1.7) shows (see also [Fig. 1.7b](01-a.md#fig-1.7) and [Table 1.1](01-a.md#table-1.1)), nothing in Figure 9.9 or Configure 1.7.");
        // the numbers of a list, each its own link; one the book has not is none
        assert_eq!(shown(&chapters, 1, 3), "Compare [Figures 2.1](02-b.md#fig-2.1), [2.2](02-b.md#fig-2.2) and [2.4](02-b.md#fig-2.4) with [Figure 1.7](01-a.md#fig-1.7), and [Tables 1.1](01-a.md#table-1.1)–1.3.");
        // a number the book has twice: the caption of the same chapter, if it has the anchor
        assert_eq!(shown(&chapters, 0, 4), "See [Figure 1](01-a.md#fig-1) here.");
        assert_eq!(shown(&chapters, 1, 5), "See Figure 1 there. In [Figure 2.1](02-b.md#fig-2.1), 2.2 is a number.");
        // (… whose second caption, without an anchor, is no reference to the first)
        assert_eq!(shown(&chapters, 1, 4), "Figure 1. Another sketch.");
        assert_eq!(caption_refs("see Figs. 4.1 and 4.2, or Table B.2.").iter().map(|r| (r.2, r.3.as_str())).collect::<Vec<_>>(), [("figure", "4.1"), ("figure", "4.2"), ("table", "B.2")]);
        assert!(caption_refs("Figures of merit, Table of contents, a Table for two").is_empty());
        // (in small letters within a sentence; no part of another word)
        assert_eq!(caption_refs("as shown in figure III.7.3 and tables 2.1 and 2.2; a vegetable 3.1").iter().map(|r| (r.2, r.3.as_str())).collect::<Vec<_>>(), [("figure", "III.7.3"), ("table", "2.1"), ("table", "2.2")]);
    }

    #[test]
    fn index_terms_found_in_text() {
        let c = term_candidates("Lamb, Willis E.", None);
        assert_eq!(c, vec!["lamb willis e", "willis e lamb", "lamb"]);
        let c = term_candidates("and Lamb shift", Some("level shift"));
        assert_eq!(c[0], "and lamb shift");
        assert_eq!(c[1], "lamb shift");
        let t = "the first approximation to the Lamb-shift; the 2s state";
        assert_eq!(find_term(t, "lamb shift"), Some((31, 10)));
        // whole words only
        assert_eq!(find_term("a lambda term", "lamb"), None);
        // word endings
        assert_eq!(find_term("anticommuting fields", "anticommute"), None);
        assert_eq!(find_stem("anticommuting fields", "anticommute"), Some((0, 13)));
    }
}

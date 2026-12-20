//! Footnotes and references.
//!
//! * **Footnote markers** are small raised numbers glued to a word (found in
//!   `blocks.rs` as [`Inline::Sup`]).
//! * **End notes**: a "Notes" chapter whose entries start with the same
//!   raised numbers. Notes are numbered 1, 2, 3 ... through the book, so we
//!   walk the text in reading order and match marker *n* to the next
//!   expected note (looking a few notes ahead, so one missed marker does not
//!   stop everything after it). Each note moves to the end of the chapter
//!   that cites it.
//! * **Page footnotes**: notes printed at the bottom of a page match
//!   markers on the same page.
//! * **References**: a "References"/"Bibliography" chapter of `[n] ...`
//!   entries; every `[n]` in the text links to its entry, which is listed at
//!   the end of each chapter that cites it.
//!
//! Every link goes both ways: marker -> note and note -> marker (↩).

use crate::{key, plain, Blk, Block, Book, Chapter, Inline, Note};
use std::collections::HashMap;

/// Split "[12] rest" into (12, rest).
fn bracket_number(t: &str) -> Option<(u32, &str)> {
    let r = t.trim_start().strip_prefix('[')?;
    let (num, rest) = r.split_once(']')?;
    if num.is_empty() || num.len() > 3 || !num.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((num.parse().ok()?, rest))
}

/// Note entries of a Notes chapter: a paragraph starting with a raised
/// number starts an entry; following paragraphs and equations belong to it.
fn parse_notes(blocks: Vec<Block>) -> Vec<Note> {
    let mut notes: Vec<Note> = Vec::new();
    for b in blocks {
        match b {
            Block::Para(mut inl) => {
                let start = match inl.first() {
                    Some(Inline::Sup(s)) if s.bytes().all(|c| c.is_ascii_digit()) => Some(s.clone()),
                    _ => None,
                };
                if let Some(label) = start {
                    inl.remove(0);
                    if let Some(Inline::Text(t)) = inl.first_mut() {
                        *t = t.trim_start().to_string();
                    }
                    notes.push(Note { label, blocks: vec![Block::Para(inl)], ..Default::default() });
                } else if let Some(n) = notes.last_mut() {
                    n.blocks.push(Block::Para(inl));
                }
            }
            Block::Equation { .. } => {
                if let Some(n) = notes.last_mut() {
                    n.blocks.push(b);
                }
            }
            _ => {}
        }
    }
    notes
}

/// The works of a list of references by their numbers, and such lists
/// under the headings a divided list sets them under.
type Works = Vec<(u32, Vec<Block>)>;
type Groups = Vec<(String, Works)>;

/// Reference entries "[n] text" with continuation paragraphs, in the
/// groups the chapter sets them in: a heading within the chapter ("Chapter
/// 3", over the works that chapter cites) begins a group, named by it.
fn parse_refs(blocks: Vec<Block>) -> Groups {
    let mut groups: Groups = vec![(String::new(), Vec::new())];
    for b in blocks {
        let refs = &mut groups.last_mut().unwrap().1;
        match b {
            Block::Heading { text, .. } => groups.push((plain(&text).trim().to_string(), Vec::new())),
            Block::Para(mut inl) => {
                let hit = match inl.first() {
                    Some(Inline::Text(t)) => bracket_number(t).map(|(n, rest)| (n, rest.trim_start().to_string())),
                    _ => None,
                };
                if let Some((n, rest)) = hit {
                    inl[0] = Inline::Text(rest);
                    refs.push((n, vec![Block::Para(inl)]));
                } else if let Some(r) = refs.last_mut() {
                    r.1.push(Block::Para(inl));
                }
            }
            Block::Equation { .. } => {
                if let Some(r) = refs.last_mut() {
                    r.1.push(b);
                }
            }
            _ => {}
        }
    }
    groups.retain(|g| !g.1.is_empty());
    groups
}

/// The numbers of a citation of several works, "[6, 7]" or "[11–14, 20]",
/// and what follows it: each number or span of numbers with the piece of
/// text before it (the bracket, a comma) — (before, first, last).
#[allow(clippy::type_complexity)]
fn bracket_numbers(t: &str) -> Option<(Vec<(String, u32, Option<u32>)>, &str)> {
    let r = t.strip_prefix('[')?;
    let (inside, rest) = r.split_once(']')?;
    if inside.len() > 60 || !inside.contains([',', '–', '-']) {
        return None;
    }
    let mut out: Vec<(String, u32, Option<u32>)> = Vec::new();
    for (k, part) in inside.split(',').enumerate() {
        let lead = part.len() - part.trim_start().len();
        let before = format!("{}{}", if k == 0 { "" } else { "," }, &part[..lead]);
        let part = part.trim();
        let number = |w: &str| (!w.is_empty() && w.len() <= 3 && w.bytes().all(|b| b.is_ascii_digit())).then(|| w.parse::<u32>().ok()).flatten();
        match part.split_once(['–', '-']) {
            Some((a, b)) => {
                let (a, b) = (number(a.trim())?, number(b.trim())?);
                if b <= a || b - a > 30 {
                    return None;
                }
                out.push((before, a, Some(b)));
            }
            None => out.push((before, number(part)?, None)),
        }
    }
    // (in rising order, as a list of citations is)
    let firsts: Vec<u32> = out.iter().map(|x| x.1).collect();
    (firsts.windows(2).all(|w| w[0] < w[1])).then_some((out, rest))
}

/// The chapter a group of a divided list of references is for, by the
/// group's heading: "Chapter 3" is the chapter numbered 3, "Appendix A"
/// the one lettered A; else the chapter of that very title.
fn chapter_of_group(chapters: &[Chapter], heading: &str) -> Option<usize> {
    let words: Vec<&str> = heading.split_whitespace().collect();
    let by_number = match &words[..] {
        [kind, label] if matches!(kind.to_lowercase().as_str(), "chapter" | "appendix" | "lecture" | "part" | "section") => {
            let appendix = kind.eq_ignore_ascii_case("appendix");
            chapters.iter().position(|c| {
                let title: Vec<&str> = c.title.split_whitespace().collect();
                let first = title.first().map(|w| w.trim_end_matches(['.', ':']));
                first == Some(*label) || (title.len() >= 2 && title[0].eq_ignore_ascii_case(kind) && title[1].trim_end_matches(['.', ':']) == *label) || (appendix && title.len() >= 2 && title[0].eq_ignore_ascii_case("appendix") && title[1].trim_end_matches(['.', ':']) == *label)
            })
        }
        _ => None,
    };
    by_number.or_else(|| chapters.iter().position(|c| key(&c.title) == key(heading)))
}

/// Whether a References chapter is a list of "[n] ..." entries, which the
/// text cites by number. A list by author and year ("Fetter, A. L., and
/// J. D. Walecka (2003) ...") has no numbers to hang its entries on: it
/// stays the chapter it is.
fn numbered_list(ch: &Chapter) -> bool {
    let (mut paras, mut numbered) = (0, 0);
    for b in &ch.blocks {
        if let Block::Para(inl) = &b.block {
            paras += 1;
            if matches!(inl.first(), Some(Inline::Text(t)) if bracket_number(t).is_some()) {
                numbered += 1;
            }
        }
    }
    numbered > 0 && numbered * 4 >= paras
}

/// Positions of a longest strictly increasing subsequence of `v`.
fn longest_increasing(v: &[usize]) -> Vec<usize> {
    let n = v.len();
    let mut len = vec![1usize; n];
    let mut prev = vec![usize::MAX; n];
    for i in 0..n {
        for j in 0..i {
            if v[j] < v[i] && len[j] + 1 > len[i] {
                len[i] = len[j] + 1;
                prev[i] = j;
            }
        }
    }
    let Some(mut i) = (0..n).max_by_key(|&i| (len[i], std::cmp::Reverse(i))) else {
        return Vec::new();
    };
    let mut out = vec![i];
    while prev[i] != usize::MAX {
        i = prev[i];
        out.push(i);
    }
    out.reverse();
    out
}

fn blocks_text(blocks: &[Block]) -> String {
    blocks
        .iter()
        .map(|b| match b {
            Block::Para(i) => plain(i),
            Block::Equation { latex, .. } => format!("$${latex}$$"),
            _ => String::new(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Remove the Notes and References chapters, link everything, and return
/// the keys of the removed chapter titles (their TOC entries are dropped).
pub fn attach(chapters: &mut Vec<Chapter>, book: &mut Book, article: bool) -> Vec<String> {
    let pdf = book.pdf_pages.clone();
    let mut removed = Vec::new();
    let mut notes: Vec<Note> = Vec::new();
    let mut groups: Groups = Vec::new();
    // (the PDF pages the list of references stands on)
    let mut ref_pages: std::collections::HashSet<u32> = std::collections::HashSet::new();
    let mut i = 1;
    while i < chapters.len() {
        let k = key(&chapters[i].title);
        let is_notes = matches!(k.as_str(), "notes" | "footnotes" | "endnotes");
        let is_refs = !article && matches!(k.as_str(), "references" | "bibliography") && numbered_list(&chapters[i]);
        if is_notes || is_refs {
            let ch = chapters.remove(i);
            if is_refs {
                ref_pages.extend(ch.blocks.iter().filter_map(|b| pdf.get(b.page).copied()));
            }
            let blocks: Vec<Block> = ch.blocks.into_iter().map(|b| b.block).collect();
            if is_notes {
                notes.extend(parse_notes(blocks));
            } else {
                groups.extend(parse_refs(blocks));
            }
            removed.push(k);
        } else {
            i += 1;
        }
    }

    // ---- footnotes ---------------------------------------------------------
    // A page that holds the end of one chapter and the beginning of the
    // next (the sections of an article): a note at its foot stands with
    // the chapter the page ends in, though its marker may be in a chapter
    // before, on the same page. It goes to the chapter of its marker.
    let marked = |ch: &Chapter, label: &str, page: usize| {
        ch.blocks.iter().any(|b| {
            let (Block::Para(inl) | Block::Heading { text: inl, .. }) = &b.block else { return false };
            let mut at = b.page;
            inl.iter().any(|i| match i {
                Inline::Anchor(a) if crate::page_label(a).is_some() => {
                    at += 1;
                    false
                }
                Inline::Sup(s) => s == label && at == page,
                _ => false,
            })
        })
    };
    for ci in 1..chapters.len() {
        let mut k = 0;
        while k < chapters[ci].blocks.len() {
            let (label, page) = match &chapters[ci].blocks[k] {
                Blk { block: Block::PageNote { label, .. }, page, .. } => (label.clone(), *page),
                _ => {
                    k += 1;
                    continue;
                }
            };
            let home = if marked(&chapters[ci], &label, page) { None } else { (0..ci).rev().take_while(|c| chapters[*c].blocks.last().is_some_and(|b| b.page >= page)).find(|c| marked(&chapters[*c], &label, page)) };
            match home {
                Some(c) => {
                    let note = chapters[ci].blocks.remove(k);
                    chapters[c].blocks.push(note);
                }
                None => k += 1,
            }
        }
    }
    // Page footnotes first: a marker matches a note printed on its own page.
    for (ci, ch) in chapters.iter_mut().enumerate() {
        // (by page, in order, so unmatched notes are listed the same way every run)
        let mut page_notes: std::collections::BTreeMap<usize, Vec<(String, Vec<Inline>, bool)>> = Default::default();
        ch.blocks.retain(|b| match &b.block {
            Block::PageNote { label, text } => {
                page_notes.entry(b.page).or_default().push((label.clone(), text.clone(), false));
                false
            }
            _ => true,
        });
        if page_notes.is_empty() {
            continue;
        }
        let mut count = 0usize;
        // (the page each of the chapter's notes stands on, as they come)
        let mut on_page: Vec<usize> = Vec::new();
        for b in ch.blocks.iter_mut() {
            let page = b.page;
            // (a marker can sit in a section heading too)
            let (Block::Para(inl) | Block::Heading { text: inl, .. }) = &mut b.block else { continue };
            for k in 0..inl.len() {
                let Inline::Sup(s) = &inl[k] else { continue };
                let s = s.clone();
                // the note on the marker's own page, or on the page the
                // marker links to (notes gathered at the end of the chapter)
                let linked = match inl.get(k + 1) {
                    Some(Inline::PageLink(p)) => Some(*p),
                    _ => None,
                };
                let has_note = |p: usize| page_notes.get(&p).is_some_and(|l| l.iter().any(|e| e.0 == s && !e.2));
                let same_page = has_note(page);
                // (a paragraph that crosses to the next pages: the marker
                // may stand after the page turned, which its page marks say)
                let turned = page + inl[..k].iter().filter(|i| matches!(i, Inline::Anchor(a) if crate::page_label(a).is_some())).count();
                let note_page = if same_page {
                    page
                } else if turned != page && has_note(turned) {
                    turned
                } else if let Some(p) = linked {
                    let Some(q) = page_notes.iter().find(|(q, l)| pdf.get(**q) == Some(&p) && l.iter().any(|e| e.0 == s && !e.2)).map(|(q, _)| *q) else { continue };
                    q
                } else {
                    continue;
                };
                let Some(list) = page_notes.get_mut(&note_page) else { continue };
                let x = &mut inl[k];
                if let Some(entry) = list.iter_mut().find(|e| e.0 == s && !e.2) {
                    entry.2 = true;
                    count += 1;
                    let id = format!("fn-{ci}-{count}");
                    let back = format!("fnref-{ci}-{count}");
                    ch.notes.push(Note {
                        id: id.clone(),
                        label: s.clone(),
                        blocks: vec![Block::Para(entry.1.clone())],
                        backrefs: vec![back.clone()],
                        page: Some(note_page),
                    });
                    on_page.push(note_page);
                    *x = Inline::NoteRef { label: s, id: back, href: format!("#{id}") };
                }
            }
        }
        // A note whose marker is not in the text (a scan: the small raised
        // number was not read) stays with the notes of its page, and says
        // that it has no marker.
        let mut lost = 0;
        // (a line at the page's foot that has no number, the publisher's
        // on a chapter's first page: it has no marker to lose, and stands
        // under the notes of its page as it is)
        let mut lines = 0;
        for (page, list) in page_notes {
            for (label, text, used) in list {
                if !used && label.is_empty() {
                    lines += 1;
                    let at = on_page.iter().rposition(|p| *p <= page).map_or(0, |k| k + 1);
                    on_page.insert(at, page);
                    ch.notes.insert(at, Note { id: format!("fn-{ci}-l{lines}"), label, blocks: vec![Block::Para(text)], backrefs: Vec::new(), page: Some(page) });
                    continue;
                }
                if !used {
                    lost += 1;
                    book.warnings.push(format!("page footnote {label} in {} has no marker", ch.title));
                    let mut inl = vec![Inline::Emph("(its marker was not found in the text)".to_string()), Inline::Text(" ".into())];
                    inl.extend(text);
                    let at = on_page.iter().rposition(|p| *p <= page).map_or(0, |k| k + 1);
                    on_page.insert(at, page);
                    ch.notes.insert(at, Note { id: format!("fn-{ci}-x{lost}"), label, blocks: vec![Block::Para(inl)], backrefs: Vec::new(), page: Some(page) });
                }
            }
        }
    }

    // End notes are numbered 1, 2, 3 ... in reading order. Collect every
    // raised number that names a note, then keep the longest run whose
    // numbers increase: that drops look-alikes such as the 16 in "O¹⁶"
    // that would otherwise steal note 16 from its real marker.
    let note_index: HashMap<&str, usize> =
        notes.iter().enumerate().map(|(k, n)| (n.label.as_str(), k)).collect();
    let mut cands: Vec<(usize, usize, usize, usize)> = Vec::new(); // chapter, block, inline, note
    for (ci, ch) in chapters.iter().enumerate() {
        if key(&ch.title) == "index" {
            continue;
        }
        for (bi, b) in ch.blocks.iter().enumerate() {
            let Block::Para(inl) = &b.block else { continue };
            for (ii, x) in inl.iter().enumerate() {
                if let Inline::Sup(s) = x {
                    if let Some(&k) = note_index.get(s.as_str()) {
                        cands.push((ci, bi, ii, k));
                    }
                }
            }
        }
    }
    let keep = longest_increasing(&cands.iter().map(|c| c.3).collect::<Vec<_>>());
    let mut placed = vec![false; notes.len()];
    for &c in &keep {
        let (ci, bi, ii, k) = cands[c];
        let label = notes[k].label.clone();
        let id = format!("fn-{label}");
        let back = format!("fnref-{label}");
        let mut n = notes[k].clone();
        n.id = id.clone();
        n.backrefs = vec![back.clone()];
        chapters[ci].notes.push(n);
        placed[k] = true;
        if let Block::Para(inl) = &mut chapters[ci].blocks[bi].block {
            inl[ii] = Inline::NoteRef { label, id: back, href: format!("#{id}") };
        }
    }
    for (k, n) in notes.iter().enumerate() {
        if !placed[k] {
            book.unplaced.push(format!("Footnote {}: {}", n.label, blocks_text(&n.blocks)));
            book.warnings.push(format!("footnote {} has no marker in the text", n.label));
        }
    }

    // ---- references ----------------------------------------------------------
    // A list divided by the book's chapters ("Chapter 1", "Chapter 2" as
    // headings within it, the numbers beginning at 1 again under each):
    // each chapter cites the works of its own group, and has them all at
    // its end. Else the list is one, and each chapter has at its end the
    // works it cites.
    let restarts = {
        let mut seen = std::collections::HashSet::new();
        groups.iter().flat_map(|g| g.1.iter().map(|r| r.0)).any(|n| !seen.insert(n))
    };
    let divided = restarts && groups.len() >= 2 && groups.iter().filter(|g| chapter_of_group(chapters, &g.0).is_some()).count() * 2 > groups.len();
    // (for each chapter: the works it may cite, and whether all are listed)
    type Cited = Option<(HashMap<u32, Vec<Block>>, bool)>;
    let mut lists: Vec<Cited> = chapters.iter().map(|_| None).collect();
    let mut cited: HashMap<u32, bool> = HashMap::new();
    if divided {
        for (heading, refs) in groups {
            match chapter_of_group(chapters, &heading) {
                Some(ci) => lists[ci] = Some((refs.into_iter().collect(), true)),
                None => {
                    for (n, blocks) in &refs {
                        book.unplaced.push(format!("{heading} [{n}] {}", blocks_text(blocks)));
                    }
                    book.warnings.push(format!("the references under \"{heading}\" belong to no chapter that was found"));
                }
            }
        }
    } else {
        let refs: HashMap<u32, Vec<Block>> = groups.into_iter().flat_map(|g| g.1).collect();
        cited = refs.keys().map(|k| (*k, false)).collect();
        if !refs.is_empty() {
            for (ci, ch) in chapters.iter().enumerate() {
                if key(&ch.title) != "index" {
                    lists[ci] = Some((refs.clone(), false));
                }
            }
        }
    }
    let mut unlisted: HashMap<u32, Vec<Block>> = HashMap::new();
    for (ci, ch) in chapters.iter_mut().enumerate() {
        let Some((refs, all)) = lists[ci].take() else { continue };
        let mut counts: HashMap<u32, usize> = HashMap::new();
        let mut order: Vec<u32> = Vec::new();
        let mut backs: HashMap<u32, Vec<String>> = HashMap::new();
        let mut cite = |inl: &mut Vec<Inline>| {
            // (a number the PDF links to its work is a piece of its own,
            // "[" before and "]" after, each with the page of the list it
            // leads to behind it: the pieces are one text again, and the
            // link to the work takes the place of the PDF's)
            let mut old: Vec<Inline> = Vec::with_capacity(inl.len());
            let mut dropped = false;
            let taken = std::mem::take(inl);
            for (k, x) in taken.iter().enumerate() {
                // (… and a link of the words before the bracket that the PDF
                // lets run on over the "[": "(2.133). These give [" and 5)
                let before_number = matches!(old.last(), Some(Inline::Text(t)) if t.trim_end().ends_with('['))
                    && matches!((taken.get(k + 1), taken.get(k + 2)), (Some(Inline::Text(n)), Some(Inline::PageLink(q))) if ref_pages.contains(q) && n.trim().bytes().all(|b| b.is_ascii_digit()));
                match (x, old.last_mut()) {
                    (Inline::PageLink(p), _) if ref_pages.contains(p) || before_number => dropped = true,
                    (Inline::Text(b), Some(Inline::Text(a))) if dropped => a.push_str(b),
                    _ => {
                        dropped = false;
                        old.push(x.clone());
                    }
                }
            }
            for x in old {
                let Inline::Text(t) = x else {
                    inl.push(x);
                    continue;
                };
                let mut rest: &str = &t;
                let mut buf = String::new();
                while let Some(p) = rest.find('[') {
                    buf.push_str(&rest[..p]);
                    // (a work cited: with the anchor its entry leads back
                    // to, or without one — a work between the two ends of
                    // a span has no number of its own in the text)
                    let mut mark = |n: u32, anchored: bool| {
                        cited.insert(n, true);
                        if !order.contains(&n) {
                            order.push(n);
                        }
                        if !anchored {
                            return String::new();
                        }
                        let k = counts.entry(n).or_insert(0);
                        *k += 1;
                        let id = format!("refback-{n}-{k}");
                        backs.entry(n).or_default().push(id.clone());
                        id
                    };
                    if let Some((n, after)) = bracket_number(&rest[p..]).filter(|(n, _)| refs.contains_key(n)) {
                        if !buf.is_empty() {
                            inl.push(Inline::Text(std::mem::take(&mut buf)));
                        }
                        let id = mark(n, true);
                        inl.push(Inline::Cite { label: n.to_string(), id, href: format!("#ref-{n}") });
                        rest = after;
                    } else if let Some((list, after)) = bracket_numbers(&rest[p..]).filter(|(l, _)| l.iter().all(|(_, a, b)| refs.contains_key(a) && b.is_none_or(|b| refs.contains_key(&b)))) {
                        // (several works in one bracket: each number is the
                        // link to its work, and a span "11–14" cites those
                        // between its ends as well)
                        buf.push('[');
                        for (before, a, b) in list {
                            buf.push_str(&before);
                            inl.push(Inline::Text(std::mem::take(&mut buf)));
                            inl.push(Inline::Anchor(mark(a, true)));
                            inl.push(Inline::Link { text: a.to_string(), href: format!("#ref-{a}") });
                            if let Some(b) = b {
                                for between in a + 1..b {
                                    if refs.contains_key(&between) {
                                        mark(between, false);
                                    }
                                }
                                inl.push(Inline::Text("–".into()));
                                inl.push(Inline::Anchor(mark(b, true)));
                                inl.push(Inline::Link { text: b.to_string(), href: format!("#ref-{b}") });
                            }
                        }
                        buf.push(']');
                        rest = after;
                    } else {
                        buf.push('[');
                        rest = &rest[p + 1..];
                    }
                }
                buf.push_str(rest);
                if !buf.is_empty() {
                    inl.push(Inline::Text(buf));
                }
            }
        };
        for b in ch.blocks.iter_mut() {
            match &mut b.block {
                Block::Para(inl) | Block::Item { text: inl, .. } => cite(inl),
                // (a table's title and its note cite works too: "Table 2.1
                // Key parameters … [5]"; its cells are left as they are)
                Block::Table { title, note, .. } => {
                    cite(title);
                    cite(note);
                }
                _ => {}
            }
        }
        for n in ch.notes.iter_mut() {
            for b in n.blocks.iter_mut() {
                if let Block::Para(inl) = b {
                    cite(inl);
                }
            }
        }
        if all {
            order = refs.keys().copied().collect();
            order.sort();
        }
        for n in order {
            ch.refs.push(Note { id: format!("ref-{n}"), label: format!("[{n}]"), blocks: refs[&n].clone(), backrefs: backs.remove(&n).unwrap_or_default(), page: None });
        }
        if !all {
            unlisted = refs;
        }
    }
    let mut keys: Vec<u32> = cited.iter().filter(|(_, c)| !**c).map(|(k, _)| *k).collect();
    keys.sort();
    for n in keys {
        book.unplaced.push(format!("[{n}] {}", unlisted.get(&n).map(|b| blocks_text(b)).unwrap_or_default()));
        book.warnings.push(format!("reference [{n}] is never cited"));
    }
    removed
}

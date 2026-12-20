//! How wide a reader's lines should be for the book's prose to break where
//! the PDF's lines break: the measure written into book.md as
//! `<!-- pdf2md:measure 31.42em -->`, in ems of the type the reader sets
//! the prose in (see [`crate::book_font`]: STIX Two Text, or CMU Serif for
//! a book in Computer Modern).
//!
//! The paragraphs of the PDF's text (lines of the text's size, without
//! formulas, scripts or links, from the text's left edge to its right) are
//! set again, word by word, in the reader's type at every measure from 15
//! to 60 ems; a reader puts on a line all the words that fit, as a browser
//! does. The measure taken is the one at which the most lines begin and end
//! with the words the PDF's lines begin and end with.
//!
//! A paragraph whose first line the PDF sets in by the book's indent (the
//! one most paragraphs are set in by) is set in by as many ems: the reader
//! is told to indent it (`<!-- pdf2md:indent -->` above it, see `emit`).

use crate::layout::{Doc, Line, Span};

/// The measures tried: from `FIRST` ems in steps of `STEP`.
const FIRST: f32 = 15.0;
const STEP: f32 = 0.02;
const STEPS: usize = 2251;
/// The indents of first lines counted: up to 4 ems in steps of 0.05.
const IN_STEP: f32 = 0.05;
const IN_STEPS: usize = 80;
/// How far a first line's indent may be from the book's for the line to
/// be set in by it (ems).
pub const IN_NEAR: f32 = 0.4;

/// How many lines come out as the PDF has them at each measure tried.
#[derive(Debug, Clone)]
pub struct Tally {
    pub same: Vec<u32>,
    /// the lines set again
    pub lines: u32,
    /// How many paragraphs' first lines are set in by each indent.
    pub indents: Vec<u32>,
}

impl Default for Tally {
    fn default() -> Self {
        Tally { same: vec![0; STEPS], lines: 0, indents: vec![0; IN_STEPS] }
    }
}

impl Tally {
    pub fn add(&mut self, other: &Tally) {
        for (a, b) in self.same.iter_mut().zip(&other.same) {
            *a += b;
        }
        for (a, b) in self.indents.iter_mut().zip(&other.indents) {
            *a += b;
        }
        self.lines += other.lines;
    }

    /// The indent the PDF sets most paragraphs' first lines in by, in ems
    /// of the text's type: the most common of them (with those a step
    /// beside it). None where fewer than ten paragraphs are set in so.
    pub fn indent(&self) -> Option<f32> {
        let near = |k: usize| self.indents[k.saturating_sub(1)..(k + 2).min(IN_STEPS)].iter().sum::<u32>();
        let k = (1..IN_STEPS).max_by_key(|&k| (near(k), self.indents[k]))?;
        if near(k) < 10 {
            return None;
        }
        // (the mean of the three steps, to a hundredth)
        let lo = k.saturating_sub(1);
        let hi = (k + 2).min(IN_STEPS);
        let sum: f32 = (lo..hi).map(|j| j as f32 * IN_STEP * self.indents[j] as f32).sum();
        Some((sum / near(k) as f32 * 100.0).round() / 100.0)
    }

    /// The measure at which the most lines come out as the PDF has them (the
    /// middle of the widest run of such measures), and how many lines of a
    /// hundred do. None without lines enough to tell (40).
    pub fn best(&self) -> Option<(f32, f32)> {
        if self.lines < 40 {
            return None;
        }
        let top = *self.same.iter().max()?;
        if top == 0 {
            return None;
        }
        let mut run = (0, 0);
        let mut k = 0;
        while k < STEPS {
            if self.same[k] == top {
                let start = k;
                while k < STEPS && self.same[k] == top {
                    k += 1;
                }
                if k - start > run.1 - run.0 {
                    run = (start, k);
                }
            } else {
                k += 1;
            }
        }
        let mid = (run.0 + run.1 - 1) as f32 / 2.0;
        Some((FIRST + mid * STEP, 100.0 * top as f32 / self.lines as f32))
    }

    /// The line book.md is given: `<!-- pdf2md:measure 31.42em -->`; empty
    /// where nothing tells.
    pub fn mark(&self) -> String {
        match self.best() {
            Some((em, _)) => format!("{em:.2}em"),
            None => String::new(),
        }
    }
}

/// The reader's type for a kind of type of the book (see [`crate::book_font`]):
/// regular, italic, bold, bold italic. None where the reader has no type of
/// its own for it (handwriting is set in the type of print, but its lines
/// tell nothing).
fn faces(kind: &str) -> Option<[&'static [u16]; 4]> {
    match kind {
        "computer-modern" => Some([&CMU_REGULAR, &CMU_ITALIC, &CMU_BOLD, &CMU_BOLD_ITALIC]),
        "times" | "serif" | "scan" => Some([&STIX_REGULAR, &STIX_ITALIC, &STIX_BOLD, &STIX_BOLD_ITALIC]),
        _ => None,
    }
}

/// The width of a character in ems of the type `face` (bold `b`, italic `i`).
fn width(face: &[&[u16]; 4], c: char, bold: bool, italic: bool) -> f32 {
    let table = face[(bold as usize) * 2 + italic as usize];
    let k = match c {
        ' '..='~' => Some(c as usize - 0x20),
        _ => EXTRA.chars().position(|e| e == c).map(|p| 95 + p),
    };
    // (a character the tables do not have: as wide as an "n")
    k.map_or(table[b'n' as usize - 0x20], |k| table[k]) as f32 / 1000.0
}

/// A word of a paragraph: its width, whether a line of the PDF ends with
/// it, and whether one ends inside it (`split`: broken by a hyphen).
#[derive(Debug, Clone, Copy)]
struct Word {
    width: f32,
    end: bool,
    split: bool,
}

/// What the lines of a document come to at every measure tried, for a book
/// in the type `kind`. Empty where the reader has no type of its own for it.
pub fn tally(doc: &Doc, kind: &str) -> Tally {
    let mut t = Tally::default();
    let paras = paragraphs(doc);
    // (the indents of paragraphs of two lines at least: a line alone that
    // is set in may stand in the middle, or in a list)
    for para in paras.iter().filter(|p| p.lines.len() >= 2 && p.first > 0.0) {
        let k = (para.first / IN_STEP).round() as usize;
        if k < IN_STEPS {
            t.indents[k] += 1;
        }
    }
    let indent = t.indent();
    let Some(face) = faces(kind) else { return t };
    let space = width(&face, ' ', false, false);
    for para in &paras {
        // (a line alone, a title or a line between formulas, fits at any
        // measure wider than itself: it tells nothing)
        if para.lines.len() < 2 {
            continue;
        }
        // (a paragraph set in by the book's indent is set in by the reader)
        let first = indent.filter(|i| para.first > 0.0 && (para.first - i).abs() <= IN_NEAR).unwrap_or(0.0);
        let words = words(&face, para);
        if words.len() < 2 {
            continue;
        }
        // (a line that goes on where it cannot be seen is not counted)
        t.lines += (para.lines.len() - para.cut as usize) as u32;
        for (k, same) in t.same.iter_mut().enumerate() {
            *same += set(&words, space, FIRST + k as f32 * STEP, first);
        }
    }
    t
}

/// How many lines come out as the PDF has them when `words` are set at the
/// measure `measure`: lines that begin where a line of the PDF begins and
/// end where it ends, with no end of the PDF's lines inside them. The
/// first line is set in by `first` ems.
fn set(words: &[Word], space: f32, measure: f32, first: f32) -> u32 {
    let mut same = 0;
    // (does the line being set begin where one of the PDF's does, and
    // has no line of the PDF ended in it yet?)
    let mut begun = true;
    let mut run = first + words[0].width;
    for k in 0..words.len() {
        let last = k + 1 == words.len();
        let breaks = last || run + space + words[k + 1].width > measure;
        begun &= !words[k].split;
        if breaks {
            if begun && words[k].end {
                same += 1;
            }
            begun = words[k].end;
            if !last {
                run = words[k + 1].width;
            }
        } else {
            begun &= !words[k].end;
            run += space + words[k + 1].width;
        }
    }
    same
}

/// A run of lines of a paragraph, one under the other; `first`: how far its
/// first line is set in, in ems (0: at the edge); `cut`: its last line
/// goes on in a line that is not among them (a formula, the next page).
struct Para<'a> {
    lines: Vec<&'a Line>,
    first: f32,
    cut: bool,
}

/// Is a line plain prose of the text's size: no formula, no raised or
/// lowered piece, nothing read from a picture?
fn plain(doc: &Doc, l: &Line) -> bool {
    (l.size - doc.body_size).abs() < 0.5
        && !l.spans.is_empty()
        && l.spans.iter().all(|s| s.tex.is_none() && s.script == crate::layout::Script::Normal && doc.fonts.get(s.font).is_some_and(|f| !f.math) && !s.overline)
}

/// The value most of `xs` come to, to the nearest whole.
fn most(xs: impl Iterator<Item = f32>) -> Option<f32> {
    let mut count: std::collections::HashMap<i32, usize> = std::collections::HashMap::new();
    for x in xs {
        *count.entry(x.round() as i32).or_default() += 1;
    }
    // (in a tie, the larger)
    count.into_iter().max_by_key(|&(x, n)| (n, x)).map(|(x, _)| x as f32)
}

/// The runs of prose lines of each page (and column), with where each
/// paragraph begins and ends.
fn paragraphs(doc: &Doc) -> Vec<Para<'_>> {
    let size = doc.body_size;
    let mut out = Vec::new();
    for page in &doc.pages {
        for col in 0..=2u8 {
            let mut lines: Vec<&Line> = page.lines.iter().filter(|l| l.col == col && (l.size - size).abs() < 0.5).collect();
            if lines.len() < 4 {
                continue;
            }
            lines.sort_by(|a, b| a.top.total_cmp(&b.top));
            // (the text's edges and its leading, by most of its lines)
            let (Some(left), Some(right)) = (most(lines.iter().map(|l| l.left)), most(lines.iter().map(|l| l.right))) else { continue };
            let Some(lead) = most(lines.windows(2).map(|w| w[1].top - w[0].top).filter(|d| *d > 0.5 * size)) else { continue };
            if right - left < 10.0 * size {
                continue;
            }
            let tol = 0.3 * size;
            let at_left = |l: &Line| (l.left - left).abs() <= tol;
            let set_in = |l: &Line| l.left > left + 0.5 * size && l.left < left + 4.0 * size;
            let within = |l: &Line| l.right <= right + tol;
            let mut run: Option<Para> = None;
            for (k, l) in lines.iter().enumerate() {
                let good = plain(doc, l) && within(l);
                if let Some(r) = run.as_mut() {
                    let prev = lines[k - 1];
                    let goes_on = prev.right >= right - 0.3 * (right - left);
                    if good && at_left(l) && goes_on && ((l.top - prev.top) - lead).abs() <= 0.2 * lead && std::ptr::eq(prev, *r.lines.last().unwrap_or(&prev)) {
                        r.lines.push(l);
                        continue;
                    }
                    r.cut = goes_on && !(good && set_in(l));
                    out.extend(run.take());
                }
                if good && (at_left(l) || set_in(l)) {
                    run = Some(Para { lines: vec![l], first: if set_in(l) { (l.left - left) / size } else { 0.0 }, cut: false });
                }
            }
            if let Some(mut r) = run {
                // (the page's last line: the paragraph may go on overleaf)
                r.cut = true;
                out.push(r);
            }
        }
    }
    out
}

/// The characters of a line, each with whether it is bold and italic, a
/// space between pieces that stand apart.
fn chars(l: &Line) -> Vec<(char, bool, bool)> {
    let mut out = Vec::new();
    let mut prev: Option<f32> = None;
    for s in &l.spans {
        if prev.is_some_and(|r| s.left - r > l.size * 0.2) {
            out.push((' ', false, false));
        }
        for (k, c) in s.text.chars().enumerate() {
            let style = s.styles.get(k).copied();
            let bold = style.map_or(s.bold, |b| b & 1 != 0);
            let italic = style.map_or(s.italic, |b| b & 2 != 0);
            let parts: &[char] = match c {
                'ﬁ' => &['f', 'i'],
                'ﬂ' => &['f', 'l'],
                'ﬀ' => &['f', 'f'],
                'ﬃ' => &['f', 'f', 'i'],
                'ﬄ' => &['f', 'f', 'l'],
                _ => &[],
            };
            if parts.is_empty() {
                out.push((c, bold, italic));
            } else {
                out.extend(parts.iter().map(|&p| (p, bold, italic)));
            }
        }
        prev = Some(span_right(s));
    }
    out
}

fn span_right(s: &Span) -> f32 {
    s.left + s.width
}

/// The words of a run of lines, as wide as the reader sets them.
fn words(face: &[&[u16]; 4], para: &Para) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    // (the first part of a word broken over the line's end)
    let mut carry: Option<f32> = None;
    for (n, l) in para.lines.iter().enumerate() {
        let cs = chars(l);
        let text: Vec<&[(char, bool, bool)]> = cs.split(|c| c.0.is_whitespace()).filter(|w| !w.is_empty()).collect();
        let next_low = para.lines.get(n + 1).and_then(|m| m.spans.first()).and_then(|s| s.text.trim_start().chars().next()).is_some_and(char::is_lowercase);
        for (k, w) in text.iter().enumerate() {
            let last = k + 1 == text.len();
            let broken = last && next_low && w.len() > 1 && matches!(w[w.len() - 1].0, '-' | '‐' | '\u{ad}') && w[w.len() - 2].0.is_alphabetic();
            let letters = if broken { &w[..w.len() - 1] } else { w };
            let split = carry.is_some();
            let width = carry.take().unwrap_or(0.0) + letters.iter().map(|&(c, b, i)| self::width(face, c, b, i)).sum::<f32>();
            if broken {
                carry = Some(width);
            } else {
                out.push(Word { width, end: last, split });
            }
        }
    }
    if para.cut {
        if let Some(w) = out.last_mut() {
            w.end = false;
        }
    }
    out
}

// The characters of the tables: ' ' to '~', then these.
const EXTRA: &str = "‘’“”–—…•°×±§¶†‡éèêëàâäáãåçñíìîïóòôöõøúùûüýÿÉÈÀÁÇÖÜßæœÆŒ";
const STIX_REGULAR: [u16; 150] = [
    235, 283, 334, 573, 495, 692, 736, 187, 343, 343, 410, 720, 245, 315, 245, 387,
    495, 495, 495, 495, 495, 495, 495, 495, 495, 495, 245, 245, 701, 720, 701, 411,
    905, 718, 618, 670, 730, 626, 588, 720, 777, 357, 396, 702, 585, 895, 742, 737,
    569, 737, 659, 504, 603, 752, 680, 944, 664, 647, 594, 347, 385, 347, 480, 512,
    222, 480, 522, 446, 539, 464, 307, 484, 577, 285, 263, 542, 283, 852, 576, 514,
    537, 521, 380, 395, 315, 570, 481, 749, 479, 483, 458, 312, 267, 312, 557, 245,
    245, 435, 434, 500, 1000, 887, 457, 405, 655, 720, 491, 605, 512, 512, 464, 464,
    464, 464, 480, 480, 480, 480, 480, 480, 446, 576, 285, 285, 285, 285, 514, 514,
    514, 514, 514, 514, 570, 570, 570, 570, 483, 483, 626, 626, 718, 718, 670, 737,
    752, 563, 709, 807, 894, 945,
];
const STIX_BOLD: [u16; 150] = [
    235, 326, 347, 573, 495, 769, 736, 193, 403, 403, 425, 752, 276, 315, 276, 414,
    495, 495, 495, 495, 495, 495, 495, 493, 495, 495, 276, 276, 733, 752, 733, 461,
    937, 749, 672, 685, 766, 660, 618, 739, 844, 405, 470, 786, 648, 996, 795, 748,
    648, 748, 729, 529, 659, 799, 710, 1046, 700, 676, 618, 394, 414, 394, 480, 512,
    222, 528, 571, 495, 592, 515, 362, 530, 640, 329, 312, 613, 327, 948, 646, 548,
    586, 578, 449, 440, 382, 631, 530, 847, 531, 530, 495, 378, 293, 378, 599, 250,
    250, 455, 455, 500, 1000, 988, 457, 429, 700, 752, 491, 705, 552, 552, 515, 515,
    515, 515, 528, 528, 528, 528, 528, 528, 495, 646, 326, 326, 326, 326, 548, 548,
    548, 548, 548, 548, 631, 631, 631, 631, 530, 530, 660, 660, 749, 749, 685, 748,
    799, 664, 760, 848, 954, 1007,
];
const STIX_ITALIC: [u16; 150] = [
    225, 273, 334, 573, 495, 685, 720, 187, 340, 339, 391, 720, 242, 315, 242, 386,
    495, 495, 495, 495, 495, 495, 494, 495, 495, 495, 242, 242, 701, 720, 701, 400,
    916, 681, 593, 656, 702, 614, 583, 697, 757, 343, 398, 655, 569, 869, 714, 707,
    569, 707, 620, 534, 610, 731, 640, 913, 637, 607, 606, 347, 415, 347, 480, 512,
    222, 534, 495, 408, 541, 412, 291, 451, 549, 279, 272, 499, 273, 825, 564, 485,
    521, 518, 383, 367, 298, 557, 429, 694, 453, 446, 425, 310, 267, 310, 554, 235,
    235, 415, 415, 500, 1000, 836, 457, 398, 655, 720, 492, 605, 512, 522, 412, 412,
    412, 412, 534, 534, 534, 534, 534, 534, 408, 564, 280, 280, 280, 280, 485, 485,
    485, 485, 485, 490, 557, 557, 557, 557, 446, 446, 614, 614, 681, 681, 656, 707,
    731, 551, 702, 720, 899, 952,
];
const STIX_BOLD_ITALIC: [u16; 150] = [
    225, 326, 347, 573, 495, 766, 807, 193, 400, 397, 425, 752, 276, 305, 276, 414,
    495, 495, 495, 495, 495, 495, 495, 495, 495, 495, 276, 276, 733, 752, 733, 461,
    948, 709, 655, 692, 754, 646, 611, 727, 818, 389, 468, 727, 636, 968, 761, 749,
    642, 748, 694, 562, 665, 770, 697, 997, 654, 652, 637, 388, 408, 389, 480, 512,
    249, 584, 558, 450, 575, 464, 341, 487, 603, 325, 318, 569, 314, 883, 618, 538,
    582, 563, 442, 421, 344, 605, 491, 789, 512, 508, 461, 376, 293, 377, 599, 250,
    250, 455, 455, 500, 1000, 976, 457, 406, 700, 752, 491, 705, 552, 553, 464, 464,
    464, 464, 584, 584, 584, 584, 584, 584, 450, 618, 325, 325, 325, 325, 538, 538,
    538, 538, 538, 538, 605, 605, 605, 605, 508, 508, 646, 646, 709, 709, 692, 749,
    770, 649, 743, 766, 971, 1022,
];
const CMU_REGULAR: [u16; 150] = [
    333, 278, 500, 833, 500, 833, 777, 278, 388, 388, 500, 778, 277, 333, 278, 500,
    500, 500, 500, 500, 500, 500, 500, 500, 500, 500, 277, 278, 778, 778, 778, 472,
    777, 750, 708, 722, 763, 680, 652, 784, 750, 361, 513, 777, 625, 916, 750, 777,
    680, 777, 736, 555, 722, 750, 750, 1027, 750, 750, 611, 278, 500, 278, 611, 778,
    500, 500, 555, 444, 555, 444, 305, 500, 555, 277, 305, 527, 277, 833, 555, 500,
    555, 527, 391, 394, 388, 555, 527, 722, 527, 527, 444, 500, 278, 500, 611, 278,
    278, 333, 333, 500, 1000, 834, 500, 333, 778, 778, 444, 611, 444, 444, 444, 444,
    444, 444, 500, 500, 500, 500, 500, 500, 444, 555, 277, 277, 277, 333, 500, 500,
    500, 500, 500, 500, 555, 555, 555, 555, 527, 527, 680, 680, 750, 750, 722, 777,
    750, 500, 722, 778, 903, 1014,
];
const CMU_BOLD: [u16; 150] = [
    383, 350, 575, 958, 575, 958, 894, 319, 447, 447, 575, 894, 319, 383, 319, 575,
    575, 575, 575, 575, 575, 575, 575, 575, 575, 575, 319, 319, 894, 894, 894, 543,
    894, 869, 818, 830, 881, 755, 723, 904, 900, 436, 594, 901, 691, 1091, 900, 863,
    786, 863, 862, 638, 800, 884, 869, 1188, 869, 869, 702, 319, 575, 319, 703, 894,
    575, 559, 638, 511, 638, 527, 351, 575, 638, 319, 351, 606, 319, 958, 638, 575,
    638, 606, 473, 453, 447, 638, 606, 830, 606, 606, 511, 575, 319, 575, 703, 319,
    319, 411, 411, 575, 1150, 957, 575, 383, 894, 894, 529, 703, 511, 511, 527, 527,
    527, 527, 559, 559, 559, 559, 559, 559, 511, 638, 319, 319, 319, 383, 575, 575,
    575, 575, 575, 575, 638, 638, 638, 638, 606, 606, 755, 755, 869, 869, 830, 863,
    884, 597, 830, 894, 1041, 1169,
];
const CMU_ITALIC: [u16; 150] = [
    358, 307, 511, 818, 511, 817, 766, 307, 408, 408, 511, 766, 306, 358, 307, 511,
    511, 511, 511, 511, 511, 511, 511, 511, 511, 511, 306, 307, 766, 766, 766, 511,
    766, 743, 703, 715, 755, 678, 652, 773, 743, 385, 525, 768, 627, 896, 743, 766,
    678, 766, 729, 562, 715, 743, 743, 998, 743, 743, 613, 307, 511, 307, 613, 766,
    511, 511, 460, 460, 511, 460, 306, 460, 511, 306, 306, 460, 255, 817, 562, 511,
    511, 460, 421, 408, 332, 536, 460, 664, 463, 485, 408, 511, 307, 511, 613, 307,
    307, 361, 361, 511, 1022, 921, 511, 358, 766, 766, 460, 613, 460, 460, 460, 460,
    460, 460, 511, 511, 511, 511, 511, 511, 460, 562, 306, 306, 306, 306, 511, 511,
    511, 511, 511, 511, 537, 537, 537, 537, 485, 485, 678, 678, 743, 743, 715, 766,
    743, 537, 715, 715, 883, 985,
];
const CMU_BOLD_ITALIC: [u16; 150] = [
    414, 386, 591, 944, 591, 944, 885, 355, 473, 473, 591, 885, 355, 414, 355, 591,
    591, 591, 591, 591, 591, 591, 591, 591, 591, 591, 355, 355, 885, 885, 885, 591,
    885, 865, 816, 826, 875, 756, 727, 895, 896, 472, 610, 895, 698, 1073, 896, 855,
    787, 855, 859, 650, 796, 881, 865, 1160, 865, 865, 709, 356, 591, 356, 709, 885,
    591, 591, 532, 532, 591, 532, 400, 532, 591, 355, 355, 532, 297, 944, 650, 591,
    591, 532, 502, 487, 385, 620, 532, 768, 560, 562, 490, 591, 355, 591, 709, 355,
    355, 444, 444, 591, 1182, 1065, 591, 414, 885, 885, 549, 709, 532, 532, 532, 532,
    532, 532, 591, 591, 591, 591, 591, 591, 532, 650, 355, 355, 355, 355, 591, 591,
    591, 591, 591, 591, 620, 620, 620, 620, 562, 562, 756, 756, 865, 865, 826, 855,
    881, 665, 826, 826, 1023, 1140,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn word(width: f32, end: bool) -> Word {
        Word { width, end, split: false }
    }

    #[test]
    fn lines_set_as_the_pdf_has_them() {
        // two lines of the PDF: "aa bb | cc", each word 2 ems, a space 0.5
        let words = [word(2.0, false), word(2.0, true), word(2.0, true)];
        // 4.5 ems hold "aa bb": both lines come out as the PDF's
        assert_eq!(set(&words, 0.5, 4.5, 0.0), 2);
        // 7 ems hold all three on one line: neither does
        assert_eq!(set(&words, 0.5, 7.0, 0.0), 0);
        // 3 ems hold one word a line: "aa" ends where no line of the PDF
        // ends, and "bb" begins where none begins; "cc" is a line of its own
        assert_eq!(set(&words, 0.5, 3.0, 0.0), 1);
    }

    #[test]
    fn a_first_line_set_in() {
        // "aa bb | cc" with the first line set in by 1 em: 5.5 ems hold it
        let words = [word(2.0, false), word(2.0, true), word(2.0, true)];
        assert_eq!(set(&words, 0.5, 5.5, 1.0), 2);
        assert_eq!(set(&words, 0.5, 5.0, 1.0), 0);
    }

    #[test]
    fn the_books_indent() {
        let mut t = Tally::default();
        // 1.45 ems 8 times, 1.5 ems 4 times, 2.5 ems 5 times
        t.indents[29] = 8;
        t.indents[30] = 4;
        t.indents[50] = 5;
        assert_eq!(t.indent(), Some(1.47));
        t.indents[30] = 1;
        assert_eq!(t.indent(), None);
    }

    #[test]
    fn a_broken_word_ends_no_line() {
        // "aa bb-|cc dd": the PDF's first line ends inside "bbcc"
        let words = [word(2.0, false), Word { split: true, ..word(4.0, false) }, word(2.0, true)];
        assert_eq!(set(&words, 0.5, 6.5, 0.0), 0);
        assert_eq!(set(&words, 0.5, 9.5, 0.0), 0);
    }

    #[test]
    fn the_middle_of_the_best_measures() {
        let mut t = Tally { lines: 100, ..Default::default() };
        t.same[100..=110].fill(60);
        t.same[105] = 50;
        t.same[200] = 60;
        // (the longer run of 60s: 100 to 104 and 106 to 110 are as long; the first is taken)
        assert_eq!(t.best().map(|(em, share)| ((em * 100.0).round() as i32, share as i32)), Some(((FIRST * 100.0) as i32 + 204, 60)));
        assert_eq!(t.mark(), "17.04em");
        assert_eq!(Tally { lines: 10, ..Default::default() }.mark(), "");
    }

    #[test]
    fn widths_of_the_readers_types() {
        let stix = faces("times").unwrap();
        assert_eq!(width(&stix, 'n', false, false), 0.576);
        // (a character the tables lack: as wide as an "n")
        assert_eq!(width(&stix, 'ж', false, false), 0.576);
        assert!(width(&faces("computer-modern").unwrap(), 'm', true, false) > width(&faces("computer-modern").unwrap(), 'm', false, false));
        assert!(faces("handwriting").is_none());
    }
}

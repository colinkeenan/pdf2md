//! Where math begins and ends in a line of prose, in a book that sets its
//! math in the text font (an ebook: no TeX math fonts to tell by).
//!
//! The PDF gives such a line as pieces by typeface: "elements of form ⟨",
//! an italic "a″", "|", an italic "X", "|", an italic "a′", "⟩, where ".
//! Each piece is cut into tokens (words, symbols, numbers, brackets,
//! punctuation), every token gets a role, and a stretch of tokens with no
//! word in it is a formula if something in it is surely math: an italic
//! letter, a Greek letter, "=", "⟨", a subscript, an equation picture.
//! Numbers, brackets, "+", a lone upright letter ("Z = 2") or a function
//! name ("sin") only go along with math beside them.
//!
//! Where a whole phrase is in italics (a theorem's statement), a letter
//! that stands as a word of it is a symbol by what it is not: the article,
//! an initial, a journal's series, the name of an item (`symbol_word`).

use crate::blocks::{Stats, K};
use crate::layout::{char_width, Doc, Script, Span};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Role {
    /// prose (also a link, a picture, an italic or bold phrase)
    Word,
    /// surely math
    Atom,
    Open,
    Close,
    Number,
    /// a lone upright letter
    Letter,
    /// "sin", "exp", "Tr"
    Func,
    /// "+", "−", "/", "!", a prime: math only beside math
    Loose,
    Punct,
    /// two or three italic letters: "kR", "dt" — or "is", "or"
    Maybe,
    /// a footnote marker
    Marker,
}

/// Short words that are set in italics as words, not as symbols.
const STOP: &[&str] = &[
    "a", "an", "as", "at", "be", "by", "do", "go", "he", "if", "in", "is", "it", "me", "my", "no", "of", "on", "or", "so", "to", "up",
    "us", "we", "the", "and", "not", "but", "for", "all", "any", "are", "can", "has", "had", "its", "may", "nor", "one", "out", "own",
    "per", "see", "set", "two", "via", "was", "who", "why", "yes", "yet", "ket", "bra", "his", "her", "our", "how", "now", "new", "old",
    "too", "off",
];
/// ... and these only in small letters ("Et" is energy times time).
const STOP_SMALL: &[&str] = &[
    "et", "al", "cf", "eg", "ie", "vs", "viz", "op", "cit", "de", "la", "le", "du", "von", "van", "der", "den", "ad", "hoc", "sic", "re",
    "ibid",
];

fn is_stop(w: &str) -> bool {
    let small = w.chars().all(char::is_lowercase);
    let cased = w.chars().skip(1).all(char::is_lowercase);
    (cased && STOP.contains(&w.to_lowercase().as_str())) || (small && STOP_SMALL.contains(&w))
}

fn is_combining(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{20d7}')
}

fn is_greek(c: char) -> bool {
    // (ɛ: the open e some ebooks set for ε)
    matches!(c, 'α'..='ω' | 'Α'..='Ω' | 'ϕ' | 'ϵ' | 'ϑ' | 'ϖ' | 'ϱ' | 'ɛ')
}

/// Relations, operators and brackets that prose never uses.
fn is_operator(c: char) -> bool {
    "=≈≡≠≤≥→←↔⇒⇄∠∼≃≅∝±∓×∞∂∇∑∫√⟨⟩〈〉\u{2329}\u{232a}|ħℏћ∈∉⊗⊕≪≫∥⊥".contains(c)
}

fn is_sure(c: char) -> bool {
    is_greek(c) || is_operator(c)
}

/// ⟨ in any of its three spellings (and ⟩).
fn is_langle(t: &str) -> bool {
    matches!(t, "⟨" | "〈" | "\u{2329}")
}
fn is_rangle(t: &str) -> bool {
    matches!(t, "⟩" | "〉" | "\u{232a}")
}

/// A letter with a dot over it as one character, "ẋ": its letter. Prose
/// in English has none; it is the time derivative of a formula.
fn dotted(c: char) -> Option<char> {
    let k = "ẋẏżṗṙȧḃċḋėḟġḣṁṅȯṡṫẇẊẎŻṖṘȦḂĊḊĖḞĠḢṀṄȮṠṪẆ".chars().position(|d| d == c)?;
    "xyzprabcdefghmnostwXYZPRABCDEFGHMNOSTW".chars().nth(k)
}

/// The signs and accented letters of a formula that an ebook takes from
/// odd places of its fonts, as the signs and letters they stand for: the
/// arrowhead "˂" for "<", the upper half of a tall integral sign for "∫",
/// the ohm sign for Ω; an accent that comes as a character of its own
/// behind its letter ("C˜"), or at the head of the next piece of text
/// (bold A, then the tilde), as the combining accent on that letter; and
/// a letter with its accent in one character (α with a tilde, z with a
/// hat, standing alone) as the letter and the accent.
fn plain_signs(spans: &[Span]) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::with_capacity(spans.len());
    for s in spans {
        let mut s = s.clone();
        // (a prime typed as an apostrophe at the head of an upright piece,
        // right behind the letter of a formula: "p" in bold, then "')" —
        // that letter's prime. Not the apostrophe of "A's", and not the
        // quotation mark that closes one opened before the letter.)
        let marks = s.text.chars().take_while(|c| matches!(c, '\'' | '’')).count();
        if marks > 0 && s.tex.is_none() && !s.italic && s.picture.is_none() && s.url.is_none() && !s.text.chars().nth(marks).is_some_and(char::is_alphabetic) {
            let opened = out.len() >= 2 && out[out.len() - 2].text.trim_end().ends_with(['‘', '\'', '“', '"']);
            let symbol = |b: &Span| {
                let t = b.text.trim();
                let letters = t.chars().rev().take_while(|c| c.is_alphabetic()).count();
                let greek = t.chars().last().is_some_and(is_greek);
                b.tex.is_none() && b.picture.is_none() && b.url.is_none() && b.script == s.script && !b.text.ends_with(char::is_whitespace) && !t.starts_with(['‘', '\'', '“', '"'])
                    && (letters == 1 && (b.italic || b.bold || greek) || (2..=3).contains(&letters) && letters == t.chars().count() && (b.italic || b.bold))
            };
            if let (false, Some(before)) = (opened, out.last_mut().filter(|b| symbol(b) && s.left - b.right() < 0.2 * s.height.max(1.0))) {
                let part = marks as f32 / s.text.chars().count().max(1) as f32;
                before.text = format!("{}{}", before.text, "′".repeat(marks));
                before.width = before.width.max(s.left + s.width * part - before.left);
                (s.left, s.width) = (s.left + s.width * part, s.width * (1.0 - part));
                s.text = s.text.chars().skip(marks).collect();
                if s.text.trim().is_empty() {
                    continue;
                }
            }
        }
        if s.tex.is_some() || s.text.is_ascii() {
            out.push(s);
            continue;
        }
        let cs: Vec<char> = s.text.chars().collect();
        let mut text = String::with_capacity(s.text.len() + 2);
        for (i, &c) in cs.iter().enumerate() {
            let letter = |k: Option<usize>| k.and_then(|k| cs.get(k)).is_some_and(|c| c.is_alphabetic());
            let alone = !letter(i.checked_sub(1)) && !letter(Some(i + 1));
            match c {
                '˂' => text.push('<'),
                '˃' => text.push('>'),
                '⌠' => text.push('∫'),
                '\u{2126}' => text.push('Ω'),
                'ᾶ' => text.push_str("α\u{303}"),
                'ẑ' | 'ŷ' | 'ĉ' | 'ĵ' | 'ĥ' | 'ĝ' | 'ŝ' | 'ŵ' if alone => {
                    let k = "ẑŷĉĵĥĝŝŵ".chars().position(|h| h == c).unwrap_or(0);
                    text.push("zycjhgsw".chars().nth(k).unwrap_or('z'));
                    text.push('\u{302}');
                }
                // (behind one letter that stands alone)
                '˜' | 'ˆ' if letter(i.checked_sub(1)) && !letter(i.checked_sub(2)) => text.push(if c == '˜' { '\u{303}' } else { '\u{302}' }),
                c => text.push(c),
            }
        }
        // (an accent at the head of a piece is of the letter the piece
        // before ends with; so is one cut off the end of that piece, where
        // the piece ends with a letter that stands alone)
        let ends_alone = |b: &Span| {
            let mut back = b.text.trim_end().chars().rev();
            back.next().is_some_and(|c| c.is_alphabetic()) && !back.next().is_some_and(|c| c.is_alphabetic())
        };
        if let Some(c) = text.chars().next().filter(|c| matches!(c, '˜' | 'ˆ') && out.last().is_some_and(ends_alone)) {
            text = format!("{}{}", if c == '˜' { '\u{303}' } else { '\u{302}' }, &text[c.len_utf8()..]);
        }
        let lead: String = text.chars().take_while(|c| is_combining(*c)).collect();
        if let (false, Some(before)) = (lead.is_empty(), out.last_mut().filter(|b| b.tex.is_none() && b.text.trim_end().ends_with(char::is_alphanumeric) && s.left - b.right() < 0.5 * s.height)) {
            before.text = format!("{}{lead}", before.text.trim_end());
            // (the letter's piece reaches as far as its accent did)
            let part = lead.chars().count() as f32 / text.chars().count().max(1) as f32;
            before.width = before.width.max(s.left + s.width * part - before.left);
            (s.left, s.width) = (s.left + s.width * part, s.width * (1.0 - part));
            text = text[lead.len()..].to_string();
            if text.trim().is_empty() {
                continue;
            }
        }
        s.text = text;
        out.push(s);
    }
    // The hyphen that ends a line right behind a letter of a formula, "z-"
    // with "direction" on the next line, is the hyphen of a compound and
    // no minus sign (the minus of these books is "−"). It is written as
    // the hyphen it is, and the lines are joined at it without a blank.
    if let [.., before, last] = out.as_mut_slice() {
        if last.text.trim() == "-" && last.tex.is_none() && before.text.trim_end().ends_with(|c: char| c.is_alphabetic() || "′″".contains(c)) && last.left - before.right() < 0.2 * last.height.max(1.0) {
            last.text = "\u{2010}".into();
        }
    }
    out
}

fn is_prime(c: char, symbols: bool) -> bool {
    "′″‴".contains(c) || (symbols && (c == '\'' || c == '"'))
}

fn is_loose(c: char) -> bool {
    "+−/*∗<>·†′″‴!".contains(c)
}

/// What comes after a symbol at the head of a sentence, and never after the
/// article: "A is Hermitian", "A and B commute" — against "A particle".
const AFTER_SYMBOL: &[&str] = &[
    "is", "are", "was", "were", "and", "or", "has", "have", "had", "can", "could", "will", "would", "must", "may", "might", "should", "does", "do", "did",
    "be", "with", "in", "on", "of", "to", "as", "by", "for", "from", "at", "into", "onto", "but", "not", "then", "that", "which", "itself", "alone",
    "commutes", "commute", "acts", "act", "satisfies", "satisfy", "gives", "becomes", "equals", "denotes", "stands", "represents",
];

/// Words that a letter numbers or names: "Option A", "part b", "Rev. D".
const LABELLED: &[&str] = &[
    "appendix", "option", "part", "parts", "case", "cases", "observer", "region", "regions", "figure", "fig", "table", "section", "chapter", "problem",
    "exercise", "type", "class", "step", "plan", "model", "group", "phase", "method", "choice", "example", "theorem", "lemma", "series", "ser", "volume",
    "vol", "rev", "lett", "phys", "vitamin", "grade", "item", "answer", "question", "player", "site", "sites", "beam", "path", "paths",
];

/// What a letter is hyphenated with as a word of the language: "x-ray".
const COMPOUNDED: &[&str] = &["ray", "rays", "mail", "mails", "book", "books", "shirt", "shirts", "turn", "turns", "bomb", "bombs", "boat", "boats"];

/// Is a letter that stands alone as a word of an italic phrase a symbol?
/// "the operator A are real", "Knowing U, we", "of rank k." — but not the
/// article ("of a Hermitian", "A catalogue of"), "I", an initial ("John
/// S. Bell"), the series of a journal ("Phys. Rev. D"), what names an
/// item ("Option A:", "part b") or the label of a list ("b. Show that").
/// `tail` is the punctuation right behind it, `prev` and `next` the words
/// beside it (none: not known, the line begins or ends there).
fn symbol_word(l: char, primed: bool, tail: &str, prev: Option<&str>, next: Option<&str>, heads_line: bool) -> bool {
    if !l.is_ascii_alphabetic() {
        return false;
    }
    // (a letter with a prime is no word)
    if primed {
        return true;
    }
    if matches!(l, 'a' | 'I') {
        return false;
    }
    let bare = |w: &str| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
    let capital = |w: Option<&str>| w.is_some_and(|w| bare(w).starts_with(char::is_uppercase));
    let figure = |w: Option<&str>| w.is_some_and(|w| bare(w).starts_with(|c: char| c.is_ascii_digit()));
    let initial = |w: Option<&str>| w.is_some_and(|w| w.chars().count() == 2 && w.starts_with(char::is_alphabetic) && w.ends_with('.'));
    if prev.is_some_and(|w| LABELLED.contains(&bare(w).to_lowercase().as_str())) || tail.contains(':') {
        return false;
    }
    let stop = tail.starts_with('.');
    if l.is_uppercase() {
        // "Rev. D", "Am. J. Phys.", "J. J. Sakurai", "John S. Bell"
        if prev.is_some_and(|w| w.ends_with('.')) && capital(prev) {
            return false;
        }
        if stop && (prev.is_none() || capital(prev) || capital(next) || figure(next)) {
            return false;
        }
        // the article at the head of a sentence, or in a title
        let begins = prev.is_none_or(|w| w.ends_with(['.', '?', '!', ':', ';', '—', '–']));
        !(l == 'A' && (capital(next) || (begins && !next.is_some_and(|w| AFTER_SYMBOL.contains(&bare(w).as_str())))))
    } else {
        // "b. Show that", "p. 279", "i. e."
        !(stop && (heads_line || figure(next) || initial(next) || initial(prev)))
    }
}

/// The symbols among the words of an italic phrase: for each, where its
/// letter begins, where the letter with its primes ends, and where the
/// punctuation behind it ends (or the hyphen of "x-polarized").
fn phrase_symbols(cs: &[char], before: Option<&str>, after: Option<&str>, heads_line: bool) -> Vec<(usize, usize, usize)> {
    let mut words: Vec<(usize, usize)> = Vec::new();
    let mut k = 0;
    while k < cs.len() {
        if cs[k].is_whitespace() {
            k += 1;
            continue;
        }
        let a = k;
        while k < cs.len() && !cs[k].is_whitespace() {
            k += 1;
        }
        words.push((a, k));
    }
    let word = |n: usize| -> String { cs[words[n].0..words[n].1].iter().collect() };
    let mut out = Vec::new();
    for (n, &(a, b)) in words.iter().enumerate() {
        let mut p = a + 1;
        while p < b && is_prime(cs[p], true) {
            p += 1;
        }
        let mut e = p;
        while e < b && ",.;:?!".contains(cs[e]) {
            e += 1;
        }
        let (prev, next) = (n.checked_sub(1).map(word), (n + 1 < words.len()).then(|| word(n + 1)));
        // (a surname is in the typeface of its initial: what follows the
        // italics in capitals, "… with H. Then", begins a sentence)
        let after = after.filter(|w| !(e > p && cs[p] == '.' && w.starts_with(char::is_uppercase)));
        let (prev, next) = (prev.as_deref().or(if n == 0 { before } else { None }), next.as_deref().or(if n + 1 == words.len() { after } else { None }));
        if e == b {
            let tail: String = cs[p..e].iter().collect();
            if symbol_word(cs[a], p > a + 1, &tail, prev, next, heads_line && n == 0) {
                out.push((a, p, e));
            }
        } else if p == a + 1 && matches!(cs[p], '-' | '\u{2010}') {
            // "x-polarized light", "t-independent": the letter of a compound
            let rest: String = cs[p + 1..b].iter().collect::<String>().trim_end_matches([',', '.', ';', ':', '?', '!']).to_string();
            let named = prev.is_some_and(|w| LABELLED.contains(&w.to_lowercase().as_str()));
            if cs[a].is_ascii_lowercase() && !matches!(cs[a], 'a' | 'e') && rest.chars().count() >= 3 && rest.chars().all(char::is_lowercase) && !COMPOUNDED.contains(&rest.as_str()) && !named {
                out.push((a, p, p + 1));
            }
        }
    }
    out
}

struct Tok {
    /// first character and the one after the last
    a: usize,
    b: usize,
    role: Role,
}

/// The tokens of one piece of text. Prose (letters, spaces, quotes) stays
/// together; in an italic piece a run of one to three letters is a symbol
/// or a candidate for one.
fn tokens(cs: &[char], italic: bool) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    let mut prose: Option<usize> = None;
    let flush = |out: &mut Vec<Tok>, prose: &mut Option<usize>, end: usize| {
        if let Some(a) = prose.take() {
            if cs[a..end].iter().any(|c| !c.is_whitespace()) {
                out.push(Tok { a, b: end, role: Role::Word });
            }
        }
    };
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        let prev = i.checked_sub(1).map(|k| cs[k]);
        let next = cs.get(i + 1).copied();
        if is_combining(c) {
            // an accent typed after its letter
            if let Some(last) = out.last_mut().filter(|t| t.b == i && prose.is_none()) {
                last.b = i + 1;
                i += 1;
                continue;
            }
        }
        let role = if is_sure(c) || dotted(c).is_some() {
            // with its primes: ψ′
            let mut j = i + 1;
            while j < cs.len() && is_prime(cs[j], italic) {
                j += 1;
            }
            if j > i + 1 {
                flush(&mut out, &mut prose, i);
                out.push(Tok { a: i, b: j, role: Role::Atom });
                i = j;
                continue;
            }
            Some(Role::Atom)
        } else if "′″‴".contains(c) && !italic && prev.is_some_and(char::is_alphabetic) && next.is_some_and(char::is_alphabetic) {
            // the apostrophe of "Green′s"
            None
        } else if "([{".contains(c) {
            Some(Role::Open)
        } else if ")]}".contains(c) {
            Some(Role::Close)
        } else if c.is_ascii_digit() {
            // "3d", "H2", "2nd" are words
            let mut j = i;
            while j < cs.len() && (cs[j].is_ascii_digit() || (".,".contains(cs[j]) && cs.get(j + 1).is_some_and(char::is_ascii_digit) && j > i)) {
                j += 1;
            }
            let glued = prev.is_some_and(char::is_alphabetic) && prose.is_some() || cs.get(j).is_some_and(|c| c.is_alphabetic() && !is_greek(*c));
            if glued && !italic {
                prose.get_or_insert(i);
                i = j;
                continue;
            }
            flush(&mut out, &mut prose, i);
            out.push(Tok { a: i, b: j, role: Role::Number });
            i = j;
            continue;
        } else if c == '-' {
            // a minus sign, not the hyphen of "x-polarized"
            let free = |c: Option<char>| c.is_none_or(char::is_whitespace);
            // (nor the hyphen left hanging in "x- and y-components": at
            // the head of its piece, with the joining word behind it)
            let rest: String = cs[i + 1..].iter().collect();
            let hanging = i == 0 && rest.starts_with(char::is_whitespace) && ["and", "or", "to"].iter().any(|w| rest.trim_start().strip_prefix(w).is_some_and(|r| r.starts_with(char::is_whitespace)));
            ((next.is_some_and(|c| c.is_ascii_digit()) && !prev.is_some_and(char::is_alphanumeric) || (free(prev) && free(next))) && !hanging).then_some(Role::Loose)
        } else if c == '/' {
            (!(prev.is_some_and(char::is_alphabetic) && next.is_some_and(char::is_alphabetic)) || italic).then_some(Role::Loose)
        } else if is_loose(c) || (italic && is_prime(c, true)) {
            Some(Role::Loose)
        } else if ",;:.?".contains(c) {
            Some(Role::Punct)
        } else if italic && c.is_alphabetic() {
            let mut j = i;
            while j < cs.len() && cs[j].is_alphabetic() && !is_greek(cs[j]) {
                j += 1;
            }
            // primes after the last letter: a″, dx′
            let mut p = j;
            while p < cs.len() && is_prime(cs[p], true) {
                p += 1;
            }
            if j - i == 1 || (p > j && j - i <= 3) {
                flush(&mut out, &mut prose, i);
                for k in i..j - 1 {
                    out.push(Tok { a: k, b: k + 1, role: Role::Atom });
                }
                out.push(Tok { a: j - 1, b: p, role: Role::Atom });
                j = p;
            } else if j - i <= 3 {
                flush(&mut out, &mut prose, i);
                out.push(Tok { a: i, b: j, role: Role::Maybe });
            } else {
                prose.get_or_insert(i);
            }
            i = j;
            continue;
        } else {
            None
        };
        match role {
            Some(role) => {
                flush(&mut out, &mut prose, i);
                out.push(Tok { a: i, b: i + 1, role });
            }
            None => {
                prose.get_or_insert(i);
            }
        }
        i += 1;
    }
    flush(&mut out, &mut prose, cs.len());
    if italic {
        return out;
    }
    // a lone letter or a function name at the edge of a stretch of prose,
    // where math may stand beside it: its own token
    let mut cut: Vec<Tok> = Vec::with_capacity(out.len() + 2);
    for t in out {
        if t.role != Role::Word {
            cut.push(t);
            continue;
        }
        let word = |a: usize, b: usize| -> Option<Role> {
            let w: String = cs[a..b].iter().collect();
            // (or one letter with its accent: "ẑ", "C̃")
            let accented = b - a == 2 && is_combining(cs[a + 1]);
            if (b - a == 1 || accented) && cs[a].is_ascii_alphabetic() && (accented || !matches!(cs[a], 'a' | 'A' | 'I')) {
                Some(Role::Letter)
            } else if crate::mathtex::is_function_word(&w) {
                Some(Role::Func)
            } else {
                None
            }
        };
        // the words of the stretch
        let mut words: Vec<(usize, usize)> = Vec::new();
        let mut k = t.a;
        while k < t.b {
            if cs[k].is_whitespace() {
                k += 1;
                continue;
            }
            let a = k;
            while k < t.b && !cs[k].is_whitespace() {
                k += 1;
            }
            words.push((a, k));
        }
        let (first, last) = (words[0], words[words.len() - 1]);
        let lead = word(first.0, first.1).filter(|r| *r == Role::Letter);
        let trail = if words.len() > 1 || lead.is_none() { word(last.0, last.1) } else { None };
        let mut a = t.a;
        if let Some(role) = lead {
            cut.push(Tok { a: first.0, b: first.1, role });
            a = first.1;
        }
        let b = if trail.is_some() { last.0 } else { t.b };
        if cs[a..b].iter().any(|c| !c.is_whitespace()) {
            cut.push(Tok { a, b, role: Role::Word });
        }
        if let Some(role) = trail {
            cut.push(Tok { a: last.0, b: last.1, role });
        }
    }
    cut
}

fn bold_font(doc: &Doc, s: &Span) -> bool {
    s.bold || crate::layout::is_bold_font(doc.family(s))
}

/// The pieces of a line cut into tokens, and what each is: text, math or
/// a note marker.
/// A piece that is not in one weight throughout, cut where its letters
/// change from bold to plain or back: "dx′" with only the x bold is a
/// plain d and a bold x′ (a vector is bold, its differential's d is not),
/// and "x′" with an italic prime is a bold upright x. Signs and spaces
/// stay with the letters before them.
fn by_weight(spans: &[Span]) -> Vec<Span> {
    let mut out = Vec::with_capacity(spans.len());
    for s in spans {
        let cs: Vec<char> = s.text.chars().collect();
        if s.styles.len() != cs.len() || cs.is_empty() {
            out.push(s.clone());
            continue;
        }
        // (runs of characters: a letter of another weight begins one)
        let mut runs: Vec<(usize, usize, bool)> = Vec::new();
        for (k, c) in cs.iter().enumerate() {
            let bold = s.styles[k] & 1 == 1;
            match runs.last_mut() {
                Some(run) if !c.is_alphabetic() || run.2 == bold => run.1 = k + 1,
                // (signs before the first letter are of its run)
                Some(run) if !cs[run.0..run.1].iter().any(|c| c.is_alphabetic()) => *run = (run.0, k + 1, bold),
                _ => runs.push((k, k + 1, bold)),
            }
        }
        let total: f32 = cs.iter().map(|&c| char_width(c)).sum();
        let scale = if total > 0.0 { s.width / total } else { 0.0 };
        let mut at = s.left;
        for (a, b, bold) in runs {
            let mut piece = s.clone();
            piece.text = cs[a..b].iter().collect();
            piece.left = at;
            piece.width = cs[a..b].iter().map(|&c| char_width(c)).sum::<f32>() * scale;
            at += piece.width;
            piece.bold = bold && cs[a..b].iter().any(|c| c.is_alphabetic());
            piece.italic = (a..b).any(|k| cs[k].is_alphabetic() && s.styles[k] & 2 == 2);
            piece.styles = Vec::new();
            out.push(piece);
        }
    }
    out
}

pub(crate) fn classify(doc: &Doc, spans: &[Span], st: &Stats) -> (Vec<Span>, Vec<K>) {
    let spans = &by_weight(spans)[..];
    let spans = &plain_signs(spans)[..];
    let mut toks: Vec<Span> = Vec::with_capacity(spans.len() * 2);
    let mut roles: Vec<Role> = Vec::with_capacity(spans.len() * 2);
    // raised numbers after a closing bracket: a power, or a footnote marker
    let mut after_close: Vec<usize> = Vec::new();
    // the tokens of each linked piece of text
    let mut linked: Vec<(usize, usize)> = Vec::new();
    let touch = 0.15 * st.body;
    for (i, s) in spans.iter().enumerate() {
        let math = doc.is_math(s) || s.tex.is_some();
        let bold = s.bold || crate::layout::is_bold_font(doc.family(s));
        let t = s.text.trim();
        if math {
            toks.push(s.clone());
            roles.push(Role::Atom);
            continue;
        }
        if s.script != Script::Normal {
            // a small raised number after a word is a footnote marker
            let prev = roles.last().copied();
            let after_word = toks.last().is_some_and(|p| p.script == Script::Normal && s.left - p.right() < 0.5 * st.body)
                && matches!(prev, Some(Role::Word | Role::Punct | Role::Close | Role::Marker));
            let stacked = spans.get(i + 1).is_some_and(|nx| nx.script == Script::Sub && (nx.left - s.left).abs() < 3.0);
            let digits = !t.is_empty() && t.len() <= 3 && t.bytes().all(|b| b.is_ascii_digit());
            let symbol = !t.is_empty() && t.chars().all(|c| "*†‡§¶".contains(c));
            let ordinal = matches!(t, "st" | "nd" | "rd" | "th");
            let marker = s.script == Script::Super && ((digits || symbol) && (after_word || i == 0) && !stacked || (ordinal && i > 0));
            // after a bracket it may be a power all the same: "(x′ − a)²"
            if marker && prev == Some(Role::Close) {
                after_close.push(toks.len());
            }
            // italic letters in a script are symbols, one each: "ikx"
            let letters = t.chars().filter(|c| c.is_alphabetic()).count();
            if !marker && s.italic && (2..=4).contains(&letters) && !t.contains(char::is_whitespace) && !is_stop(t) {
                let cs: Vec<char> = t.chars().collect();
                let w = s.width / cs.len() as f32;
                let mut k = 0;
                while k < cs.len() {
                    let mut e = k + 1;
                    while e < cs.len() && (is_prime(cs[e], true) || is_combining(cs[e])) {
                        e += 1;
                    }
                    let mut one = s.clone();
                    one.text = cs[k..e].iter().collect::<String>().replace('\'', "′").replace('"', "″");
                    one.left = s.left + w * k as f32;
                    one.width = w * (e - k) as f32;
                    toks.push(one);
                    roles.push(Role::Atom);
                    k = e;
                }
                continue;
            }
            // What an index or exponent stands on is math with it: the
            // last letter of the words right before it ("the operator p"
            // and a lowered x, all in italics; "A" and a raised "(I)"), or
            // the last two letters of italic words ("me" and a raised 2).
            if !marker && !ordinal {
                // (two italic letters that would pass for a word, "me", "Be",
                // are symbols under an exponent)
                if roles.last() == Some(&Role::Maybe) && toks.last().is_some_and(|p| p.script == Script::Normal && p.text.trim().chars().count() == 2 && s.left - p.right() < 0.25 * st.body) {
                    if let Some(r) = roles.last_mut() {
                        *r = Role::Atom;
                    }
                }
                // (a unit or a molecule with its number: "cm" and a raised
                // −1, "NH" and a lowered 3, upright in the formula)
                let figures = !t.is_empty() && t.chars().all(|c| c.is_ascii_digit() || "+−-".contains(c));
                let unit = toks.last().filter(|p| roles.last() == Some(&Role::Word) && !p.italic && p.script == Script::Normal && p.picture.is_none() && p.url.is_none() && p.tex.is_none() && s.left - p.right() < 0.25 * st.body).and_then(|p| {
                    let cs: Vec<char> = p.text.chars().collect();
                    let from = cs.iter().rposition(|c| !c.is_ascii_alphabetic()).map_or(0, |k| k + 1);
                    let letters = cs.len() - from;
                    let own = from == 0 || cs[from - 1].is_whitespace() || "(·/".contains(cs[from - 1]);
                    (figures && own && (2..=3).contains(&letters) && cs.len() == cs.iter().rposition(|c| !c.is_whitespace()).map_or(0, |k| k + 1)).then_some(from)
                });
                if let (Some(from), Some(p)) = (unit, toks.last().cloned()) {
                    let cs: Vec<char> = p.text.chars().collect();
                    let w = p.width / cs.len().max(1) as f32;
                    toks.pop();
                    roles.pop();
                    if cs[..from].iter().any(|c| !c.is_whitespace()) {
                        let mut head = p.clone();
                        head.text = cs[..from].iter().collect();
                        head.width = w * from as f32;
                        toks.push(head);
                        roles.push(Role::Word);
                    }
                    let mut one = p.clone();
                    one.text = cs[from..].iter().collect();
                    one.left = p.left + w * from as f32;
                    one.width = w * (cs.len() - from) as f32;
                    one.link = None;
                    one.tex = Some(format!("\\mathrm{{{}}}", one.text));
                    toks.push(one);
                    roles.push(Role::Atom);
                }
                let base = toks.last().filter(|p| {
                    roles.last() == Some(&Role::Word) && p.script == Script::Normal && p.picture.is_none() && p.url.is_none() && p.tex.is_none() && s.left - p.right() < 0.25 * st.body && !p.text.ends_with(char::is_whitespace)
                });
                let cut = base.and_then(|p| {
                    let cs: Vec<char> = p.text.chars().collect();
                    let from = cs.iter().rposition(|c| !c.is_alphabetic()).map_or(0, |k| k + 1);
                    let letters = cs.len() - from;
                    // (a word of its own, not the end of one: after a space,
                    // a bracket, or at the piece's start)
                    let own = from == 0 || cs[from - 1].is_whitespace() || "([{/=+−".contains(cs[from - 1]);
                    let symbol = letters == 1 || (letters == 2 && p.italic && !bold_font(doc, p));
                    (own && symbol).then_some(from)
                });
                if let (Some(from), Some(p)) = (cut, toks.last().cloned()) {
                    let cs: Vec<char> = p.text.chars().collect();
                    let w = if cs.is_empty() { 0.0 } else { p.width / cs.len() as f32 };
                    toks.pop();
                    roles.pop();
                    if cs[..from].iter().any(|c| !c.is_whitespace()) {
                        let mut head = p.clone();
                        head.text = cs[..from].iter().collect();
                        head.width = w * from as f32;
                        toks.push(head);
                        roles.push(Role::Word);
                    }
                    for (k, c) in cs.iter().enumerate().skip(from) {
                        let mut one = p.clone();
                        one.text = c.to_string();
                        one.left = p.left + w * k as f32;
                        one.width = w;
                        one.link = None;
                        // (the bold of a caption's or a title's words is
                        // not the bold of a vector)
                        if from > 0 {
                            one.bold = false;
                        }
                        toks.push(one);
                        roles.push(Role::Atom);
                    }
                }
            }
            toks.push(s.clone());
            roles.push(if marker && prev != Some(Role::Close) { Role::Marker } else { Role::Atom });
            continue;
        }
        // a linked number is a reference: "2.28" of "(2.28)", a page in the index
        let reference = s.link.is_some() && t.starts_with(|c: char| c.is_ascii_digit()) && t.chars().all(|c| c.is_ascii_digit() || c == '.');
        if s.picture.is_some() || reference || s.url.is_some() {
            toks.push(s.clone());
            roles.push(Role::Word);
            continue;
        }
        if t.is_empty() {
            continue;
        }
        // an accent in a piece of its own goes with the letter before it
        if t.chars().all(is_combining) {
            if let Some(last) = toks.last_mut().filter(|_| !matches!(roles.last(), Some(Role::Word | Role::Marker))) {
                last.text = format!("{}{t}", last.text.trim_end());
                continue;
            }
        }
        let cs: Vec<char> = s.text.chars().collect();
        if bold {
            // bold symbols are vectors ("x", "|k", "dx′"); bold words, and
            // the label of a list item ("a.", "(b)"), are not
            let runs: Vec<&str> = t.split(|c: char| !c.is_alphabetic() || is_greek(c)).filter(|w| !w.is_empty()).collect();
            let label = i == 0 && t.ends_with(['.', ')']);
            let symbols = !t.is_empty() && !label && !t.contains(|c: char| c.is_ascii_digit()) && t.chars().any(char::is_alphabetic) && runs.iter().all(|w| w.chars().count() <= 2) && (!t.contains(char::is_whitespace) || t.contains(is_operator));
            if !symbols {
                toks.push(s.clone());
                roles.push(Role::Word);
                continue;
            }
        }
        if s.italic {
            // "i.e.", "e.g."
            let abbreviation = cs.len() >= 3 && t.ends_with('.') && t.chars().filter(|c| *c == '.').count() >= 2 && t.chars().all(|c| c.is_alphabetic() || c == '.');
            if abbreviation {
                toks.push(s.clone());
                roles.push(Role::Word);
                continue;
            }
            // an italic phrase: several words, one of them long or a common word
            let runs: Vec<String> = t.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(str::to_string).collect();
            // (letters alone are a list of symbols, "k, a, q": the "a" in
            // it is no article)
            let phrase = t.contains(char::is_whitespace) && runs.len() >= 2 && runs.iter().any(|w| w.chars().count() >= 4 || (w.chars().count() >= 2 && is_stop(w)));
            if phrase || t.is_empty() {
                // (the lone letter that ends the phrase, right against the
                // formula behind it or before its relation, is that
                // formula's: "not c" and "⟨α|" are "not" and "c⟨α|")
                let opens = spans.get(i + 1).filter(|nx| nx.script == Script::Normal && nx.picture.is_none() && nx.url.is_none() && (nx.top - s.top).abs() < 0.5 * st.body).is_some_and(|nx| {
                    let touches = !nx.text.starts_with(char::is_whitespace) && !s.text.ends_with(char::is_whitespace) && nx.left - s.right() < 0.15 * st.body;
                    match nx.text.trim_start().chars().next() {
                        Some(c) if is_operator(c) => touches || "=≈≡≠≤≥≃≅∝∈≪≫".contains(c),
                        Some('(' | '[') => touches,
                        _ => false,
                    }
                });
                let lone = cs.len() >= 3 && cs[cs.len() - 1].is_alphabetic() && cs[cs.len() - 2].is_whitespace();
                if phrase && opens && lone {
                    let at = cs.len() - 1;
                    let w = cs[..at].iter().map(|&c| char_width(c)).sum::<f32>() / cs.iter().map(|&c| char_width(c)).sum::<f32>().max(1e-3) * s.width;
                    let mut head = s.clone();
                    head.text = cs[..at].iter().collect();
                    head.width = w;
                    toks.push(head);
                    roles.push(Role::Word);
                    let mut one = s.clone();
                    one.text = cs[at].to_string();
                    one.left = s.left + w;
                    one.width = s.width - w;
                    one.link = None;
                    toks.push(one);
                    roles.push(Role::Atom);
                    continue;
                }
                // The letters that stand as words of the phrase and are
                // symbols all the same, where a statement is in italics
                // throughout: "Suppose that A and B are compatible".
                let plain = |b: &&Span| b.picture.is_none() && b.tex.is_none() && !b.text.trim().is_empty();
                let before = spans[..i].iter().rev().find(plain);
                let after = spans[i + 1..].iter().find(plain);
                let word_before = before.and_then(|b| b.text.split_whitespace().last());
                let word_after = after.and_then(|b| b.text.split_whitespace().next());
                let mut symbols = if phrase { phrase_symbols(&cs, word_before, word_after, spans[..i].iter().all(|b| b.text.trim().is_empty())) } else { Vec::new() };
                // (not the end of a word that began in the piece before:
                // the s of "Bell" + "'s", or of an upright "Green’" + "s")
                let glued = i > 0 && !s.text.starts_with(char::is_whitespace) && {
                    let b = &spans[i - 1];
                    b.script == Script::Normal && s.left - b.right() < touch && b.text.ends_with(|c: char| c.is_alphanumeric() || "'’′-\u{2010}".contains(c))
                };
                if glued && symbols.first().is_some_and(|f| cs[..f.0].iter().all(|c| c.is_whitespace())) {
                    symbols.remove(0);
                }
                if !symbols.is_empty() {
                    let total: f32 = cs.iter().map(|&c| char_width(c)).sum();
                    let scale = if total > 0.0 { s.width / total } else { 0.0 };
                    let mut x = Vec::with_capacity(cs.len() + 1);
                    let mut at = s.left;
                    for &c in &cs {
                        x.push(at);
                        at += char_width(c) * scale;
                    }
                    x.push(s.right());
                    let first = toks.len();
                    let mut piece = |a: usize, b: usize, role: Role, italic: bool| {
                        let mut one = s.clone();
                        one.text = cs[a..b].iter().collect();
                        (one.left, one.width) = (x[a], x[b] - x[a]);
                        one.italic = italic;
                        if role == Role::Atom {
                            one.text = one.text.replace("''", "″").replace('\'', "′").replace('"', "″");
                            one.link = None;
                        }
                        toks.push(one);
                        roles.push(role);
                    };
                    let mut from = 0;
                    for (a, p, e) in symbols {
                        if cs[from..a].iter().any(|c| !c.is_whitespace()) {
                            piece(from, a, Role::Word, true);
                        }
                        piece(a, p, Role::Atom, true);
                        // (the punctuation behind it is punctuation, the
                        // hyphen of a compound a hyphen: neither is italic)
                        for (k, c) in cs.iter().enumerate().take(e).skip(p) {
                            piece(k, k + 1, if ",.;:?!".contains(*c) { Role::Punct } else { Role::Word }, false);
                        }
                        from = e;
                    }
                    if cs[from..].iter().any(|c| !c.is_whitespace()) {
                        piece(from, cs.len(), Role::Word, true);
                    }
                    if s.link.is_some() {
                        linked.push((first, toks.len()));
                    }
                    continue;
                }
                toks.push(s.clone());
                roles.push(Role::Word);
                continue;
            }
        }
        // where each character starts on the page
        let total: f32 = cs.iter().map(|&c| char_width(c)).sum();
        let scale = if total > 0.0 { s.width / total } else { 0.0 };
        let mut x = Vec::with_capacity(cs.len() + 1);
        let mut at = s.left;
        for &c in &cs {
            x.push(at);
            at += char_width(c) * scale;
        }
        x.push(s.right());
        let first = toks.len();
        // (in a linked piece the reference comes first, "(8.145a) by (1 +":
        // what follows words after it is not the reference)
        let (mut seen_number, mut reference_over) = (false, false);
        let cut = tokens(&cs, s.italic || bold);
        // ("(1 + ε" is no reference: after its number comes an operator)
        let sum: Vec<bool> = (0..cut.len())
            .map(|j| {
                let role = |k: usize| cut.get(k).map(|t| t.role);
                match cut[j].role {
                    Role::Number => matches!(role(j + 1), Some(Role::Loose | Role::Atom)),
                    Role::Open => role(j + 1) == Some(Role::Number) && matches!(role(j + 2), Some(Role::Loose | Role::Atom)),
                    _ => false,
                }
            })
            .collect();
        for (j, tok) in cut.into_iter().enumerate() {
            let mut piece = s.clone();
            piece.text = cs[tok.a..tok.b].iter().collect();
            // (a letter with its dot as one character: the letter, then the dot)
            if tok.role == Role::Atom && piece.text.chars().any(|c| dotted(c).is_some()) {
                piece.text = piece.text.chars().flat_map(|c| match dotted(c) { Some(l) => vec![l, '\u{307}'], None => vec![c] }).collect();
            }
            // (a figure with an accent, the 0̃ of a ket: written as it is to be)
            if tok.role == Role::Number && piece.text.chars().any(is_combining) {
                piece.tex = Some(crate::mathtex::chars_tex(&piece.text));
            }
            if (s.italic || bold) && tok.role != Role::Word {
                // primes typed as quotes
                piece.text = piece.text.replace("''", "″").replace('\'', "′").replace('"', "″");
            }
            piece.left = x[tok.a];
            piece.width = x[tok.b] - x[tok.a];
            // The star of the keyboard right behind a letter is that
            // letter's star, c* for the complex conjugate of c: a text font
            // draws it small and raised, as an exponent stands. (The star
            // of a formula font, "∗", is drawn on the line, and stays there.)
            if tok.role == Role::Loose && piece.text == "*" && s.script == Script::Normal {
                let base = toks.last().filter(|b| {
                    let t = b.text.trim();
                    roles.last() == Some(&Role::Atom) && b.script == Script::Normal && b.picture.is_none() && b.url.is_none() && piece.left - b.right() < touch
                        && !b.text.ends_with(char::is_whitespace)
                        && t.chars().filter(|c| c.is_alphabetic()).count() == 1
                        && t.chars().all(|c| c.is_alphabetic() || is_prime(c, true) || is_combining(c))
                        && !b.tex.as_deref().is_some_and(|x| x.contains('^'))
                });
                if let Some(b) = base {
                    let mut one = crate::mathtex::MSpan::new(doc, b);
                    // (primes typed as quotes, as they are read further on)
                    if one.atom.is_none() {
                        one.text = one.text.trim().replace("''", "″").replace('\'', "′").replace('"', "″");
                    }
                    let letter = crate::mathtex::build(&[one]);
                    if !letter.is_empty() {
                        let b = toks.last_mut().expect("the letter before the star");
                        b.tex = Some(format!("{letter}^{{*}}"));
                        b.width = piece.right() - b.left;
                        continue;
                    }
                }
            }
            // punctuation set in italics is punctuation all the same
            if s.italic && !matches!(tok.role, Role::Word | Role::Maybe) {
                piece.italic = tok.role == Role::Atom && piece.text.chars().any(char::is_alphabetic);
            }
            // a bar or a bracket between bold letters is not itself bold
            if bold && !piece.text.chars().any(|c| c.is_alphabetic() || "·×".contains(c)) {
                piece.bold = false;
            }
            toks.push(piece);
            // in linked text a number is the reference ("(2.28)"), not math
            if s.link.is_some() {
                // ("8.145a" is a word with figures in it)
                let figures = cs[tok.a..tok.b].iter().any(char::is_ascii_digit);
                match tok.role {
                    // (the piece may open with the bracket that closes the
                    // reference, whose number is the piece before)
                    Role::Close if tok.a == 0 || cs[..tok.a].iter().all(|c| c.is_whitespace()) => seen_number = true,
                    Role::Number => seen_number = true,
                    Role::Word if figures => seen_number = true,
                    Role::Word if seen_number => reference_over = true,
                    _ => {}
                }
            }
            let linked_number = s.link.is_some() && !reference_over && !sum[j] && matches!(tok.role, Role::Number | Role::Open | Role::Close | Role::Punct);
            roles.push(if linked_number { Role::Word } else { tok.role });
        }
        if s.link.is_some() {
            linked.push((first, toks.len()));
        }
    }
    let n = toks.len();
    let gap = |a: usize, b: usize| toks[b].left - toks[a].right();
    let text = |i: usize| toks[i].text.trim();

    // a lone italic letter between italic words is a word of the phrase
    // (the article "a"), not a variable
    for i in 0..n {
        let italic_word = |k: Option<usize>| k.is_some_and(|k| k < n && toks[k].italic && roles[k] == Role::Word);
        if roles[i] == Role::Atom && toks[i].italic && toks[i].script == Script::Normal && italic_word(i.checked_sub(1)) && italic_word(Some(i + 1)) {
            let l = toks[i].text.trim();
            let (prev, next) = (toks[i - 1].text.split_whitespace().last(), toks[i + 1].text.split_whitespace().next());
            let symbol = l.chars().count() == 1 && l.chars().next().is_some_and(|c| symbol_word(c, false, "", prev, next, false));
            if !symbol {
                roles[i] = Role::Word;
            }
        }
    }
    // two or three italic letters: symbols ("kR") unless a common word;
    // three need math right beside them
    for i in 0..n {
        if roles[i] != Role::Maybe {
            continue;
        }
        // "is", "Is" — but "iS" is a symbol
        let w = text(i);
        let mathy = |k: usize| !matches!(roles[k], Role::Word | Role::Punct | Role::Marker | Role::Maybe);
        let beside = (i > 0 && mathy(i - 1) && (roles[i - 1] == Role::Atom || gap(i - 1, i) < touch))
            || (i + 1 < n && mathy(i + 1) && (roles[i + 1] == Role::Atom || gap(i, i + 1) < touch));
        let symbol = !is_stop(w) && (w.chars().count() == 2 || beside);
        roles[i] = if symbol { Role::Atom } else { Role::Word };
    }

    // stretches without a word
    let mut kinds = vec![K::Text; n];
    let mut lo = 0;
    while lo < n {
        if matches!(roles[lo], Role::Word | Role::Marker) {
            if roles[lo] == Role::Marker {
                kinds[lo] = K::Marker;
            }
            lo += 1;
            continue;
        }
        let mut hi = lo;
        while hi < n && !matches!(roles[hi], Role::Word | Role::Marker) {
            hi += 1;
        }
        // cut at punctuation that ends a clause: followed by a space, and
        // not inside brackets ("⟨x′, y′|" stays whole)
        let ket_closes_later = |k: usize| {
            (k + 1..hi).find(|&m| is_rangle(text(m)) || is_langle(text(m))).is_some_and(|m| is_rangle(text(m)))
        };
        let mut depth = 0i32;
        let mut start = lo;
        for k in lo..hi {
            match (roles[k], text(k)) {
                (Role::Open, _) => depth += 1,
                (Role::Close, _) => depth = (depth - 1).max(0),
                (_, t) if is_langle(t) => depth += 1,
                (_, t) if is_rangle(t) => depth = (depth - 1).max(0),
                (_, "|") => {
                    if ket_closes_later(k) {
                        depth += 1
                    } else {
                        depth = (depth - 1).max(0)
                    }
                }
                (Role::Punct, t) => {
                    let ends = k + 1 == hi || gap(k, k + 1) > touch;
                    if depth == 0 && (ends || matches!(t, ":" | "?")) {
                        segment(&toks, &mut roles, &mut kinds, start, k, touch);
                        start = k + 1;
                    }
                }
                _ => {}
            }
        }
        segment(&toks, &mut roles, &mut kinds, start, hi, touch);
        lo = hi;
    }
    if std::env::var("PDF2MD_TMDEBUG").is_ok() && (0..n).any(|i| kinds[i] == K::Text && roles[i] != Role::Word && toks[i].text.chars().any(|c| is_sure(c) || c == '′')) || std::env::var("PDF2MD_TMDEBUG").is_ok_and(|v| v == "2") && (0..n).any(|i| kinds[i] == K::Text && toks[i].italic && toks[i].text.trim().chars().count() <= 3) {
        let line: Vec<String> = (0..n)
            .map(|i| {
                let t: String = if roles[i] == Role::Word { toks[i].text.chars().map(|c| if c.is_alphabetic() { 'w' } else { c }).collect() } else { toks[i].text.clone() };
                format!("{t}‹{:?}{}{}{}›", roles[i], if kinds[i] == K::Math { "*" } else { "" }, if toks[i].italic { "i" } else { "" }, if toks[i].bold { "b" } else { "" })
            })
            .collect();
        eprintln!("TM {}", line.join(" "));
    }
    // a raised number after a bracket that is no math: a footnote marker
    for &k in &after_close {
        if k < n && kinds[k] == K::Math && (k == 0 || kinds[k - 1] != K::Math) {
            kinds[k] = K::Marker;
        }
    }
    // "… 2j" / "+ 1 …": a formula that goes on in the next line starts
    // with its operator there, and is math by that
    let sign = |k: usize| roles[k] == Role::Loose && matches!(text(k), "+" | "−" | "-");
    if n >= 2 && kinds[0] == K::Text && sign(0) && roles[1] == Role::Number && kinds[1] == K::Text {
        kinds[0] = K::Math;
        kinds[1] = K::Math;
    }
    if n >= 2 && kinds[n - 1] == K::Text && sign(n - 1) && kinds[n - 2] == K::Math {
        kinds[n - 1] = K::Math;
    }
    // a number is one piece: "1.5", not "1 . 5"
    for k in 0..n {
        if kinds[k] == K::Math && roles[k] == Role::Number && toks[k].tex.is_none() && toks[k].script == Script::Normal {
            let number = toks[k].text.trim().to_string();
            toks[k].tex = Some(number);
        }
    }
    // a script with nothing before it to stand on ("cm" and a raised −1)
    for k in 0..n {
        let s = &toks[k];
        if kinds[k] == K::Math && s.script != Script::Normal && s.tex.is_none() && (k == 0 || kinds[k - 1] != K::Math) && (k + 1 == n || kinds[k + 1] != K::Math) {
            let mut flat = crate::mathtex::MSpan::new(doc, s);
            flat.atom = None;
            let t = crate::mathtex::build(&[flat]);
            if !t.is_empty() {
                toks[k].tex = Some(format!("{{}}{}{{{t}}}", if s.script == Script::Super { '^' } else { '_' }));
            }
        }
    }
    // PDF2MD_TMDEBUG=3: the lines that have an index with nothing to stand on
    if std::env::var("PDF2MD_TMDEBUG").is_ok_and(|v| v == "3") && toks.iter().any(|t| t.tex.as_deref().is_some_and(|x| x.starts_with("{}"))) {
        let line: Vec<String> = (0..n)
            .map(|i| {
                let t: String = if roles[i] == Role::Word { toks[i].text.chars().map(|c| if c.is_alphabetic() { 'w' } else { c }).collect() } else { toks[i].text.clone() };
                format!("{t}‹{:?}{}{}{}{}›", roles[i], if kinds[i] == K::Math { "*" } else { "" }, if toks[i].italic { "i" } else { "" }, if toks[i].bold { "b" } else { "" }, match toks[i].script { Script::Super => "^", Script::Sub => "_", _ => "" })
            })
            .collect();
        eprintln!("TM {}", line.join(" "));
    }
    // a linked piece of text says where it links once, after its last word
    for (a, b) in linked {
        let last = (a..b).rev().find(|&k| kinds[k] == K::Text);
        for (k, t) in toks.iter_mut().enumerate().take(b).skip(a) {
            if Some(k) != last {
                t.link = None;
                t.link_top = None;
            }
        }
    }
    // two or three italic letters that are symbols: one token each
    let mut out_t = Vec::with_capacity(n);
    let mut out_k = Vec::with_capacity(n);
    for (s, k) in toks.into_iter().zip(kinds) {
        // a prime goes with the symbol before it: a″ is "a''"
        let primes = !s.text.trim().is_empty() && s.text.trim().chars().all(|c| "′″‴".contains(c));
        if k == K::Math && primes && out_k.last() == Some(&K::Math) {
            let p: &mut Span = out_t.last_mut().expect("as many spans as kinds");
            if p.tex.is_none() && p.script == Script::Normal && s.script == Script::Normal {
                p.text = format!("{}{}", p.text.trim_end(), s.text.trim());
                p.width = s.right() - p.left;
                continue;
            }
        }
        let letters = s.text.trim().chars().count();
        if k == K::Math && (s.italic || s.bold) && s.tex.is_none() && letters > 1 && s.text.trim().chars().all(char::is_alphabetic) {
            let w = s.width / letters as f32;
            for (j, c) in s.text.trim().chars().enumerate() {
                let mut one = s.clone();
                one.text = c.to_string();
                one.left = s.left + w * j as f32;
                one.width = w;
                out_t.push(one);
                out_k.push(K::Math);
            }
        } else {
            out_t.push(s);
            out_k.push(k);
        }
    }
    (out_t, out_k)
}

/// One stretch `a..b` between clause-ending punctuation: a formula if,
/// with the prose around it taken off (brackets around the whole, an
/// unmatched bracket, punctuation, a number or letter that only stands
/// next to it), something in it is surely math.
fn segment(toks: &[Span], roles: &mut [Role], kinds: &mut [K], mut a: usize, mut b: usize, touch: f32) {
    let gap = |i: usize, j: usize| toks[j].left - toks[i].right();
    let text = |i: usize| toks[i].text.trim();
    // an operator or bracket holds what stands next to it, even across a space
    let holds = |i: usize, roles: &[Role]| {
        matches!(roles[i], Role::Open | Role::Close | Role::Loose) || (roles[i] == Role::Atom && text(i).chars().all(is_operator) && !text(i).is_empty())
    };
    loop {
        if a >= b {
            return;
        }
        // which round and square brackets have their partner
        let mut matched = vec![false; b - a];
        let mut stack: Vec<usize> = Vec::new();
        for k in a..b {
            match roles[k] {
                Role::Open => stack.push(k),
                Role::Close => {
                    if let Some(o) = stack.pop() {
                        matched[o - a] = true;
                        matched[k - a] = true;
                    }
                }
                _ => {}
            }
        }
        // a bracket without its partner, inside: prose around two formulas
        // ("l (k fixed)")
        if let Some(k) = (a + 1..b.saturating_sub(1)).find(|&k| matches!(roles[k], Role::Open | Role::Close) && !matched[k - a]) {
            segment(toks, roles, kinds, a, k, touch);
            segment(toks, roles, kinds, k + 1, b, touch);
            return;
        }
        let whole = roles[a] == Role::Open && roles[b - 1] == Role::Close && {
            // the first bracket's partner is the last token
            let mut d = 0;
            let mut partner = a;
            for (k, role) in roles.iter().enumerate().take(b).skip(a) {
                match role {
                    Role::Open => d += 1,
                    Role::Close => {
                        d -= 1;
                        if d == 0 {
                            partner = k;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            partner == b - 1
        };
        let first_goes = match roles[a] {
            Role::Punct => true,
            Role::Open | Role::Close => whole || !matched[0],
            Role::Number | Role::Letter | Role::Func | Role::Loose => a + 1 >= b || !(gap(a, a + 1) < touch || holds(a + 1, roles)) || matches!(roles[a + 1], Role::Punct),
            _ => false,
        };
        let last_goes = match roles[b - 1] {
            Role::Punct => true,
            Role::Open | Role::Close => whole || !matched[b - 1 - a],
            Role::Func => true,
            Role::Number | Role::Letter | Role::Loose => b - 1 == a || !(gap(b - 2, b - 1) < touch || holds(b - 2, roles)) || matches!(roles[b - 2], Role::Punct),
            _ => false,
        };
        if !first_goes && !last_goes {
            break;
        }
        if first_goes {
            a += 1;
        }
        if last_goes && b > a {
            b -= 1;
        }
    }
    if (a..b).any(|k| roles[k] == Role::Atom) {
        for k in kinds.iter_mut().take(b).skip(a) {
            *k = K::Math;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::blocks::{line_inlines, Stats};
    use crate::emit::render_inlines;
    use crate::layout::{char_width, Doc, Font, Line, Script, Span};

    /// A line from pieces: (text, style) with style "" (upright), "i"
    /// (italic), "b" (bold) or "^" (a small raised piece).
    fn line(pieces: &[(&str, &str)]) -> String {
        let doc = Doc {
            fonts: vec![
                Font { size: 22.0, family: "TimesNewRomanPSMT".into(), math: false, color: [0; 3] },
                Font { size: 17.0, family: "TimesNewRomanPSMT".into(), math: false, color: [0; 3] },
            ],
            pages: Vec::new(),
            body_size: 22.0,
            sideways: Vec::new(),
            gutter: None,
            column_offset: 0.0,
        };
        let st = Stats {
            left: 100.0,
            right: 900.0,
            body: 22.0,
            spacing: 26.0,
            chapter_size: None,
            section_size: None,
            toc_pages: Default::default(),
            hyphenated: Default::default(),
            words: Default::default(),
            article: false,
            indents: false,
            wide: None,
        };
        let mut x = 100.0;
        let mut spans = Vec::new();
        for &(text, style) in pieces {
            let raised = style == "^";
            let size = if raised { 17.0 } else { 22.0 };
            let width: f32 = text.chars().map(char_width).sum::<f32>() * size;
            spans.push(Span {
                text: text.into(),
                left: x,
                top: if raised { 96.0 } else { 100.0 },
                width,
                height: size,
                font: raised as usize,
                bold: style == "b",
                italic: style == "i",
                script: if raised { Script::Super } else { Script::Normal },
                overline: false,
                styles: Vec::new(),
                picture: None,
                tex: None,
                link: None,
                url: None,
                url_text: None,
                link_top: None,
                image_key: None,
            });
            x += width;
        }
        let l = Line { top: 100.0, left: 100.0, right: x, size: 22.0, col: 0, bars: Vec::new(), spans };
        render_inlines(&line_inlines(&doc, &l, &st))
    }

    #[test]
    fn signs_and_accents_from_odd_places_of_an_ebooks_fonts() {
        // Sakurai: "˂" for "<", the ohm sign, half an integral sign
        assert_eq!(line(&[("and ", ""), ("V", "i"), ("(", ""), ("r", "i"), (")", ""), (" ˂ 0 everywhere", "")]), "and $`V ( r ) < 0`$ everywhere");
        assert_eq!(line(&[("the element ", ""), ("d", "i"), ("\u{2126}; clearly", "")]), "the element $`d \\Omega`$; clearly");
        assert_eq!(line(&[("[", ""), ("σ", "i"), (" = ⌠(", ""), ("dσ", "i"), ("/", ""), ("d", "i"), ("Ω)", ""), ("d", "i"), ("Ω]", "")]), "[$`\\sigma = \\int ( d \\sigma / d \\Omega ) d \\Omega`$]");
        // accents: in one character with the letter, behind it, or at the
        // head of the next piece
        assert_eq!(line(&[("state |", ""), ("ᾶ", ""), ("⟩", ""), (", that is", "")]), "state $`| \\tilde{\\alpha} \\rangle`$, that is");
        assert_eq!(line(&[("momentum ", ""), ("p", "b"), (" = ", ""), ("p", "i"), ("ẑ, that is", "")]), "momentum $`\\mathbf{p} = p \\hat{z}`$, that is");
        assert_eq!(line(&[("presence of ", ""), ("A", "b"), ("\u{303} must satisfy", "")]), "presence of $`\\mathbf{\\tilde{A}}`$ must satisfy");
        assert_eq!(line(&[("the left by C˜", ""), (".", ""), (" The result is", "")]), "the left by C\u{303}. The result is");
        assert_eq!(line(&[("only if |0\u{303}", ""), ("⟩", ""), (" coincides", "")]), "only if $`| \\tilde{0} \\rangle`$ coincides");
        // the star of the keyboard behind a letter is raised, as the text
        // font draws it
        assert_eq!(line(&[("is postulated to be ", ""), ("c*", "i"), ("⟨", ""), ("α", "i"), ("|, ", ""), ("not c", "i"), ("⟨", ""), ("α", "i"), ("|, which is", "")]), "is postulated to be $`c^{*} \\langle \\alpha |`$, _not_ $`c \\langle \\alpha |`$, which is");
        assert_eq!(line(&[("difference ", ""), ("a′", "i"), (" − ", ""), ("a″*", "i"), (" that appears", "")]), "difference $`a' - a''^{*}`$ that appears");
        assert_eq!(line(&[("that ", ""), ("ψ", "i"), ("*(", ""), ("x", "b"), (", −", ""), ("t", "i"), (") is the", "")]), "that $`\\psi^{*} ( \\mathbf{x} , - t )`$ is the");
        assert_eq!(line(&[("of ", ""), ("z", "i"), (" and ", ""), ("z", "i"), ("* using ", ""), ("x", "i"), (" = (", ""), ("z", "i"), ("+", ""), ("z", "i"), ("*)/2 and", "")]), "of $`z`$ and $`z^{*}`$ using $`x = ( z + z^{*} ) / 2`$ and");
        // a prime typed as an apostrophe behind the letter of a formula
        assert_eq!(line(&[("or ", ""), ("ϕ", ""), ("*(−", ""), ("p", "b"), ("')", ""), (" in the", "")]), "or $`\\phi^{*} ( - \\mathbf{p'} )`$ in the");
        assert_eq!(line(&[("in terms of |", ""), ("a", "i"), ("'", ""), ("⟩", ""), (" and ", ""), ("F", "i"), ("’’’(0) = 1", ""), (", then", "")]), "in terms of $`| a' \\rangle`$ and $`F''' ( 0 ) = 1`$, then");
        assert_eq!(line(&[("the ", ""), ("A", "i"), ("'s and the ‘", ""), ("b", "i"), ("’ state", "")]), "the $`A`$'s and the ‘$`b`$’ state");
        // (a star that follows a word or stands alone is a mark of the text)
        assert_eq!(line(&[("the value* is", "")]), "the value\\* is");
        // the lone letter that ends an italic phrase before a relation
        assert_eq!(line(&[("at ", ""), ("some time t", "i"), (" = −", ""), ("δt", "i"), (" is", "")]), "at _some time_ $`t = - \\delta t`$ is");
        assert_eq!(line(&[("for ", ""), ("any j", "i"), (" (integer or not)", "")]), "for _any_ $`j`$ (integer or not)");
        // a star set on the line stays on the line (the book's own way of
        // writing a complex conjugate here), in the formula
        assert_eq!(line(&[("However, ", ""), ("ψ", "i"), ("∗", ""), ("(", ""), ("x", "b"), (", −", ""), ("t", "i"), (") is a solution", "")]), "However, $`\\psi * ( \\mathbf{x} , - t )`$ is a solution");
    }

    #[test]
    fn a_letter_that_stands_as_a_word_of_an_italic_phrase_is_a_symbol() {
        // a statement in italics throughout: its operators are in the
        // typeface of its words
        assert_eq!(line(&[("Theorem 1 ", "b"), ("The eigenvalues of a Hermitian operator A are real; the", "i")]), "**Theorem 1** _The eigenvalues of a Hermitian operator_ $`A`$ _are real; the_");
        assert_eq!(line(&[("Suppose that A and B are", "i")]), "_Suppose that_ $`A`$ _and_ $`B`$ _are_");
        assert_eq!(line(&[("Knowing U, we may construct a", "i")]), "_Knowing_ $`U`$, _we may construct a_");
        assert_eq!(line(&[("is independent of m and m', and q.", "i")]), "_is independent of_ $`m`$ _and_ $`m'`$, _and_ $`q`$.");
        assert_eq!(line(&[("eigenstate of H with eigenvalue", "i"), (" ", ""), ("E", "i")]), "_eigenstate of_ $`H`$ _with eigenvalue_ $`E`$");
        assert_eq!(line(&[("commute with H.", "i"), (" Then the", "")]), "_commute with_ $`H`$. Then the");
        assert_eq!(line(&[("A is Hermitian and A commutes with it", "i")]), "$`A`$ _is Hermitian and_ $`A`$ _commutes with it_");
        // the letter of a compound
        assert_eq!(line(&[("for short an ", ""), ("x-polarized light", "i"), (", has", "")]), "for short an $`x`$-_polarized light_, has");
        // letters alone are a list of symbols, the "a" among them too
        assert_eq!(line(&[("where ", ""), ("k, a, q", "i"), (", and", "")]), "where $`k`$, $`a`$, $`q`$, and");
        // the article, "I", an initial, a journal's series, what names an
        // item, the label of a list, a page: words
        assert_eq!(line(&[("A catalogue of a new kind, which I made", "i")]), "_A catalogue of a new kind, which I made_");
        assert_eq!(line(&[("there exists a", "i"), (" unitary ", ""), ("operator", "i")]), "_there exists a_ unitary _operator_");
        assert_eq!(line(&[("Phys. Rev. D", "i"), (" ", ""), ("12", "b"), (", 3", "")]), "_Phys. Rev. D_ **12**, 3");
        assert_eq!(line(&[("in ", ""), ("Am. J. Phys.", "i"), (" and ", ""), ("Proc. R. Soc. London, Ser. A", "i")]), "in _Am. J. Phys._ and _Proc. R. Soc. London, Ser. A_");
        assert_eq!(line(&[("Speakable by John S. Bell", "i")]), "_Speakable by John S. Bell_");
        assert_eq!(line(&[("Option A:", "i"), (" the first", "")]), "_Option A:_ the first");
        assert_eq!(line(&[("b. Show that it holds", "i")]), "_b. Show that it holds_");
        assert_eq!(line(&[("as shown on p. 279 and in part b", "i")]), "_as shown on p. 279 and in part b_");
        assert_eq!(line(&[("that is, i. e. always", "i")]), "_that is, i. e. always_");
        assert_eq!(line(&[("Translator’", ""), ("s Note", "i")]), "Translator’_s Note_");
        assert_eq!(line(&[("by ", ""), ("x-ray scattering", "i")]), "by _x-ray scattering_");
    }

    #[test]
    fn a_piece_in_two_weights_is_cut_where_the_weight_changes() {
        let piece = |text: &str, styles: &[u8]| Span {
            text: text.into(),
            left: 100.0,
            top: 100.0,
            width: 30.0,
            height: 22.0,
            font: 0,
            bold: true,
            italic: true,
            script: Script::Normal,
            overline: false,
            styles: styles.to_vec(),
            picture: None,
            tex: None,
            link: None,
            url: None,
            url_text: None,
            link_top: None,
            image_key: None,
        };
        // "dx′": an italic d, a bold upright x, an italic prime
        let cut = super::by_weight(&[piece("dx′", &[2, 1, 2])]);
        assert_eq!(cut.iter().map(|s| (s.text.as_str(), s.bold, s.italic)).collect::<Vec<_>>(), [("d", false, true), ("x′", true, false)]);
        // "x′" alone: one piece, bold and upright
        let cut = super::by_weight(&[piece("x′", &[1, 2])]);
        assert_eq!(cut.iter().map(|s| (s.text.as_str(), s.bold, s.italic)).collect::<Vec<_>>(), [("x′", true, false)]);
        // (a piece in one weight, or one whose marks do not fit its text, stays)
        assert_eq!(super::by_weight(&[piece("dx′", &[])]).len(), 1);
    }

    #[test]
    fn a_bra_ket_in_a_sentence_is_one_formula() {
        // Sakurai [p. 19]: pieces by typeface, as the PDF gives them
        assert_eq!(
            line(&[("exactly ", ""), ("N", "i"), ("2", "^"), ("  numbers  of  form ", ""), ("⟨", ""), ("a″", "i"), ("|", ""), ("X", "i"), ("|", ""), ("a′", "i"), ("⟩", ""), (",  where ", ""), ("N", "i"), ("  is  the", "")]),
            "exactly $`N^{2}`$ numbers of form $`\\langle a'' | X | a' \\rangle`$, where $`N`$ is the"
        );
    }

    #[test]
    fn words_stay_words() {
        assert_eq!(line(&[("is an ", ""), ("x", "i"), ("-polarized beam, which is ", ""), ("not", "i"), (" a", "")]), "is an $`x`$-polarized beam, which is _not_ a");
        assert_eq!(line(&[("(see part b and Figure 3) in 1925, a", "")]), "(see part b and Figure 3) in 1925, a");
        assert_eq!(line(&[("the kets (", ""), ("x", "i"), (") and ", ""), ("y", "i"), (", ", ""), ("z", "i"), (".", "")]), "the kets ($`x`$) and $`y`$, $`z`$.");
    }

    #[test]
    fn numbers_and_upright_letters_go_with_the_math_beside_them() {
        assert_eq!(line(&[("atoms with Z = 2 and ", ""), ("l", "i"), (" = 0, so", "")]), "atoms with $`Z = 2`$ and $`l = 0`$, so");
        assert_eq!(line(&[("a 2 × 2 matrix ", ""), ("f", "i"), ("(", ""), ("x", "i"), (", ", ""), ("y", "i"), (") of", "")]), "a $`2 \\times 2`$ matrix $`f ( x , y )`$ of");
        assert_eq!(line(&[("vector ", ""), ("x′", "b"), (" and ", ""), ("kR", "i"), (" ≫ 1 here", "")]), "vector $`\\mathbf{x'}`$ and $`k R \\gg 1`$ here");
        // the hyphen of a compound: at a line's end, and left hanging
        assert_eq!(line(&[("in the ", ""), ("z", "i"), ("-", "")]), "in the $`z`$\u{2010}");
        assert_eq!(line(&[("the ", ""), ("x", "i"), ("- and ", ""), ("y", "i"), ("-components", "")]), "the $`x`$- and $`y`$-components");
    }
}

//! Write the chapters as Markdown files.

use crate::progress::Step;
use crate::{page_label, Block, Book, Inline, Note};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Escape characters that Markdown would otherwise treat as formatting.
/// Plain text escaped for Markdown (for link texts built elsewhere).
pub fn escape_text(t: &str) -> String {
    escape(t)
}

fn escape(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for (i, c) in t.char_indices() {
        match c {
            '\\' | '*' | '_' | '`' | '$' => {
                s.push('\\');
                s.push(c);
            }
            // (a bracket that a reader would take for a link's: "[He](2s)²",
            // an electron configuration, is no link to "2s")
            '[' if t[i + 1..].find(']').is_some_and(|k| !t[i + 1..i + 1 + k].contains('[') && t[i + 2 + k..].starts_with('(')) => s.push_str("\\["),
            '<' => s.push_str("&lt;"),
            '>' => s.push_str("&gt;"),
            c => s.push(c),
        }
    }
    s
}

/// How formulas are written: the two forms inside which GitHub leaves the
/// LaTeX alone. In `$…$` and `$$…$$` it reads the LaTeX as Markdown first
/// ("*" and "_" become italics, `\\`, `\{` and `\,` lose their backslash),
/// and takes no `$` for a formula that has a letter, a digit, a hyphen or a
/// quotation mark right beside it.
///
/// A reader that knows only `$…$` and `$$…$$` (most Markdown programs)
/// shows these two forms as program code, so the book can be written
/// that way instead: [`MathForm::Dollar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MathForm {
    /// ``$`…`$`` and a ```` ```math ```` block, an equation's number as
    /// text behind it: right on GitHub, and read by GitLab and mdBun
    #[default]
    GitHub,
    /// `$…$` and `$$…$$`, an equation's number as `\tag{…}`
    Dollar,
}

impl MathForm {
    /// "github" or "standard", as the choice is kept and given on the
    /// command line.
    pub fn named(name: &str) -> Option<MathForm> {
        match name.trim().to_lowercase().as_str() {
            "github" => Some(MathForm::GitHub),
            "standard" | "dollar" | "latex" => Some(MathForm::Dollar),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            MathForm::GitHub => "github",
            MathForm::Dollar => "standard",
        }
    }

    /// The form for a reader started with `command`, if that program is
    /// known to show math only between `$` (None: not known, no advice).
    pub fn for_reader(command: &str) -> Option<MathForm> {
        let program = command.split_whitespace().next()?;
        let program = program.rsplit('/').next().unwrap_or(program).to_lowercase();
        DOLLAR_ONLY.contains(&program.as_str()).then_some(MathForm::Dollar)
    }
}

/// Programs that show math only between `$` and `$$` (their commands):
/// VS Code and its builds, Obsidian, Typora, MarkText, Zettlr, ghostwriter,
/// Joplin, Logseq, pandoc.
const DOLLAR_ONLY: [&str; 13] =
    ["code", "code-oss", "codium", "vscodium", "code-insiders", "obsidian", "typora", "marktext", "zettlr", "ghostwriter", "joplin", "logseq", "pandoc"];

static FORM: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Write formulas in this form from now on (for the whole program).
pub fn set_math_form(form: MathForm) {
    FORM.store(form as u8, std::sync::atomic::Ordering::Relaxed);
}

// (one list for each thread: a book is written by the thread that read
// it, and tests that write books side by side keep their own)
thread_local! {
    /// The LaTeX, as converted, of the equations the reader has corrected
    /// by hand (the `was` of each `pdf2md:fix` and `pdf2md:gone` mark), for
    /// the book being written: see [`rule_stays`].
    static FIXED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Tell which equations of the book that is written next were corrected
/// by hand.
pub(crate) fn set_fixed(user: &crate::userdata::UserData) {
    FIXED.with_borrow_mut(|f| *f = user.eqs.iter().map(|e| e.was.clone()).collect());
}

/// Is this block, written from what the rules built, one the reader has
/// corrected? Then it is written so again, though a second reading would
/// take its place: the correction is of that LaTeX and finds it by it.
fn rule_stays(block: &str) -> bool {
    FIXED.with_borrow(|f| f.iter().any(|was| [(DISPLAY_OPEN, DISPLAY_CLOSE), ("$$\n", "\n$$")].iter().any(|(open, close)| block.contains(&format!("{open}{was}{close}")))))
}

pub fn math_form() -> MathForm {
    if FORM.load(std::sync::atomic::Ordering::Relaxed) == MathForm::Dollar as u8 {
        MathForm::Dollar
    } else {
        MathForm::GitHub
    }
}

pub const MATH_OPEN: &str = "$`";
pub const MATH_CLOSE: &str = "`$";
pub const DISPLAY_OPEN: &str = "```math\n";
pub const DISPLAY_CLOSE: &str = "\n```";

/// How an equation's number is written: behind the equation, as text.
/// (`\tag{…}` would set it at the right margin, but GitHub breaks an
/// equation that has one into a column of single symbols.)
pub const NUMBER_OPEN: &str = "\\qquad \\text{(";
pub const NUMBER_CLOSE: &str = ")}";

/// `\tag{N}` and `\tag*{N}` of a formula, written as its number (see
/// [`NUMBER_OPEN`]).
fn numbers_as_text(latex: &str) -> String {
    let mut out = String::with_capacity(latex.len() + 16);
    let mut rest = latex;
    while let Some((i, len)) = ["\\tag*{", "\\tag{"].iter().filter_map(|p| rest.find(p).map(|i| (i, p.len()))).min() {
        let after = &rest[i + len..];
        let Some(end) = after.find('}') else { break };
        out.push_str(&rest[..i]);
        out.push_str(&format!("{NUMBER_OPEN}{}{NUMBER_CLOSE}", &after[..end]));
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

/// A displayed formula as written. (GitHub adds a third "\" to a line of
/// it that ends in `\\`, which starts the next row with a space of its
/// own: a blank behind the `\\` keeps the row break as it is.)
fn display(latex: &str, form: MathForm) -> String {
    if form == MathForm::Dollar {
        return format!("$$\n{latex}\n$$\n\n");
    }
    let latex = numbers_as_text(latex);
    let lines: Vec<String> = latex.lines().map(|l| if l.ends_with("\\\\") { format!("{l} ") } else { l.to_string() }).collect();
    format!("{DISPLAY_OPEN}{}{DISPLAY_CLOSE}\n\n", lines.join("\n"))
}

/// A number right behind a formula is part of it ("$t =$0" is "$t = 0$"):
/// viewers do not take a "$" with a digit behind it for the end of a
/// formula (it could be a price), and would show the LaTeX as it is.
/// A formula read from a picture is left as read (it may be corrected by
/// hand); there a space parts the two.
fn numbers_into_formulas(mut inl: Vec<Inline>) -> Vec<Inline> {
    // (and a number before a formula that begins with a sign waiting for
    // its first side, "0 $= k_μ Δ^μ$": it is that side)
    for i in 1..inl.len() {
        let (before, after) = inl.split_at_mut(i);
        let (Some(Inline::Text(t)), Inline::Math(m)) = (before.last_mut(), &mut after[0]) else { continue };
        const WAITING: [&str; 16] = ["=", "<", ">", "\\to ", "\\sim ", "\\simeq ", "\\approx ", "\\equiv ", "\\neq ", "\\geq ", "\\leq ", "\\ll ", "\\gg ", "\\times ", "\\otimes ", "\\oplus "];
        let padded = format!("{} ", m.trim_start());
        if !WAITING.iter().any(|w| padded.starts_with(w)) {
            continue;
        }
        let kept = t.trim_end();
        let digits = kept.chars().rev().take_while(char::is_ascii_digit).count();
        let cut = kept.len() - digits;
        if digits == 0 || !(cut == 0 || kept[..cut].ends_with(' ')) {
            continue;
        }
        *m = format!("{} {}", &kept[cut..], m.trim_start());
        *t = t[..cut].to_string();
    }
    for i in 1..inl.len() {
        let read = i >= 2 && matches!(inl[i - 2], Inline::Source(_));
        let (before, after) = inl.split_at_mut(i);
        let (Some(Inline::Math(m)), Inline::Text(t)) = (before.last_mut(), &mut after[0]) else { continue };
        // (after a sign that waits for its other side, "x =" or "b →", the
        // number is that side, though a space parts them)
        const WAITING: [&str; 19] = ["=", "<", ">", "\\to", "\\sim", "\\simeq", "\\approx", "\\equiv", "\\neq", "\\geq", "\\leq", "\\ll", "\\gg", "\\propto", "\\rightarrow", "\\cong", "\\times", "\\otimes", "\\oplus"];
        let waits = !read && WAITING.iter().any(|w| m.trim_end().ends_with(w));
        if waits && t.starts_with(' ') && t[1..].starts_with(|c: char| c.is_ascii_digit()) {
            t.remove(0);
        }
        if !t.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        if read {
            t.insert(0, ' ');
            continue;
        }
        // the digits, and a decimal point between digits
        let chars: Vec<char> = t.chars().collect();
        let n = (0..chars.len())
            .take_while(|&k| chars[k].is_ascii_digit() || (chars[k] == '.' && chars.get(k + 1).is_some_and(char::is_ascii_digit)))
            .count();
        // (under a root sign that ends the formula, "1/√" and then "2")
        *m = match m.trim().strip_suffix("\\surd") {
            Some(before) => format!("{} \\sqrt{{{}}}", before.trim_end(), &t[..n]).trim_start().to_string(),
            None => format!("{} {}", m.trim(), &t[..n]),
        };
        *t = t[n..].to_string();
    }
    inl
}

/// `\left` and `\right` have to pair within one cell of a formula set in
/// rows (between two "&" or line ends): a tall bracket that opens in one
/// cell and closes in another, or does not close, stops the whole formula
/// from rendering. Such a bracket is written at its plain size (an
/// invisible one, `\left.`, is dropped).
fn paired_in_cells(latex: &str) -> String {
    if !latex.contains("\\left") && !latex.contains("\\right") {
        return latex.to_string();
    }
    // the pieces: "\left(", "\right\}", "&", "\\\\", "\begin{…}", "\end{…}", anything else
    let mut pieces: Vec<String> = Vec::new();
    let b = latex.as_bytes();
    let mut i = 0;
    let mut plain = String::new();
    let delimiter = |from: usize| -> usize {
        let mut k = from;
        while k < b.len() && b[k] == b' ' {
            k += 1;
        }
        if k < b.len() && b[k] == b'\\' {
            let mut e = k + 1;
            while e < b.len() && b[e].is_ascii_alphabetic() {
                e += 1;
            }
            if e == k + 1 && e < b.len() {
                e += 1;
            }
            e
        } else if k < b.len() {
            k + latex[k..].chars().next().map_or(1, char::len_utf8)
        } else {
            k
        }
    };
    while i < b.len() {
        let rest = &latex[i..];
        let word = |w: &str| rest.starts_with(w) && !rest[w.len()..].starts_with(|c: char| c.is_ascii_alphabetic());
        let end = if word("\\left") {
            delimiter(i + 5)
        } else if word("\\right") {
            delimiter(i + 6)
        } else if rest.starts_with("\\begin{") || rest.starts_with("\\end{") {
            i + rest.find('}').map_or(rest.len(), |k| k + 1)
        } else if rest.starts_with("\\\\") {
            i + 2
        } else if rest.starts_with(['&', '{', '}']) {
            i + 1
        } else if rest.starts_with('\\') {
            // (any other command, or an escaped sign: not looked into)
            plain.push_str(&rest[..rest.chars().take(2).map(char::len_utf8).sum::<usize>().min(rest.len())]);
            i += rest.chars().take(2).map(char::len_utf8).sum::<usize>().min(rest.len());
            continue;
        } else {
            let n = rest.chars().next().map_or(1, char::len_utf8);
            plain.push_str(&rest[..n]);
            i += n;
            continue;
        };
        if !plain.is_empty() {
            pieces.push(std::mem::take(&mut plain));
        }
        pieces.push(latex[i..end].to_string());
        i = end;
    }
    if !plain.is_empty() {
        pieces.push(plain);
    }
    // each scope (the formula, each environment in it) has the tall
    // brackets open in its present cell
    let mut scopes: Vec<Vec<usize>> = vec![Vec::new()];
    let mut loose: Vec<usize> = Vec::new();
    for (k, p) in pieces.iter().enumerate() {
        if p.starts_with("\\left") && !p.starts_with("\\leftarrow") && !p.starts_with("\\leftrightarrow") {
            scopes.last_mut().unwrap().push(k);
        } else if p.starts_with("\\right") && !p.starts_with("\\rightarrow") && !p.starts_with("\\rightleftarrows") {
            if scopes.last_mut().unwrap().pop().is_none() {
                loose.push(k);
            }
        } else if p == "&" || p == "\\\\" {
            loose.append(scopes.last_mut().unwrap());
        } else if p.starts_with("\\begin{") || p == "{" {
            // (a group in braces is closed in itself as an environment is)
            scopes.push(Vec::new());
        } else if p.starts_with("\\end{") || p == "}" {
            loose.append(scopes.last_mut().unwrap());
            if scopes.len() > 1 {
                scopes.pop();
            }
        }
    }
    loose.append(scopes.last_mut().unwrap());
    if loose.is_empty() {
        return latex.to_string();
    }
    for k in loose {
        let p = &pieces[k];
        let d = p.trim_start_matches("\\left").trim_start_matches("\\right").trim();
        pieces[k] = if d == "." { String::new() } else { format!("{d} ") };
    }
    // (a bar as tall as a bracket that is tall no more is a plain bar)
    crate::mathtex::settle_middles(&pieces.concat())
}

/// What a recognizer writes that no reader of math can set, made a formula
/// that can be (the rules' own formulas have none of it and pass as they
/// are):
/// * a "\" left alone at the end, and the "\[", "\)" of a document;
/// * a prime before an index with an exponent behind it ("A'_{x}^{2}",
///   two exponents on one letter): the prime goes into the exponent;
/// * a "}" that closes nothing is left out, one that is missing is set
///   at the end;
/// * the end of a table under another name than its beginning takes the
///   beginning's, an end without a beginning is left out, a table left
///   open is closed (before the equation's number);
/// * rows with several "&" in a `split`, which takes one: `aligned`;
/// * rows and cells with no table around them get one, as many columns
///   as the fullest row has cells;
/// * a `\middle` outside `\left … \right` is the plain sign;
/// * a "_" or "^" with nothing behind it is left out.
///
/// A formula that ends in one letter twelve times over ("{cccccccc…") is
/// one the recognizer ran aground on: nothing makes it sound, and it is
/// left as it is, to be seen.
pub fn sound(latex: &str) -> String {
    if !latex.contains(['\\', '{', '}', '&', '\'']) && !latex.trim_end().ends_with(['_', '^']) {
        return latex.to_string();
    }
    let mut t = latex.trim_end().to_string();
    // the equation's number at the end stays the end
    let number = t.rfind(NUMBER_OPEN).filter(|&i| t.ends_with(NUMBER_CLOSE) && !t[i + NUMBER_OPEN.len()..t.len() - NUMBER_CLOSE.len()].contains(['{', '}'])).map(|i| t.split_off(i)).unwrap_or_default();
    t.truncate(t.trim_end().len());
    if let Some(last) = t.chars().last().filter(|c| c.is_ascii_alphabetic()) {
        if t.chars().rev().take_while(|c| *c == last).count() >= 12 {
            return latex.to_string();
        }
    }
    if (t.len() - t.trim_end_matches('\\').len()) % 2 == 1 {
        t.pop();
        t.truncate(t.trim_end().len());
    }
    while t.ends_with(['_', '^']) && !t.ends_with("\\_") && !t.ends_with("\\^") {
        t.pop();
        t.truncate(t.trim_end().len());
    }
    // one pass: the document's brackets, braces, primes
    let chars: Vec<char> = t.chars().collect();
    let argument = |at: usize| -> usize {
        match chars.get(at) {
            Some('{') => {
                let (mut depth, mut k) = (0, at);
                while k < chars.len() {
                    match chars[k] {
                        '\\' => k += 1,
                        '{' => depth += 1,
                        '}' => {
                            depth -= 1;
                            if depth == 0 {
                                return k + 1;
                            }
                        }
                        _ => {}
                    }
                    k += 1;
                }
                chars.len()
            }
            Some('\\') => at + 1 + chars[at + 1..].iter().take_while(|c| c.is_ascii_alphabetic()).count().max(1),
            Some(_) => at + 1,
            None => at,
        }
    };
    let mut out = String::with_capacity(t.len() + 16);
    let (mut i, mut depth) = (0, 0usize);
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\\' => {
                match chars.get(i + 1) {
                    Some('[' | ']' | '(' | ')') => {}
                    Some(n) => {
                        out.push(c);
                        out.push(*n);
                    }
                    None => out.push(c),
                }
                i += 2;
                continue;
            }
            '{' => depth += 1,
            '}' => {
                if depth == 0 {
                    i += 1;
                    continue;
                }
                depth -= 1;
            }
            '\'' => {
                let primes = chars[i..].iter().take_while(|c| **c == '\'').count();
                if chars.get(i + primes) == Some(&'_') {
                    let sub_end = argument(i + primes + 1);
                    if chars.get(sub_end) == Some(&'^') && sub_end > i + primes + 1 {
                        let sup_end = argument(sub_end + 1);
                        let sub: String = chars[i + primes..sub_end].iter().collect();
                        let sup: String = chars[sub_end + 1..sup_end].iter().collect();
                        let closed = |x: &str| x.matches('{').count() == x.matches('}').count();
                        if closed(&sub) && closed(&sup) && !sup.is_empty() {
                            let sup = sup.strip_prefix('{').and_then(|x| x.strip_suffix('}')).unwrap_or(&sup).to_string();
                            out.push_str(&format!("{sub}^{{{} {sup}}}", "\\prime".repeat(primes)));
                            i = sup_end;
                            continue;
                        }
                    }
                }
            }
            _ => {}
        }
        out.push(c);
        i += 1;
    }
    out.push_str(&"}".repeat(depth));
    let mut t = out;
    // the tables: each end to its beginning
    if t.contains("\\begin{") || t.contains("\\end{") {
        let mut out = String::with_capacity(t.len() + 16);
        let mut open: Vec<String> = Vec::new();
        let mut rest = t.as_str();
        loop {
            let next = [("\\begin{", true), ("\\end{", false)].iter().filter_map(|(p, b)| rest.find(p).map(|i| (i, p.len(), *b))).min();
            let Some((at, len, begins)) = next else { break };
            let Some(close) = rest[at + len..].find('}') else { break };
            let name = &rest[at + len..at + len + close];
            out.push_str(&rest[..at]);
            rest = &rest[at + len + close + 1..];
            if begins {
                open.push(name.to_string());
                out.push_str(&format!("\\begin{{{name}}}"));
            } else if open.iter().any(|o| o == name) {
                while let Some(o) = open.pop() {
                    out.push_str(&format!("\\end{{{o}}}"));
                    if o == name {
                        break;
                    }
                }
            } else if let Some(o) = open.pop() {
                out.push_str(&format!("\\end{{{o}}}"));
            }
        }
        out.push_str(rest);
        while let Some(o) = open.pop() {
            out.push_str(&format!(" \\end{{{o}}}"));
        }
        t = out;
    }
    // rows and cells outside every table: how many "&" the fullest row has
    let outside = {
        let (mut level, mut cells, mut most, mut k) = (0i32, 0usize, 0usize, 0);
        let b = t.as_bytes();
        while k < b.len() {
            match b[k] {
                b'\\' if t[k..].starts_with("\\begin{") => level += 1,
                b'\\' if t[k..].starts_with("\\end{") => level -= 1,
                b'\\' if b.get(k + 1) == Some(&b'\\') && level == 0 => {
                    cells = 0;
                    k += 1;
                }
                b'\\' => k += 1,
                b'&' if level == 0 => {
                    cells += 1;
                    most = most.max(cells);
                }
                _ => {}
            }
            k += 1;
        }
        most
    };
    if outside > 0 {
        // (each row lined up at its relation: `aligned`)
        let at_relations = outside == 1 && t.split("\\\\").all(|row| row.find('&').is_none_or(|k| row[k + 1..].trim_start().starts_with(['=', '<', '>', '+', '-', '\\'])));
        t = if at_relations { format!("\\begin{{aligned}}\n{}\n\\end{{aligned}}", t.trim()) } else { format!("\\begin{{array}}{{{}}}\n{}\n\\end{{array}}", "l".repeat(outside + 1), t.trim()) };
    }
    if t.contains("\\begin{split}") {
        let inside = t.split("\\begin{split}").nth(1).and_then(|x| x.split("\\end{split}").next()).unwrap_or_default();
        if !inside.contains("\\begin{") && inside.split("\\\\").any(|row| row.matches('&').count() > 1 + row.matches("\\&").count()) {
            t = t.replace("{split}", "{aligned}");
        }
    }
    // \middle outside \left … \right
    if t.contains("\\middle") {
        let mut out = String::with_capacity(t.len());
        let (mut level, mut rest) = (0i32, t.as_str());
        while let Some(at) = rest.find('\\') {
            out.push_str(&rest[..at]);
            let name: String = rest[at + 1..].chars().take_while(|c| c.is_ascii_alphabetic()).collect();
            let len = 1 + name.len().max(rest[at + 1..].chars().next().map_or(0, char::len_utf8));
            match name.as_str() {
                "left" => level += 1,
                "right" => level -= 1,
                _ => {}
            }
            if !(name == "middle" && level <= 0) {
                out.push_str(&rest[at..at + len]);
            }
            rest = &rest[at + len..];
        }
        out.push_str(rest);
        t = out;
    }
    if number.is_empty() {
        t
    } else {
        format!("{t} {number}")
    }
}

/// LaTeX that would not render, made to: math inside `\text{…}` ("^" and
/// "_" mean nothing in text) is taken out of it, and two subscripts or
/// two superscripts on one symbol are one.
pub fn mend(latex: &str) -> String {
    let mut t = paired_in_cells(&sound(latex));
    // \text{ R^{-1}=1 \Rightarrow … }: a formula, no words in it
    let mut from = 0;
    while let Some(at) = t[from..].find("\\text{").map(|i| i + from) {
        let open = at + "\\text".len();
        let Some(close) = closing_brace(&t, open) else { break };
        let inside = &t[open + 1..close];
        let commands_out: String = {
            // (the letters of commands are no words)
            let mut out = String::new();
            let mut cs = inside.chars().peekable();
            while let Some(c) = cs.next() {
                if c == '\\' {
                    while cs.peek().is_some_and(|n| n.is_ascii_alphabetic()) {
                        cs.next();
                    }
                    out.push(' ');
                } else {
                    out.push(c);
                }
            }
            out
        };
        let math = inside.contains('^') || inside.contains('_');
        let words = commands_out.split(|c: char| !c.is_alphabetic()).any(|w| w.chars().count() >= 3);
        if math && !words {
            t = format!("{}{{{}}}{}", &t[..at], inside, &t[close + 1..]);
            from = at;
        } else {
            from = close + 1;
        }
    }
    // x_{a}_{b}: x_{a b}
    for mark in ['_', '^'] {
        let mut k = 0;
        while let Some(at) = t[k..].find(mark).map(|i| i + k) {
            k = at + 1;
            if at > 0 && t.as_bytes()[at - 1] == b'\\' {
                continue;
            }
            let Some((first, end)) = script(&t, at + 1) else { continue };
            let rest = &t[end..];
            let gap = rest.len() - rest.trim_start().len();
            if !rest.trim_start().starts_with(mark) {
                continue;
            }
            let Some((second, end2)) = script(&t, end + gap + 1) else { continue };
            t = format!("{}{mark}{{{first} {second}}}{}", &t[..at], &t[end2..]);
            k = at;
        }
    }
    // (what is left of them, inside an index of its own or apart: an
    // empty base for the second)
    word_hyphens(&bold_symbols(&crate::mathtex::fix_double_scripts(&t)))
}

/// Words with a hyphen that a recognizer set as upright math
/// ("x\mathrm{-direction}", "\mathrm{half-integer}") are set as text:
/// in math the hyphen is a minus sign, with a minus sign's length and
/// spaces. Only letters, spaces and stops beside the hyphen: "\mathrm{-1}"
/// and what holds a command or an index stay as they are.
fn word_hyphens(latex: &str) -> String {
    const OPEN: &str = "\\mathrm{";
    let mut out = String::with_capacity(latex.len());
    let mut rest = latex;
    while let Some(at) = rest.find(OPEN) {
        let inside = &rest[at + OPEN.len()..];
        let words = inside.find('}').map(|end| &inside[..end]).filter(|w| {
            w.contains('-') && w.chars().any(char::is_alphabetic) || w.starts_with("-,")
        });
        match words.filter(|w| w.chars().all(|c| c.is_alphabetic() || " ~,.;:-".contains(c))) {
            Some(w) => {
                out.push_str(&rest[..at]);
                out.push_str(&format!("\\text{{{w}}}"));
                rest = &inside[w.len() + 1..];
            }
            None => {
                out.push_str(&rest[..at + OPEN.len()]);
                rest = inside;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A bold Greek letter is written `\boldsymbol{\mu}`: `\mathbf{\mu}`, as
/// a recognizer may write it, sets only Latin letters and capitals bold,
/// and the μ of a vector came out like any other. So does the bold ∇.
fn bold_symbols(latex: &str) -> String {
    const SIGNS: [&str; 44] = [
        "alpha", "beta", "gamma", "delta", "epsilon", "varepsilon", "zeta", "eta", "theta", "vartheta", "iota", "kappa", "lambda", "mu", "nu", "xi", "pi", "varpi", "rho", "varrho", "sigma", "varsigma", "tau", "upsilon", "phi", "varphi", "chi", "psi", "omega", "nabla", "ell", "partial", "hbar",
        "Gamma", "Delta", "Theta", "Lambda", "Xi", "Pi", "Sigma", "Upsilon", "Phi", "Psi", "Omega",
    ];
    // ("{\\bf\\Pi}", the older way of writing it: the same letter)
    let mut older = String::with_capacity(latex.len());
    let mut rest = latex;
    while let Some(at) = rest.find("{\\bf") {
        let inside = rest[at + "{\\bf".len()..].trim_start();
        let sign = inside.find('}').map(|end| inside[..end].trim()).and_then(|t| t.strip_prefix('\\')).filter(|name| SIGNS.contains(name));
        match sign {
            Some(name) => {
                older.push_str(&rest[..at]);
                older.push_str(&format!("\\boldsymbol{{\\{name}}}"));
                rest = &inside[inside.find('}').map_or(inside.len(), |end| end + 1)..];
            }
            None => {
                older.push_str(&rest[..at + "{\\bf".len()]);
                rest = &rest[at + "{\\bf".len()..];
            }
        }
    }
    older.push_str(rest);
    let latex = older.as_str();
    let mut out = String::with_capacity(latex.len());
    let mut rest = latex;
    while let Some(at) = rest.find("\\mathbf{") {
        let inside = &rest[at + "\\mathbf{".len()..];
        let sign = inside.find('}').map(|end| inside[..end].trim()).and_then(|t| t.strip_prefix('\\')).filter(|name| SIGNS.contains(name));
        match sign {
            Some(name) => {
                out.push_str(&rest[..at]);
                out.push_str(&format!("\\boldsymbol{{\\{name}}}"));
                rest = &inside[inside.find('}').map_or(inside.len(), |end| end + 1)..];
            }
            None => {
                out.push_str(&rest[..at + "\\mathbf{".len()]);
                rest = inside;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The place of the "}" that closes the "{" at `open`.
fn closing_brace(t: &str, open: usize) -> Option<usize> {
    let b = t.as_bytes();
    if b.get(open) != Some(&b'{') {
        return None;
    }
    let mut depth = 0;
    let mut i = open;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 1,
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// What a "_" or "^" is followed by at `at`: a group in braces (its
/// inside), a command, or one character; and where it ends.
fn script(t: &str, at: usize) -> Option<(String, usize)> {
    let rest = t.get(at..)?;
    let c = rest.chars().next()?;
    if c == '{' {
        let close = closing_brace(t, at)?;
        return Some((t[at + 1..close].to_string(), close + 1));
    }
    if c == '\\' {
        let n = 1 + rest[1..].chars().take_while(|c| c.is_ascii_alphabetic()).count();
        return (n > 1).then(|| (rest[..n].to_string(), at + n));
    }
    (!c.is_whitespace()).then(|| (c.to_string(), at + c.len_utf8()))
}

pub fn render_inlines(inl: &[Inline]) -> String {
    render_inlines_as(inl, math_form())
}

fn render_inlines_as(inl: &[Inline], form: MathForm) -> String {
    // a title with a line under it: the whole of it over the line, the
    // frame at its head standing on the line
    // a title with a line from its end to the margin, at the foot of its
    // letters
    if let Some((Inline::RuledAfter, title)) = inl.split_last() {
        let title = render_inlines_as(title, form);
        return format!("<span style=\"display:flex;align-items:baseline;gap:0.5em\"><span>{}</span><span style=\"flex:1;border-bottom:1px solid\"></span></span>", title.trim_end());
    }
    if let Some((Inline::Ruled, title)) = inl.split_first() {
        let title = render_inlines_as(title, form).replace(FRAME, FRAME_ON_RULE);
        return format!("<span style=\"display:block;border-bottom:1px solid\">{title}</span>");
    }
    // an accent and its letter that came in separate pieces ("f¨" + "ur")
    let joined: Vec<Inline> = inl
        .iter()
        .map(|i| match i {
            Inline::Text(t) => Inline::Text(crate::layout::compose_accents(t)),
            Inline::Emph(t) => Inline::Emph(crate::layout::compose_accents(t)),
            Inline::Strong(t) => Inline::Strong(crate::layout::compose_accents(t)),
            other => other.clone(),
        })
        .collect();
    let joined = numbers_into_formulas(joined);
    let inl = &joined[..];
    let mut s = String::new();
    // the picture the next formula was read from
    let mut source: Option<&String> = None;
    let mut improved: Option<String> = None;
    for i in inl {
        match i {
            Inline::Text(t) => s.push_str(&escape(t)),
            Inline::Emph(t) => {
                // keep surrounding spaces outside the markers: "_word_ "
                let core = t.trim();
                if t.starts_with(' ') {
                    s.push(' ');
                }
                if !core.is_empty() {
                    s.push_str(&format!("_{}_", escape(core)));
                }
                if t.ends_with(' ') && !core.is_empty() {
                    s.push(' ');
                }
            }
            Inline::Strong(t) => {
                // like italic: spaces outside the markers
                let core = t.trim();
                if t.starts_with(' ') {
                    s.push(' ');
                }
                if !core.is_empty() {
                    s.push_str(&format!("**{}**", escape(core)));
                }
                if t.ends_with(' ') && !core.is_empty() {
                    s.push(' ');
                }
            }
            Inline::Math(m) if form == MathForm::Dollar => {
                // (a formula right behind a formula is one with it: "$a$$b$"
                // would read as "$$", the mark of a displayed formula, and
                // put all that follows in the file out of joint)
                if s.ends_with('$') && !s.ends_with("\\$") && !s.ends_with("$$") && s.matches('$').count().is_multiple_of(2) {
                    s.pop();
                    s.push(' ');
                } else {
                    s.push('$');
                }
                let m = &numbers_as_text(&mend(m));
                s.push_str(m.trim());
                s.push('$');
                if let Some(mark) = improved.take() {
                    s.push_str(&mark);
                }
            }
            Inline::Math(m) => {
                // (a formula right behind a formula is one with it; one
                // read from a picture stays by itself, as its marker says)
                if s.ends_with(MATH_CLOSE) && source.is_none() {
                    s.truncate(s.len() - MATH_CLOSE.len());
                    s.push(' ');
                } else {
                    s.push_str(MATH_OPEN);
                }
                // (a "`" would end the formula: the quote mark it prints)
                let m = numbers_as_text(&mend(m)).replace('`', "‘");
                s.push_str(m.trim());
                s.push_str(MATH_CLOSE);
                // which picture it was read from: behind it (in front, a
                // marker that starts a paragraph makes GitHub take the
                // whole line for HTML and show it as it is)
                if let Some(k) = source.take() {
                    s.push_str(&format!("<!-- pdf2md:eq {k} -->"));
                    // (and mdBun's mark of the reader's change of it,
                    // which it looks for there)
                    if let Some(mark) = crate::ocr::read_mark(k) {
                        s.push_str(&mark);
                    }
                }
            }
            Inline::Sup(t) => s.push_str(&format!("<sup>{}</sup>", escape(t))),
            // (a viewer that drops `style` shows it without its frame)
            Inline::Framed(t) => s.push_str(&format!("<span style=\"{FRAME}\">{}</span>", escape(t))),
            Inline::Ruled | Inline::RuledAfter => {}
            Inline::NoteRef { label, id, href } => {
                s.push_str(&format!("<sup><a id=\"{id}\" href=\"{href}\">{label}</a></sup>"))
            }
            Inline::Cite { label, id, href } => {
                s.push_str(&format!("<a id=\"{id}\"></a>[[{label}]]({href})"))
            }
            Inline::Anchor(id) => match page_label(id) {
                // a small marker where the printed page starts, so pages
                // can be found ("p. 18") and index links visibly land there
                Some(l) => {
                    let approx = if crate::page_is_approx(id) { "≈" } else { "" };
                    s.push_str(&page_mark_inline(id, &format!("{approx}p. {l}")));
                }
                None => s.push_str(&format!("<a id=\"{id}\"></a>")),
            },
            Inline::Target { id, text, emph } => {
                let t = escape(text);
                let t = if *emph { format!("<em>{t}</em>") } else { t };
                s.push_str(&format!("<a id=\"{id}\">{t}</a>"));
            }
            Inline::PageLink(_) | Inline::Label(_) => {}
            // (between "$" the marker stands in front of its formula, as
            // it always did there)
            Inline::Source(k) if form == MathForm::Dollar => {
                s.push_str(&format!("<!-- pdf2md:eq {k} -->"));
                // (mdBun's mark of a change goes behind the formula)
                improved = crate::ocr::read_mark(k);
            }
            Inline::Source(k) => source = Some(k),
            Inline::Picture { page, area } => s.push_str(&format!("![equation]({})", picture_file(*page, area))),
            Inline::Break => {
                let trimmed = s.trim_end().len();
                s.truncate(trimmed);
                s.push_str("<br>\n");
            }
            Inline::Indent(n) => s.push_str(&"&emsp;".repeat(*n)),
            Inline::Link { text, href } => s.push_str(&format!("[{text}]({href})")),
        }
    }
    s
}

/// How a framed piece of a title is drawn, and how where the title has a
/// line under it: the frame then stands on that line, open at its foot.
const FRAME: &str = "border:1px solid;padding:0 0.3em;margin-right:0.15em";
const FRAME_ON_RULE: &str = "display:inline-block;border:1px solid;border-bottom:0;padding:0 0.3em;margin-right:0.15em";

/// The bar above a page marker: where a printed page begins is easy to
/// find when scrolling. Translucent, in the colour of the text, so it shows
/// on a light and on a dark page alike.
const PAGE_BAR: &str = "<hr class=\"page\" style=\"height:2px;border:0;background:currentColor;opacity:0.25\">";

/// The page marker inside a paragraph, where the page turns in the middle
/// of a line: the bar and the marker under it, written into the sentence
/// as a float as wide as the text. The browser cannot set such a float
/// beside the words already on the line, so it puts it under that line,
/// and goes on filling the line with the words that follow: the line the
/// page ends in runs to the right margin as on the printed page, the
/// marker stands alone under its bar, and the text goes on below — at any
/// width of the window, with any type. (A viewer that drops `style`
/// shows the marker in the sentence, without the bar.)
fn page_mark_inline(id: &str, label: &str) -> String {
    page_mark_span(id, "", label)
}

/// (`attrs`: what else the marker's `<a>` holds, each with a blank before it.)
fn page_mark_span(id: &str, attrs: &str, label: &str) -> String {
    format!(
        "<span class=\"page\" style=\"float:left;width:100%;margin:0.4em 0 0.6em\">{BAR_SPAN}<a id=\"{id}\"{attrs}><sup>[{label}]</sup></a></span>"
    )
}

/// The page marker in front of an entry inside a list (a section in the
/// contents, a sub-entry of the index): a line that goes on the entry
/// before it, the bar under that entry, and the next entry under the
/// marker. A bar on lines of its own would end the list there, and the
/// entries after it, set in from the margin, would be taken for program
/// code.
fn page_mark_in_list(id: &str, attrs: &str, label: &str) -> String {
    format!("{}<span style=\"display:block;clear:both\"></span>\n", page_mark_span(id, attrs, label))
}

/// The PDF the book was made from, as the chapter files name it: a link
/// to it in the book's folder (see `link_pdf`), so that a viewer that
/// shows only what is in that folder can open it.
pub const PDF_NAME: &str = "book.pdf";

/// What makes a page marker a link to its page of the PDF, in a new tab
/// (the place in the book stays open). `#page=` is what the PDF viewers
/// of the browsers go by: the page counted from the first sheet.
fn pdf_link(page: u32) -> String {
    format!(" href=\"{PDF_NAME}#page={page}\" target=\"_blank\" title=\"This page in the PDF\"")
}

/// Every page marker of a text as a link to its page of the PDF.
fn link_pages(text: &str, book: &Book) -> String {
    if book.source.is_none() || book.pdf_of.is_empty() {
        return text.to_string();
    }
    const OPEN: &str = "<a id=\"";
    let mut out = String::with_capacity(text.len() + text.len() / 16);
    let mut rest = text;
    while let Some(i) = rest.find(OPEN) {
        let Some(e) = rest[i + OPEN.len()..].find('"') else { break };
        let id = &rest[i + OPEN.len()..i + OPEN.len() + e];
        let after = i + OPEN.len() + e + 1;
        out.push_str(&rest[..after]);
        rest = &rest[after..];
        if let (true, Some(n)) = (rest.starts_with("><sup>["), book.pdf_of.get(id)) {
            out.push_str(&pdf_link(*n));
        }
    }
    out.push_str(rest);
    out
}

/// A paragraph that pictures break off in the middle of a sentence, at
/// the top of the next page mostly: the sentence stops at the end of a
/// full line, and goes on under the pictures and their captions. Written
/// as two paragraphs with the pictures between, the first would end in a
/// short line, and the caption under it would read as its next words. So
/// the two parts stand in one block, and what is between them in a float
/// as wide as the text: a viewer that sets the two parts as one run of
/// words (`.over-page > p { display: inline }` in its style sheet, as
/// mdBun has it) puts the float under the line the first part ends in and
/// fills that line with the words that follow, as `page_mark_span` does
/// for a page that turns with nothing between. Any other viewer shows two
/// paragraphs with the pictures between them.
const OVER_PAGE: &str = "<div class=\"over-page\" style=\"margin:1em 0\">\n\n";
const OVER_FLOAT: &str = "<div style=\"float:left;width:100%;margin-top:0.4em\">\n\n";
/// (the block ends under its float, however short the last part is)
const OVER_END: &str = "<div style=\"clear:both\"></div>\n</div>\n\n";

/// A caption of several lines is set single-spaced, much closer than the
/// text, so that it reads as one thing under its picture and not as the
/// next paragraph. (At 1.0 the letters of one line touch the next.)
const CAPTION: &str = "<div style=\"line-height:1.1\">\n\n";

/// The opening of a table's style (see [`crate::table_look`]), on the line
/// under the table's key; a reader's own style says whose it is in it:
/// `<!-- pdf2md:style by="Ann"`.
pub const STYLE_OPEN: &str = "<!-- pdf2md:style";

/// The line right above a paragraph whose first line the PDF sets in by
/// the book's indent: a reader that knows it sets the line in as far (mdBun
/// gives the paragraph `class="indent"`); to any other it is a comment.
pub const INDENT_MARK: &str = "<!-- pdf2md:indent -->\n";

thread_local! {
    /// The next paragraph written is set in (see `INDENT_MARK`): told so to
    /// the writing of the paragraph's words, which a page's mark may stand
    /// before.
    static INDENT_NEXT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The indent most of the book's paragraphs are set in by, in ems of its
/// text's type: as the PDF's lines tell it (see [`crate::prose_width`]),
/// else as the book's paragraphs do (a scan's), the most common of their
/// first lines' indents from half an em to four, where ten at least are so.
/// None for a book that does not set its paragraphs in: where fewer than
/// one in five of its paragraphs of two lines or more, the lines after the
/// first at the margin, are set in by it (UCSD's notes set in only blocks
/// of their own, an answer under its question).
pub(crate) fn book_indent(book: &Book) -> Option<f32> {
    let paras: Vec<(&crate::Blk, crate::Indent)> = book
        .chapters
        .iter()
        .flat_map(|c| &c.blocks)
        .filter_map(|b| match (&b.block, b.indent) {
            (crate::Block::Para(_), Some(i)) if i.rest.is_none_or(|r| r < 0.5) && !b.hangs && !b.centered && i.opens == 0 => Some((b, i)),
            _ => None,
        })
        .collect();
    let indent = book.lines.indent().or_else(|| {
        let mut count: HashMap<i32, usize> = HashMap::new();
        for (_, i) in paras.iter().filter(|(_, i)| (0.5..=4.0).contains(&i.first)) {
            *count.entry((i.first * 10.0).round() as i32).or_default() += 1;
        }
        let near = |k: i32| (k - 1..=k + 1).map(|j| count.get(&j).copied().unwrap_or(0)).sum::<usize>();
        let k = count.keys().copied().max_by_key(|&k| (near(k), k))?;
        (near(k) >= 10).then_some(k as f32 / 10.0)
    })?;
    let long: Vec<f32> = paras.iter().filter(|(_, i)| i.rest.is_some()).map(|(_, i)| i.first).collect();
    let set_in = long.iter().filter(|f| (**f - indent).abs() <= crate::prose_width::IN_NEAR).count();
    (set_in * 5 >= long.len()).then_some(indent)
}

/// Is a paragraph set in by the book's indent `indent` in the PDF: its first
/// line, not the others (a block set in, an item of a list), and not one
/// whose label hangs (see `outlined`, `hung`), nor one that opens with a
/// label ("(a)", "2."): a part of a problem is set as one (see `parted`),
/// by its label at the paragraph's head.
fn set_in(b: &crate::Blk, indent: Option<f32>) -> bool {
    let (Some(indent), crate::Block::Para(inl), Some(i)) = (indent, &b.block, b.indent) else { return false };
    let labelled = crate::plain(inl).split_whitespace().next().is_some_and(crate::is_label);
    (i.first - indent).abs() <= crate::prose_width::IN_NEAR && i.rest.is_none_or(|r| r < 0.5) && !b.hangs && !b.centered && i.opens == 0 && i.closes == 0 && !labelled
}

/// The bar of the page marker written into a paragraph (see `page_mark_span`).
const BAR_SPAN: &str = "<span style=\"display:block;height:2px;background:currentColor;opacity:0.25\"></span>";

/// Above every page bar, at the right, the marker of the page that ends
/// there: with the marker of the page that begins, under the bar at the
/// left, a reader who has one bar in the window sees both pages named,
/// each a link to its page of the PDF. (Only the marker under the bar
/// has the page's anchor.)
fn page_ends(text: &str, book: &Book) -> String {
    const OPEN: &str = "<a id=\"";
    let mut out = String::with_capacity(text.len() + text.len() / 16);
    let mut rest = text;
    // the marker before this one in the text: (label, link)
    let mut last: Option<(String, String)> = None;
    while let Some(i) = rest.find(OPEN) {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let tag_end = rest.find('>').unwrap_or(rest.len() - 1);
        let tag = &rest[..=tag_end];
        let id = tag[OPEN.len()..].split('"').next().unwrap_or("");
        let unnumbered = id.strip_prefix("pdf-p").and_then(|n| n.parse::<u32>().ok());
        let label = rest[tag_end + 1..].strip_prefix("<sup>[").and_then(|l| l.split_once(']')).map(|(l, _)| l);
        let (Some(label), true) = (label, unnumbered.is_some() || page_label(id).is_some()) else {
            out.push_str(tag);
            rest = &rest[tag_end + 1..];
            continue;
        };
        let link = tag.find(" href=").map_or(String::new(), |h| tag[h..tag.len() - 1].to_string());
        // The page before it in the PDF, where the printed pages are the
        // PDF's pages; else the page of the marker before this one, or
        // the number before this one.
        let sheet = unnumbered.or_else(|| book.pdf_of.get(id).copied()).and_then(|n| book.pdf_pages.iter().position(|p| *p == n));
        let by_sheet = sheet.filter(|&k| unnumbered.is_some() || book.labels.get(k).and_then(|l| l.as_deref()) == page_label(id));
        // The running title of the page that begins, shown behind its
        // marker, and the foot line of the page that ends, before that
        // page's marker: small, as the markers are.
        let small = |t: &String| format!("<sup>{}</sup>", t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"));
        let head = by_sheet.and_then(|k| book.heads.get(k)).and_then(|h| h.as_ref()).map(small);
        let foot = by_sheet.and_then(|k| k.checked_sub(1)).and_then(|k| book.feet.get(k)).and_then(|f| f.as_ref()).map(small);
        let before = match by_sheet {
            Some(0) => None,
            Some(k) => {
                let n = book.pdf_pages[k - 1];
                let label = book.labels.get(k - 1).and_then(|l| l.as_ref()).map_or(format!("PDF p. {n}"), |l| format!("p. {l}"));
                Some((label, if book.source.is_some() { pdf_link(n) } else { String::new() }))
            }
            None => last.clone().or_else(|| {
                let n: u32 = page_label(id)?.parse().ok()?;
                let l = n.checked_sub(1).filter(|l| *l > 0)?;
                Some((format!("p. {l}"), book.pdf_of.get(&format!("p{l}")).filter(|_| book.source.is_some()).map_or(String::new(), |n| pdf_link(*n))))
            }),
        };
        // (not above the first bar of a file: nothing of that page is there)
        if let Some((label, link)) = before.filter(|_| !out.trim().trim_end_matches(PAGE_BAR).trim().is_empty()) {
            let mark = if link.is_empty() { format!("<sup>[{label}]</sup>") } else { format!("<a{link}><sup>[{label}]</sup></a>") };
            let mark = foot.map_or(mark.clone(), |f| format!("{f} {mark}"));
            // (in a bulleted item the bar and the marker are set in under it)
            let indent = out.len() - out.trim_end_matches(' ').len();
            if out.ends_with(&format!("{PAGE_BAR}\n")) {
                out.insert_str(out.len() - PAGE_BAR.len() - 1, &format!("<div align=\"right\">{mark}</div>\n"));
            } else if indent > 0 && out[..out.len() - indent].ends_with(&format!("{PAGE_BAR}\n")) {
                let pad = " ".repeat(indent);
                out.insert_str(out.len() - indent - PAGE_BAR.len() - 1, &format!("<div align=\"right\">{mark}</div>\n{pad}"));
            } else if out.ends_with(BAR_SPAN) {
                out.insert_str(out.len() - BAR_SPAN.len(), &format!("<span style=\"display:block;text-align:right\">{mark}</span>"));
            }
        }
        last = Some((label.to_string(), link));
        out.push_str(tag);
        rest = &rest[tag_end + 1..];
        if let (Some(head), Some(end)) = (head, rest.find("</a>")) {
            out.push_str(&rest[..end + 4]);
            out.push(' ');
            out.push_str(&head);
            rest = &rest[end + 4..];
        }
    }
    out.push_str(rest);
    out
}

/// The pages (their places in the page list) that have no printed number
/// to mark them by: each gets "[PDF p. 5]", its number in the PDF, so that
/// every page of the PDF has its bar and no page seems to be missing. In a
/// book whose printed pages are not the pages of the PDF (an ebook: the
/// markers come from its index), only the pages before the first printed
/// page and after the last one.
fn unnumbered_pages(book: &Book) -> std::collections::BTreeSet<usize> {
    if book.source.is_none() {
        return Default::default();
    }
    let marked: HashSet<u32> = book.pdf_of.values().copied().collect();
    let ebook = !marked.is_empty() && book.labels.iter().all(Option::is_none);
    let (first, last) = (marked.iter().min().copied().unwrap_or(0), marked.iter().max().copied().unwrap_or(0));
    (0..book.pdf_pages.len()).filter(|&page| {
        let n = book.pdf_pages[page];
        !marked.contains(&n) && (!ebook || n < first || n > last)
    })
    .collect()
}

fn render_block(b: &Block, out: &mut String, in_list: &mut bool) {
    let is_item = matches!(b, Block::Item { .. });
    if *in_list && !is_item {
        out.push('\n');
    }
    // A page marker stands on a line of its own, under its bar. One inside
    // a paragraph is written into it (see `page_mark_inline`: the browser
    // puts it under the line the page ends in); one at the very start or
    // end of a paragraph stands before or after it; one inside a heading
    // or a list item goes in front of it.
    let is_marker = |x: &Inline| matches!(x, Inline::Anchor(id) if page_label(id).is_some());
    let blank = |x: &Inline| matches!(x, Inline::Text(t) if t.trim().is_empty());
    match b {
        Block::Para(inl) if inl.first().is_some_and(is_marker) || inl.iter().position(is_marker).is_some_and(|m| inl[..m].iter().all(blank)) => {
            let m = inl.iter().position(is_marker).unwrap_or(0);
            if let Inline::Anchor(id) = &inl[m] {
                render_block(&Block::Anchor(id.clone()), out, in_list);
            }
            if inl[m + 1..].iter().any(|x| !blank(x)) {
                render_block(&Block::Para(inl[m + 1..].to_vec()), out, in_list);
            }
            return;
        }
        Block::Para(inl) if inl.iter().rposition(is_marker).is_some_and(|m| inl[m + 1..].iter().all(blank)) => {
            let m = inl.iter().rposition(is_marker).unwrap_or(0);
            render_block(&Block::Para(inl[..m].to_vec()), out, in_list);
            if let Inline::Anchor(id) = &inl[m] {
                render_block(&Block::Anchor(id.clone()), out, in_list);
            }
            return;
        }
        Block::Heading { text, .. } | Block::Item { text, .. } | Block::PageNote { text, .. } if text.iter().any(is_marker) => {
            let nested = *in_list && matches!(b, Block::Item { level, .. } if *level > 0);
            for m in text.iter().filter(|x| is_marker(x)) {
                let Inline::Anchor(id) = m else { continue };
                match page_label(id) {
                    Some(l) if nested => {
                        let approx = if crate::page_is_approx(id) { "≈" } else { "" };
                        out.push_str(&page_mark_in_list(id, "", &format!("{approx}p. {l}")));
                    }
                    _ => render_block(&Block::Anchor(id.clone()), out, in_list),
                }
            }
            let rest: Vec<Inline> = text.iter().filter(|x| !is_marker(x)).cloned().collect();
            let mut bare = b.clone();
            if let Block::Heading { text, .. } | Block::Item { text, .. } | Block::PageNote { text, .. } = &mut bare {
                *text = rest;
            }
            render_block(&bare, out, in_list);
            return;
        }
        _ => {}
    }
    *in_list = is_item;
    match b {
        Block::Heading { level, id, text, .. } => {
            let hashes = "#".repeat((*level).clamp(1, 6));
            // (a heading is styled by its #s: no italic or bold inside)
            let plain = crate::no_emph(text.clone());
            // (a line break inside it: on the heading's own line)
            out.push_str(&format!("{hashes} <a id=\"{id}\"></a>{}\n\n", render_inlines(&plain).replace("<br>\n", "<br>")));
        }
        Block::Para(inl) => {
            let t = render_inlines(inl);
            if !t.trim().is_empty() {
                if INDENT_NEXT.take() {
                    out.push_str(INDENT_MARK);
                }
                out.push_str(t.trim());
                out.push_str("\n\n");
            }
        }
        Block::Equation { latex, tag, source, place } => {
            // (what the second reading of an equation built from the
            // page's letters came to: the recognizer's LaTeX in place of
            // the rules', unless the reader corrected the rules' by hand;
            // or a doubt, and then an anchor for the list of those)
            let second = place.as_ref().and_then(|p| p.second.as_ref());
            let number = tag.as_ref().map(|t| format!(" \\tag{{{t}}}")).unwrap_or_default();
            let latex = match second.and_then(|s| s.rule.as_ref()) {
                Some(rule) if rule_stays(&display(&format!("{}{number}", mend(rule)), math_form())) => rule,
                _ => latex,
            };
            // (one the reader has corrected is in no doubt any more)
            if let Some(s) = second.filter(|s| s.doubt.is_some() && !rule_stays(&display(&format!("{}{number}", mend(latex)), math_form()))) {
                out.push_str(&format!("<a id=\"second-{}\"></a>\n\n", s.key));
            }
            // an invisible anchor per equation number, for references to it
            for t in crate::equation_numbers(latex, tag.as_deref()) {
                out.push_str(&format!("<a id=\"{}\"></a>\n\n", crate::equation_id(&t)));
            }
            // which equation image this is (invisible): a hand correction
            // of the LaTeX below is kept for the next conversion; the anchor
            // is for the list of equations to check
            if let Some(k) = source {
                // (an empty line under it: a block fenced with ``` would else
                // be part of the HTML of these two lines)
                let gap = if math_form() == MathForm::GitHub { "\n" } else { "" };
                out.push_str(&format!("<a id=\"img-{k}\"></a>\n<!-- pdf2md:eq {k} -->\n{gap}"));
            }
            if latex.is_empty() {
                // only an equation number survived
                if let Some(t) = tag {
                    out.push_str(&display(&format!("\\tag{{{t}}}"), math_form()));
                }
                return;
            }
            // (not where the formula shows its number itself, as a hand
            // correction may: "=[\Lambda]. \ \text{(E.74)}", "\text{, (5.159)}",
            // or at the end of a row of a table of rows)
            let tag = tag.as_ref().filter(|t| !latex.contains(&format!("({t})"))).map(|t| format!(" \\tag{{{t}}}")).unwrap_or_default();
            out.push_str(&display(&format!("{}{tag}", mend(latex)), math_form()));
            // (changed by the reader: mdBun's mark of that, on the line
            // under the block)
            if let Some(mark) = source.as_deref().and_then(crate::ocr::read_mark) {
                out.truncate(out.trim_end().len());
                out.push_str(&format!("\n{mark}\n\n"));
            }
        }
        Block::Anchor(id) => match page_label(id) {
            Some(l) => {
                let approx = if crate::page_is_approx(id) { "≈" } else { "" };
                out.push_str(&format!("{PAGE_BAR}\n<a id=\"{id}\"><sup>[{approx}p. {l}]</sup></a>\n\n"))
            }
            None => out.push_str(&format!("<a id=\"{id}\"></a>\n\n")),
        },
        Block::Item { level, text } => {
            out.push_str(&format!("{}- {}\n", "  ".repeat(*level), render_inlines(text)));
        }
        // columns side by side: a table of one row, Markdown in its cells
        // (columns of one width, whatever is in them: on a narrow window a
        // picture wider than its column is made smaller and a name longer
        // than it is broken, not the page made wider)
        Block::Columns(n) => out.push_str(&format!("<table width=\"100%\" style=\"table-layout:fixed;overflow-wrap:anywhere\"><tr>\n<td valign=\"top\" width=\"{}%\">\n\n", 100 / (*n).max(1))),
        Block::ColumnBreak => out.push_str("</td>\n<td valign=\"top\">\n\n"),
        Block::ColumnsEnd => out.push_str("</td>\n</tr></table>\n\n"),
        // The printed table under a table: to check the table against,
        // and to fold away (or take out) once that is done. How the reader
        // left it is how it is written again.
        Block::Picture { page, area, alt } if alt == crate::TABLE_READ || alt == crate::TABLE_SET => {
            // (which table: the one just written)
            // (behind mdBun's mark, if the reader changed the table as a whole)
            let end = out.trim_end();
            let end = end.rsplit_once('\n').filter(|(_, last)| crate::ocr::mdbun_mark(last).is_some_and(|m| m.len() == last.len())).map_or(end, |(t, _)| t);
            let key = end.ends_with("</table>").then(|| out.rfind("<!-- pdf2md:table ").and_then(|i| out.get(i + 18..i + 34))).flatten();
            let state = key.and_then(crate::ocr::read_picture_state);
            if state.as_deref() != Some("removed") {
                let open = if state.is_none() { " open" } else { "" };
                out.push_str(&format!("<details{open}>\n<summary>The table as printed</summary>\n\n![{alt}]({})\n\n</details>\n\n", picture_file(*page, area)));
            }
        }
        Block::Picture { alt, .. } if alt == crate::TABLE_MAYBE => {}
        Block::Picture { page, area, alt } => out.push_str(&format!("![{alt}]({})\n\n", picture_file(*page, area))),
        Block::Table { rows, widths, key, title, note } => {
            // (which table this is, invisible: a cell the reader corrects
            // is kept for the next conversion)
            if !key.is_empty() {
                out.push_str(&format!("<!-- pdf2md:table {key} -->\n"));
                // (how it looks in the PDF, or as the reader set it: see `table_look`)
                if let Some(style) = crate::ocr::read_table_style(key) {
                    out.push_str(&format!("{style}\n"));
                } else if let Some(css) = crate::table_look::look_of(key) {
                    out.push_str(&format!("{STYLE_OPEN}\n{css}-->\n"));
                }
                // (its reading kept beside its corrected cells, or those of
                // an earlier reading of it carried over)
                let read: Vec<Vec<String>> = rows.iter().map(|row| row.iter().map(|cell| render_inlines(&cell.text).replace("<br>\n", "<br>")).collect()).collect();
                crate::ocr::table_written(key, &read);
                // (changed by the reader as a whole: written as the reader left it,
                // with mdBun's mark under it)
                if let Some((html, mark)) = crate::ocr::read_whole_table(key) {
                    out.push_str(&format!("{html}\n{mark}\n\n"));
                    return;
                }
            }
            // (html, with each cell's text between empty lines: Markdown
            // is read inside it, so links and headings work)
            if widths.is_empty() {
                out.push_str("<table>\n");
            } else {
                out.push_str("<table width=\"100%\">\n<colgroup>");
                for w in widths {
                    out.push_str(&if *w > 0 { format!("<col width=\"{w}%\">") } else { "<col>".to_string() });
                }
                out.push_str("</colgroup>\n");
            }
            // the title: a cell across all the columns (its row is marked,
            // and the row of the note: they are no rows of cells, see
            // `ocr::marked_tables`)
            let columns = rows.iter().map(|r| r.iter().map(|c| c.span.max(1)).sum::<usize>()).max().unwrap_or(1);
            if !title.is_empty() {
                out.push_str(&format!("<tr class=\"title\">\n<td colspan=\"{columns}\" align=\"center\">\n\n{}\n\n</td>\n</tr>\n", render_inlines(title).replace("<br>\n", "<br>").trim()));
            }
            for (r, row) in rows.iter().enumerate() {
                out.push_str("<tr>\n");
                for (c, cell) in row.iter().enumerate() {
                    let mut tag = String::from("<td");
                    if cell.span > 1 {
                        tag.push_str(&format!(" colspan=\"{}\"", cell.span));
                    }
                    match cell.align {
                        crate::Align::Left => {}
                        crate::Align::Center => tag.push_str(" align=\"center\""),
                        crate::Align::Right => tag.push_str(" align=\"right\""),
                    }
                    // the reader's own correction of the cell comes first
                    let corrected = if key.is_empty() { None } else { crate::ocr::read_cell_correction(key, r, c) };
                    let text = corrected.unwrap_or_else(|| render_inlines(&cell.text).replace("<br>\n", "<br>"));
                    if text.trim().is_empty() {
                        out.push_str(&format!("{tag}></td>\n"));
                    } else {
                        let hashes = if cell.heading > 0 { format!("{} ", "#".repeat(cell.heading.clamp(1, 6))) } else { String::new() };
                        out.push_str(&format!("{tag}>\n\n{hashes}{}\n\n</td>\n", text.trim()));
                    }
                }
                out.push_str("</tr>\n");
            }
            // the note at its foot: a cell across all the columns, too
            if !note.is_empty() {
                out.push_str(&format!("<tr class=\"note\">\n<td colspan=\"{columns}\">\n\n{}\n\n</td>\n</tr>\n", render_inlines(note).replace("<br>\n", "<br>").trim()));
            }
            out.push_str("</table>\n\n");
        }
        Block::Toc(entries) => {
            for e in entries {
                out.push_str(&format!("- {}\n", render_inlines(&e.title)));
            }
            out.push('\n');
        }
        // numbered by chapter_markdown, which writes the caption
        Block::Figure { page, n, .. } => {
            out.push_str(&format!("![Figure]({})\n\n", figure_file(*page, *n)));
        }
        Block::Code { text, key } => {
            // which image this was read from (invisible): a correction of
            // the text below is kept for the next conversion
            // (an empty line under it: the fence would else be part of the
            // HTML of the mark's line)
            if let Some(k) = key {
                out.push_str(&format!("{}{k} -->\n\n", crate::ocr::CODE_MARK));
            }
            out.push_str(&format!("```\n{text}\n```\n\n"));
        }
        Block::Rule => out.push_str("---\n\n"),
        // (marks for `bulleted`, which writes the item when all of it is there)
        Block::Bullet => out.push(ITEM_OPEN),
        Block::BulletEnd => out.push(ITEM_CLOSE),
        Block::Quote => out.push(QUOTE_OPEN),
        Block::QuoteEnd => out.push(QUOTE_CLOSE),
        Block::Panel => out.push(PANEL_OPEN),
        Block::BarPanel => out.push(BAR_OPEN),
        Block::PanelEnd => out.push(PANEL_CLOSE),
        Block::PageNote { label, text } => {
            out.push_str(&format!("{label}. {}\n\n", render_inlines(text)));
        }
    }
}

/// Blocks as Markdown, each as it stands in a chapter's file (an erratum's
/// paragraphs and formulas, see [`crate::errata`]).
pub(crate) fn blocks_markdown(blocks: &[Block]) -> String {
    let mut out = String::new();
    let mut in_list = false;
    for b in blocks {
        render_block(b, &mut out, &mut in_list);
    }
    out
}

fn backlinks(n: &Note) -> String {
    match n.backrefs.len() {
        0 => String::new(),
        1 => format!(" [↩](#{})", n.backrefs[0]),
        _ => n
            .backrefs
            .iter()
            .enumerate()
            .map(|(i, b)| format!(" [↩{}](#{})", i + 1, b))
            .collect(),
    }
}

/// A footnote as it stands in the bar's block where its page turns in
/// the middle of a paragraph (see `page_mark_inline`): a line of its own
/// above the bar. `size`: its type's, where the book sets its notes smaller.
fn note_inline(n: &Note, size: &str) -> String {
    let text: Vec<String> = n
        .blocks
        .iter()
        .filter_map(|b| match b {
            Block::Para(inl) => Some(render_inlines(inl).trim().to_string()),
            _ => None,
        })
        .collect();
    // (a line at the page's foot that has no number: as it is)
    let label = if n.label.is_empty() { String::new() } else { format!("**{}.** ", n.label) };
    format!("<span class=\"footnote\" style=\"display:block;{size}margin:0 0 0.5em\"><a id=\"{}\"></a>{label}{}{}</span>", n.id, text.join(" "), backlinks(n))
}

/// A share as a figure of CSS: "0.8", "0.85".
fn share(v: f32) -> String {
    let t = format!("{v:.2}");
    t.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The notes at the foot of a page are set apart from its text as the
/// printed page sets them apart: in smaller type, under a short rule at
/// the left — each where the book has it, the type as much smaller and
/// the rule as wide as it is there (see [`crate::FootLook`]). What is
/// written for it: the type's size as a style, and the rule on a line
/// of its own and inside the bar's block.
struct Foot {
    size: String,
    rule: String,
    rule_span: String,
}

impl Foot {
    fn of(look: Option<&crate::FootLook>) -> Foot {
        let size = look.map_or(1.0, |l| (l.size * 20.0).round() / 20.0);
        let wide = look.map_or(0.0, |l| (l.rule * 100.0).round());
        let size = if size < 0.95 { format!("font-size:{}em;", share(size.max(0.6))) } else { String::new() };
        // (`align` and `width` say the same to a reader that drops `style`)
        let (rule, rule_span) = if wide >= 1.0 {
            (
                format!("<hr class=\"footnote\" align=\"left\" width=\"{wide}%\" style=\"width:{wide}%;height:1px;border:0;margin:1.2em auto 0.7em 0;background:currentColor;opacity:0.6\">"),
                format!("<span class=\"footnote\" style=\"display:block;width:{wide}%;height:1px;margin:0.8em 0 0.6em;background:currentColor;opacity:0.6\"></span>"),
            )
        } else {
            Default::default()
        };
        Foot { size, rule, rule_span }
    }

    fn plain(&self) -> bool {
        self.size.is_empty() && self.rule.is_empty()
    }
}

/// The notes at the feet of pages, each page's set apart as that page
/// sets them (see [`Foot`]): a container around ordinary Markdown, like
/// a box of text ([`PANEL`]). Where the book sets them as it does its
/// text, they are paragraphs like the text's.
fn render_foot(notes: &[&Note], book: &Book, out: &mut String) {
    let mut k = 0;
    while k < notes.len() {
        let page = notes[k].page;
        let foot = Foot::of(page.and_then(|p| book.foot_looks.get(&p)));
        if !foot.plain() {
            let style = if foot.size.is_empty() { String::new() } else { format!(" style=\"{}\"", foot.size.trim_end_matches(';')) };
            out.push_str(&format!("<div class=\"footnote\"{style}>{}\n\n", foot.rule));
        }
        while k < notes.len() && notes[k].page == page {
            if notes[k].label.is_empty() {
                // (a line at the page's foot that has no number: as it is)
                let text: Vec<String> = notes[k].blocks.iter().filter_map(|b| if let Block::Para(inl) = b { Some(render_inlines(inl).trim().to_string()) } else { None }).collect();
                out.push_str(&format!("<a id=\"{}\"></a>{}\n\n", notes[k].id, text.join(" ")));
            } else {
                render_note(notes[k], &format!("{}.", notes[k].label), out);
            }
            k += 1;
        }
        if !foot.plain() {
            out.push_str("</div>\n\n");
        }
    }
}

fn render_note(n: &Note, label: &str, out: &mut String) {
    let mut first = true;
    let mut in_list = false;
    for b in &n.blocks {
        if first {
            first = false;
            if let Block::Para(inl) = b {
                out.push_str(&format!(
                    "<a id=\"{}\"></a>**{label}** {}{}\n\n",
                    n.id,
                    render_inlines(inl).trim(),
                    backlinks(n)
                ));
                continue;
            }
            out.push_str(&format!("<a id=\"{}\"></a>**{label}**{}\n\n", n.id, backlinks(n)));
        }
        render_block(b, out, &mut in_list);
    }
}

pub fn chapter_markdown(book: &Book, i: usize) -> String {
    bulleted(&chapter_markdown_marked(book, i))
}

/// [`chapter_markdown`] with the bulleted items still only marked (see
/// [`bulleted`]): the reader's notes and fixes are put back into this
/// text, where every block stands at the margin, and the items are
/// written after that — so a note inside an item is set in with it.
fn chapter_markdown_marked(book: &Book, i: usize) -> String {
    let mut s = chapter_body_marked(book, i);
    let mut nav = Vec::new();
    if i > 0 {
        let p = &book.chapters[i - 1];
        nav.push(format!("[← {}]({}.md)", p.title, p.slug));
    }
    if i + 1 < book.chapters.len() {
        let n = &book.chapters[i + 1];
        nav.push(format!("[{} →]({}.md)", n.title, n.slug));
    }
    // the way to the files before and after: at the top and at the bottom
    if !nav.is_empty() {
        let nav = nav.join(" · ");
        s = format!("{nav}\n\n---\n\n{s}---\n\n{nav}\n");
    }
    s
}

/// An equation's number that comes again in one chapter (a solutions
/// manual counts "(1)", "(2)" anew in each solution) gets an anchor of its
/// own each time: "eq-1", then "eq-1--2", "eq-1--3". A reference to the
/// number goes to the first.
fn distinct_equation_ids(text: &str) -> String {
    const OPEN: &str = "<a id=\"eq-";
    const CLOSE: &str = "\"></a>";
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(a) = rest.find(OPEN) {
        let after = &rest[a + OPEN.len()..];
        let Some(b) = after.find(CLOSE).filter(|&b| !after[..b].contains(['"', '<', '>', '\n'])) else {
            out.push_str(&rest[..a + OPEN.len()]);
            rest = after;
            continue;
        };
        let number = &after[..b];
        let n = seen.entry(number.to_string()).or_insert(0);
        *n += 1;
        out.push_str(&rest[..a + OPEN.len()]);
        out.push_str(number);
        if *n > 1 {
            out.push_str(&format!("--{n}"));
        }
        rest = &after[b..];
    }
    out.push_str(rest);
    out
}

/// The whole book in one file (`book.md`), so a browser's Ctrl+F searches
/// all of it. Links to chapter files become links inside the page (each
/// chapter starts with an anchor named after its file); an id used in
/// more than one chapter (each chapter's "ref-4") gets the chapter's file
/// name in front, in that chapter's links too.
pub fn book_markdown(book: &Book) -> String {
    bulleted(&book_markdown_marked(book))
}

fn book_markdown_marked(book: &Book) -> String {
    let bodies: Vec<String> = (0..book.chapters.len()).map(|i| chapter_body_marked(book, i)).collect();
    let slugs: Vec<&str> = book.chapters.iter().map(|c| c.slug.as_str()).collect();
    join_bodies(&book.title, &slugs, &bodies, true)
}

/// The line that opens book.md where it is known whom the book is by (a
/// reader names the book's tabs by it): the line of the book.md that is
/// there already, so a name the reader has put in or set right stays, else
/// `found`. Empty if there is neither.
pub(crate) fn by_line(dir: &Path, found: &str) -> String {
    const OPEN: &str = "<!-- pdf2md:by ";
    let old = std::fs::read_to_string(dir.join("book.md")).ok().and_then(|t| t.lines().next().and_then(|l| l.strip_prefix(OPEN)).and_then(|l| l.strip_suffix(" -->")).map(|l| l.trim().to_string()));
    let by = old.unwrap_or_else(|| found.trim().to_string()).replace("--", "-");
    if by.is_empty() { String::new() } else { format!("{OPEN}{by} -->\n\n") }
}

/// The line of book.md that names the type the book is set in, for a
/// reader to set its prose in a type like it (see [`crate::book_font`]):
/// `<!-- pdf2md:font times -->`, under the line of whom it is by. As that
/// line: the one of the book.md that is there already, so a type the reader
/// has put in or set right stays, else `found`. Empty if there is neither.
pub(crate) fn font_line(dir: &Path, found: &str) -> String {
    const OPEN: &str = "<!-- pdf2md:font ";
    let old = std::fs::read_to_string(dir.join("book.md")).ok().and_then(|t| t.lines().take(4).find_map(|l| l.strip_prefix(OPEN).and_then(|l| l.strip_suffix(" -->")).map(|l| l.trim().to_string())));
    let font = old.unwrap_or_else(|| found.trim().to_string()).replace("--", "-");
    if font.is_empty() { String::new() } else { format!("{OPEN}{font} -->\n\n") }
}

/// The line of book.md that tells how wide a reader's lines should be for
/// the prose to break where the PDF's lines do (see [`crate::prose_width`]):
/// `<!-- pdf2md:measure 31.48em -->`, under the line of the book's type. As
/// measured each time (not kept from an earlier book.md: it is no choice of
/// the reader's, and it follows the rules). Empty where nothing tells.
pub(crate) fn measure_line(lines: &crate::prose_width::Tally) -> String {
    let m = lines.mark();
    if m.is_empty() { String::new() } else { format!("<!-- pdf2md:measure {m} -->\n\n") }
}

/// The line of book.md that tells how far a reader sets in the first line
/// of a paragraph marked so (see `INDENT_MARK`): the book's indent,
/// `<!-- pdf2md:indent 1.47em -->`, under the line of its measure. As
/// measured each time. Empty where the book has none.
pub(crate) fn indent_line(indent: Option<f32>) -> String {
    match indent {
        Some(i) => format!("<!-- pdf2md:indent {i:.2}em -->\n\n"),
        None => String::new(),
    }
}

/// How the ids and the link targets of files read once the files are one
/// text (see [`join_bodies`]): `names` (without .md) and what each holds.
pub(crate) struct Joined<'a> {
    names: &'a [&'a str],
    slugs: HashMap<&'a str, usize>,
    /// how many of the files use an id
    seen: HashMap<String, usize>,
}

impl<'a> Joined<'a> {
    pub(crate) fn new(names: &'a [&'a str], bodies: &[String]) -> Self {
        let mut seen: HashMap<String, usize> = HashMap::new();
        for body in bodies {
            let ids: HashSet<&str> = scan(body, "id=\"", '"').into_iter().map(|(a, b)| &body[a..b]).collect();
            for id in ids {
                *seen.entry(id.to_string()).or_default() += 1;
            }
        }
        Joined { names, slugs: names.iter().enumerate().map(|(i, c)| (*c, i)).collect(), seen }
    }

    /// An id of file `ci`: one that more than one file uses gets its
    /// file's name in front.
    fn id(&self, ci: usize, id: &str) -> String {
        if self.seen.get(id).copied().unwrap_or(0) > 1 {
            format!("{}--{id}", self.names[ci])
        } else {
            id.to_string()
        }
    }

    /// The target of a link in file `ci`: a link into one of the files is
    /// a link inside the page. None: it leads elsewhere, and stays.
    fn target(&self, ci: usize, t: &str) -> Option<String> {
        if let Some(id) = t.strip_prefix('#') {
            return Some(format!("#{}", self.id(ci, id)));
        }
        let (file, frag) = t.split_once('#').map_or((t, None), |(f, g)| (f, Some(g)));
        let target = *file.strip_suffix(".md").and_then(|s| self.slugs.get(s))?;
        Some(match frag {
            Some(id) => format!("#{}", self.id(target, id)),
            None => format!("#{}", self.names[target]),
        })
    }

    /// What the reader added to the files (see [`crate::userdata`]), as it
    /// stands in the one text: a note's or a fix's link into one of the
    /// files is a link inside the page there, like the text's own — left as
    /// it was written it would open the chapter's file, out of the book.
    /// (A fix replaces text as converted, which has a link of its own
    /// in the page's form too.)
    pub(crate) fn user(&self, user: &crate::userdata::UserData) -> crate::userdata::UserData {
        let mut user = user.clone();
        let file = |slug: &Option<String>| slug.as_deref().and_then(|s| self.slugs.get(s).copied());
        for n in user.notes.iter_mut() {
            if let Some(ci) = file(&n.slug) {
                n.text = retarget(&n.text, |t| self.target(ci, t));
            }
        }
        for f in user.fixes.iter_mut() {
            if let Some(ci) = file(&f.slug) {
                f.was = retarget(&f.was, |t| self.target(ci, t));
                f.span = retarget(&f.span, |t| self.target(ci, t));
            }
        }
        user
    }
}

/// `text` with each of its link targets (`](…)`, `href="…"`) as `new`
/// gives it; None leaves one as it is.
pub(crate) fn retarget(text: &str, new: impl Fn(&str) -> Option<String>) -> String {
    let mut spots = scan(text, "href=\"", '"');
    spots.extend(scan(text, "](", ')'));
    spots.sort();
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for (a, b) in spots {
        if let Some(t) = new(&text[a..b]) {
            out.push_str(&text[last..a]);
            out.push_str(&t);
            last = b;
        }
    }
    out.push_str(&text[last..]);
    out
}

/// Files as one text: `names` (without .md) and what each holds. Links
/// between them become links inside the page, and an id that more than one
/// of them uses gets its file's name in front. `rules`: a line between.
pub(crate) fn join_bodies(title: &str, names: &[&str], bodies: &[String], rules: bool) -> String {
    let joined = Joined::new(names, bodies);
    // the book's title on top (a viewer names its tab after it)
    let mut out = if title.is_empty() { String::new() } else { format!("# {title}\n\n") };
    for (ci, body) in bodies.iter().enumerate() {
        if ci > 0 && rules {
            out.push_str("---\n\n");
        }
        out.push_str(&format!("<a id=\"{}\"></a>\n\n", names[ci]));
        // (start, end) of every id and link target, in order
        let mut spots: Vec<(usize, usize, bool)> = Vec::new();
        spots.extend(scan(body, "id=\"", '"').into_iter().map(|(a, b)| (a, b, true)));
        spots.extend(scan(body, "href=\"", '"').into_iter().map(|(a, b)| (a, b, false)));
        spots.extend(scan(body, "](", ')').into_iter().map(|(a, b)| (a, b, false)));
        spots.sort();
        let mut last = 0;
        for (a, b, is_id) in spots {
            let t = &body[a..b];
            let new = if is_id {
                joined.id(ci, t)
            } else {
                match joined.target(ci, t) {
                    Some(new) => new,
                    None => continue,
                }
            };
            out.push_str(&body[last..a]);
            out.push_str(&new);
            last = b;
        }
        out.push_str(&body[last..]);
    }
    out
}

/// (start, end) of the text between each `open` and the next `close`.
pub(crate) fn scan(s: &str, open: &str, close: char) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    let mut from = 0;
    while let Some(k) = s[from..].find(open) {
        let a = from + k + open.len();
        let Some(len) = s[a..].find(close) else { break };
        // a link target or id has no spaces or line breaks
        if !s[a..a + len].contains(char::is_whitespace) {
            v.push((a, a + len));
        }
        from = a;
    }
    v
}

const QUOTE_OPEN: char = '\u{3}';
const QUOTE_CLOSE: char = '\u{4}';
const PANEL_OPEN: char = '\u{5}';
const PANEL_CLOSE: char = '\u{6}';
const BAR_OPEN: char = '\u{7}';
/// A box of text: the book's panel of grey, drawn by any reader that
/// shows HTML (the look is written here, so that it needs no style sheet).
pub const PANEL: &str = "<div class=\"panel\" style=\"background:#8882;padding:0.1em 0.7em;margin:1em 0;border-radius:4px\">\n\n";
/// A box of text the book marks with a bar of grey down its left side:
/// that bar, and no ground.
pub const BAR_PANEL: &str = "<div class=\"panel\" style=\"border-left:3px solid #8889;padding:0.1em 0 0.1em 0.7em;margin:1em 0\">\n\n";
const PANEL_END: &str = "</div>\n\n";

const HANG_OPEN: char = '\u{8}';
/// An item whose label hangs (see `outlined`): opened, the character after
/// it telling its depth and how far its label hangs out; closed.
const HANG_ITEM: char = '\u{f}';
const HANG_ITEM_END: char = '\u{10}';

/// The depth of an item and how far its label hangs out, in tenths of a
/// type size, as one character (of the private area: no word of the text).
fn item_code(depth: u8, hang: f32, right: bool) -> char {
    char::from_u32(0xE000 + depth.min(9) as u32 * 1000 + if right { 500 } else { 0 } + ((hang * 10.0).round() as u32).clamp(5, 60)).unwrap_or('\u{E000}')
}

/// Items set as the book sets them, their labels hanging out to the left
/// of their text ("5.", and in it "(a)", "(b)": see
/// `structure::hanging_items`): each a block set in by as much as its
/// label hangs out, the label in the room to its left, in its own type;
/// the item holds what follows it up to its end — marked, or the next
/// item at its depth or less deep, a heading, a box, a problem of the
/// outline rule (`hung`), a page's notes, the end of the text.
fn outlined(text: &str) -> String {
    if !text.contains(HANG_ITEM) {
        return text.replace(HANG_ITEM_END, "");
    }
    fn close(out: &mut String) {
        let kept = out.trim_end_matches('\n').len();
        out.truncate(kept);
        out.push_str(if kept == 0 { "</div>\n\n" } else { "\n\n</div>\n\n" });
    }
    let mut out = String::with_capacity(text.len() + 4096);
    let mut open: Vec<u32> = Vec::new();
    let mut chars = text.char_indices().peekable();
    let mut line_start = true;
    while let Some((at, c)) = chars.next() {
        // (a rule drawn across the text ends the items as a heading does)
        let heading = line_start && (c == '#' || text[at..].starts_with("---\n"));
        if heading || matches!(c, HANG_OPEN | HANG_CLOSE | PANEL_OPEN | PANEL_CLOSE | BAR_OPEN) {
            while open.pop().is_some() {
                close(&mut out);
            }
        }
        match c {
            HANG_ITEM_END => {
                if open.pop().is_some() {
                    close(&mut out);
                }
                continue;
            }
            HANG_ITEM => {
                let code = chars.next().map_or(0, |(_, c)| c as u32).saturating_sub(0xE000);
                let (depth, right, hang) = (code / 1000, code % 1000 >= 500, (code % 500) as f32 / 10.0);
                while open.last().is_some_and(|&d| d >= depth) {
                    open.pop();
                    close(&mut out);
                }
                open.push(depth);
                if !out.is_empty() && !out.ends_with("\n\n") {
                    out.push_str(if out.ends_with('\n') { "\n" } else { "\n\n" });
                }
                out.push_str(&format!("<div class=\"item\" style=\"clear:both;padding-left:{hang}em\">\n\n"));
                // (the label, after the anchors at the paragraph's head)
                let rest = &text[at + c.len_utf8()..];
                let rest = &rest[rest.chars().next().map_or(0, char::len_utf8)..];
                let mut head = 0;
                while rest[head..].starts_with("<a id=\"") {
                    match rest[head..].find("</a>") {
                        Some(e) => head += e + 4,
                        None => break,
                    }
                }
                let word_end = rest[head..].find([' ', '\n']).map_or(rest.len(), |e| head + e);
                let word = &rest[head..word_end];
                let bare = word.trim_start_matches("**").trim_end_matches("**");
                let letter = bare.len() == 1 && bare.bytes().all(|b| b.is_ascii_lowercase());
                if (crate::is_label(bare) || letter) && rest[word_end..].starts_with(' ') {
                    out.push_str(&rest[..head]);
                    let label = if word.starts_with("**") { format!("<b>{bare}</b>") } else { bare.to_string() };
                    // (set to the right: a space's room after it)
                    let align = if right { ";text-align:right;padding-right:0.3em;box-sizing:border-box" } else { "" };
                    out.push_str(&format!("<span style=\"display:inline-block;white-space:nowrap;width:{hang}em;margin-left:-{hang}em{align}\">{label} </span>"));
                    // (a run of bold that goes on past the label: on again after it)
                    if word.starts_with("**") && !word.ends_with("**") {
                        out.push_str("**");
                    }
                    // (skip what was written: the label and the space after it)
                    let skip_to = at + c.len_utf8() + (text[at + c.len_utf8()..].len() - rest.len()) + word_end + 1;
                    while chars.peek().is_some_and(|&(k, _)| k < skip_to) {
                        chars.next();
                    }
                }
                line_start = false;
                continue;
            }
            _ => {}
        }
        out.push(c);
        line_start = c == '\n';
    }
    while open.pop().is_some() {
        close(&mut out);
    }
    out
}
const HANG_CLOSE: char = '\u{e}';
/// How far a problem's text is set in from its number that hangs out.
const HANG: &str = "2.6em";

/// The problems of a text whose numbers hang out to the left of their
/// text, as the book sets them (see `Blk::hangs`), each marked where it
/// begins: each as a container around ordinary Markdown, set in, its
/// number out in the room to its left. A problem goes on to the next, or
/// to a heading, or to the end of the text. Where HTML is not shown as
/// such (GitHub keeps no style), the number stands before the text as
/// before.
fn hung(text: &str) -> String {
    if !text.contains(HANG_OPEN) {
        return text.replace(HANG_CLOSE, "");
    }
    let open = format!("<div class=\"problem\" style=\"padding-left:{HANG}\">\n\n");
    let mut out = String::with_capacity(text.len() + 2048);
    let mut parts = text.split(HANG_OPEN);
    out.push_str(&parts.next().unwrap_or("").replace(HANG_CLOSE, ""));
    for part in parts {
        // (it ends before a heading of any level, or where its chapter's
        // text ends)
        let end = [part.find("\n#").map(|at| at + 1), part.find(HANG_CLOSE)].into_iter().flatten().min().unwrap_or(part.len());
        let (body, after) = part.split_at(end);
        let body = body.trim_start_matches('\n');
        // (its number, the first word set in bold: out to the left; a name
        // set in bold with it, "2.1 Measuring B", stays in bold at the head
        // of the text)
        let number = body.find("**").and_then(|a| {
            let b = body[a + 2..].find("**")? + a + 2;
            let bold = &body[a + 2..b];
            let (n, name) = bold.split_once(' ').map_or((bold, ""), |(n, name)| (n, name.trim()));
            (a < 200 && n.contains(|c: char| c.is_ascii_digit()) && body[..a].matches('<').count() == body[..a].matches('>').count()).then_some((a, b + 2, n, name))
        });
        let body = match number {
            Some((a, b, n, name)) => {
                let name = if name.is_empty() { String::new() } else { format!("**{name}** ") };
                format!("{}<b style=\"display:inline-block;width:{HANG};margin-left:-{HANG}\">{n}</b>{name}{}", &body[..a], body[b..].trim_start_matches(' '))
            }
            None => body.to_string(),
        };
        if !out.is_empty() && !out.ends_with("\n\n") {
            out.push_str(if out.ends_with('\n') { "\n" } else { "\n\n" });
        }
        out.push_str(&open);
        out.push_str(lettered(&body).trim_end_matches('\n'));
        out.push_str("\n\n</div>\n\n");
        out.push_str(after.replace(HANG_CLOSE, "").trim_start_matches('\n'));
    }
    out
}

/// How far a problem's part is set in from its letter that hangs out.
const PART: &str = "1.6em";
/// A problem's number hung out to the left (see `hung`), as written.
const HUNG_NUMBER: &str = "<b style=\"display:inline-block;width:2.6em;margin-left:-2.6em\">";

/// Where a problem's problems end, in the text of `part` that follows the
/// mark of its beginning (see `hung`).
fn problem_end(part: &str) -> usize {
    [part.find("\n#").map(|at| at + 1), part.find(HANG_CLOSE)].into_iter().flatten().min().unwrap_or(part.len())
}

/// The blocks of a text, parted at its empty lines; a fenced formula or
/// code is one block, blank lines in it and all.
fn chunks(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut open = false;
    for c in text.split("\n\n") {
        if open {
            let last = out.last_mut().unwrap();
            last.push_str("\n\n");
            last.push_str(c);
        } else {
            out.push(c.to_string());
        }
        let fences = c.lines().filter(|l| l.trim_start().starts_with("```")).count();
        open ^= fences % 2 == 1;
    }
    out
}

/// The mark of a problem's part at the head of a block, "a. " or "(a) ",
/// behind the anchors and the problem's number that may stand before it:
/// where the mark begins, its letter, whether it is in brackets, and its
/// length without the space after it.
fn part_mark(chunk: &str) -> Option<(usize, char, bool, usize)> {
    // (behind the mark of a paragraph set in, see `INDENT_MARK`)
    let mut at = if chunk.starts_with(INDENT_MARK) { INDENT_MARK.len() } else { 0 };
    loop {
        let rest = &chunk[at..];
        let anchor = rest.strip_prefix("<a id=\"").and_then(|r| r.find("\"></a>").filter(|&e| !r[..e].contains(['>', ' '])).map(|e| 7 + e + 6));
        let number = rest.strip_prefix(HUNG_NUMBER).and_then(|r| r.find("</b>").map(|e| HUNG_NUMBER.len() + e + 4));
        let bold = rest.strip_prefix("**").and_then(|r| r.find("**").filter(|&e| e > 0 && r[..e].chars().all(|c| c.is_ascii_digit() || c == '.')).map(|e| 2 + e + 2));
        match anchor.or(number) {
            Some(n) => at += n,
            None => match bold {
                Some(n) => {
                    at += n;
                    at += chunk[at..].len() - chunk[at..].trim_start_matches(' ').len();
                }
                None => break,
            },
        }
    }
    let rest = &chunk.as_bytes()[at..];
    match rest {
        [b'(', c @ b'a'..=b'z', b')', b' ', ..] => Some((at, *c as char, true, 3)),
        [c @ b'a'..=b'z', b'.', b' ', ..] => Some((at, *c as char, false, 2)),
        _ => None,
    }
}

/// A block that opens a worked solution ("**Solution:**"): the parts
/// after it are counted anew, from "a".
fn opens_solution(chunk: &str) -> bool {
    // (behind the mark of a paragraph set in, see `INDENT_MARK`)
    let mut c = chunk.strip_prefix(INDENT_MARK).unwrap_or(chunk);
    while let Some(r) = c.strip_prefix("<a id=\"").and_then(|r| r.find("\"></a>").map(|e| &r[e + 6..])) {
        c = r;
    }
    c.starts_with("**Solution")
}

/// The parts of a problem or an example, "a.", "b.", … or "(a)", "(b)",
/// … in turn, as the blocks each begins and the block before which it
/// ends: the next part, the solution that follows a statement, or the
/// end. Counted anew after "Solution:"; none in a run without "a" and "b".
fn part_spans(chunks: &[String]) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut run: Vec<usize> = Vec::new();
    let mut style = None;
    let close = |run: &mut Vec<usize>, end: usize, spans: &mut Vec<(usize, usize)>| {
        if run.len() >= 2 {
            for (k, &s) in run.iter().enumerate() {
                spans.push((s, run.get(k + 1).copied().unwrap_or(end)));
            }
        }
        run.clear();
    };
    for (i, c) in chunks.iter().enumerate() {
        if opens_solution(c) {
            close(&mut run, i, &mut spans);
            style = None;
            continue;
        }
        let Some((_, letter, paren, _)) = part_mark(c) else { continue };
        let next = (b'a' + run.len() as u8) as char;
        if letter == next && style.is_none_or(|s| s == paren) {
            style = Some(paren);
            run.push(i);
        }
    }
    close(&mut run, chunks.len(), &mut spans);
    spans
}

/// The first part missing at the head of a block while the next begins
/// one: its letter, whether in brackets, and the blocks it may be run
/// into (from the part before it, or the opening, to the next part).
fn run_in(cs: &[String]) -> Option<(char, bool, usize, usize)> {
    let mut next = b'a';
    let mut from = 0;
    let mut style = None;
    for (i, c) in cs.iter().enumerate() {
        if opens_solution(c) {
            (next, from, style) = (b'a', i, None);
            continue;
        }
        let Some((_, letter, paren, _)) = part_mark(c) else { continue };
        if style.is_some_and(|s| s != paren) {
            continue;
        }
        if letter as u8 == next {
            (next, from, style) = (next + 1, i, Some(paren));
        } else if letter as u8 == next + 1 {
            return Some((next as char, paren, from, i));
        }
    }
    None
}

/// Formulas labelled by capitals read into a display, "( A ) ∇ × L = …",
/// where the label that comes next heads the line after it, "(B) …" and
/// its formula: the lines of one list, the first a line too (Zangwill's
/// two identities of Application 1.1). The small letters of a problem's
/// parts follow `parted_problem`'s count.
fn capitals_go_on(parts: &[(char, String)], after: Option<&String>) -> bool {
    let Some(&(last, _)) = parts.last() else { return false };
    parts[0].0 == 'A' && last.is_ascii_uppercase() && after.is_some_and(|a| a.starts_with(&format!("({}) $`", (last as u8 + 1) as char)))
}

/// A part's letter at the head of a formula, "( a ) …", "(a) …" or
/// "\text{(a)} \quad …": the letter and the rest.
fn tex_mark(tex: &str) -> Option<(char, &str)> {
    let t = tex.trim_start().trim_start_matches('&').trim_start();
    let (letter, rest) = if let Some(r) = t.strip_prefix("\\text{(").or_else(|| t.strip_prefix("\\mathrm{(")) {
        let mut ch = r.chars();
        let l = ch.next()?;
        (l, ch.as_str().strip_prefix(")}")?)
    } else {
        let r = t.strip_prefix('(')?.trim_start();
        let mut ch = r.chars();
        let l = ch.next()?;
        (l, ch.as_str().trim_start().strip_prefix(')')?)
    };
    if !('a'..='h').contains(&letter) && !('A'..='H').contains(&letter) {
        return None;
    }
    let rest = rest.trim_start();
    let rest = rest.strip_prefix("\\quad").or_else(|| rest.strip_prefix("\\qquad")).unwrap_or(rest).trim();
    (!rest.is_empty() && !rest.starts_with(['=', '&'])).then_some((letter, rest))
}

/// The places (keys of `second-` anchors) of the displayed formulas that
/// `parted` made lines of a problem's parts: lines of the text, which the
/// list of equations to check leaves out, as it leaves out every formula
/// in a sentence.
static LINED: std::sync::Mutex<std::collections::BTreeSet<String>> = std::sync::Mutex::new(std::collections::BTreeSet::new());

/// A displayed formula into which the conversion read the letters of
/// parts set as lines "(a) formula" (Zangwill: "( a ) \nabla \cdot …",
/// "\text{(b)} \quad …", or the rows of one aligned block): the parts as
/// lines of their own, letter and formula in the sentence, as printed.
/// Not a formula with a number of its own.
fn math_parts(chunk: &str) -> Option<Vec<(char, String)>> {
    let c = chunk.trim();
    let c = c.strip_prefix("```math\n")?;
    let end = c.rfind("\n```")?;
    let after = c[end + 4..].trim();
    if !(after.is_empty() || (after.starts_with("<!-- mdBun:corrected") && after.ends_with("-->") && !after.contains('\n'))) {
        return None;
    }
    let tex = c[..end].trim();
    let rows: Vec<&str> = match tex.strip_prefix("\\begin{aligned}").and_then(|t| t.strip_suffix("\\end{aligned}")) {
        Some(inner) => inner.split("\\\\").map(str::trim).filter(|r| !r.is_empty()).collect(),
        None => vec![tex],
    };
    let parts: Vec<(char, String)> = rows.iter().map(|r| tex_mark(r).map(|(l, rest)| (l, rest.trim_end_matches("\\\\").trim().to_string()))).collect::<Option<_>>()?;
    let in_turn = parts.windows(2).all(|w| w[1].0 as u8 == w[0].0 as u8 + 1);
    (in_turn && !parts.iter().any(|(_, t)| t.contains("\\tag") || t.contains('&'))).then_some(parts)
}

/// A block that is a sentence's words (and inline formulas), not a
/// displayed formula, a table, a page's mark or the like.
fn wordy(chunk: &str) -> bool {
    let c = chunk.trim_start();
    !(c.is_empty() || c.contains("```") || ["<div", "<hr", "<!--", "<a id=\"img-", "<a id=\"eq-", "<table", "|", "#", ">", "$$", "- "].iter().any(|p| c.starts_with(p)))
}

/// Each box of a text (see `panelled`), its text between the mark that
/// opens it and the one that closes it, given to `f`.
fn in_panels(text: &str, f: impl Fn(&str) -> String) -> String {
    if !text.contains([PANEL_OPEN, BAR_OPEN]) {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + 256);
    let mut rest = text;
    while let Some(at) = rest.find([PANEL_OPEN, BAR_OPEN]) {
        let m = rest[at..].chars().next().unwrap().len_utf8();
        out.push_str(&rest[..at + m]);
        rest = &rest[at + m..];
        let end = [rest.find([PANEL_OPEN, BAR_OPEN, PANEL_CLOSE]), rest.find("\n# ").map(|e| e + 1)].into_iter().flatten().min().unwrap_or(rest.len());
        out.push_str(&f(&rest[..end]));
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// The parts of each problem (see `hung`) and of each example in a box,
/// "a.", "b.", … or "(a)", "(b)", …, each made a paragraph of its own
/// where the conversion ran them together: parts set as lines of one
/// paragraph ("a. …<br>" over "b. …"), a part run into the sentence
/// before it (part "a" behind the problem's opening sentence where it
/// begins on the next page), parts read into a displayed formula (see
/// `math_parts`), and a line of a part's sentence taken for a paragraph
/// of its own (its first word in small letters, the paragraph above it a
/// sentence that has not ended). Done before the reader's notes and fixes
/// are put back, which find their paragraphs by their first words.
fn parted(text: &str) -> String {
    let text = in_panels(text, parted_problem);
    if !text.contains(HANG_OPEN) {
        return text;
    }
    let mut out = String::with_capacity(text.len() + 256);
    let mut parts = text.split(HANG_OPEN);
    out.push_str(parts.next().unwrap_or(""));
    for part in parts {
        out.push(HANG_OPEN);
        let (body, after) = part.split_at(problem_end(part));
        out.push_str(&parted_problem(body));
        out.push_str(after);
    }
    out
}

fn parted_problem(body: &str) -> String {
    let lead = body.len() - body.trim_start_matches('\n').len();
    let tail = body.len() - body.trim_end_matches('\n').len();
    if lead + tail >= body.len() {
        return body.to_string();
    }
    let inner = &body[lead..body.len() - tail];
    // (lines of one paragraph, each a part)
    let mut text = String::with_capacity(inner.len());
    let mut rest = inner;
    while let Some(at) = rest.find("<br>\n") {
        text.push_str(&rest[..at]);
        let next = &rest[at + 5..];
        text.push_str(if part_mark(next).is_some_and(|(at, ..)| at == 0) { "\n\n" } else { "<br>\n" });
        rest = next;
    }
    text.push_str(rest);
    let mut cs = chunks(&text);
    // (parts read into a displayed formula, each where the letters before
    // it lead up to it: a line "(b) formula" of their own)
    let mut next = b'a';
    let mut capitals = false;
    let mut i = 0;
    while i < cs.len() {
        if opens_solution(&cs[i]) {
            next = b'a';
        } else if let Some((l, ..)) = part_mark(&cs[i]) {
            if l as u8 == next {
                next += 1;
            }
        } else if let Some(parts) = math_parts(&cs[i]).filter(|p| p[0].0 as u8 == next || capitals_go_on(p, cs.get(i + 1))) {
            let mut lines: Vec<String> = parts.iter().map(|(l, t)| format!("({l}) $`{t}`$")).collect();
            if parts[0].0.is_ascii_lowercase() {
                next += lines.len() as u8;
            } else {
                capitals = true;
            }
            let n = lines.len();
            cs.splice(i..=i, lines.drain(..));
            // (the formula's own anchor, a block of its own above it, goes
            // to the head of its line)
            if i > 0 && cs[i - 1].starts_with("<a id=\"") && cs[i - 1].ends_with("\"></a>") && !cs[i - 1].contains('\n') {
                let anchor = cs.remove(i - 1);
                if let Some(key) = anchor.strip_prefix("<a id=\"second-").and_then(|k| k.strip_suffix("\"></a>")) {
                    LINED.lock().unwrap().insert(key.to_string());
                }
                i -= 1;
                cs[i].insert_str(0, &anchor);
            }
            // (the conversion's own reading of a formula corrected by hand
            // goes with it)
            if i > 0 && cs[i - 1].starts_with("<!-- pdf2md:fix ") && cs[i - 1].ends_with("-->") && !cs[i - 1].contains('\n') {
                cs.remove(i - 1);
                i -= 1;
            }
            i += n;
            continue;
        }
        i += 1;
    }
    // (a part run into the sentence before it: "… wave functions. a.
    // Construct …", where the part after it begins a paragraph)
    while let Some((letter, paren, from, to)) = run_in(&cs) {
        let mark = if paren { format!("({letter}) ") } else { format!("{letter}. ") };
        let found = (from..to).rev().find_map(|k| {
            let c = &cs[k];
            [". ", ": ", "? ", "! ", "; ", ".`$ "].iter().filter_map(|end| c.find(&format!("{end}{mark}")).map(|at| at + end.len())).min().map(|at| (k, at))
        });
        let Some((k, at)) = found else { break };
        let (head, tail) = cs[k].split_at(at);
        let (head, tail) = (head.trim_end().to_string(), tail.to_string());
        cs[k] = head;
        cs.insert(k + 1, tail);
    }
    if part_spans(&cs).is_empty() {
        return if capitals { format!("{}{}{}", &body[..lead], cs.join("\n\n"), &body[body.len() - tail..]) } else { body.to_string() };
    }
    // (a line of a part's sentence apart: back into its paragraph)
    'join: loop {
        for (start, end) in part_spans(&cs) {
            for k in start + 1..end {
                let begins_lower = cs[k].starts_with(|c: char| c.is_ascii_lowercase()) && part_mark(&cs[k]).is_none();
                let open_end = !cs[k - 1].trim_end().ends_with(['.', '?', '!', ':']);
                if begins_lower && open_end && wordy(&cs[k - 1]) && wordy(&cs[k]) {
                    let line = cs.remove(k);
                    let prev = &mut cs[k - 1];
                    prev.truncate(prev.trim_end().len());
                    prev.push(' ');
                    prev.push_str(&line);
                    continue 'join;
                }
            }
        }
        break;
    }
    format!("{}{}{}", &body[..lead], cs.join("\n\n"), &body[body.len() - tail..])
}

/// The parts of a problem or an example (see `parted`), each a container
/// set in, its letter out in the room to its left, in the text's type, as
/// the books set them: the parts nest in the problems as the problems
/// stand in their list.
fn lettered(body: &str) -> String {
    let lead = body.len() - body.trim_start_matches('\n').len();
    let tail = body.len() - body.trim_end_matches('\n').len();
    if lead + tail >= body.len() {
        return body.to_string();
    }
    let cs = chunks(&body[lead..body.len() - tail]);
    let spans = part_spans(&cs);
    if spans.is_empty() {
        return body.to_string();
    }
    let open = format!("<div class=\"part\" style=\"padding-left:{PART}\">\n\n");
    let mut out = String::with_capacity(body.len() + 256 * spans.len());
    out.push_str(&body[..lead]);
    for (i, c) in cs.iter().enumerate() {
        if i > 0 {
            out.push_str("\n\n");
        }
        if spans.iter().any(|&(_, end)| end == i) {
            out.push_str("</div>\n\n");
        }
        if spans.iter().any(|&(start, _)| start == i) {
            let (at, _, _, len) = part_mark(c).unwrap();
            let (head, mark, text) = (&c[..at], &c[at..at + len], &c[at + len + 1..]);
            out.push_str(&open);
            // (the problem's number on the line of part "a": out past the
            // letter, the two side by side)
            match head.find(HUNG_NUMBER) {
                Some(n) => {
                    out.push_str(&head[..n]);
                    out.push_str(&format!("<b style=\"display:inline-block;width:{HANG};margin-left:-4.2em\">"));
                    out.push_str(&head[n + HUNG_NUMBER.len()..]);
                    out.push_str(&format!("<span style=\"display:inline-block;width:{PART}\">{mark}</span>"));
                }
                None => {
                    out.push_str(head);
                    out.push_str(&format!("<span style=\"display:inline-block;width:{PART};margin-left:-{PART}\">{mark}</span>"));
                }
            }
            out.push_str(text);
        } else {
            out.push_str(c);
        }
    }
    if spans.iter().any(|&(_, end)| end == cs.len()) {
        out.push_str("\n\n</div>");
    }
    out.push_str(&body[body.len() - tail..]);
    out
}

/// The boxes of a text, marked where they begin and end, as containers
/// around ordinary Markdown. Each that is opened is closed: at its end,
/// before the title of a file ("# "), or where the text ends.
fn panelled(text: &str) -> String {
    let text = &in_panels(&hung(&outlined(text)), lettered);
    if !text.contains([PANEL_OPEN, BAR_OPEN, PANEL_CLOSE]) {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + 256);
    let mut open = false;
    let close = |out: &mut String| {
        let kept = out.trim_end_matches('\n').len();
        out.truncate(kept);
        out.push_str("\n\n");
        out.push_str(PANEL_END);
    };
    for (n, part) in text.split_inclusive([PANEL_OPEN, BAR_OPEN, PANEL_CLOSE]).enumerate() {
        let (body, mark) = match part.chars().last() {
            Some(m @ (PANEL_OPEN | BAR_OPEN | PANEL_CLOSE)) => (&part[..part.len() - m.len_utf8()], Some(m)),
            _ => (part, None),
        };
        let body = if n > 0 { body.trim_start_matches('\n') } else { body };
        // (a file's title inside an open box: the box ends before it)
        match body.find("\n# ").filter(|_| open) {
            Some(at) => {
                out.push_str(&body[..at + 1]);
                close(&mut out);
                open = false;
                out.push_str(&body[at + 1..]);
            }
            None => out.push_str(body),
        }
        match mark {
            Some(m @ (PANEL_OPEN | BAR_OPEN)) if !open => {
                if !out.is_empty() && !out.ends_with("\n\n") {
                    out.push_str(if out.ends_with('\n') { "\n" } else { "\n\n" });
                }
                out.push_str(if m == BAR_OPEN { BAR_PANEL } else { PANEL });
                open = true;
            }
            Some(PANEL_CLOSE) if open => {
                close(&mut out);
                open = false;
            }
            _ => {}
        }
    }
    if open {
        close(&mut out);
    }
    out
}

/// The quotations of a text, marked where they begin and end, as
/// Markdown block quotations: "> " before each of their lines.
fn quoted(text: &str) -> String {
    let text = &panelled(text);
    if !text.contains(QUOTE_OPEN) {
        return text.replace(QUOTE_CLOSE, "");
    }
    let mut out = String::with_capacity(text.len() + text.len() / 50);
    let mut parts = text.split(QUOTE_OPEN);
    out.push_str(&parts.next().unwrap_or("").replace(QUOTE_CLOSE, ""));
    for part in parts {
        let (quote, after) = part.split_once(QUOTE_CLOSE).unwrap_or((part, ""));
        for line in quote.trim_matches('\n').lines() {
            out.push_str(if line.is_empty() { ">" } else { "> " });
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
        out.push_str(after.replace(QUOTE_CLOSE, "").trim_start_matches('\n'));
    }
    out
}

const ITEM_OPEN: char = '\u{1}';
const ITEM_CLOSE: char = '\u{2}';

/// The bulleted items of a text, marked where they begin and end, as
/// Markdown list items: "- " before the item's first line, and every
/// other line of it set in under that, so its equations and further
/// paragraphs stay part of the item.
fn bulleted(text: &str) -> String {
    let text = &quoted(text);
    if !text.contains(ITEM_OPEN) {
        return text.replace(ITEM_CLOSE, "");
    }
    let mut out = String::with_capacity(text.len() + text.len() / 20);
    let mut parts = text.split(ITEM_OPEN);
    out.push_str(&parts.next().unwrap_or("").replace(ITEM_CLOSE, ""));
    for part in parts {
        let (item, after) = part.split_once(ITEM_CLOSE).unwrap_or((part, ""));
        if !out.is_empty() && !out.ends_with("\n\n") {
            out.push_str(if out.ends_with('\n') { "\n" } else { "\n\n" });
        }
        let mut first = true;
        for line in item.trim_matches('\n').lines() {
            if line.is_empty() {
                out.push('\n');
            } else {
                out.push_str(if first { "- " } else { "  " });
                out.push_str(line);
                out.push('\n');
                first = false;
            }
        }
        out.push('\n');
        out.push_str(after.replace(ITEM_CLOSE, "").trim_start_matches('\n'));
    }
    out
}

/// A chapter's text without the links to the chapters before and after.
pub(crate) fn chapter_body(book: &Book, i: usize) -> String {
    bulleted(&chapter_body_marked(book, i))
}

fn chapter_body_marked(book: &Book, i: usize) -> String {
    let ch = &book.chapters[i];
    let indent = book_indent(book);
    // (a title set centered, or in lines of its own: as it is set)
    let title = if ch.heading.is_empty() { ch.title.clone() } else { render_inlines(&crate::no_emph(ch.heading.clone())).replace("<br>\n", "<br>") };
    // (what stands above the title: the book's title above "Contents")
    let mut s = String::new();
    for b in &ch.lead {
        let mut text = String::new();
        render_block(&b.block, &mut text, &mut false);
        s.push_str(&if b.centered { format!("<div align=\"center\">\n\n{text}</div>\n\n") } else { text });
    }
    // The page the file opens on begins above its title: the title is
    // printed on that page, not at the foot of the page before. So the
    // page's bar and marker come first.
    // (one page: a marker after it is of the page after the title's, an
    // empty one)
    let opening = ch.blocks.iter().take(1).take_while(|b| matches!(&b.block, crate::Block::Anchor(id) if page_label(id).is_some())).count();
    for b in &ch.blocks[..opening] {
        render_block(&b.block, &mut s, &mut false);
    }
    // Pages without a printed number: a marker by their number in the
    // PDF, before the first thing that starts on them. An empty one has
    // its bar before the next page that holds something; those after the
    // file's last text close the file (an empty page belongs to what
    // comes before it). The file's pages: from its first to the next
    // file's first.
    let first_page = |c: &crate::Chapter| c.blocks.iter().find(|b| !matches!(b.block, crate::Block::Anchor(_))).or(c.blocks.first()).map(|b| b.page);
    let own_from = if i == 0 { 0 } else { first_page(ch).unwrap_or(usize::MAX) };
    let own_to = book.chapters[i + 1..].iter().find_map(first_page).unwrap_or(book.pdf_pages.len());
    let mut unnumbered: std::collections::BTreeSet<usize> = unnumbered_pages(book).into_iter().filter(|q| *q >= own_from && *q < own_to).collect();
    let pdf_mark = |q: usize| {
        let n = book.pdf_pages[q];
        format!("{PAGE_BAR}\n<a id=\"pdf-p{n}\"{}><sup>[PDF p. {n}]</sup></a>\n\n", pdf_link(n))
    };
    if let (0, Some(first)) = (opening, first_page(ch)) {
        while let Some(q) = unnumbered.first().copied().filter(|q| *q <= first) {
            unnumbered.remove(&q);
            s.push_str(&pdf_mark(q));
        }
    }
    s.push_str(&if ch.centered { format!("<div align=\"center\">\n\n# {title}\n\n</div>\n\n") } else { format!("# {title}\n\n") });
    let mut in_list = false;
    // a run of centered blocks goes in one centered div (page markers
    // between them don't break it)
    let mut centered = false;
    // pictures are numbered through the whole book
    // (the book's cover, a picture alone on the PDF's first page, is no
    // figure of the book: it has no number and no caption)
    let cover = book.pdf_pages.first() == Some(&1)
        && book.chapters.iter().flat_map(|c| &c.blocks).filter(|b| b.page == 0 && !matches!(b.block, crate::Block::Anchor(_))).count() == 1;
    let is_fig = |b: &crate::Blk| matches!(b.block, crate::Block::Figure { .. }) && !(cover && b.page == 0);
    let mut fig_no = book.chapters[..i].iter().flat_map(|c| &c.blocks).filter(|b| is_fig(b)).count();
    // The footnotes of a page stand at the foot of that page: before the
    // bar of the next page (inside the bar's own block, where the page
    // turns in the middle of a paragraph), or at the chapter's end.
    let mut foot: std::collections::VecDeque<&Note> = ch.notes.iter().filter(|n| n.page.is_some()).collect();
    // The paragraphs that pictures break off in the middle of a sentence
    // (see `OVER_PAGE`): where each of them stops.
    let breaks: HashSet<usize> = (0..ch.blocks.len()).filter(|c| ch.blocks[*c].goes_on).filter_map(|c| crate::before_floats(&ch.blocks, c)).filter(|p| *p >= opening).collect();
    // (such a block is open: what is written goes into its float)
    let mut over = false;
    // (how many bulleted items the block at hand stands in: their
    // paragraphs begin where the item's words do, and are not set in)
    let mut bullets = 0usize;
    for (bi, b) in ch.blocks.iter().enumerate().skip(opening) {
        match b.block {
            crate::Block::Bullet => bullets += 1,
            crate::Block::BulletEnd => bullets = bullets.saturating_sub(1),
            _ => {}
        }
        // (what stands on a later page: the notes of the pages before it first)
        let mut ending: Vec<&Note> = Vec::new();
        while foot.front().is_some_and(|n| n.page.is_some_and(|p| p < b.page)) {
            ending.push(foot.pop_front().unwrap());
        }
        if !ending.is_empty() {
            if in_list {
                s.push('\n');
                in_list = false;
            }
            // (a problem set in from its number ends before the notes: see `hung`)
            s.push(HANG_CLOSE);
            render_foot(&ending, book, &mut s);
        }
        // A page that turns between the entries of a list, before an entry
        // set in from the margin (the chapters of a part, in the contents):
        // the marker goes onto the entry before it, as for a page without
        // a number below. A bar on lines of its own would end the list,
        // and the entries after it would start a new one at the margin.
        if let (true, crate::Block::Anchor(id)) = (in_list, &b.block) {
            let next = ch.blocks[bi + 1..].iter().find(|b| !matches!(b.block, crate::Block::Anchor(_)));
            if let (Some(l), Some(Block::Item { level, .. })) = (page_label(id), next.map(|b| &b.block)) {
                if *level > 0 {
                    let approx = if crate::page_is_approx(id) { "≈" } else { "" };
                    s.push_str(&page_mark_in_list(id, "", &format!("{approx}p. {l}")));
                    continue;
                }
            }
        }
        let neutral = matches!(b.block, crate::Block::Anchor(_));
        while let Some(q) = unnumbered.first().copied().filter(|q| *q <= b.page) {
            unnumbered.remove(&q);
            let n = book.pdf_pages[q];
            if q == b.page && in_list && matches!(b.block, Block::Item { level, .. } if level > 0) {
                s.push_str(&page_mark_in_list(&format!("pdf-p{n}"), &pdf_link(n), &format!("PDF p. {n}")));
            } else {
                if in_list {
                    s.push('\n');
                    in_list = false;
                }
                if centered {
                    s.push_str("</div>\n\n");
                    centered = false;
                }
                s.push_str(&pdf_mark(q));
            }
        }
        // (a page's bar and marker stand at the left like all others, not
        // in the middle with the centered lines around them)
        if centered && matches!(&b.block, crate::Block::Anchor(id) if page_label(id).is_some()) {
            s.push_str("</div>\n\n");
            centered = false;
        }
        if !neutral && b.centered != centered {
            if in_list {
                s.push('\n');
                in_list = false;
            }
            s.push_str(if b.centered { "<div align=\"center\">\n\n" } else { "</div>\n\n" });
            centered = b.centered;
        }
        if let crate::Block::Figure { page, n, label, .. } = &b.block {
            if in_list {
                s.push('\n');
                in_list = false;
            }
            if !is_fig(b) {
                s.push_str(&format!("![Cover]({})\n\n", figure_file(*page, *n)));
                continue;
            }
            fig_no += 1;
            // the book's own caption right after it ("Fig. 1.1 …"): that is
            // the caption; otherwise a visible one of ours, so a search for
            // "Figure" finds each picture
            // (several pictures side by side over one caption are that
            // figure's, each of them)
            let next = ch.blocks[bi + 1..].iter().find(|o| !matches!(o.block, crate::Block::Anchor(_)) && !(matches!(o.block, crate::Block::Figure { .. }) && o.page == b.page));
            let own_caption = |b: &crate::Blk| match &b.block {
                crate::Block::Para(inl) => crate::links::caption(inl).filter(|(kind, _)| *kind == "figure"),
                _ => None,
            };
            // (or after one line under the pictures: the names of the
            // people in them, above the caption)
            let after = ch.blocks[bi + 1..].iter().filter(|o| !matches!(o.block, crate::Block::Anchor(_) | crate::Block::Figure { .. })).take_while(|o| o.page == b.page).nth(1);
            let named = next.is_some_and(|o| matches!(&o.block, crate::Block::Para(inl) if crate::plain(inl).len() <= 120) && o.page == b.page);
            // (or after the row it stands in, each picture over its name)
            let row_end = ch.blocks[bi + 1..].iter().position(|o| matches!(o.block, crate::Block::ColumnsEnd)).filter(|k| ch.blocks[bi + 1..bi + 1 + k].iter().all(|o| o.page == b.page && !matches!(o.block, crate::Block::Columns(_))));
            let under_row = row_end.and_then(|k| ch.blocks[bi + 2 + k..].iter().find(|o| !matches!(o.block, crate::Block::Anchor(_))));
            if let Some(own) = next.and_then(own_caption).or_else(|| after.filter(|_| named).and_then(own_caption)).or_else(|| under_row.and_then(own_caption)) {
                s.push_str(&format!("![Fig. {}]({})\n\n", own.1, figure_file(*page, *n)));
                continue;
            }
            let caption = match label {
                Some(l) => format!("Figure {fig_no} (p. {l})"),
                None => format!("Figure {fig_no}"),
            };
            s.push_str(&format!("![{caption}]({})\n\n_{caption}_\n\n", figure_file(*page, *n)));
            continue;
        }
        let para = if let crate::Block::Para(inl) = &b.block { Some(inl) } else { None };
        let (resumes, stops) = (over && para.is_some() && b.goes_on, para.is_some() && breaks.contains(&bi));
        // (a caption in lines as long as the text's: set closer)
        let caption = !resumes && !stops && !b.centered && para.is_some_and(|inl| crate::links::caption(inl).is_some());
        if (resumes || stops || caption) && in_list {
            s.push('\n');
            in_list = false;
        }
        // (an item whose label hangs out to the left: see `outlined`;
        // inside the bar of a paragraph that goes on over a page)
        let items = |s: &mut String| {
            if let Some(i) = b.indent.filter(|_| para.is_some()) {
                s.extend(std::iter::repeat_n(HANG_ITEM_END, i.closes as usize));
                if i.opens > 0 {
                    s.push(HANG_ITEM);
                    s.push(item_code(i.opens, i.hang, i.right));
                }
            }
        };
        if resumes {
            s.push_str("</div>\n\n");
            items(&mut s);
        } else {
            items(&mut s);
            s.push_str(if stops { OVER_PAGE } else if caption { CAPTION } else { "" });
        }
        // (a problem whose number hangs out to the left: see `hung`)
        if b.hangs && para.is_some() {
            s.push(HANG_OPEN);
        }
        INDENT_NEXT.set(!resumes && !stops && !caption && bullets == 0 && set_in(b, indent));
        let mut written = false;
        // A paragraph that goes on over a page: the notes of the page
        // that ends in it go into the bar's block, above the bar. (Only
        // where its markers are the pages of the PDF, one after another.)
        if let crate::Block::Para(inl) = &b.block {
            let marks: Vec<&String> = inl.iter().filter_map(|x| if let Inline::Anchor(id) = x { page_label(id).map(|_| id) } else { None }).collect();
            let turns = |k: usize| book.labels.get(b.page + k + 1).and_then(|l| l.as_ref()).is_some_and(|l| marks[k] == &format!("p{l}"));
            if !marks.is_empty() && (0..marks.len()).all(turns) && foot.front().is_some_and(|n| n.page.is_some_and(|p| p < b.page + marks.len())) {
                let mut text = String::new();
                render_block(&b.block, &mut text, &mut in_list);
                for (k, id) in marks.iter().enumerate() {
                    let mut ending: Vec<&Note> = Vec::new();
                    while foot.front().is_some_and(|n| n.page.is_some_and(|p| p <= b.page + k)) {
                        ending.push(foot.pop_front().unwrap());
                    }
                    if ending.is_empty() {
                        continue;
                    }
                    // (right after the opening of the bar's block)
                    let mark = text.find(&format!("<a id=\"{id}\"><sup>["));
                    let at = mark.and_then(|m| text[..m].rfind("<span class=\"page\"")).and_then(|open| text[open..].find('>').map(|e| open + e + 1));
                    // The page may turn at the paragraph's end (an empty
                    // page follows): its bar is then a line of its own, and
                    // the notes stand as paragraphs above it.
                    let bar = text.find(&format!("<a id=\"{id}\"")).and_then(|m| text[..m].rfind(PAGE_BAR));
                    let mut apart = String::new();
                    render_foot(&ending, book, &mut apart);
                    match (at, bar) {
                        (Some(at), _) => {
                            // (the notes of a page, of two where an empty one lies between: as the first is set)
                            let foot = Foot::of(ending[0].page.and_then(|p| book.foot_looks.get(&p)));
                            text.insert_str(at, &format!("{}{}", foot.rule_span, ending.iter().map(|n| note_inline(n, &foot.size)).collect::<String>()));
                        }
                        (None, Some(bar)) => text.insert_str(bar, &apart),
                        (None, None) => text.push_str(&apart),
                    }
                }
                s.push_str(&text);
                written = true;
            }
        }
        if !written {
            render_block(&b.block, &mut s, &mut in_list);
        }
        INDENT_NEXT.set(false);
        if stops {
            s.push_str(OVER_FLOAT);
            over = true;
        } else if resumes {
            s.push_str(OVER_END);
            over = false;
        } else if caption {
            s.push_str("</div>\n\n");
        }
    }
    if in_list {
        s.push('\n');
    }
    // (the last problem ends with the chapter's text: not the notes of its
    // last page, nor what follows the file's text)
    s.push(HANG_CLOSE);
    if over {
        s.push_str("</div>\n\n");
        s.push_str(OVER_END);
    }
    if centered {
        s.push_str("</div>\n\n");
    }
    // (the empty pages after the file's last text)
    for q in std::mem::take(&mut unnumbered) {
        s.push_str(&pdf_mark(q));
    }
    // the notes of the chapter's last page
    render_foot(&Vec::from(foot), book, &mut s);
    // notes from the end of the book: at the end of their chapter
    if ch.notes.iter().any(|n| n.page.is_none()) {
        s.push_str("---\n\n## Notes\n\n");
        for n in ch.notes.iter().filter(|n| n.page.is_none()) {
            render_note(n, &format!("{}.", n.label), &mut s);
        }
    }
    if !ch.refs.is_empty() {
        s.push_str("---\n\n## References\n\n");
        for n in &ch.refs {
            render_note(n, &n.label, &mut s);
        }
    }
    distinct_equation_ids(&parted(&page_ends(&link_pages(&s, book), book)))
}

/// Write one `<slug>.md` per chapter into `dir` (plus `unplaced-notes.md`
/// if some notes could not be matched).
/// Where a picture's image file goes, relative to the chapter files.
fn figure_file(page: u32, n: usize) -> String {
    let ext = if DRAWN.lock().unwrap().contains(&(page, n)) { "svg" } else { "png" };
    format!("images/fig-p{page:03}-{n}.{ext}")
}

/// The figures of the book being written that were cut out of their pages
/// as drawings (SVG), by page and number: see [`write_figures`]. Every
/// other figure is a PNG.
static DRAWN: std::sync::Mutex<std::collections::BTreeSet<(u32, usize)>> = std::sync::Mutex::new(std::collections::BTreeSet::new());

/// A figure as a drawing: what `pdftocairo -svg` made of the whole points
/// around its place on the page, shown as the figure's own box. `view` is
/// that box within the drawing, in points (left, top, width, height);
/// `shown` how many pixels the figure's PNG has, so that the drawing takes
/// the same room in the text. The lettering comes as outlines, no font is
/// needed to show it; the page's white is put under it, since the PDF
/// draws on paper and a reader may show the text on a dark ground.
///
/// None where the PDF has no drawing to give: a figure that is a bitmap
/// (a photograph, a scan, a plot stored as pixels: the SVG would only wrap
/// the same pixels), one that Cairo could draw only by way of a bitmap, an
/// empty place, or a drawing of so many strokes that the PNG is the
/// lighter file to show.
fn drawing(svg: &str, view: (f32, f32, f32, f32), shown: (i64, i64)) -> Option<String> {
    if svg.contains("<image") || svg.len() > DRAWING_MOST {
        return None;
    }
    let open = svg.find("<svg")?;
    let end = open + svg[open..].find('>')?;
    let body = &svg[end + 1..];
    if !body.contains("<path") {
        return None;
    }
    let (x, y, w, h) = view;
    let n = |v: f32| {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    Some(format!(
        "{}<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{}\" height=\"{}\" viewBox=\"{} {} {} {}\">\n<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#fff\"/>{body}",
        &svg[..open],
        shown.0,
        shown.1,
        n(x),
        n(y),
        n(w),
        n(h),
        n(x),
        n(y),
        n(w),
        n(h),
    ))
}

/// How wide and high each page of a PDF is, in points, as `pdftocairo`
/// lays it out (its media box, turned as the page says): from what
/// `pdfinfo -box` tells of the pages.
fn media_sizes(told: &str) -> HashMap<u32, (f32, f32)> {
    let mut turned: HashMap<u32, bool> = HashMap::new();
    let mut out = HashMap::new();
    for line in told.lines() {
        let mut words = line.split_whitespace();
        if words.next() != Some("Page") {
            continue;
        }
        let Some(page) = words.next().and_then(|n| n.parse::<u32>().ok()) else { continue };
        match words.next() {
            Some("rot:") => {
                let quarter = words.next().and_then(|r| r.parse::<i32>().ok()).is_some_and(|r| r.rem_euclid(180) == 90);
                turned.insert(page, quarter);
            }
            Some("MediaBox:") => {
                let v: Vec<f32> = words.filter_map(|x| x.parse().ok()).collect();
                if let [x0, y0, x1, y1] = v[..] {
                    let (w, h) = (x1 - x0, y1 - y0);
                    out.insert(page, if turned.get(&page) == Some(&true) { (h, w) } else { (w, h) });
                }
            }
            _ => {}
        }
    }
    out
}

fn page_sizes(pdf: &Path) -> HashMap<u32, (f32, f32)> {
    let told = std::process::Command::new("pdfinfo").args(["-box", "-f", "1", "-l", "100000"]).arg(pdf).output();
    told.map(|o| media_sizes(&String::from_utf8_lossy(&o.stdout))).unwrap_or_default()
}

/// The longest drawing kept as one (bytes): see [`drawing`].
const DRAWING_MOST: usize = 600_000;

/// Whether figures that the PDF holds as drawings are cut out as drawings
/// (SVG, sharp at every size) and not as pictures of them: they are,
/// unless `PDF2MD_SVG=0` asks for PNGs throughout.
fn drawings_wanted() -> bool {
    std::env::var("PDF2MD_SVG").map_or(true, |v| v != "0")
}

/// Cut each picture out of its PDF page with pdftocairo (150 dpi PNG).
/// Without pdftocairo or the PDF the Markdown still links them.
/// Notes whose place was not found again: at the end, never dropped.
pub(crate) fn lost_notes(lost: &[crate::userdata::Note]) -> String {
    if lost.is_empty() {
        return String::new();
    }
    let mut s = String::from("\n---\n\n## Your notes whose place was not found\n\nThe text these followed changed in this conversion; move each one back where it belongs.\n\n");
    for n in lost {
        s.push_str(&format!("{}\n\n", n.text));
    }
    s
}

/// The equations worth checking against the book: read from their image
/// as a different formula a second time, not corrected since. Links with
/// each equation's number and printed page, biggest differences first,
/// each group in book order. None if there are none.
/// The part of the list of equations to check that holds those built from
/// a page's letters which the recognizer read otherwise (see `second`).
pub(crate) fn doubts_section(doubts: &[String]) -> String {
    if doubts.is_empty() {
        return String::new();
    }
    format!(
        "## Built from the page's letters, read otherwise by the recognizer ({})\n\nThese equations were put together by rule from where the letters stand on the page. The recognizer, reading the same place as a picture, saw another formula: other letters or signs, or the same ones put together otherwise without reading them so twice. Under each is what it read. The letters are surer in the book's equation (the PDF names them); how they are put together, exponents, small fractions and rows, is often surer in the recognizer's. Compare with the PDF page and correct the equation where it is wrong. A few are listed though the recognizer read them as they stand: the PDF has glyphs right beside them that they lack, and their place on the page may be cut too small.\n\n{}\n",
        doubts.len(),
        doubts.join("\n")
    )
}

/// The equations of a book (one PDF of a course) that the second reading
/// leaves in doubt: the key of each (its anchor is `second-KEY`), its
/// name, and what its line of the list says after them (the recognizer's
/// reading, or the glyphs beside its place: `second::doubt_said`).
pub(crate) fn doubts(book: &Book) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for ch in &book.chapters {
        for b in &ch.blocks {
            if let Block::Equation { tag, latex, place: Some(crate::Place { second: Some(s), .. }), .. } = &b.block {
                let number = tag.as_ref().map(|t| format!(" \\tag{{{t}}}")).unwrap_or_default();
                let corrected = rule_stays(&display(&format!("{}{number}", mend(latex)), math_form()));
                if let Some(reading) = s.doubt.as_ref().filter(|_| !corrected) {
                    let name = tag.as_ref().map_or("equation".to_string(), |t| format!("({t})"));
                    let other: String = display(&mend(&crate::ocr::tidy_reading(reading)), math_form()).trim_end().lines().map(|l| format!("  {l}\n")).collect();
                    out.push((s.key.clone(), name, crate::second::doubt_said(reading, &other)));
                }
            }
        }
    }
    out
}

fn check_list(book: &Book) -> Option<String> {
    // (symbols that differ, line of the list)
    let mut items: Vec<(usize, String)> = Vec::new();
    // equations whose picture has bold letters and whose reading has none
    let mut lacking: Vec<String> = Vec::new();
    // equations built from a page's letters that the recognizer read
    // otherwise (see `second`): each with that reading under it
    let mut doubts: Vec<String> = Vec::new();
    for ch in &book.chapters {
        let mut page: Option<String> = None;
        let see = |id: &str, page: &mut Option<String>| {
            if let Some(l) = page_label(id) {
                *page = Some(format!("{}p. {l}", if crate::page_is_approx(id) { "≈" } else { "" }));
            }
        };
        for b in &ch.blocks {
            match &b.block {
                Block::Anchor(id) => see(id, &mut page),
                Block::Para(inl) => {
                    for x in inl {
                        if let Inline::Anchor(id) = x {
                            see(id, &mut page);
                        }
                    }
                }
                Block::Equation { tag, source: Some(k), .. } => {
                    if let Some(n) = crate::ocr::needs_check(k) {
                        let name = tag.as_ref().map_or("equation".to_string(), |t| format!("({t})"));
                        let at = page.as_ref().map(|p| format!(", {p}")).unwrap_or_default();
                        let symbols = if n == 1 { "1 symbol".to_string() } else { format!("{n} symbols") };
                        let bold = if crate::ocr::bold_differs(k) { " — **bold?**" } else { "" };
                        items.push((n, format!("- [{name}]({}.md#img-{k}) — {}{at} — {symbols} differ{bold}", ch.slug, ch.title)));
                    }
                    if crate::ocr::lacks_bold(k) {
                        let name = tag.as_ref().map_or("equation".to_string(), |t| format!("({t})"));
                        let at = page.as_ref().map(|p| format!(", {p}")).unwrap_or_default();
                        lacking.push(format!("- [{name}]({}.md#img-{k}) — {}{at}", ch.slug, ch.title));
                    }
                }
                Block::Equation { tag, latex, place: Some(crate::Place { second: Some(s), .. }), .. } => {
                    // (not one the reader has corrected by hand)
                    let number = tag.as_ref().map(|t| format!(" \\tag{{{t}}}")).unwrap_or_default();
                    let corrected = rule_stays(&display(&format!("{}{number}", mend(latex)), math_form()));
                    let lined = LINED.lock().unwrap().contains(&s.key);
                    if let Some(reading) = s.doubt.as_ref().filter(|_| !corrected && !lined) {
                        let name = tag.as_ref().map_or("equation".to_string(), |t| format!("({t})"));
                        let at = page.as_ref().map(|p| format!(", {p}")).unwrap_or_default();
                        let other: String = display(&mend(&crate::ocr::tidy_reading(reading)), math_form()).trim_end().lines().map(|l| format!("  {l}\n")).collect();
                        doubts.push(format!("- [{name}]({}.md#second-{}) — {}{at}. {}", ch.slug, s.key, ch.title, crate::second::doubt_said(reading, &other)));
                    }
                }
                _ => {}
            }
        }
    }
    let doubts = doubts_section(&doubts);
    if items.is_empty() && lacking.is_empty() {
        return (!doubts.is_empty()).then(|| format!("# Equations to check\n\n{doubts}"));
    }
    let lacking = if lacking.is_empty() {
        String::new()
    } else {
        format!(
            "## Bold letters the reading may lack ({})\n\nThe pictures of these equations have strokes as thick as bold letters have, but they were read without a bold letter. Which letters are bold, the picture does not tell: see the book. (A large letter has thick strokes, too.)\n\n{}\n\n",
            lacking.len(),
            lacking.join("\n")
        )
    };
    let group = |title: &str, keep: &dyn Fn(usize) -> bool| -> String {
        let lines: Vec<&str> = items.iter().filter(|(n, _)| keep(*n)).map(|(_, l)| l.as_str()).collect();
        if lines.is_empty() {
            String::new()
        } else {
            format!("## {title} ({})\n\n{}\n\n", lines.len(), lines.join("\n"))
        }
    };
    let bold = items.iter().filter(|(_, l)| l.ends_with("**bold?**")).count();
    let bold = if bold == 0 { String::new() } else { format!(" In {bold} of them the two readings set different letters bold: those are marked **bold?**, for a look at which letters are bold in the book.") };
    Some(format!(
        "# Equations to check\n\nThese equations were read from their pictures as different formulas (formatting aside) by the two recognizers, or by the one in its two readings, so compare them with the book. The bigger the difference, the likelier the reading is wrong. Correct one in the chapter file (or in book.md); the next conversion keeps your correction and drops it from this list.{bold}\n\n{}{}{}{lacking}{doubts}",
        group("Big differences (more than 10 symbols)", &|n| n > 10),
        group("Medium differences (4–10 symbols)", &|n| (4..=10).contains(&n)),
        group("Small differences (1–3 symbols)", &|n| n <= 3),
    ))
}

/// Where a small picture inside the text goes: named by page and place.
fn picture_file(page: u32, area: &crate::layout::Figure) -> String {
    format!("images/eq-p{page:03}-{:.0}-{:.0}.png", area.left, area.top)
}

/// Cut each picture out of its PDF page with pdftocairo (150 dpi PNG):
/// figures, and the unread equation images inside the text.
/// Without pdftocairo or the PDF the Markdown still links them.
/// The room a picture is cut out of its page with, on every side of it,
/// in the pixels of a figure's area.
pub(crate) const FIGURE_ROOM: f32 = 10.0;

pub(crate) fn write_figures(book: &Book, dir: &Path) {
    let Some(pdf) = book.upright.as_ref().or(book.source.as_ref()) else { return };
    let cut = |page: u32, area: &crate::layout::Figure, name: &str, pad: f32| {
        let file = dir.join(name);
        if let Some(parent) = file.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        // pdftohtml pixels are 1.5 × points; 150 dpi is 150/72 px per point
        let dpi = 150.0f32;
        let px = |v: f32| (v / 1.5 * dpi / 72.0).round().max(0.0) as i64;
        // (on the page itself: see `layout::Page::shift`)
        let shift = book.shifts.get(&page).copied().unwrap_or(0.0);
        // (… and where it was before the page was unfolded from two columns)
        let area = &book.unfolds.get(&page).map_or(*area, |s| crate::columns::printed(s, area));
        let (x, y) = (px(area.left + shift - pad), px(area.top - pad));
        let (w, h) = (px(area.right - area.left + 2.0 * pad), px(area.bottom - area.top + 2.0 * pad));
        // (cut to a name of its own first: a picture that comes out as it
        // was is not written again, see `write_changed`)
        let stem = file.with_file_name(format!(".new-{}", file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()));
        let _ = std::process::Command::new("pdftocairo")
            .args(["-png", "-singlefile", "-r", "150"])
            .args(["-f", &page.to_string(), "-l", &page.to_string()])
            .args(["-x", &x.to_string(), "-y", &y.to_string(), "-W", &w.to_string(), "-H", &h.to_string()])
            .arg(pdf)
            .arg(&stem)
            .status();
        move_changed(&stem.with_extension("png"), &file);
    };
    // The same place as a drawing, where the PDF has one (see `drawing`).
    let drawings = drawings_wanted();
    let sizes = if drawings { page_sizes(pdf) } else { HashMap::new() };
    let draw = |page: u32, area: &crate::layout::Figure, name: &str, pad: f32| -> bool {
        let file = dir.join(name);
        if let Some(parent) = file.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let shift = book.shifts.get(&page).copied().unwrap_or(0.0);
        let area = &book.unfolds.get(&page).map_or(*area, |s| crate::columns::printed(s, area));
        // (pdftohtml pixels are 1.5 × points; the PNG has 150/72 px a point)
        let (left, top) = (((area.left + shift - pad) / 1.5).max(0.0), ((area.top - pad) / 1.5).max(0.0));
        let (w, h) = ((area.right - area.left + 2.0 * pad) / 1.5, (area.bottom - area.top + 2.0 * pad) / 1.5);
        // (no further than the page goes, as the PNG is cut)
        let (w, h) = sizes.get(&page).map_or((w, h), |(pw, ph)| (w.min(pw - left), h.min(ph - top)));
        if w < 1.0 || h < 1.0 {
            return false;
        }
        let shown = |v: f32| (v * 150.0 / 72.0).round().max(0.0) as i64;
        // (pdftocairo cuts at whole points: the box of whole points around)
        let (x, y) = (left.floor(), top.floor());
        let (bw, bh) = ((left + w - x).ceil(), (top + h - y).ceil());
        let stem = file.with_file_name(format!(".new-{}.svg", file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()));
        let cairo = |paper: (f32, f32)| -> Option<String> {
            let _ = std::process::Command::new("pdftocairo")
                .args(["-svg", "-f", &page.to_string(), "-l", &page.to_string()])
                .args(["-x", &format!("{x:.0}"), "-y", &format!("{y:.0}"), "-W", &format!("{bw:.0}"), "-H", &format!("{bh:.0}")])
                .args(["-paperw", &format!("{:.0}", paper.0), "-paperh", &format!("{:.0}", paper.1)])
                .arg(pdf)
                .arg(&stem)
                .status();
            let svg = std::fs::read_to_string(&stem).ok();
            let _ = std::fs::remove_file(&stem);
            svg
        };
        // (a page that lies on its side gets its paper turned: asked for
        // the other way round then)
        let sized = |svg: &str, (w, h): (f32, f32)| svg.contains(&format!("viewBox=\"0 0 {w:.0} {h:.0}\""));
        let svg = cairo((bw, bh)).filter(|s| sized(s, (bw, bh))).or_else(|| cairo((bh, bw)).filter(|s| sized(s, (bw, bh))));
        let Some(svg) = svg.and_then(|s| drawing(&s, (left - x, top - y, w, h), (shown(w), shown(h)))) else { return false };
        write_changed(&file, svg).is_ok()
    };
    // which pictures there are, then one by one (to tell how far it is)
    DRAWN.lock().unwrap().clear();
    let mut todo: Vec<(u32, &crate::layout::Figure, String, f32)> = Vec::new();
    // (figures: cut as drawings where they are drawings, see below)
    let mut figures: Vec<(u32, usize, &crate::layout::Figure)> = Vec::new();
    for ch in &book.chapters {
        let notes = ch.notes.iter().chain(&ch.refs).flat_map(|n| &n.blocks);
        for b in ch.blocks.iter().map(|b| &b.block).chain(notes) {
            match b {
                crate::Block::Figure { page, n, area, .. } => figures.push((*page, *n, area)),
                crate::Block::Picture { page, area, .. } => todo.push((*page, area, picture_file(*page, area), 4.0)),
                crate::Block::Para(inl) | crate::Block::Item { text: inl, .. } | crate::Block::PageNote { text: inl, .. } | crate::Block::Heading { text: inl, .. } => {
                    for x in inl {
                        if let crate::Inline::Picture { page, area } = x {
                            todo.push((*page, area, picture_file(*page, area), 1.0));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let all = todo.len() + figures.len();
    for (k, (page, n, area)) in figures.iter().enumerate() {
        crate::progress::report(Step::Pictures, k, all);
        // (the file's name says which it is: as a PNG first, asked of
        // `figure_file` again once it is known to be a drawing)
        let png = figure_file(*page, *n);
        let svg = png.replace(".png", ".svg");
        if drawings && draw(*page, area, &svg, FIGURE_ROOM) {
            DRAWN.lock().unwrap().insert((*page, *n));
            let _ = std::fs::remove_file(dir.join(&png));
        } else {
            cut(*page, area, &png, FIGURE_ROOM);
            let _ = std::fs::remove_file(dir.join(&svg));
        }
    }
    for (k, (page, area, name, pad)) in todo.iter().enumerate() {
        crate::progress::report(Step::Pictures, figures.len() + k, all);
        cut(*page, area, name, *pad);
    }
    crate::progress::report(Step::Pictures, all, all);
}

/// Write a file of a book, unless it stands there with these very bytes
/// already: what a new conversion leaves as it was keeps its date, so that
/// whatever copies the book elsewhere (to a phone, to a drive on the web)
/// takes only what has changed.
pub(crate) fn write_changed(path: &Path, bytes: impl AsRef<[u8]>) -> std::io::Result<()> {
    if std::fs::read(path).is_ok_and(|old| old == bytes.as_ref()) {
        return Ok(());
    }
    std::fs::write(path, bytes)
}

/// Put a file just made in its place in the book: thrown away if the file
/// there has the same bytes (see [`write_changed`]).
pub(crate) fn move_changed(new: &Path, to: &Path) {
    let same = match (std::fs::read(new), std::fs::read(to)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    };
    let _ = if same { std::fs::remove_file(new) } else { std::fs::rename(new, to) };
}

/// Each file in a book's folder (its pictures too; links left out): how
/// long it is, a print of its bytes, and its date. Taken before the folder
/// is emptied for a new conversion, for [`keep_dates`].
pub fn file_dates(dir: &Path) -> HashMap<PathBuf, (u64, u64, std::time::SystemTime)> {
    fn walk(base: &Path, dir: &Path, out: &mut HashMap<PathBuf, (u64, u64, std::time::SystemTime)>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            let p = e.path();
            let Ok(meta) = std::fs::symlink_metadata(&p) else { continue };
            if meta.is_dir() {
                walk(base, &p, out);
            } else if meta.is_file() {
                if let (Ok(bytes), Ok(time), Ok(rel)) = (std::fs::read(&p), meta.modified(), p.strip_prefix(base)) {
                    out.insert(rel.to_path_buf(), (meta.len(), print(&bytes), time));
                }
            }
        }
    }
    let mut out = HashMap::new();
    walk(dir, dir, &mut out);
    out
}

fn print(bytes: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

/// After a conversion into a folder that was emptied for it: each file
/// that is again what it was `before` gets the date it had (see
/// [`write_changed`]). Returns how many files that were.
pub fn keep_dates(dir: &Path, before: &HashMap<PathBuf, (u64, u64, std::time::SystemTime)>) -> usize {
    let mut kept = 0;
    for (rel, (len, hash, time)) in before {
        let p = dir.join(rel);
        let same = std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_file() && m.len() == *len) && std::fs::read(&p).is_ok_and(|b| print(&b) == *hash);
        if same && std::fs::File::options().write(true).open(&p).and_then(|f| f.set_modified(*time)).is_ok() {
            kept += 1;
        }
    }
    kept
}

/// The PDF in the book's folder, as `book.pdf`: a link to where it is (no
/// second copy), for the page markers to open. Set right with every
/// conversion; a file of that name that is no such link is left alone.
fn link_pdf(pdf: &Path, dir: &Path) {
    let at = dir.join(PDF_NAME);
    let linked = match std::fs::symlink_metadata(&at) {
        Ok(m) if m.file_type().is_symlink() => true,
        Ok(_) => return,
        Err(_) => false,
    };
    let (Ok(pdf), Ok(dir)) = (pdf.canonicalize(), dir.canonicalize()) else { return };
    // (a link that goes there already stays as it is)
    if linked && std::fs::read_link(&at).is_ok_and(|to| to == relative(&dir, &pdf)) {
        return;
    }
    if linked {
        let _ = std::fs::remove_file(&at);
    }
    #[cfg(unix)]
    let _ = std::os::unix::fs::symlink(relative(&dir, &pdf), &at);
    #[cfg(not(unix))]
    let _ = std::fs::copy(&pdf, &at);
}

/// The way from a folder to a file, both given in full: "../My Book.pdf"
/// for the PDF beside the book's folder. The two can be moved together.
pub(crate) fn relative(dir: &Path, file: &Path) -> PathBuf {
    let (d, f): (Vec<_>, Vec<_>) = (dir.components().collect(), file.components().collect());
    let common = d.iter().zip(&f).take_while(|(a, b)| a == b).count();
    let mut p = PathBuf::new();
    for _ in common..d.len() {
        p.push("..");
    }
    for c in &f[common..] {
        p.push(c);
    }
    p
}

/// An equation a hand fix gives the book: the reader of a scan took it for
/// words or left it out ("of the form" with nothing after it, Carroll
/// (3.109); Zettili's line of orbitals (8.72)), and the fix that writes it
/// in ends in its number. The fix gets the anchor of that number, unless the
/// book has one, and every reference "(3.109)" in the text outside a fix or
/// a formula links to it, as the references to the equations the rules
/// found do. `texts`: the files after the fixes went in, with how each
/// links to an anchor in it (its file's name, or "" in book.md).
fn anchor_fixed_equations(texts: &mut [(String, String)]) {
    const FIX: &str = "<span class=\"fix\"";
    let have: HashSet<String> = texts
        .iter()
        .flat_map(|(_, t)| t.match_indices("<a id=\"eq-").map(move |(at, _)| t[at + 10..].split('"').next().unwrap_or("").to_string()))
        .collect();
    // (the number of each fix that ends in one, and where it is)
    let mut home: HashMap<String, String> = HashMap::new();
    for (slug, text) in texts.iter_mut() {
        let mut out = String::with_capacity(text.len() + 64);
        let mut rest = text.as_str();
        while let Some(at) = rest.find(FIX) {
            let Some(open) = rest[at..].find('>').map(|o| at + o + 1) else { break };
            let Some(close) = rest[open..].find("</span>").map(|c| open + c) else { break };
            out.push_str(&rest[..open]);
            let inner = &rest[open..close];
            let tail = inner.trim_end();
            let number = tail.ends_with(')').then(|| tail.rfind('(').map(|o| &tail[o..])).flatten().and_then(crate::blocks::equation_ref).filter(|n| n.contains('.'));
            if let Some(n) = number {
                let id = crate::equation_id(n);
                if inner.contains(&format!("<a id=\"{id}\"></a>")) {
                    home.entry(n.to_string()).or_insert_with(|| slug.clone());
                } else if !have.contains(&id[3..]) {
                    out.push_str(&format!("<a id=\"{id}\"></a>"));
                    home.entry(n.to_string()).or_insert_with(|| slug.clone());
                }
            }
            out.push_str(inner);
            rest = &rest[close..];
        }
        out.push_str(rest);
        *text = out;
    }
    if home.is_empty() {
        return;
    }
    for (_, text) in texts.iter_mut() {
        *text = link_fixed_numbers(text, &home);
    }
}

/// "(3.109)" in the text, outside code, formulas, tags, links and fixes,
/// as a link to the equation of that number in `home` (number -> the file
/// it is in, "" for the same file of the whole book).
fn link_fixed_numbers(text: &str, home: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(text.len() + 256);
    let mut fence = false;
    for line in text.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            fence = !fence;
        }
        if fence || line.trim_start().starts_with("```") || !line.contains('(') {
            out.push_str(line);
            continue;
        }
        let b = line.as_bytes();
        let (mut k, mut from) = (0, 0);
        while k < b.len() {
            match b[k] {
                // a formula, a tag, a fix (its own number), a link's text
                b'$' => k = line[k + 1..].find('$').map_or(b.len(), |e| k + 1 + e + 1),
                b'<' if line[k..].starts_with("<span class=\"fix\"") => k = line[k..].find("</span>").map_or(b.len(), |e| k + e + 7),
                b'<' => k = line[k..].find('>').map_or(b.len(), |e| k + e + 1),
                b'[' => k = line[k..].find(')').map_or(b.len(), |e| k + e + 1),
                b'(' => {
                    let end = line[k..].find(')').map(|e| k + e);
                    let n = end.map(|e| &line[k + 1..e]).filter(|n| home.contains_key(*n));
                    // (not "Problem (3.1)", "Figure (3.1)")
                    let before = line[..k].trim_end();
                    let named = ["Problem", "Problems", "Section", "Figure", "Fig.", "Table", "Chapter", "Appendix", "Example", "Exercise"].iter().any(|w| before.ends_with(w));
                    match (n, end) {
                        (Some(n), Some(e)) if !named => {
                            let slug = &home[n];
                            let file = if slug.is_empty() { String::new() } else { format!("{slug}.md") };
                            out.push_str(&line[from..k + 1]);
                            out.push_str(&format!("[{n}]({file}#{})", crate::equation_id(n)));
                            from = e;
                            k = e;
                        }
                        _ => k += 1,
                    }
                }
                _ => k += 1,
            }
        }
        out.push_str(&line[from..]);
    }
    out
}

pub fn write_book(book: &Book, dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    std::fs::create_dir_all(dir)?;
    set_fixed(&book.user);
    crate::table_look::use_looks(&book.table_looks);
    if let Some(pdf) = &book.source {
        link_pdf(pdf, dir);
    }
    write_figures(book, dir);
    crate::progress::report(Step::Files, 0, 1);
    let mut out = Vec::new();
    let mut written = Vec::new();
    // (the tables of the book, before any is written: see `ocr::table_written`)
    let tables = book.chapters.iter().flat_map(|c| c.lead.iter().chain(&c.blocks)).filter_map(|b| match &b.block {
        Block::Table { key, .. } if !key.is_empty() => Some(key.clone()),
        _ => None,
    });
    crate::ocr::tables_in_book(tables.collect());
    let texts: Vec<String> = (0..book.chapters.len()).map(|i| chapter_markdown_marked(book, i)).collect();
    crate::ocr::tables_done();
    // notes made when the chapter files had other names go where their
    // chapters are now
    let mut user = book.user.clone();
    let files: Vec<(&str, &str)> = book.chapters.iter().zip(&texts).map(|(c, t)| (c.slug.as_str(), t.as_str())).collect();
    crate::userdata::follow_renames(&mut user, &files);
    // the entries of the errata sheets that are not in the book yet, as
    // notes at their places
    let mut errata_now = Vec::new();
    if let Some(errata) = &book.errata {
        let (notes, prints, lost) = crate::errata::notes(errata, book, &files, &user.notes);
        eprintln!("Errata: {} entries; {} put into the book now as {} note(s), {} were in it before.", errata.entries.len(), prints.len(), notes.len(), errata.entries.len() - prints.len());
        for l in &lost {
            eprintln!("warning: no place found for the erratum \"{l}…\": it stands at the front of the book");
        }
        user.notes.extend(notes);
        errata_now = prints;
    }
    let mut applied: Vec<(String, String)> = Vec::new();
    for (ch, text) in book.chapters.iter().zip(&texts) {
        let mut s = text.clone();
        // the reader's notes and fixes from the earlier conversion
        let lost = crate::userdata::apply(&mut s, &user, Some(&ch.slug));
        s.push_str(&lost_notes(&lost));
        applied.push((ch.slug.clone(), s));
    }
    anchor_fixed_equations(&mut applied);
    for (slug, s) in &applied {
        let p = dir.join(format!("{slug}.md"));
        let s = bulleted(s);
        write_changed(&p, &s)?;
        written.push(s);
        out.push(p);
    }
    // what was written for each equation, to tell later edits from it
    crate::ocr::record_written(dir, &written.iter().map(String::as_str).collect::<Vec<_>>())?;
    let p = dir.join("check-equations.md");
    if let Some(list) = check_list(book) {
        write_changed(&p, list)?;
        out.push(p);
    } else if std::fs::read_to_string(&p).is_ok_and(|t| t.starts_with("# Equations to check")) {
        // (nothing left to check: the list of an earlier conversion goes)
        std::fs::remove_file(&p)?;
    }
    if book.chapters.len() > 1 {
        let p = dir.join("book.md");
        let by = by_line(dir, &book.by) + &font_line(dir, &book.font) + &measure_line(&book.lines) + &indent_line(book_indent(book));
        let bodies: Vec<String> = (0..book.chapters.len()).map(|i| chapter_body_marked(book, i)).collect();
        let slugs: Vec<&str> = book.chapters.iter().map(|c| c.slug.as_str()).collect();
        let mut s = join_bodies(&book.title, &slugs, &bodies, true);
        let lost = crate::userdata::apply(&mut s, &Joined::new(&slugs, &bodies).user(&user), None);
        s.push_str(&lost_notes(&lost));
        let mut whole = [(String::new(), s)];
        anchor_fixed_equations(&mut whole);
        let [(_, s)] = whole;
        write_changed(&p, by + &bulleted(&s))?;
        out.push(p);
    }
    if !book.unplaced.is_empty() {
        let p = dir.join("unplaced-notes.md");
        let mut s = String::from(
            "# Unplaced notes and references\n\nThese could not be matched to a place in the text.\n\n",
        );
        for u in &book.unplaced {
            s.push_str(&format!("- {}\n", u));
        }
        write_changed(&p, s)?;
        out.push(p);
    }
    // what the files hold of the reader's, to know later what was taken away
    crate::userdata::record(dir);
    if let Some(errata) = &book.errata {
        crate::errata::record(dir, errata, &errata_now);
    }
    crate::progress::report(Step::Files, 1, 1);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_equation_a_fix_writes_in_gets_its_anchor_and_its_references() {
        let fix = "should be <span class=\"fix\" data-was=\"of the form\" data-by=\"Claude\">of the form $`\\delta V = R V`$ (3.109)</span>\n\nIf (3.109) is taken as a definition, see ([3.113](03-curvature.md#eq-3.113)), Problem (3.109) and $`(3.109)`$.\n";
        let mut texts = [("03-curvature".to_string(), fix.to_string()), ("04-gravitation".to_string(), "As in (3.109).\n```math\n(3.109)\n```\n".to_string())];
        anchor_fixed_equations(&mut texts);
        assert!(texts[0].1.starts_with("should be <span class=\"fix\" data-was=\"of the form\" data-by=\"Claude\"><a id=\"eq-3.109\"></a>of the form"));
        assert!(texts[0].1.contains("If ([3.109](03-curvature.md#eq-3.109)) is taken") && texts[0].1.contains("Problem (3.109) and $`(3.109)`$"));
        assert_eq!(texts[1].1, "As in ([3.109](03-curvature.md#eq-3.109)).\n```math\n(3.109)\n```\n");
        // (a second time: the anchor is in the fix, nothing is added)
        let again = texts[0].1.clone();
        anchor_fixed_equations(&mut texts);
        assert_eq!(texts[0].1, again);
        // (a number the book has an equation for is not taken)
        let mut book = [(String::new(), "<a id=\"eq-2.1\"></a>\n\n<span class=\"fix\" data-was=\"x\">y (2.1)</span>\n".to_string())];
        anchor_fixed_equations(&mut book);
        assert!(!book[0].1.contains("fix\" data-was=\"x\"><a"));
    }

    #[test]
    fn a_number_counted_anew_in_a_chapter_gets_anchors_of_its_own() {
        let t = "<a id=\"eq-1\"></a>\n\nA\n\n<a id=\"eq-2\"></a>\n\n<a id=\"eq-1\"></a>\n\nB <a id=\"eq-1\"></a>\n\n<a id=\"eq-1.1\"></a>\n";
        assert_eq!(distinct_equation_ids(t), "<a id=\"eq-1\"></a>\n\nA\n\n<a id=\"eq-2\"></a>\n\n<a id=\"eq-1--2\"></a>\n\nB <a id=\"eq-1--3\"></a>\n\n<a id=\"eq-1.1\"></a>\n");
    }

    #[test]
    fn a_problem_whose_number_hangs_out_is_set_in_from_it() {
        let marked = format!("# Problems\n\n{HANG_OPEN}<a id=\"problem-1.1\"></a>**1.1** A beam.\n\n```math\nx\n```\n\n{HANG_OPEN}<a id=\"problem-1.2\"></a>**1.2** Prove it.\n\n{HANG_CLOSE}<div class=\"footnote\">\n\nnote\n\n</div>\n\n# Next\n");
        let number = |n: &str| format!("<b style=\"display:inline-block;width:{HANG};margin-left:-{HANG}\">{n}</b>");
        let open = format!("<div class=\"problem\" style=\"padding-left:{HANG}\">\n\n");
        assert_eq!(
            hung(&marked),
            format!("# Problems\n\n{open}<a id=\"problem-1.1\"></a>{}A beam.\n\n```math\nx\n```\n\n</div>\n\n{open}<a id=\"problem-1.2\"></a>{}Prove it.\n\n</div>\n\n<div class=\"footnote\">\n\nnote\n\n</div>\n\n# Next\n", number("1.1"), number("1.2"))
        );
        // (a name in bold with the number stays in bold)
        assert!(hung(&format!("{HANG_OPEN}<a id=\"problem-2.1\"></a>**2.1 Measuring B** Let\n")).contains(&format!("{}**Measuring B** Let", number("2.1"))));
        // (a problem ends before a heading too; a text without problems is as it was)
        assert!(hung(&format!("{HANG_OPEN}**2.1** a\n\n## Notes\n\nb\n")).ends_with("a\n\n</div>\n\n## Notes\n\nb\n"));
        assert_eq!(hung(&format!("a\n\n{HANG_CLOSE}b\n")), "a\n\nb\n");
    }

    #[test]
    fn items_whose_labels_hang_are_set_so() {
        let open = |d: u8, h: f32, r: bool| format!("{HANG_ITEM}{}", item_code(d, h, r));
        let text = format!("Text.\n\n{}<a id=\"problem-9\"></a>9. A beam.\n\n```math\nx\n```\n\n{}(a) Part one.\n\n{}(b) Part two.\n\n{}10. Next.\n\n{HANG_ITEM_END}Back.\n\n## Heading\n", open(1, 1.8, true), open(2, 1.5, false), open(2, 1.5, false), open(1, 1.8, true));
        let div = |h: &str| format!("<div class=\"item\" style=\"clear:both;padding-left:{h}em\">\n\n");
        let right = |l: &str| format!("<span style=\"display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box\">{l} </span>");
        let left = |l: &str| format!("<span style=\"display:inline-block;white-space:nowrap;width:1.5em;margin-left:-1.5em\">{l} </span>");
        assert_eq!(
            outlined(&text),
            format!(
                "Text.\n\n{}<a id=\"problem-9\"></a>{}A beam.\n\n```math\nx\n```\n\n{}{}Part one.\n\n</div>\n\n{}{}Part two.\n\n</div>\n\n</div>\n\n{}{}Next.\n\n</div>\n\nBack.\n\n## Heading\n",
                div("1.8"),
                right("9."),
                div("1.5"),
                left("(a)"),
                div("1.5"),
                left("(b)"),
                div("1.8"),
                right("10.")
            )
        );
        // (an item open at a heading ends there)
        assert!(outlined(&format!("{}1. One.\n\n## Next\n", open(1, 1.5, false))).ends_with("One.\n\n</div>\n\n## Next\n"));
        // (a title with a line from its end to the margin: the line at the
        // foot of its letters, filling the room)
        let ruled = render_inlines(&[Inline::Text("Example 2.2.1".into()), Inline::RuledAfter]);
        assert!(ruled.starts_with("<span style=\"display:flex;align-items:baseline") && ruled.contains("<span>Example 2.2.1</span><span style=\"flex:1;border-bottom:1px solid\"></span>"));
        // (and at a rule drawn across the text, Lucid's end of an Example)
        assert!(outlined(&format!("{}5. Plug in.\n\n---\n\n### Example 4.4.1\n", open(1, 1.5, false))).ends_with("Plug in.\n\n</div>\n\n---\n\n### Example 4.4.1\n"));
    }

    #[test]
    fn the_labels_of_items() {
        for l in ["5.", "1.4", "1.4.", "(a)", "a.", "a)", "(iv)", "iv.", "10."] {
            assert!(crate::is_label(l), "{l}");
        }
        for l in ["a", "5", "(a", "The", "ab.", "1999,", "(12345)", "1.3.1"] {
            assert!(!crate::is_label(l), "{l}");
        }
    }

    #[test]
    fn a_problems_parts_hang_their_letters() {
        let part = |m: &str| format!("<span style=\"display:inline-block;width:{PART};margin-left:-{PART}\">{m}</span>");
        let open = format!("<div class=\"part\" style=\"padding-left:{PART}\">\n\n");
        // (parts as lines of one paragraph; a line of a part apart)
        let marked = format!("{HANG_OPEN}**1.6** Prove:\n\na. one;<br>\nb. exp[A] in ket-bra form, where A is an operator\n\nwhose eigenvalues are known;\n\n```math\nx\n```\n\nc. three.\n\n{HANG_CLOSE}after\n");
        let p = parted(&marked);
        assert!(p.contains("a. one;\n\nb. exp[A] in ket-bra form, where A is an operator whose eigenvalues are known;\n\n```math"), "{p}");
        let h = hung(&p);
        assert!(h.contains(&format!("Prove:\n\n{open}{}one;\n\n</div>\n\n{open}{}exp[A]", part("a."), part("b."))), "{h}");
        assert!(h.contains(&format!("```\n\n</div>\n\n{open}{}three.\n\n</div>\n\n</div>\n\nafter", part("c."))), "{h}");
        // (part "a" run into the opening sentence; on the number's line)
        let p = parted(&format!("{HANG_OPEN}**2.19** Do it algebraically. a. Construct it\n\nas large as possible.\n\nb. Then.\n"));
        assert!(p.contains("algebraically.\n\na. Construct it as large as possible.\n\nb. Then."), "{p}");
        let h = hung(&format!("{HANG_OPEN}<a id=\"problem-1.7\"></a>**1.7** (a) Consider.\n\n(b) Then.\n"));
        assert!(h.contains(&format!("{open}<a id=\"problem-1.7\"></a><b style=\"display:inline-block;width:{HANG};margin-left:-4.2em\">1.7</b><span style=\"display:inline-block;width:{PART}\">(a)</span>Consider.")), "{h}");
        // (a later part run into the part before it)
        let p = parted(&format!("{HANG_OPEN}**5.11** Evaluate:\n\na. x.\n\nb. y.\n\nc. z for $`l = 4`$. d. w.\n\ne. v.\n"));
        assert!(p.contains("c. z for $`l = 4`$.\n\nd. w.\n\ne. v."), "{p}");
        // (parts read into displayed formulas; a corrected one's old reading goes)
        let p = parted(&format!("{HANG_OPEN}**1.4** Prove that\n\n<a id=\"second-1\"></a>\n\n```math\n( a ) \\nabla f = g.\n```\n\n<!-- pdf2md:fix ( b ) x -->\n\n```math\n\\text{{(b)}} \\quad x = y.\n```\n<!-- mdBun:corrected by=\"Claude\" -->\n\n(c) $`z`$.\n"));
        assert!(p.contains("Prove that\n\n<a id=\"second-1\"></a>(a) $`\\nabla f = g.`$\n\n(b) $`x = y.`$\n\n(c) $`z`$."), "{p}");
        let p = parted(&format!("{HANG_OPEN}**1.2** Evaluate\n\n```math\n\\begin{{aligned}}\n& \\text{{(a)}} \\quad \\delta_{{ii}}. \\\\ \n& \\text{{(b)}} \\quad \\delta_{{ij}}.\n\\end{{aligned}}\n```\n"));
        assert!(p.contains("Evaluate\n\n(a) $`\\delta_{ii}.`$\n\n(b) $`\\delta_{ij}.`$"), "{p}");
        // (an example's parts, counted anew in its solution)
        let ex = format!("{PANEL_OPEN}**Example 20.1** A solenoid.\n\n(a) Find A.\n\n(b) Find E.\n\n**Solution:**\n\n(a) The current.\n\n```math\nx\n```\n\n(b) Then.\n\n{PANEL_CLOSE}after\n");
        let h = panelled(&parted(&ex));
        assert!(h.contains(&format!("{open}{}Find E.\n\n</div>\n\n**Solution:**\n\n{open}{}The current.\n\n```math\nx\n```\n\n</div>\n\n{open}{}Then.\n\n</div>\n\n</div>", part("(b)"), part("(a)"), part("(b)"))), "{h}");
        // (lines labelled by capitals in a box, the first read into a
        // display: a line too, where the next label heads the line after)
        let ids = format!("{PANEL_OPEN}#### Application 1.1\n\nidentities:\n\n<!-- pdf2md:fix ( A ) \\quad x = y -->\n\n```math\n( A ) \\quad x = y\n```\n\n(B) $`z = w`$.\n\n{PANEL_CLOSE}");
        assert!(parted(&ids).contains("identities:\n\n(A) $`x = y`$\n\n(B) $`z = w`$."), "{}", parted(&ids));
        let alone = format!("{PANEL_OPEN}Then\n\n```math\n( A ) \\quad x = y\n```\n\nwhere z.\n\n{PANEL_CLOSE}");
        assert_eq!(parted(&alone), alone);
        // (one part only, or letters out of turn: as it was)
        let one = format!("{HANG_OPEN}**3.1** Show it.\n\na. Only.\n");
        assert_eq!(parted(&one), one);
        assert!(!hung(&format!("{HANG_OPEN}**3.1** Show it.\n\nb. x.\n\nc. y.\n")).contains("class=\"part\""));
    }

    #[test]
    fn the_line_of_the_type_a_book_is_set_in() {
        let dir = std::env::temp_dir().join(format!("pdf2md-font-line-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut lines = crate::prose_width::Tally { lines: 50, ..Default::default() };
        lines.same[825] = 40;
        assert_eq!(measure_line(&lines), "<!-- pdf2md:measure 31.50em -->\n\n");
        assert_eq!(measure_line(&crate::prose_width::Tally::default()), "");
        assert_eq!(font_line(&dir, "times"), "<!-- pdf2md:font times -->\n\n");
        assert_eq!(font_line(&dir, ""), "");
        // (the line the reader has set in book.md stays, under the line of whom it is by)
        std::fs::write(dir.join("book.md"), "<!-- pdf2md:by Dyson -->\n\n<!-- pdf2md:font serif -->\n\n# Title\n").unwrap();
        assert_eq!(font_line(&dir, "computer-modern"), "<!-- pdf2md:font serif -->\n\n");
        assert_eq!(by_line(&dir, "Other"), "<!-- pdf2md:by Dyson -->\n\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn brackets_that_are_no_link() {
        assert_eq!(escape_text("[He](2s)2 and [Ar](4s)1"), "\\[He](2s)2 and \\[Ar](4s)1");
        assert_eq!(escape_text("[a, b] (c) and [0, 1]"), "[a, b] (c) and [0, 1]");
    }

    #[test]
    fn a_box_of_text_is_a_container_around_ordinary_markdown() {
        // each box by itself, closed where it ends
        let marked = format!("before\n\n{PANEL_OPEN}**Example** Let us derive it.\n\n```math\nx = 1\n```\n\n{PANEL_CLOSE}{PANEL_OPEN}**Exercise 2.2** Derive it.\n\n{PANEL_CLOSE}after\n");
        assert_eq!(panelled(&marked), format!("before\n\n{PANEL}**Example** Let us derive it.\n\n```math\nx = 1\n```\n\n</div>\n\n{PANEL}**Exercise 2.2** Derive it.\n\n</div>\n\nafter\n"));
        // one left open is closed at the end of the text, or before a file's title
        assert_eq!(panelled(&format!("a\n\n{PANEL_OPEN}b\n")), format!("a\n\n{PANEL}b\n\n</div>\n\n"));
        assert_eq!(panelled(&format!("{PANEL_OPEN}b\n\n# Next\n\nc\n")), format!("{PANEL}b\n\n</div>\n\n# Next\n\nc\n"));
        // (a box marked by a bar down its side)
        assert_eq!(panelled(&format!("a\n\n{BAR_OPEN}#### Application 2.1\n\nb\n\n{PANEL_CLOSE}c\n")), format!("a\n\n{BAR_PANEL}#### Application 2.1\n\nb\n\n</div>\n\nc\n"));
        // an end without a beginning is nothing
        assert_eq!(panelled(&format!("a\n\n{PANEL_CLOSE}b\n")), "a\n\nb\n");
    }

    #[test]
    fn a_recognizer_s_formula_is_made_sound() {
        // as they are: what the rules write
        for ok in ["x' = y^{2}", "\\begin{aligned} a &= b \\\\ &= c \\end{aligned} \\qquad \\text{(3)}", "\\left( a \\middle| b \\right)", "\\{ a \\}", "a \\\\[2pt] b", "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}"] {
            assert_eq!(sound(ok), ok);
        }
        assert_eq!(sound("u'_{\\rm EM} = \\epsilon_0 E'_{\\rm i}^2"), "u'_{\\rm EM} = \\epsilon_0 E_{\\rm i}^{\\prime 2}");
        assert_eq!(sound("A'_x^2 + A'_y^2"), "A_x^{\\prime 2} + A_y^{\\prime 2}");
        assert_eq!(sound("a & b \\\\ c & d"), "\\begin{array}{ll}\na & b \\\\ c & d\n\\end{array}");
        assert_eq!(sound("a &= b \\\\ &= c"), "\\begin{aligned}\na &= b \\\\ &= c\n\\end{aligned}");
        assert_eq!(sound("\\{\\hat{e}_{(\\hat{\\mu})}\\}\\"), "\\{\\hat{e}_{(\\hat{\\mu})}\\}");
        assert_eq!(sound("\\[\\frac{dx}{d\\lambda}\\] = L^0"), "\\frac{dx}{d\\lambda} = L^0");
        assert_eq!(sound("x \\begin{vmatrix} a \\\\ b \\end{pmatrix} = 1"), "x \\begin{vmatrix} a \\\\ b \\end{vmatrix} = 1");
        assert_eq!(sound("N \\begin{pmatrix} 1 \\\\ 0 \\qquad \\text{(7.1)}"), "N \\begin{pmatrix} 1 \\\\ 0 \\end{pmatrix} \\qquad \\text{(7.1)}");
        assert_eq!(sound("\\begin{aligned} a &= \\begin{pmatrix} 1 & 0 \\end{aligned}"), "\\begin{aligned} a &= \\begin{pmatrix} 1 & 0 \\end{pmatrix}\\end{aligned}");
        assert_eq!(sound("a \\end{bmatrix} + \\frac{1}{2"), "a  + \\frac{1}{2}");
        assert_eq!(sound("\\begin{split} a &= b & c &= d \\end{split}"), "\\begin{aligned} a &= b & c &= d \\end{aligned}");
        assert_eq!(sound("\\langle a \\middle| b \\rangle"), "\\langle a | b \\rangle");
        assert_eq!(sound("x_"), "x");
        let aground = format!("\\begin{{array}}{{{}", "c".repeat(40));
        assert_eq!(sound(&aground), aground);
    }

    #[test]
    fn tall_brackets_pair_within_a_cell() {
        // paired in its cell, or around a whole matrix: left alone
        let fine = "\\begin{aligned} a &= \\left( \\frac{1}{2} \\right)^{2} \\\\ &= \\left( \\begin{pmatrix} 1 & 0 \\\\ 0 & 1 \\end{pmatrix} \\right) \\end{aligned}";
        assert_eq!(paired_in_cells(fine), fine);
        // opened in one cell, closed in another; an invisible one alone
        let squeezed = |t: &str| paired_in_cells(t).split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(squeezed("\\begin{aligned} \\left. \\left( 1 - e \\right)^{2} &= \\left( a \\right) b \\right) \\\\ \\left. &= c \\end{aligned}"), "\\begin{aligned} \\left( 1 - e \\right)^{2} &= \\left( a \\right) b ) \\\\ &= c \\end{aligned}");
        assert_eq!(squeezed("x \\leftarrow \\left[ y"), "x \\leftarrow [ y");
        // … nor across the braces of a group
        assert_eq!(squeezed("\\left. a^{b \\right.} + \\left( \\frac{1}{2} \\right)"), "a^{b } + \\left( \\frac{1}{2} \\right)");
    }

    #[test]
    fn a_second_reading_is_written_unless_the_rules_latex_was_corrected_by_hand() {
        let rule = "e^{- \\tfrac{x 2}{4}}";
        let second = crate::second::Second { rule: Some(rule.into()), doubt: None, key: "0123456789abcdef".into() };
        let place = crate::Place { page: 3, area: [0.0, 0.0, 10.0, 10.0], second: Some(second) };
        let eq = Block::Equation { latex: "e^{-\\frac{x^2}{4}}".into(), tag: Some("1.2".into()), source: None, place: Some(place.clone()) };
        let written = |b: &Block| {
            let mut out = String::new();
            render_block(b, &mut out, &mut false);
            out
        };
        assert!(written(&eq).contains("e^{-\\frac{x^2}{4}} \\qquad \\text{(1.2)}"), "{}", written(&eq));
        // the reader corrected what the rules built: that is written, for
        // the correction to find it
        let fix = crate::userdata::EqFix { slug: None, was: format!("{rule} \\qquad \\text{{(1.2)}}"), block: String::new() };
        set_fixed(&crate::userdata::UserData { eqs: vec![fix], ..Default::default() });
        assert!(written(&eq).contains(rule), "{}", written(&eq));
        set_fixed(&Default::default());
        // an equation the recognizer read otherwise without being taken:
        // an anchor above it, for the list of equations to check
        let doubt = crate::second::Second { rule: None, doubt: Some("x".into()), key: "0123456789abcdef".into() };
        let eq = Block::Equation { latex: "y".into(), tag: None, source: None, place: Some(crate::Place { second: Some(doubt), ..place }) };
        assert!(written(&eq).starts_with("<a id=\"second-0123456789abcdef\"></a>\n\n"), "{}", written(&eq));
    }

    #[test]
    fn a_file_that_comes_out_the_same_keeps_its_date() {
        let dir = std::env::temp_dir().join(format!("pdf2md-dates-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("images")).unwrap();
        let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        let dated = |name: &str, text: &str| {
            std::fs::write(dir.join(name), text).unwrap();
            std::fs::File::options().write(true).open(dir.join(name)).unwrap().set_modified(old).unwrap();
        };
        let date = |name: &str| std::fs::metadata(dir.join(name)).unwrap().modified().unwrap();
        dated("01-a.md", "one");
        dated("02-b.md", "two");
        dated("images/fig.png", "png");
        // written in place: only what differs is written
        write_changed(&dir.join("01-a.md"), "one").unwrap();
        write_changed(&dir.join("02-b.md"), "two, changed").unwrap();
        assert_eq!(date("01-a.md"), old);
        assert!(date("02-b.md") > old);
        assert_eq!(std::fs::read_to_string(dir.join("02-b.md")).unwrap(), "two, changed");
        // a picture made anew beside its place: thrown away if it is the same
        std::fs::write(dir.join("images/.new-fig.png"), "png").unwrap();
        move_changed(&dir.join("images/.new-fig.png"), &dir.join("images/fig.png"));
        assert!(!dir.join("images/.new-fig.png").exists());
        assert_eq!(date("images/fig.png"), old);
        // the folder emptied and written anew (the app's Replace): the
        // files that are what they were get their dates back
        dated("02-b.md", "two");
        let before = file_dates(&dir);
        for name in ["01-a.md", "02-b.md", "images/fig.png"] {
            std::fs::remove_file(dir.join(name)).unwrap();
        }
        std::fs::write(dir.join("01-a.md"), "one").unwrap();
        std::fs::write(dir.join("02-b.md"), "2").unwrap();
        std::fs::write(dir.join("images/fig.png"), "png").unwrap();
        assert_eq!(keep_dates(&dir, &before), 2);
        assert_eq!((date("01-a.md"), date("images/fig.png")), (old, old));
        assert!(date("02-b.md") > old);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_quotation_is_written_as_a_block_quotation() {
        let marked = format!("before\n\n{QUOTE_OPEN}It is rather\ndiscomforting.\n\n{QUOTE_CLOSE}after\n");
        assert_eq!(bulleted(&marked), "before\n\n> It is rather\n> discomforting.\n\nafter\n");
    }

    #[test]
    fn a_figure_the_pdf_draws_is_kept_as_a_drawing() {
        let cairo = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"120pt\" height=\"61pt\" viewBox=\"0 0 120 61\">\n<path d=\"M 1 1 L 9 9\"/>\n</svg>\n";
        // shown as the figure's own box within the whole points cut, as
        // many pixels wide and high as its PNG, on the page's white
        let svg = drawing(cairo, (0.4, 0.25, 119.2, 60.0), (248, 125)).unwrap();
        assert_eq!(
            svg,
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"248\" height=\"125\" viewBox=\"0.4 0.25 119.2 60\">\n<rect x=\"0.4\" y=\"0.25\" width=\"119.2\" height=\"60\" fill=\"#fff\"/>\n<path d=\"M 1 1 L 9 9\"/>\n</svg>\n"
        );
        // a bitmap in the figure, or nothing drawn there: the PNG it is
        assert!(drawing(&cairo.replace("<path d=\"M 1 1 L 9 9\"/>", "<image width=\"603\" height=\"341\" xlink:href=\"data:image/png;base64,AAAA\"/>"), (0.0, 0.0, 120.0, 61.0), (250, 127)).is_none());
        assert!(drawing(&cairo.replace("<path d=\"M 1 1 L 9 9\"/>", ""), (0.0, 0.0, 120.0, 61.0), (250, 127)).is_none());
        // … and so is a drawing of very many strokes
        let strokes = "<path d=\"M 1 1 L 9 9\"/>\n".repeat(DRAWING_MOST / 20);
        assert!(drawing(&cairo.replace("<path d=\"M 1 1 L 9 9\"/>\n", &strokes), (0.0, 0.0, 120.0, 61.0), (250, 127)).is_none());
    }

    #[test]
    fn a_page_is_as_wide_as_its_media_box_turned_as_it_says() {
        let told = "Pages:           2\nPage    1 size:  612 x 792 pts (letter)\nPage    1 rot:   0\nPage    2 size:  792 x 612 pts (letter)\nPage    2 rot:   90\nPage    1 MediaBox:     79.37    36.85   535.75   759.68\nPage    1 CropBox:      79.37    36.85   535.75   759.68\nPage    2 MediaBox:      0.00     0.00   612.00   792.00\n";
        let sizes = media_sizes(told);
        assert!((sizes[&1].0 - 456.38).abs() < 0.01 && (sizes[&1].1 - 722.83).abs() < 0.01, "{sizes:?}");
        assert_eq!(sizes[&2], (792.0, 612.0));
    }

    #[test]
    fn a_sentence_goes_on_behind_the_pictures_of_the_next_page() {
        let blk = |block: Block, page: usize, goes_on: bool| crate::Blk { block, page, centered: false, goes_on, hangs: false, indent: None };
        let para = |t: &str| Block::Para(vec![Inline::Text(t.into())]);
        let chapter = |blocks: Vec<crate::Blk>| {
            let mut book = Book::default();
            book.chapters.push(crate::Chapter { title: "T".into(), slug: "t".into(), blocks, ..Default::default() });
            chapter_body(&book, 0)
        };
        let out = chapter(vec![
            blk(para("The sentence stops at this"), 0, false),
            blk(Block::Anchor("p8".into()), 1, false),
            blk(para("Figure 1.2: What the picture shows."), 1, false),
            blk(para("word and goes on."), 1, true),
            blk(para("The next paragraph."), 1, false),
        ]);
        // one block: the first part, the float with the page's bar and the
        // caption (set closer), the part that goes on
        // (above the bar, the page that ends)
        let float = format!("{OVER_FLOAT}<div align=\"right\"><sup>[p. 7]</sup></div>\n{PAGE_BAR}\n<a id=\"p8\"><sup>[p. 8]</sup></a>\n\n{CAPTION}Figure 1.2: What the picture shows.\n\n</div>\n\n</div>\n\n");
        assert_eq!(out, format!("# T\n\n{OVER_PAGE}The sentence stops at this\n\n{float}word and goes on.\n\n{OVER_END}The next paragraph.\n\n"));
        // a heading between: two paragraphs, as they come
        let out = chapter(vec![
            blk(para("The sentence stops at this"), 0, false),
            blk(Block::Heading { level: 2, size: 0.0, id: "s".into(), text: vec![Inline::Text("Title".into())] }, 1, false),
            blk(para("word and goes on."), 1, true),
        ]);
        assert!(!out.contains("over-page") && !out.contains("float"), "{out}");
    }

    #[test]
    fn a_page_marker_opens_its_page_of_the_pdf() {
        let blk = |block: Block, page: usize| crate::Blk { block, page, centered: false, goes_on: false, hangs: false, indent: None };
        let long = "word ".repeat(40);
        let mut book = Book {
            labels: vec![None, None, Some("1".into())],
            pdf_pages: vec![4, 5, 6],
            source: Some("x.pdf".into()),
            ..Default::default()
        };
        book.pdf_of.insert("p1".into(), 6);
        book.chapters.push(crate::Chapter {
            title: "T".into(),
            slug: "t".into(),
            blocks: vec![
                // a title page: too little for a marker of its own
                blk(Block::Para(vec![Inline::Text("A Book".into())]), 0),
                // a page of preface without a number: by its PDF page
                blk(Block::Para(vec![Inline::Text(long.clone())]), 1),
                blk(Block::Para(vec![Inline::Text("More of it.".into())]), 1),
                blk(Block::Para(vec![Inline::Text("It ends ".into()), Inline::Anchor("p1".into()), Inline::Text("here.".into())]), 1),
                // a link target that is no page marker stays as it is
                blk(Block::Anchor("pdf-page-9".into()), 2),
            ],
            ..Default::default()
        });
        let out = chapter_body(&book, 0);
        let attrs = " target=\"_blank\" title=\"This page in the PDF\"";
        // above the bar, at the right, the page that ends there
        let ends = |n: u32| format!("<a href=\"book.pdf#page={n}\"{attrs}><sup>[PDF p. {n}]</sup></a>");
        // (every page has its bar, a title page too; the file's first above its title)
        assert!(out.starts_with(&format!("{PAGE_BAR}\n<a id=\"pdf-p4\" href=\"book.pdf#page=4\"{attrs}><sup>[PDF p. 4]</sup></a>\n\n# T\n\nA Book\n\n<div align=\"right\">{}</div>\n<hr class=\"page\"", ends(4))), "{out}");
        assert_eq!(out.matches(&format!("<a id=\"pdf-p5\" href=\"book.pdf#page=5\"{attrs}><sup>[PDF p. 5]</sup></a>\n\nword")).count(), 1, "{out}");
        assert_eq!(out.matches("<sup>[PDF p. 5]").count(), 2, "{out}");
        assert!(out.contains(&format!("<span style=\"display:block;text-align:right\">{}</span>{BAR_SPAN}<a id=\"p1\"", ends(5))), "{out}");
        assert!(out.contains(&format!("<a id=\"p1\" href=\"book.pdf#page=6\"{attrs}><sup>[p. 1]</sup></a></span>here.")), "{out}");
        assert!(out.contains("<a id=\"pdf-page-9\"></a>"), "{out}");
        // no PDF to open: markers as they were
        book.source = None;
        let out = chapter_body(&book, 0);
        assert!(!out.contains("href") && out.contains("<a id=\"p1\"><sup>[p. 1]</sup></a>"), "{out}");
    }

    #[test]
    fn a_page_marker_inside_a_list_leaves_the_list_whole() {
        let blk = |block: Block, page: usize| crate::Blk { block, page, centered: false, goes_on: false, hangs: false, indent: None };
        let item = |level: usize, t: &str| Block::Item { level, text: vec![Inline::Text(t.into())] };
        let mut book = Book { labels: vec![None, None], pdf_pages: vec![4, 5], source: Some("x.pdf".into()), ..Default::default() };
        let mut blocks = vec![blk(item(0, "One"), 0), blk(item(2, "deep"), 0)];
        blocks.extend((0..30).map(|k| blk(item(2, &format!("entry {k}")), 1)));
        // (a printed page's marker in front of a nested entry, too)
        blocks.push(blk(Block::Item { level: 1, text: vec![Inline::Anchor("p9".into()), Inline::Text("last".into())] }, 1));
        book.chapters.push(crate::Chapter { title: "T".into(), slug: "t".into(), blocks, ..Default::default() });
        let out = chapter_body(&book, 0);
        // no line of the list stands after an empty line: none is taken for code
        let lines: Vec<&str> = out.lines().collect();
        assert!(lines.windows(2).all(|w| !(w[0].is_empty() && w[1].starts_with("  "))), "{out}");
        assert!(out.contains("    - deep\n<span class=\"page\"") && out.contains("[PDF p. 5]</sup></a></span><span style=\"display:block;clear:both\"></span>\n    - entry 0\n"), "{out}");
        assert!(out.contains("<a id=\"p9\"><sup>[p. 9]</sup></a></span><span style=\"display:block;clear:both\"></span>\n  - last\n"), "{out}");
    }

    #[test]
    fn the_way_to_the_pdf_from_the_books_folder() {
        assert_eq!(relative(Path::new("/a/b/My Book"), Path::new("/a/b/My Book.pdf")), PathBuf::from("../My Book.pdf"));
        assert_eq!(relative(Path::new("/a/out/x"), Path::new("/a/in/y.pdf")), PathBuf::from("../../in/y.pdf"));
        assert_eq!(relative(Path::new("/a/b"), Path::new("/a/b/y.pdf")), PathBuf::from("y.pdf"));
    }

    #[test]
    fn a_page_marker_stands_alone_under_its_bar() {
        let para = Block::Para(vec![
            Inline::Text("The page ends ".into()),
            Inline::Anchor("p8".into()),
            Inline::Text("in this sentence.".into()),
        ]);
        // inside a paragraph: written into it, for the browser to put
        // under the line the page ends in
        let (mut out, mut in_list) = (String::new(), false);
        render_block(&para, &mut out, &mut in_list);
        assert_eq!(out, format!("The page ends {}in this sentence.\n\n", page_mark_inline("p8", "p. 8")));
        assert!(page_mark_inline("p8", "p. 8").contains("float:left;width:100%") && page_mark_inline("p8", "p. 8").contains("<a id=\"p8\"><sup>[p. 8]</sup></a>"));
        // at the end of a paragraph, or at its start: a bar of its own
        let ends = Block::Para(vec![Inline::Text("The page ends here. ".into()), Inline::Anchor("p8".into())]);
        let mut out = String::new();
        render_block(&ends, &mut out, &mut in_list);
        assert_eq!(out, format!("The page ends here.\n\n{PAGE_BAR}\n<a id=\"p8\"><sup>[p. 8]</sup></a>\n\n"));
        let starts = Block::Para(vec![Inline::Anchor("p8".into()), Inline::Text("A new page.".into())]);
        let mut out = String::new();
        render_block(&starts, &mut out, &mut in_list);
        assert_eq!(out, format!("{PAGE_BAR}\n<a id=\"p8\"><sup>[p. 8]</sup></a>\n\nA new page.\n\n"));
        // in a heading: in front of it
        let head = Block::Heading { level: 1, size: 0.0, id: "s-x".into(), text: vec![Inline::Anchor("p9-approx".into()), Inline::Text("Title".into())] };
        let mut out = String::new();
        render_block(&head, &mut out, &mut in_list);
        assert_eq!(out, format!("{PAGE_BAR}\n<a id=\"p9-approx\"><sup>[≈p. 9]</sup></a>\n\n# <a id=\"s-x\"></a>Title\n\n"));
    }

    #[test]
    fn a_number_right_behind_a_formula_is_part_of_it() {
        // two formulas with nothing between them are written as one
        let two = vec![Inline::Text("is ".into()), Inline::Math("\\pm 2".into()), Inline::Math("\\pi".into()), Inline::Text(", so".into())];
        assert_eq!(render_inlines(&two), "is $`\\pm 2 \\pi`$, so");
        // LaTeX that would not render is mended
        assert_eq!(mend("\\text{If:}\\ \\text{ R^{-1}=1\\Rightarrow\\mathscr{D}(R) }"), "\\text{If:}\\ { R^{-1}=1\\Rightarrow\\mathscr{D}(R) }");
        assert_eq!(mend("\\text{ for all x_i }"), "\\text{ for all x_i }");
        assert_eq!(mend("N N_{4}_{5} + a^2^{3} + x_1^2 + \\_"), "N N_{4 5} + a^{2 3} + x_1^2 + \\_");
        let inl = vec![Inline::Text("at ".into()), Inline::Math("t =".into()), Inline::Text("0.5. Then".into())];
        assert_eq!(render_inlines(&inl), "at $`t = 0.5`$. Then");
        // between "$": as pdf2md wrote formulas before
        let inl = vec![Inline::Text("is ".into()), Inline::Source("k".into()), Inline::Math("x^{*}".into()), Inline::Math("y".into()), Inline::Text(".".into())];
        assert_eq!(render_inlines_as(&inl, MathForm::Dollar), "is <!-- pdf2md:eq k -->$x^{*} y$.");
        assert_eq!(display("a \\\\\nb \\tag{1}", MathForm::Dollar), "$$\na \\\\\nb \\tag{1}\n$$\n\n");
        assert_eq!(display("a \\\\\nb \\tag{1}", MathForm::GitHub), "```math\na \\\\ \nb \\qquad \\text{(1)}\n```\n\n");
        assert_eq!(MathForm::for_reader("/usr/bin/code -n {folder}"), Some(MathForm::Dollar));
        assert_eq!(MathForm::for_reader("md"), None);
        // a formula read from a picture is left as read
        let inl = vec![Inline::Math("a".into()), Inline::Source("k".into()), Inline::Math("x".into())];
        assert_eq!(render_inlines(&inl), "$`a`$$`x`$<!-- pdf2md:eq k -->");
        let inl = vec![Inline::Source("k".into()), Inline::Math("x".into()), Inline::Text("2 times".into())];
        assert_eq!(render_inlines(&inl), "$`x`$<!-- pdf2md:eq k --> 2 times");
    }

    #[test]
    fn a_bold_greek_letter_is_a_bold_symbol() {
        assert_eq!(bold_symbols("F_{z}=(\\mathbf{\\mu}\\cdot\\mathbf{B})"), "F_{z}=(\\boldsymbol{\\mu}\\cdot\\mathbf{B})");
        assert_eq!(bold_symbols("\\mathbf{ \\nabla } \\times \\mathbf{\\hat{n}} + \\mathbf{\\Sigma}"), "\\boldsymbol{\\nabla} \\times \\mathbf{\\hat{n}} + \\boldsymbol{\\Sigma}");
        assert_eq!(bold_symbols("\\mathbf{x^{\\prime}} \\mathbf{"), "\\mathbf{x^{\\prime}} \\mathbf{");
        // (capital Greek letters, and the older way of writing bold)
        assert_eq!(bold_symbols("\\langle{\\bf\\Pi}\\rangle + {\\bf \\nabla} \\cdot {\\bf E} + \\mathbf{\\Sigma} {\\bf"), "\\langle\\boldsymbol{\\Pi}\\rangle + \\boldsymbol{\\nabla} \\cdot {\\bf E} + \\boldsymbol{\\Sigma} {\\bf");
    }

    #[test]
    fn a_hyphen_in_upright_words_is_no_minus() {
        assert_eq!(word_hyphens("S_{z}+\\rightarrow\\hat{\\epsilon}\\quad\\mathrm{in~}x\\mathrm{-direction},"), "S_{z}+\\rightarrow\\hat{\\epsilon}\\quad\\mathrm{in~}x\\text{-direction},");
        assert_eq!(word_hyphens("x\\mathrm{-,~}y\\mathrm{-polarized~light} \\mathrm{half-integer}"), "x\\text{-,~}y\\text{-polarized~light} \\text{half-integer}");
        // (a number, an index, a command, or no hyphen: as they are)
        let stay = "\\mathrm{-1} \\mathrm{cm^{-1}} \\mathrm{e-\\mu} \\mathrm{erg} \\mathrm{-} \\mathrm{";
        assert_eq!(word_hyphens(stay), stay);
    }

    #[test]
    fn footnotes_are_set_apart_as_the_printed_page_sets_them() {
        let blk = |block: Block, page: usize| crate::Blk { block, page, centered: false, goes_on: false, hangs: false, indent: None };
        let para = |t: &str| Block::Para(vec![Inline::Text(t.into())]);
        let note = |k: usize, page: usize| Note { id: format!("fn-{k}"), label: k.to_string(), blocks: vec![para(&format!("Note {k}."))], backrefs: Vec::new(), page: Some(page) };
        let book = |looks: &[(usize, f32, f32)]| {
            let mut book = Book { labels: vec![Some("1".into()), Some("2".into()), Some("3".into())], pdf_pages: vec![1, 2, 3], ..Default::default() };
            book.foot_looks = looks.iter().map(|(page, size, rule)| (*page, crate::FootLook { size: *size, rule: *rule })).collect();
            let blocks = vec![blk(para("Text of page 1."), 0), blk(Block::Anchor("p2".into()), 1), blk(para("Text of page 2."), 1), blk(Block::Anchor("p3".into()), 2), blk(para("Text of page 3."), 2)];
            book.chapters.push(crate::Chapter { title: "T".into(), slug: "t".into(), blocks, notes: vec![note(1, 0), note(2, 0), note(3, 1)], ..Default::default() });
            chapter_body(&book, 0)
        };
        // smaller type under a short rule: the two notes of the first page
        // in one container, before the bar of the next page; the note of
        // the second page, in a book part that draws no rule, only smaller
        let out = book(&[(0, 0.81, 0.394), (1, 0.84, 0.0)]);
        let rule = "<hr class=\"footnote\" align=\"left\" width=\"39%\" style=\"width:39%;height:1px;border:0;margin:1.2em auto 0.7em 0;background:currentColor;opacity:0.6\">";
        assert!(out.contains(&format!("Text of page 1.\n\n<div class=\"footnote\" style=\"font-size:0.8em\">{rule}\n\n<a id=\"fn-1\"></a>**1.** Note 1.\n\n<a id=\"fn-2\"></a>**2.** Note 2.\n\n</div>\n\n")), "{out}");
        assert!(out.contains("Text of page 2.\n\n<div class=\"footnote\" style=\"font-size:0.85em\">\n\n<a id=\"fn-3\"></a>**3.** Note 3.\n\n</div>\n\n"), "{out}");
        // a rule over notes in the text's own size; and notes a book does
        // not set apart (or of which nothing is known) are paragraphs
        let out = book(&[(0, 1.0, 0.25)]);
        assert!(out.contains("Text of page 1.\n\n<div class=\"footnote\"><hr class=\"footnote\" align=\"left\" width=\"25%\""), "{out}");
        assert!(out.contains("Text of page 2.\n\n<a id=\"fn-3\"></a>**3.** Note 3.\n\n"), "{out}");
        assert!(!book(&[]).contains("class=\"footnote\""));
    }

    #[test]
    fn a_line_at_a_pages_foot_without_a_number_is_written_without_one() {
        let blk = |block: Block, page: usize| crate::Blk { block, page, centered: false, goes_on: false, hangs: false, indent: None };
        let para = |t: &str| Block::Para(vec![Inline::Text(t.into())]);
        let mut book = Book { labels: vec![Some("1".into()), Some("2".into())], pdf_pages: vec![1, 2], ..Default::default() };
        book.foot_looks.insert(0, crate::FootLook { size: 0.8, rule: 0.0 });
        let blocks = vec![blk(para("Text of page 1."), 0), blk(Block::Anchor("p2".into()), 1), blk(para("Text of page 2."), 1)];
        let line = Note { id: "fn-0-l1".into(), label: String::new(), blocks: vec![para("Published 2022 by the publisher.")], backrefs: Vec::new(), page: Some(0) };
        book.chapters.push(crate::Chapter { title: "T".into(), slug: "t".into(), blocks, notes: vec![line.clone()], ..Default::default() });
        let out = chapter_body(&book, 0);
        assert!(out.contains("Text of page 1.\n\n<div class=\"footnote\" style=\"font-size:0.8em\">\n\n<a id=\"fn-0-l1\"></a>Published 2022 by the publisher.\n\n</div>\n\n"), "{out}");
        // (… and in the bar's block of a page that turns in a sentence)
        assert_eq!(note_inline(&line, "font-size:0.8em;"), "<span class=\"footnote\" style=\"display:block;font-size:0.8em;margin:0 0 0.5em\"><a id=\"fn-0-l1\"></a>Published 2022 by the publisher.</span>");
    }

    #[test]
    fn footnotes_of_a_page_that_turns_in_a_sentence_are_set_apart_inside_its_bar() {
        let blk = |block: Block, page: usize| crate::Blk { block, page, centered: false, goes_on: false, hangs: false, indent: None };
        let mut book = Book { labels: vec![Some("1".into()), Some("2".into())], pdf_pages: vec![1, 2], ..Default::default() };
        book.foot_looks.insert(0, crate::FootLook { size: 0.8, rule: 0.4 });
        let blocks = vec![blk(Block::Para(vec![Inline::Text("The sentence begins ".into()), Inline::Anchor("p2".into()), Inline::Text("and ends.".into())]), 0)];
        let notes = vec![Note { id: "fn-1".into(), label: "1".into(), blocks: vec![Block::Para(vec![Inline::Text("A note.".into())])], backrefs: Vec::new(), page: Some(0) }];
        book.chapters.push(crate::Chapter { title: "T".into(), slug: "t".into(), blocks, notes, ..Default::default() });
        let out = chapter_body(&book, 0);
        let rule = "<span class=\"footnote\" style=\"display:block;width:40%;height:1px;margin:0.8em 0 0.6em;background:currentColor;opacity:0.6\"></span>";
        assert!(out.contains(&format!("{rule}<span class=\"footnote\" style=\"display:block;font-size:0.8em;margin:0 0 0.5em\"><a id=\"fn-1\"></a>**1.** A note.</span>")), "{out}");
        // (a book that does not set its notes apart: as before)
        book.foot_looks.clear();
        let out = chapter_body(&book, 0);
        assert!(out.contains("<span class=\"footnote\" style=\"display:block;margin:0 0 0.5em\"><a id=\"fn-1\"></a>**1.** A note.</span>") && !out.contains("height:1px"), "{out}");
    }

    #[test]
    fn running_title_and_foot_line_stand_at_the_page_turn() {
        let book = Book {
            labels: vec![Some("11".into()), Some("12".into())],
            pdf_pages: vec![21, 22],
            heads: vec![None, Some("CHAPTER 2. A & B".into())],
            feet: vec![Some("© The Author".into()), None],
            pdf_of: [("p12".to_string(), 22)].into(),
            ..Default::default()
        };
        let text = format!("Words of page 11.\n\n{PAGE_BAR}\n<a id=\"p12\"><sup>[p. 12]</sup></a>\n\nWords of page 12.\n");
        let out = page_ends(&text, &book);
        assert!(out.contains("<div align=\"right\"><sup>© The Author</sup> <sup>[p. 11]</sup></div>\n<hr class=\"page\""), "{out}");
        assert!(out.contains("<a id=\"p12\"><sup>[p. 12]</sup></a> <sup>CHAPTER 2. A &amp; B</sup>\n\nWords of page 12."), "{out}");
    }

    #[test]
    fn paragraphs_set_in_as_the_pdf_sets_them() {
        let para = |t: &str, first: f32| crate::Blk {
            block: Block::Para(vec![Inline::Text(t.into())]),
            page: 0,
            centered: false,
            goes_on: false,
            hangs: false,
            indent: Some(crate::Indent { first, rest: Some(0.0), words: None, opens: 0, hang: 0.0, right: false, closes: 0 }),
        };
        let plain = |block: Block| crate::Blk { block, page: 0, centered: false, goes_on: false, hangs: false, indent: None };
        let mut blocks = vec![para("Flat.", 0.0)];
        blocks.extend((0..10).map(|k| para(&format!("In {k}."), 1.5)));
        blocks.extend([plain(Block::Bullet), para("Item.", 1.5), plain(Block::BulletEnd), para("Far.", 3.0), para("(a) Show it.", 1.5)]);
        let book = Book { chapters: vec![crate::Chapter { title: "T".into(), slug: "t".into(), blocks, ..Default::default() }], ..Default::default() };
        assert_eq!(book_indent(&book), Some(1.5));
        let out = chapter_body(&book, 0);
        assert!(out.contains("Flat.") && !out.contains(&format!("{INDENT_MARK}Flat.")), "{out}");
        assert!(out.contains(&format!("{INDENT_MARK}In 3.")), "{out}");
        // (not an item's words, nor a paragraph set in by another indent)
        assert!(!out.contains(&format!("{INDENT_MARK}Item.")) && !out.contains(&format!("{INDENT_MARK}Far.")), "{out}");
        // (nor a part of a problem, set by its label)
        assert!(!out.contains(&format!("{INDENT_MARK}(a)")), "{out}");
        // (a solution set in still opens the parts anew)
        let l = lettered(&format!("**Example 1** Find it.\n\n(a) One.\n\n(b) Two.\n\n{INDENT_MARK}**Solution:**\n\n(a) First.\n\n(b) Second.\n"));
        assert_eq!(l.matches("class=\"part\"").count(), 4, "{l}");
        assert!(l.contains(&format!("</div>\n\n{INDENT_MARK}**Solution:**")), "{l}");
        assert_eq!(indent_line(Some(1.5)), "<!-- pdf2md:indent 1.50em -->\n\n");
        // (a book that sets few of its paragraphs in sets none)
        let mut few = book;
        few.chapters[0].blocks.extend((0..50).map(|_| para("Flat.", 0.0)));
        assert_eq!(book_indent(&few), None);
    }

}

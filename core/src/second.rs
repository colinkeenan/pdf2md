//! A second reading of the displayed equations of a PDF that holds text.
//!
//! In such a PDF (a TeX book) each formula is built by rule from where the
//! letters stand on the page. The letters themselves are sure, the PDF
//! names them; how they stand to each other (what is an exponent, which
//! pieces are the halves of a small fraction, the rows of a matrix) is
//! told from their places, and there the rules go wrong. So the place of
//! each displayed equation is cut out of its page and read by the page
//! reader's recognizer, where that is installed (the environment of
//! scanned books): it reads how a formula is put together well, and
//! single letters less surely than the PDF gives them.
//!
//! * Where it reads the formula the rules built, nothing is done.
//! * Where it reads the same letters and signs, each as often, but put
//!   together otherwise, and reads them so a second time from a larger
//!   picture, its reading is written (the rules' LaTeX is kept: a
//!   correction made by hand of what the rules built still finds its
//!   equation, see [`crate::emit`]).
//! * Where the two differ in more, the equation is listed to check.
//!
//! The readings are kept in `~/.cache/pdf2md/second/`, by PDF, page and
//! place: each place is read once. `PDF2MD_SECOND=0` turns it all off.

use crate::{Block, Book, Place};
use std::path::{Path, PathBuf};

/// The rules by which a verdict is reached (here and in `math_check.py`):
/// a verdict made by older rules is made again from the readings kept.
const RULES: &str = "places 18";

/// Put before a doubt that is no reading but the glyphs the PDF has right
/// beside the equation's place and its formula lacks ("“r” over it"): the
/// place may be cut too small, and both readers saw only what is in it.
pub(crate) const BESIDE: &str = "\u{1}beside:";

/// What the list of equations to check says under an equation in doubt:
/// the recognizer's reading (`shown`, the reading as typeset there), or
/// the glyphs beside its place.
pub(crate) fn doubt_said(doubt: &str, shown: &str) -> String {
    match doubt.strip_prefix(BESIDE) {
        Some(glyphs) => format!("The recognizer read it as it stands, but the PDF has {glyphs}, which it lacks: its place may be cut too small.\n"),
        None => format!("The recognizer read:\n\n{shown}"),
    }
}

/// What became of an equation's second reading.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Second {
    /// The LaTeX the rules built, where the recognizer's reading is
    /// written in its place.
    pub rule: Option<String>,
    /// The recognizer's reading, where the equation is listed to check.
    pub doubt: Option<String>,
    /// What the place's readings are kept by.
    pub key: String,
}

fn cache_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))?;
    Some(base.join("pdf2md").join("second"))
}

fn fnv(bytes: &[u8], mut h: u64) -> u64 {
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// A print of the PDF: its length and its first and last stretch.
fn pdf_print(pdf: &Path) -> Option<u64> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(pdf).ok()?;
    let len = f.metadata().ok()?.len();
    let mut buf = vec![0u8; 1 << 16];
    let n = f.read(&mut buf).ok()?;
    let mut h = fnv(&buf[..n], fnv(&len.to_le_bytes(), 0xcbf29ce484222325));
    if len > (1 << 16) {
        f.seek(SeekFrom::End(-(1 << 16))).ok()?;
        let n = f.read(&mut buf).ok()?;
        h = fnv(&buf[..n], h);
    }
    Some(h)
}

/// The equations of a book that were built from a page's letters.
fn equations(book: &mut Book) -> Vec<(&mut String, &mut Place)> {
    let mut out = Vec::new();
    for ch in &mut book.chapters {
        let notes = ch.notes.iter_mut().chain(ch.refs.iter_mut()).flat_map(|n| n.blocks.iter_mut());
        for b in ch.blocks.iter_mut().map(|b| &mut b.block).chain(notes) {
            if let Block::Equation { latex, place: Some(place), .. } = b {
                out.push((latex, place));
            }
        }
    }
    out
}

/// Read the equations of `book` (made from `pdf`, the copy with its
/// sideways pages upright where there is one) a second time, and write
/// the recognizer's reading where the verdict says so.
pub(crate) fn read(book: &mut Book, pdf: &Path) {
    if std::env::var("PDF2MD_SECOND").is_ok_and(|v| v == "0") {
        return;
    }
    let (Some(dir), Some(print)) = (cache_dir(), pdf_print(pdf)) else { return };
    let (shifts, unfolds) = (book.shifts.clone(), book.unfolds.clone());
    let mut eqs = equations(book);
    if eqs.is_empty() {
        return;
    }
    // where each stands on the PDF's page itself, its key and its stamp
    let mut jobs: Vec<(String, u32, [f32; 4], String)> = Vec::with_capacity(eqs.len());
    for (latex, place) in eqs.iter() {
        let [left, top, right, bottom] = place.area;
        let fig = crate::layout::Figure { left, right, top, bottom };
        let fig = unfolds.get(&place.page).map_or(fig, |s| crate::columns::printed(s, &fig));
        let shift = shifts.get(&place.page).copied().unwrap_or(0.0);
        let area = [fig.left + shift, fig.top, fig.right + shift, fig.bottom];
        let at = format!("{print:016x} {} {:.0} {:.0} {:.0} {:.0}", place.page, area[0], area[1], area[2], area[3]);
        let key = format!("{:016x}", fnv(at.as_bytes(), 0xcbf29ce484222325));
        let stamp = format!("{RULES} {:016x}", fnv(latex.as_bytes(), 0xcbf29ce484222325));
        jobs.push((key, place.page, area, stamp));
    }
    let verdict = |key: &str, stamp: &str| -> Option<(String, String)> {
        let t = std::fs::read_to_string(dir.join(format!("{key}.second"))).ok()?;
        let mut lines = t.splitn(3, '\n');
        let (verdict, stamped, reading) = (lines.next()?, lines.next()?, lines.next().unwrap_or(""));
        (stamped == stamp).then(|| (verdict.to_string(), reading.trim().to_string()))
    };
    // (a third reader, where one is installed: a place left to check that
    // it has not been shown is judged again, with its reading. Not a
    // formula with a glyph the PDF does not name: there its letters, by
    // which the third reading is judged, are not sure)
    let third = crate::ocr::confirm_python();
    let unseen = |i: usize| third.is_some() && !dir.join(format!("{}.paddle", jobs[i].0)).exists() && !eqs[i].0.contains('\u{fffd}');
    let todo: Vec<usize> = (0..jobs.len()).filter(|&i| verdict(&jobs[i].0, &jobs[i].3).is_none_or(|(v, _)| v == "check" && unseen(i))).collect();
    // (without the recognizer the equations not yet read stay as the rules
    // built them)
    if let (false, Some(py)) = (todo.is_empty(), crate::scan::python()) {
        let list: String = todo
            .iter()
            .map(|&i| {
                let (key, page, a, stamp) = &jobs[i];
                format!("{key}\t{page}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{stamp}\t{}\n", a[0], a[1], a[2], a[3], eqs[i].0.replace(['\n', '\t'], " "))
            })
            .collect();
        let file = dir.join(format!("jobs-{print:016x}.tsv"));
        // (and every place of the PDF: a glyph beside one place may be
        // another's — see `beside` in math_check.py)
        let areas_file = dir.join(format!("areas-{print:016x}.tsv"));
        let areas: String = jobs.iter().map(|(key, page, a, _)| format!("{key}\t{page}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\n", a[0], a[1], a[2], a[3])).collect();
        if std::fs::create_dir_all(&dir).is_ok() && std::fs::write(&file, &list).is_ok() && std::fs::write(&areas_file, &areas).is_ok() {
            let unread = todo.iter().filter(|&&i| !dir.join(format!("{}.surya", jobs[i].0)).exists()).count();
            if unread > 0 {
                eprintln!("Reading {unread} displayed equations a second time, with the page reader's recognizer…");
            }
            let script = dir.join("math_check.py");
            let _ = crate::ocr::put_script(&script, crate::ocr::CHECK_SCRIPT);
            let _ = crate::ocr::put_script(&dir.join("math_ocr.py"), crate::ocr::SCRIPT);
            crate::progress::report(crate::progress::Step::Check, 0, todo.len());
            // (the pictures of the places left to check are laid out for
            // the third reader, in a folder of this PDF's own: several
            // PDFs may be converted at once)
            let pending = dir.join(format!("pending-third-{print:016x}"));
            let _ = std::fs::remove_dir_all(&pending);
            let places = |jobs: &Path, lay_out: bool| {
                let mut cmd = std::process::Command::new(&py);
                cmd.arg(&script).arg("--places").arg(pdf).arg(jobs).arg(&dir);
                cmd.env("PDF2MD_AREAS", &areas_file);
                if lay_out {
                    cmd.env("PDF2MD_THIRD", &pending);
                } else {
                    cmd.env_remove("PDF2MD_THIRD");
                }
                crate::ocr::run_recognizer(&mut cmd)
            };
            let ok = places(&file, third.is_some());
            if !ok {
                eprintln!("The second reading failed; the equations it did not reach are as the rules built them.");
            }
            let shown: Vec<String> = std::fs::read_dir(&pending)
                .map(|d| d.flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".png").map(str::to_string)).collect())
                .unwrap_or_default();
            if let (false, Some(third)) = (shown.is_empty(), &third) {
                eprintln!("Showing {} equations the two readings differ in to a third reader…", shown.len());
                let reader = dir.join("math_confirm.py");
                let _ = crate::ocr::put_script(&reader, crate::ocr::CONFIRM_SCRIPT);
                if crate::ocr::run_recognizer(std::process::Command::new(third).arg(&reader).arg("--read").arg(&pending).arg(&dir)) {
                    // (… and those places are judged again, with its readings)
                    let again: String = list.lines().filter(|l| l.split('\t').next().is_some_and(|k| shown.iter().any(|s| s == k))).map(|l| format!("{l}\n")).collect();
                    if std::fs::write(&file, again).is_ok() {
                        places(&file, false);
                    }
                } else {
                    eprintln!("The third reader failed; those equations stay on the list to check.");
                }
            }
            let _ = std::fs::remove_dir_all(&pending);
            let _ = std::fs::remove_file(&file);
            let _ = std::fs::remove_file(&areas_file);
            // (a run that ended well and left equations without a verdict
            // has not done its work: said, not passed over)
            let left = todo.iter().filter(|&&i| verdict(&jobs[i].0, &jobs[i].3).is_none()).count();
            if ok && left > 0 {
                eprintln!("The second reading left {left} equations unread; they are as the rules built them.");
            }
        }
    }
    // (on a page whose formulas lack glyphs the PDF does not name, the
    // letters the rules have are not all of them: the reading is taken,
    // whatever the verdict, where the recognizer read the place)
    let blind = crate::layout::blind_pages(pdf);
    for (i, (latex, place)) in eqs.iter_mut().enumerate() {
        let (key, _, _, stamp) = &jobs[i];
        if blind.contains(&place.page) {
            if let Some((_, reading)) = verdict(key, stamp).filter(|(v, r)| v != "unread" && !r.is_empty()) {
                let reading = reading.replace("\\mathbb{1}", "𝟙").replace("\\mathbb 1", "𝟙").replace("\\mathbbm{1}", "𝟙");
                let rule = std::mem::replace(*latex, crate::ocr::tidy_reading(&reading));
                place.second = Some(Second { key: key.clone(), rule: Some(rule), doubt: None });
                continue;
            }
        }
        let mut second = Second { key: key.clone(), ..Default::default() };
        // (the 1 with a doubled stem: the sign itself, which is drawn so
        // where "\mathbb{1}" comes out as a plain 1)
        let verdict = verdict(key, stamp).map(|(v, reading)| (v, reading.replace("\\mathbb{1}", "𝟙").replace("\\mathbb 1", "𝟙").replace("\\mathbbm{1}", "𝟙")));
        match verdict {
            Some((v, reading)) if v == "take" && !reading.is_empty() => {
                second.rule = Some(std::mem::replace(*latex, crate::ocr::tidy_reading(&reading)));
            }
            Some((v, reading)) if v == "check" && !reading.is_empty() => second.doubt = Some(reading),
            // (read as the rules built it, but with glyphs right beside its
            // place that the formula lacks: listed with them)
            Some((v, glyphs)) if v == "edge" && !glyphs.is_empty() => second.doubt = Some(format!("{BESIDE}{glyphs}")),
            _ => {}
        }
        place.second = Some(second);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_doubt_of_glyphs_beside_its_place_is_said_so() {
        let shown = "  ```math\n  x\n  ```\n";
        assert_eq!(doubt_said("x", shown), format!("The recognizer read:\n\n{shown}"));
        let said = doubt_said(&format!("{BESIDE}“r” over it"), shown);
        assert!(said.contains("the PDF has “r” over it, which it lacks") && !said.contains("```"), "{said}");
    }
}

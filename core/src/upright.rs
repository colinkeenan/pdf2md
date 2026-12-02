//! Pages whose content is set sideways (a wide figure turned to fill the
//! page, its caption running down the page): turned upright in a copy of
//! the PDF, which is then read in place of the book's file. The figure,
//! its caption and the formulas in it then come out as on any page.

use std::path::{Path, PathBuf};

/// The pages (1 = first sheet) of `pdftohtml -xml` output whose text is
/// mostly set sideways, and whether it reads down the page (the page was
/// turned to the right) or up it. pdftohtml gives a piece of text that
/// is not upright with no width, and where it begins.
pub fn sideways_pages(xml: &str) -> Vec<(u32, bool)> {
    let attr = |tag: &str, name: &str| -> Option<f32> { tag.split(&format!(" {name}=\"")).nth(1)?.split('"').next()?.parse().ok() };
    let mut out = Vec::new();
    for page in xml.split("<page ").skip(1) {
        let head = format!(" {}", page.split('>').next().unwrap_or(""));
        let Some(number) = attr(&head, "number") else { continue };
        // (left, top) of every sideways piece that holds a letter or figure; the upright ones counted
        let (mut turned, mut upright): (Vec<(f32, f32)>, usize) = (Vec::new(), 0);
        for text in page.split("<text ").skip(1) {
            let tag = format!(" {}", text.split('>').next().unwrap_or(""));
            let body = text.split_once('>').map_or("", |(_, b)| b).split("</text>").next().unwrap_or("");
            if !body.chars().any(char::is_alphanumeric) {
                continue;
            }
            match (attr(&tag, "width"), attr(&tag, "left"), attr(&tag, "top")) {
                (Some(w), Some(l), Some(t)) if w < 0.5 => turned.push((l, t)),
                (Some(_), _, _) => upright += 1,
                _ => {}
            }
        }
        // (a stamp in the margin is a few pieces; a page set sideways has
        // only its running head and foot upright)
        if turned.len() < 15 || turned.len() < 3 * upright {
            continue;
        }
        // down the page: within a line (one `left`), each piece begins under the one before
        let (mut down, mut up) = (0, 0);
        for w in turned.windows(2) {
            if (w[0].0 - w[1].0).abs() <= 3.0 {
                if w[1].1 > w[0].1 {
                    down += 1;
                } else if w[1].1 < w[0].1 {
                    up += 1;
                }
            }
        }
        out.push((number as u32, down >= up));
    }
    out
}

/// Is a page of the PDF cut out of a larger sheet (its crop box is not
/// its media box)? The text of such a page is given by its place on the
/// sheet and what is drawn on it by its place on the page as cut: the
/// bars of fractions, the brackets and the pictures all stood beside
/// their letters by the width of the margin cut off. Such a PDF is read
/// from a copy whose sheets are the pages as cut (see [`upright_copy`]).
pub fn cut_pages(path: &Path) -> bool {
    let Ok(out) = std::process::Command::new("pdfinfo").args(["-box", "-f", "1", "-l", "99999"]).arg(path).output() else { return false };
    let text = String::from_utf8_lossy(&out.stdout);
    let numbers = |line: &str| -> Vec<f32> { line.split_whitespace().filter_map(|w| w.parse().ok()).collect() };
    let (mut media, mut cut) = (Vec::new(), false);
    for line in text.lines() {
        if line.contains("MediaBox:") {
            media = numbers(line.split("MediaBox:").nth(1).unwrap_or(""));
        } else if line.contains("CropBox:") {
            let crop = numbers(line.split("CropBox:").nth(1).unwrap_or(""));
            cut |= crop.len() == 4 && media.len() == 4 && crop.iter().zip(&media).any(|(a, b)| (a - b).abs() > 0.5);
        }
    }
    cut
}

/// A copy of the PDF with those pages turned upright, and with every page
/// that is cut out of a larger sheet on a sheet of its own size, in the
/// cache. None if it cannot be made (the book is then read as it is).
pub fn upright_copy(path: &Path, pages: &[(u32, bool)]) -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))?;
    let dir = base.join("pdf2md").join("upright");
    std::fs::create_dir_all(&dir).ok()?;
    let name = path.file_stem()?.to_string_lossy().into_owned();
    let to = dir.join(format!("{name}.pdf"));
    let mut doc = lopdf::Document::load(path).ok()?;
    let ids = doc.get_pages();
    for (number, down) in pages {
        let id = *ids.get(number)?;
        let page = doc.get_object_mut(id).ok()?.as_dict_mut().ok()?;
        let now = page.get(b"Rotate").ok().and_then(|r| r.as_i64().ok()).unwrap_or(0);
        // (text that reads down the page: a quarter turn to the left sets it upright)
        let turn = if *down { 270 } else { 90 };
        page.set("Rotate", lopdf::Object::Integer((now + turn).rem_euclid(360)));
    }
    // (the box a page has of its own, or the one its parents hand down)
    let inherited = |doc: &lopdf::Document, id: lopdf::ObjectId, key: &[u8]| -> Option<Vec<f32>> {
        let mut at = id;
        for _ in 0..12 {
            let dict = doc.get_object(at).ok()?.as_dict().ok()?;
            if let Ok(found) = dict.get(key) {
                let array = doc.dereference(found).ok()?.1.as_array().ok()?;
                let values: Vec<f32> = array.iter().filter_map(|v| doc.dereference(v).ok().and_then(|(_, v)| v.as_float().ok().or_else(|| v.as_i64().ok().map(|n| n as f32)))).collect();
                return (values.len() == 4).then_some(values);
            }
            at = dict.get(b"Parent").ok()?.as_reference().ok()?;
        }
        None
    };
    for id in ids.values() {
        let (Some(media), Some(crop)) = (inherited(&doc, *id, b"MediaBox"), inherited(&doc, *id, b"CropBox")) else { continue };
        if crop.iter().zip(&media).all(|(a, b)| (a - b).abs() <= 0.5) {
            continue;
        }
        // (no more of the sheet than there is)
        let within = [crop[0].max(media[0]), crop[1].max(media[1]), crop[2].min(media[2]), crop[3].min(media[3])];
        let page = doc.get_object_mut(*id).ok()?.as_dict_mut().ok()?;
        let boxed = lopdf::Object::Array(within.iter().map(|v| lopdf::Object::Real(*v)).collect());
        page.set("MediaBox", boxed.clone());
        page.set("CropBox", boxed);
    }
    doc.save(&to).ok()?;
    Some(to)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_of_sideways_text_is_found() {
        let piece = |top: u32, t: &str| format!("<text top=\"{top}\" left=\"150\" width=\"0\" height=\"13\" font=\"1\">{t}</text>\n");
        let turned: String = (0..20).map(|k| piece(100 + 20 * k, "word")).collect();
        let xml = format!("<page number=\"1\" height=\"1188\" width=\"918\">\n<text top=\"61\" left=\"54\" width=\"26\" height=\"16\" font=\"0\">240</text>\n<text top=\"61\" left=\"320\" width=\"316\" height=\"16\" font=\"0\">CHAPTER</text>\n</page>\n<page number=\"2\" height=\"1188\" width=\"918\">\n<text top=\"61\" left=\"54\" width=\"26\" height=\"16\" font=\"0\">240</text>\n{turned}</page>\n");
        assert_eq!(sideways_pages(&xml), vec![(2, true)]);
    }
}

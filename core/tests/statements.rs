//! Statements — theorems, lemmas, definitions: blocks of text a book sets
//! apart by their type, under a name of a few words — get an anchor made
//! of the name, and so do the headings a book sets at the head of
//! ordinary text ("Proof", "Note:"). A tiny made-up book, written as the
//! XML that `pdftohtml -xml` would print for it.
//!
//! Body text CMR10 at 15 px, margins 111..806; bold CMBX10, italic CMTI10,
//! sans serif CMSS10.

use pdf2md_core::{convert_doc, emit, layout};

const FONTS: &str = r##"
<fontspec id="0" size="15" family="AAAAAA+CMR10" color="#000000"/>
<fontspec id="1" size="15" family="AAAAAA+CMBX10" color="#000000"/>
<fontspec id="2" size="15" family="AAAAAA+CMTI10" color="#000000"/>
<fontspec id="3" size="15" family="AAAAAA+CMSS10" color="#000000"/>
"##;

fn t(top: u32, left: u32, width: u32, font: u32, text: &str) -> String {
    format!(r#"<text top="{top}" left="{left}" width="{width}" height="15" font="{font}">{text}</text>"#)
}

/// A paragraph of two lines that begins at `top`: `head` in font `hf` (if
/// any), then its text in font `f`, a full line and a short one.
fn para(top: u32, head: Option<(u32, &str)>, f: u32, first: &str, last: &str) -> Vec<String> {
    let mut v = Vec::new();
    let left = match head {
        Some((hf, h)) => {
            v.push(t(top, 111, 80, hf, h));
            200
        }
        None => 111,
    };
    v.push(t(top, left, 806 - left, f, first));
    v.push(t(top + 18, 111, 300, f, last));
    v
}

fn chapter() -> String {
    let filler = "and this sentence keeps going so that the line reaches the right margin";
    let italic = |t: &str| format!("<i>{t} {filler}</i>");
    let plain = |t: &str| format!("{t} {filler}");
    // (the name at its head and its font, the font of its text, its two lines)
    type Para<'a> = (Option<(u32, &'a str)>, u32, String, &'a str);
    let paras: [Para; 11] = [
        // ordinary prose, which speaks of the statements
        (None, 0, plain("The text begins with plain words"), "by Theorem 2 and Theorem 3, as Theorem 9 of another book says."),
        // bold name, block in italics
        (Some((1, "<b>Theorem 2</b>")), 2, italic("Suppose that the two are compatible"), "<i>and so the elements are all diagonal.</i>"),
        // bold name, plain text: a proof, called by what it proves
        (Some((1, "<b>Proof</b>")), 0, plain("The proof of this theorem is simple"), "which is what was to be shown."),
        // bold name, block in another typeface
        (Some((1, "<b>Theorem 3.</b>")), 3, plain("Given two sets of kets there is an operator"), "that takes the one into the other."),
        // another typeface, but nothing at its head
        (None, 3, plain("A remark set in sans serif without a name"), "is a paragraph like any other."),
        // a name that would read as a page's mark ("p" and a number)
        (Some((1, "<b>Postulate</b>")), 2, italic("Every observable has a complete set"), "<i>of eigenkets, whatever it is.</i>"),
        // the same name again in this file
        (Some((1, "<b>Theorem 2</b>")), 2, italic("A second statement under the same name"), "<i>is counted on from the first.</i>"),
        // an italic sentence that begins with a bold term is no statement
        (Some((1, "<b>degenerate</b>")), 2, italic("is what such eigenvalues are called"), "<i>in the books on the subject.</i>"),
        // plain words and a colon: a heading, or the beginning of a sentence
        (None, 0, plain("Note: the operators here are Hermitian"), "and their eigenvalues are real."),
        (None, 0, plain("We may ask: what are the eigenvalues"), "of such an operator then."),
        // a sentence that begins in bold
        (Some((1, "<b>Water waves</b>")), 0, plain("are the example everybody knows"), "of what is meant here."),
    ];
    let lines: Vec<String> = paras.iter().enumerate().flat_map(|(k, (head, f, first, last))| para(120 + 60 * k as u32, *head, *f, first, last)).collect();
    format!(
        "<pdf2xml>\n<page number=\"1\" position=\"absolute\" top=\"0\" left=\"0\" height=\"1188\" width=\"918\">{FONTS}\n{}\n</page>\n</pdf2xml>\n",
        lines.join("\n")
    )
}

#[test]
fn statements_get_anchors_made_of_their_names() {
    let doc = layout::parse_xml(&chapter()).unwrap();
    let book = convert_doc(&doc);
    let text = emit::chapter_markdown(&book, 0);
    // bold over italics
    assert!(text.contains("<a id=\"theorem-2\"></a>**Theorem 2** _Suppose that the two are compatible"), "{text}");
    // bold over another typeface
    assert!(text.contains("<a id=\"theorem-3\"></a>**Theorem 3.** Given two sets of kets"), "{text}");
    // counted on; and "p…" is no page here
    assert!(text.contains("<a id=\"theorem-2-2\"></a>**Theorem 2** _A second statement"), "{text}");
    assert!(text.contains("<a id=\"postulate-1\"></a>**Postulate** _Every observable"), "{text}");
    // a heading over ordinary text; the proof is the theorem's
    assert!(text.contains("<a id=\"theorem-2-proof\"></a>**Proof** The proof of this theorem"), "{text}");
    assert!(text.contains("<a id=\"note\"></a>Note: the operators here"), "{text}");
    // a block without a name, a sentence in italics, the beginnings of sentences
    assert!(text.contains("\n\nA remark set in sans serif"), "{text}");
    assert!(text.contains("\n\n**degenerate** _is what such"), "{text}");
    assert!(text.contains("\n\nWe may ask: what are"), "{text}");
    assert!(text.contains("\n\n**Water waves** are the example"), "{text}");
    assert_eq!(text.matches("<a id=").count(), 6, "{text}");
    // the text's references: the only one of its name is linked; a name
    // two statements have, and one the book has not, stay as they are
    assert!(text.contains("by Theorem 2 and [Theorem 3](00-front-matter.md#theorem-3), as Theorem 9 of another book says."), "{text}");
}

use pdf2md_core::{convert_pdf_pages, write_book};
use std::{env, path::Path, process};

fn main() {
    let mut args: Vec<String> = env::args().skip(1).collect();
    // --math github|standard: how formulas are written (see emit::MathForm)
    if let Some(i) = args.iter().position(|a| a == "--math") {
        let form = args.get(i + 1).and_then(|n| pdf2md_core::emit::MathForm::named(n)).unwrap_or_else(|| {
            eprintln!("--math takes \"github\" ($`…`$ and ```math, for GitHub and mdBun) or \"standard\" ($…$ and $$…$$)");
            process::exit(2)
        });
        pdf2md_core::emit::set_math_form(form);
        args.drain(i..i + 2);
    }
    // --errata: the errata sheets in the book's folder (PDFs with "errata"
    // in their names) are put into the book, each entry as a note at its
    // place (see pdf2md_core::errata)
    let errata = args.iter().position(|a| a == "--errata").map(|i| args.remove(i)).is_some();
    // --measure PDF…: how wide a reader's lines should be for the prose to
    // break where the PDF's lines break (see pdf2md_core::prose_width)
    if args.first().map(String::as_str) == Some("--measure") {
        let mut all = pdf2md_core::prose_width::Tally::default();
        for pdf in &args[1..] {
            let doc = match pdf2md_core::layout::read_text(Path::new(pdf), None) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("{pdf}: {e}");
                    continue;
                }
            };
            let kind = pdf2md_core::book_font(&doc);
            let t = pdf2md_core::prose_width::tally(&doc, kind);
            match t.best() {
                Some((em, share)) => println!("{pdf}: {kind}, {em:.2}em, {share:.1}% of {} lines, indent {:?}", t.lines, t.indent()),
                None => println!("{pdf}: {kind}, nothing to tell ({} lines)", t.lines),
            }
            all.add(&t);
        }
        if args.len() > 2 {
            if let Some((em, share)) = all.best() {
                println!("all: {em:.2}em, {share:.1}% of {} lines", all.lines);
            }
        }
        return;
    }
    if args.first().map(String::as_str) == Some("--dump") {
        dump(&args[1..]);
        return;
    }
    // --record folder: note what the reader's notes and fixes in a book's
    // files are now, as a conversion does when it has written them (for a
    // book converted before that record was kept: from then on what is
    // deleted in one of its files is not brought back from book.md)
    if args.first().map(String::as_str) == Some("--record") {
        if args.len() != 2 || !Path::new(&args[1]).is_dir() {
            eprintln!("usage: pdf2md-cli --record <book folder>");
            process::exit(2);
        }
        pdf2md_core::userdata::record(Path::new(&args[1]));
        return;
    }
    // --course folder out: a course's saved pages and PDFs as one book
    if args.first().map(String::as_str) == Some("--course") {
        if args.len() != 3 {
            eprintln!("usage: pdf2md-cli --course <folder of pages and PDFs> <output-dir>");
            process::exit(2);
        }
        match pdf2md_core::course::write_course(Path::new(&args[1]), Path::new(&args[2])) {
            Ok(files) => {
                for f in &files {
                    println!("{}", f.display());
                }
            }
            Err(e) => {
                eprintln!("error: {e}");
                process::exit(1);
            }
        }
        return;
    }
    // book.epub out: an eBook as a book
    if args.len() == 2 && Path::new(&args[0]).extension().is_some_and(|x| x.eq_ignore_ascii_case("epub")) {
        match pdf2md_core::epub::write_epub(Path::new(&args[0]), Path::new(&args[1])) {
            Ok(files) => {
                for f in &files {
                    println!("{}", f.display());
                }
            }
            Err(e) => {
                eprintln!("error: {e}");
                process::exit(1);
            }
        }
        return;
    }
    if args.len() != 2 && args.len() != 4 {
        eprintln!("usage: pdf2md-cli [--math github|standard] [--errata] <input.pdf> <output-dir> [first-page last-page]");
        eprintln!("       pdf2md-cli [--math github|standard] <input.epub> <output-dir>");
        eprintln!("       pdf2md-cli --course <folder of pages and PDFs> <output-dir>");
        eprintln!("       pdf2md-cli --dump <input.pdf> [first-page last-page]");
        eprintln!("       pdf2md-cli --record <book folder>");
        process::exit(2);
    }
    let range = page_range(&args[2..]);
    // PDF2MD_PROGRESS=1: print the steps with their times as they go
    if env::var_os("PDF2MD_PROGRESS").is_some() {
        use pdf2md_core::progress::{duration, Tracker};
        let began = std::time::Instant::now();
        let tracker = std::sync::Mutex::new(Tracker::new(began));
        pdf2md_core::progress::watch(move |step, done, total| {
            let now = std::time::Instant::now();
            let mut t = tracker.lock().unwrap_or_else(|e| e.into_inner());
            t.update(step, done, total, now);
            eprintln!("{:7.2} s  {} {done}/{total}  (about {} left)", t.spent(now), step.label(), duration(t.remaining(now), true));
        });
    }
    // equations corrected by hand in an earlier conversion are kept
    let kept = pdf2md_core::ocr::collect_corrections(Path::new(&args[1]));
    if kept > 0 {
        eprintln!("Kept {kept} hand correction(s) (equations, table cells, pictures under tables folded away) from the earlier conversion.");
    }
    // and the reader's notes and prose fixes
    let user = pdf2md_core::userdata::collect(Path::new(&args[1]));
    pdf2md_core::userdata::backup(&user, Path::new(&args[1]));
    if !user.is_empty() {
        eprintln!(
            "Kept {} note(s), {} marker(s), {} fix(es) and {} corrected equation(s) from the earlier conversion.",
            user.notes.len(),
            user.marks.len(),
            user.fixes.len(),
            user.eqs.len()
        );
    }
    let mut book = convert_pdf_pages(Path::new(&args[0]), range).unwrap_or_else(|e| {
        eprintln!("error reading PDF: {e}");
        process::exit(1)
    });
    book.user = user;
    if errata {
        book.errata = pdf2md_core::errata::gather(Path::new(&args[1]));
        if book.errata.is_none() {
            eprintln!("warning: --errata: no PDF with \"errata\" in its name lies in {}", args[1]);
        }
    }
    match write_book(&book, Path::new(&args[1])) {
        Ok(files) => {
            for f in &files {
                println!("{}", f.display());
            }
            for w in &book.warnings {
                eprintln!("warning: {w}");
            }
            // (the reader's corrections of table cells: carried over, or unused)
            for n in pdf2md_core::ocr::take_notices() {
                eprintln!("note: {n}");
            }
        }
        Err(e) => {
            eprintln!("error writing output: {e}");
            process::exit(1);
        }
    }
}

/// `--dump book.pdf [first last]`: print every text line with its position,
/// font size and style, so you can see what the PDF really contains.
fn dump(args: &[String]) {
    let Some(input) = args.first() else {
        eprintln!("usage: pdf2md-cli --dump <input.pdf> [first-page last-page]");
        process::exit(2);
    };
    let range = page_range(&args[1..]);
    match pdf2md_core::layout::read_pdf(Path::new(input), range) {
        Ok(mut doc) => {
            // (as the converter reads it: two columns unfolded into one)
            pdf2md_core::columns::unfold(&mut doc, Path::new(input));
            print!("{}", pdf2md_core::layout::dump(&doc))
        }
        Err(e) => {
            eprintln!("error reading PDF: {e}");
            process::exit(1);
        }
    }
}

/// Optional "first last" page numbers.
fn page_range(args: &[String]) -> Option<(u32, u32)> {
    match (args.first(), args.get(1)) {
        (Some(a), Some(b)) => match (a.parse(), b.parse()) {
            (Ok(a), Ok(b)) => Some((a, b)),
            _ => {
                eprintln!("page numbers must be whole numbers");
                process::exit(2);
            }
        },
        _ => None,
    }
}

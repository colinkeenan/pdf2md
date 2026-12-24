# pdf2md — PDF textbook to Markdown

pdf2md turns a PDF textbook into Markdown you can read, search and annotate: one file per chapter, formulas as LaTeX and not as pictures, and the contents, index, footnotes and references as links. Every printed page is marked, and the mark opens that page of the PDF, so you can check the text against the book.

It is made for physics and math textbooks. The books are best read with [mdBun](https://github.com/colinkeenan/mdBun), a small Markdown viewer written alongside pdf2md: it typesets the math, sets the text in a type like the book's, and lets you correct an equation or add a note by clicking. The [manual](MANUAL.md) has the details of everything below.

**A page of a PDF on a phone** (left), and **the same page converted, in mdBun** (right):

<p>
<img src="screenshots/pdf-phone.png" width="48%" alt="A page of lecture notes as a PDF, at a phone's width: the whole page, its text very small">
<img src="screenshots/mdbun-phone.png" width="48%" alt="The start of the same page converted, in mdBun on a phone: the text large, the formulas typeset">
</p>

What pdf2md wrote for the start of it (the paragraph is cut short at both ends here):

````markdown
**2.1.1 Inner Products**

… which is a set $`\{| \alpha_{j} \rangle \}`$ of vectors that are linearly independent, …

<a id="eq-2.1"></a>

```math
| \beta \rangle = \sum_{i} c_{i} | \alpha_{i} \rangle . \qquad \text{(2.1)}
```
````

## Try it

Two converted courses of MIT OpenCourseWare are in [`samples`](samples): *8.321 Quantum Theory I*, with its lecture notes, problem sets and exams, and *8.323 Relativistic Quantum Field Theory I*, with the transcripts of its lectures and lecture notes that Claude wrote from the recordings. Clone this repository and open one with mdBun, `md pdf2md/samples/mit-quantum-theory-1`. GitHub shows them less well. [`samples/README.md`](samples/README.md) has their sources and licence.

## What you get

* **A file per chapter**, and `book.md` with the whole book in one file, for searching.
* **Math as LaTeX**, in sentences and as displayed equations with their numbers, written the way GitHub shows it or [the standard way](MANUAL.md#math-github-or-standard).
* **Links**: contents entries go to their chapters and sections, index page numbers to the word on that page, footnote markers to their notes and back, and "Section 3.5", "Figure 1.1" or "(3.422)" to what they name.
* **Page markers** where each printed page starts. Click one to open that page of the PDF.
* **Pictures and tables**: pictures cut from the PDF, with their captions, drawings as SVG that stays sharp when enlarged; tables as tables, each with a picture of the printed table under it to check against.
* **Your corrections and notes are kept** when you convert the book again.

It also converts an EPUB, an article in two columns, and a course's web pages and PDFs as one book, and can put a publisher's errata into the book as notes: see [the manual](MANUAL.md#what-you-get).

## Three kinds of PDF, easiest first

pdf2md looks at the PDF and picks the way to read it. What you need to install depends on the kind.

| The PDF | How it is read | Needs |
|---|---|---|
| Holds text and math as text (made with TeX) | From the positions and fonts of the characters | poppler |
| Holds text, but math as small pictures (made from an ebook) | Text as above; each equation picture by a math-recognition model | poppler, texify, Tesseract |
| Holds only pictures of pages (a scan) | Every page by a page-reading model | poppler, marker, Tesseract |

A book made with TeX is the easy one: nothing but poppler, and 550 pages take about ten seconds. For the other two, the models run on your own computer and nothing is sent anywhere. Their readings are kept, so the first conversion of such a book is slow (minutes to half an hour with a recent graphics card) and later ones take seconds.

## Use

**The app.** Start pdf2md from your app launcher. The window lists the PDFs in the chosen folder: check the ones you want and press Convert. Each book is written to a folder of its name beside its PDF. Enter `md` as the Reader, and "Open" beside a converted book shows it in mdBun.

**The command line.**

```sh
cargo run -p pdf2md-core --bin pdf2md-cli -- book.pdf out/
```

Converting a book again replaces it and keeps your corrections and notes. The manual has the rest: [the app's options](MANUAL.md#the-app), [page ranges and the form of the math](MANUAL.md#the-command-line), [an eBook](MANUAL.md#an-ebook), and [a course as a book](MANUAL.md#a-course-as-a-book), with a downloader for MIT OpenCourseWare.

## Correcting a book

No conversion is perfect, and a textbook is something you write in. In mdBun, click an equation to correct its LaTeX, select words to fix them, or add a note of your own after any paragraph. pdf2md keeps all of it when it converts the book again, with who made each change and what stood there before.

For a book read by a model, each displayed equation is read more than once. Where the readings differ, the equation is listed in `check-equations.md` in the book's folder, for you to compare with the book. [More in the manual](MANUAL.md#correcting-and-annotating-a-book).

## Install

pdf2md runs on Linux.

**On Arch Linux and its relatives** there is a package, which brings in everything but the models: [`pdf2md-git`](https://aur.archlinux.org/packages/pdf2md-git) from the AUR, or `makepkg -si` in the `arch` folder. It installs the app, and the command-line tool as `pdf2md-cli`.

**Elsewhere**, **poppler** is always needed: Debian/Ubuntu/Fedora `poppler-utils`.

**The app** needs Rust (from your distribution's packages or <https://rustup.rs>), Qt 6 and KDE Frameworks 6:

* Arch: `sudo pacman -S rust qt6-base qt6-declarative kirigami`
* Fedora: `sudo dnf install qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qtdeclarative kf6-kirigami-devel kf6-kirigami qt6-qtbase-private-devel`
* Debian/Ubuntu: `sudo apt install qt6-base-dev qt6-declarative-dev qml6-module-qtquick-controls qml6-module-qtquick-dialogs qml6-module-org-kde-kirigami qml6-module-qt-labs-folderlistmodel` (a release that ships KF6)

Clone this repository, and in it:

```sh
cargo build --release -p pdf2md-app
install -Dm755 target/release/pdf2md-app ~/.local/bin/pdf2md-app
install -Dm644 app/pdf2md-app.desktop ~/.local/share/applications/pdf2md-app.desktop
install -Dm644 app/pdf2md.svg ~/.local/share/icons/hicolor/scalable/apps/pdf2md.svg
```

That builds the app and puts it in your app launcher as "pdf2md"; it needs `~/.local/bin` on your PATH. After a `git pull`, run the first two lines again. `cargo run --release -p pdf2md-app` runs it from the repository without installing. The command-line tool needs only Rust and poppler.

**The models**, for books whose math is pictures and for scans, are installed separately: texify (about 7 GB), marker (about 9 GB), and Tesseract. [The manual has the commands](MANUAL.md#install). Read marker's licence before you use it: its model weights are free for personal use and research only ([`licenses/marker`](licenses/marker)).

## Limitations

* **Recognized math is good, not perfect.** A misread formula does not always look broken. Check equations you rely on against the book; the page markers make that one click.
* **Each new book brings cases not seen before.** pdf2md has been worked through eleven books, an article and five lecture courses, and its rules are tuned on those.
* **TeX-made PDFs need known math fonts**: Computer Modern, AMS, or fonts named "Math", "Symbol" or "STIX".
* **GitHub shows a converted book less well** than mdBun does: its math is thinner, and page markers do not open the PDF at their page.

[The manual lists the rest](MANUAL.md#limitations), and [`docs/how-it-works.md`](docs/how-it-works.md) says how each kind of PDF is read.

## History

Colin Keenan began pdf2md in November 2026. He had gone back to studying physics and found that the ebooks of his textbooks showed their equations as small, low-resolution pictures, no easier to read at any zoom. He wanted the books as text whose formulas are typeset, and which he could correct and write notes in. [mdBun](https://github.com/colinkeenan/mdBun), which he had started as a plain Markdown reader, became the reader for them.

pdf2md has been written by Claude in [Claude Code](https://claude.com/claude-code) (Opus 5.5, then Fable 5.2), working from his requests and from his reading of the converted books. Each commit says which model wrote it.

## Licence

pdf2md is free software under the GNU General Public License, version 3 or later, and comes without any warranty; see [`LICENSE`](LICENSE). Copyright (C) 2026 Colin Keenan.

The programs it runs have licences of their own: poppler (GPL), [texify](https://github.com/VikParuchuri/texify) (code GPL 3, model weights CC BY-SA 4.0), [Tesseract](https://github.com/tesseract-ocr/tesseract) (Apache 2.0) and [marker](https://github.com/datalab-to/marker) (code GPL 3, model weights under a licence that limits who may use them: see [`licenses/marker`](licenses/marker)). None of them is contained in pdf2md; you install them yourself.

The samples in `samples/` and the two pictures above are of courses of MIT OpenCourseWare and are under its licence, CC BY-NC-SA 4.0, not pdf2md's: see [`samples/README.md`](samples/README.md) and [`screenshots/README.md`](screenshots/README.md).

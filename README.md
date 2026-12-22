# pdf2md — PDF textbook to Markdown

pdf2md turns a PDF textbook into Markdown you can read, search and annotate: one file per chapter, plus `book.md` with the whole book in one file. Formulas become LaTeX, not pictures. The contents, the index, footnotes and references become links. Every printed page is marked, and the mark opens that page of the PDF, so you can check the text against the book.

It is made for physics and math textbooks and has been used on four: two TeX-made PDFs, a PDF made from an ebook, and a scan. Two converted samples are in the repository, both courses of MIT OpenCourseWare: *8.321 Quantum Theory I*, with its lecture notes, problem sets and exams, in [`samples/mit-quantum-theory-1`](samples/mit-quantum-theory-1), and *8.323 Relativistic Quantum Field Theory I*, with the transcripts of its lectures and lecture notes written from the recordings by Claude, in [`samples/mit-relativistic-quantum-field-theory-1`](samples/mit-relativistic-quantum-field-theory-1) ([their sources and licence](samples/README.md)). To see one as intended, clone the repository and open its folder with mdBun; GitHub shows it less well (see [below](#math-github-or-standard)).

The books are best read with [mdBun](https://github.com/colinkeenan/mdBun), a small Markdown viewer written alongside pdf2md. It typesets the math, sets the text in a type like the book's (pdf2md tells it which), flashes the target of a link, and lets you correct an equation or add a note by clicking.

## What you get

* **Chapter files** named by chapter number (`03-theory-of-angular-momentum.md`), with `00-front-matter.md` and the table of contents before them (where prefaces are printed after the contents: `00a-title-pages.md`, `00b-contents.md`, `00c-additional-front-matter.md`), and `book.md` holding everything.
* **Page markers** at a faint bar where each printed page starts: <sup>[p. 32]</sup> under the bar at the left for the page that begins, <sup>[p. 31]</sup> above it at the right for the page that ends. Search for "p. 32" to find a page; click a marker to open that page of the PDF. The line above a bar runs to the right margin as on the printed page, also where the sentence goes on behind the pictures of the next page (in mdBun; elsewhere the pictures stand between two paragraphs).
* **Previous and next** file are linked at the top and at the bottom of every file.
* **Links**: contents entries go to their chapters and sections, index page numbers go to the word on that page, footnote markers go to their notes and back, and "Section 3.5", "Figure 1.1" or "(3.422)" go to what they name. Where the book ends with a bibliography by author and year, a citation like "Fetter and Walecka (2003)" goes to its entry. The words an index entry points to are marked as its target; mdBun shows them in blue, though they are not links themselves. A heading the book sets within its text has an anchor made of its words, so a note of yours can link to it, `[Theorem 2](01-fundamental-concepts.md#theorem-2)`: a theorem, lemma or definition (a block set apart in italics, bold or another typeface, under a name set differently again); a few words in bold or italics, or before a colon, a dash or an arrow, over a paragraph or at its head, that make sense only as its heading (`#example-1`, `#case-2`, `#note`); and an exercise's number in bold (`#iv-3-2`). A proof is named after what it proves (`#theorem-2-proof`). Where the book itself says "see Lemma 3" or "exercise IV.3.2", that is a link.
* **Errata**, if you ask for them: put the publisher's or author's list of errata into the book's folder as a PDF with "errata" in its name, and convert with "Put errata into the books" checked (`--errata` on the command line). Each entry of the list — "Page 200. Equation (3.297) is missing …" — becomes a note at the equation, figure, table, problem or section it names, else at the head of its page; what it names is a link, and the note links to the list's own page. pdf2md does not change the book's text for it: the note says what to change, and you change it in mdBun if you like. The notes are yours like any note: an entry comes once, and a note you delete stays away. An entry whose place is not found stands at the front of the book.
* **Math** as LaTeX, in sentences and as displayed equations with their numbers.
* **Pictures** cut from the PDF into `images/`, with captions numbered through the book. What stands right over a figure's caption is the figure, lettering and all. "Figure 1.7" or "Table 3.1" in the text links to its caption. A long caption of the book's own is set single-spaced.
* **Tables** as tables, each with a picture of the printed table under it to check against. Text set in a drawn frame is a one-cell table. Where the book sets a table's title or its note as part of the table, they are cells across the top and the foot of it. A table that runs over a page turn is one table. A table's title stands above the table where the book sets it there, below it where the book sets it below.
* **Bulleted lists** as lists: each item with the equations and the paragraphs the book sets in under its bullet.
* **Footnotes** at the foot of their page, set apart from the text as the book sets them apart: in smaller type where the book's notes are smaller, under a short rule where the book draws one. A publisher's line printed at the foot of each chapter's first page stands there too, without a number. End notes at the end of the chapter that cites them. Numbered references ("[12]", "[6, 7]", "[11–14]") link to their works, listed at the end of each chapter that cites them; a list the book divides by chapter gives each chapter its own.

An **article** is recognised by itself: it has no chapters, and its sections carry numbers ("IV. The Method"). Two columns are written as one; each numbered section is a file named by its number (`04-the-method.md`), with the title, authors and abstract in `00-front-matter.md` and the list of references in a file of its own at the end. Citations like [9] link to their entry in that list, and "Section IV" to that section. Quotations set apart are block quotations.

## Three kinds of PDF

pdf2md looks at the PDF and picks the way to read it. What you need to install depends on the kind.

| The PDF | How it is read | Needs |
|---|---|---|
| Holds text and math as text (made with TeX) | From the positions and fonts of the characters | poppler |
| Holds text, but math as small pictures (made from an ebook) | Text as above; each equation picture by a math-recognition model | poppler, texify, Tesseract |
| Holds only pictures of pages (a scan) | Every page by a page-reading model | poppler, marker, Tesseract; texify for the list of equations to check |

The models run on your own computer; nothing is sent anywhere. Their readings are cached, so the first conversion of an ebook-made or scanned book is slow (minutes to half an hour with a recent graphics card) and later ones take seconds. After an update of pdf2md, the first conversion of such a book can take a few minutes again: readings kept from before are checked by the new rules once.

## Install

**poppler** is always needed: Arch `poppler`, Debian/Ubuntu/Fedora `poppler-utils`.

**The app** needs Rust, Qt 6 and KDE Frameworks 6. Rust can come from your distribution's packages (Arch: `sudo pacman -S rust`) or from <https://rustup.rs>.

* Arch: `sudo pacman -S qt6-base qt6-declarative kirigami`
* Fedora: `sudo dnf install qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qtdeclarative kf6-kirigami-devel kf6-kirigami qt6-qtbase-private-devel`
* Debian/Ubuntu: `sudo apt install qt6-base-dev qt6-declarative-dev qml6-module-qtquick-controls qml6-module-qtquick-dialogs qml6-module-org-kde-kirigami qml6-module-qt-labs-folderlistmodel` (a release that ships KF6)

There are two ways to start the app. Both are run in the cloned repository.

*Run it from the repository*, with nothing installed:

```sh
cargo run --release -p pdf2md-app
```

This builds the app into the repository's `target/release/` folder if the source has changed, then starts it. It always runs the current source, but only from a terminal. Without `--release`, cargo makes a slower debug build in `target/debug/` instead.

*Install it*, so that it appears as "pdf2md" in your app launcher and `pdf2md-app` works in any terminal:

```sh
cargo build --release -p pdf2md-app
install -Dm755 target/release/pdf2md-app ~/.local/bin/pdf2md-app
install -Dm644 app/pdf2md-app.desktop ~/.local/share/applications/pdf2md-app.desktop
install -Dm644 app/pdf2md.svg ~/.local/share/icons/hicolor/scalable/apps/pdf2md.svg
```

The first line builds the app; the others copy the program, its launcher entry and its icon into your home folder. The installed program is a copy: after you update the source (`git pull`), run the first two lines again, or the launcher keeps starting the old version.

The launcher and the terminal find the installed program only if `~/.local/bin` is on your PATH. Not every distribution puts it there: check with `echo $PATH`. If it is missing, add it and log in again:

* bash or zsh: add `export PATH="$HOME/.local/bin:$PATH"` to `~/.profile` (zsh: `~/.zprofile`). Putting the line in `~/.bashrc` or `~/.zshrc` works too, but usually only for terminals: the app launcher does not read those files.
* fish: `fish_add_path ~/.local/bin`

Building needs `qmake6` on your PATH (or set `QMAKE=/usr/lib/qt6/bin/qmake`). The command-line tool needs only Rust and poppler.

**texify**, for equations that are pictures (about 7 GB with PyTorch):

```sh
mkdir -p ~/.local/share/pdf2md/ocr && cd ~/.local/share/pdf2md/ocr
uv venv --python 3.12 .venv
uv pip install --python .venv/bin/python torch torchvision --index-url https://download.pytorch.org/whl/cu128
uv pip install --python .venv/bin/python texify "transformers==4.45.2"
```

texify 0.2.1 does not work with newer transformers. Without texify, equation pictures stay pictures.

**marker**, for scanned books (about 6 GB, plus 3 GB of models downloaded at the first book):

```sh
mkdir -p ~/.local/share/pdf2md/scan && cd ~/.local/share/pdf2md/scan
uv venv --python 3.12 .venv
uv pip install --python .venv/bin/python "marker-pdf==1.10.2"
```

Read marker's licence before you use it: its model weights are free for personal use and research only, with limits for larger organizations. The texts and a summary are in [`licenses/marker`](licenses/marker).

**PaddleOCR-VL**, a third reader that confirms doubtful equations (about 6 GB with PyTorch, plus 2 GB of model downloaded at its first use):

```sh
mkdir -p ~/.local/share/pdf2md/confirm && cd ~/.local/share/pdf2md/confirm
uv venv --python 3.12 .venv
uv pip install --python .venv/bin/python "transformers[torch,vision]==5.25.0" pillow accelerate
```

Where two readings of an equation picture differ, the equation is listed in `check-equations.md` for you to compare with the book. With this reader installed, each such equation is shown to it as well. Where it reads the formula that is written, the equation leaves the list. Where it reads another formula and an earlier reading of the same picture had read that one too, the earlier reading is written instead, and the equation leaves the list as well; the rest stays listed. On a scanned book of 5,300 equations it took 1,821 of 2,490 doubtful equations off the list by confirming them; about one in fifty of those was a reading that a person comparing with the book had changed. Of the readings it replaces, about two in three are the ones a person had corrected to, and some are changes for the worse: look at `check-equations.md` all the same. In a PDF that holds text, the displayed equations whose second reading differs from what the rules built are shown to it too: on ten such books it took 432 of 657 listed equations that were right off the list, and wrote 67 of 295 that were wrong as a person had corrected them. Its model is under the Apache licence. Set `PDF2MD_CONFIRM_PYTHON=` (empty) to convert without it.

**Tesseract** reads program code, table cells and words that the models miss: Arch `tesseract tesseract-data-eng`. Where marker is installed, its recognizer reads the program code instead, which it does far better.

## Use

### The app

Start pdf2md from your app launcher, or with `cargo run --release -p pdf2md-app` in the repository (see [Install](#install)). The window lists everything in the chosen folder that can be converted: PDFs, and folders of a course's saved web pages and PDFs. Check the ones you want and press Convert; they are converted one after the other. Each book is written to a folder of its name beside its PDF.

* **A different folder, different math.** Check one of the two boxes under the list, and each checked book gets its own output folder or math form to set.

* **Converting again.** If a book's folder exists, the app asks whether to replace it or keep both. Replace moves the old files to the Trash and keeps your corrections and notes (see below). A file that comes out the same as before keeps its date, so a sync of the folder (to a phone, to a drive on the web) takes only what changed.
* **Reader** is the command of your Markdown viewer, for example `md` for mdBun. "Open" beside a converted book starts it with the book's folder. It is the same for all books. Write `{file}` in the command to pass `book.md` instead, as in `okular {file}`.
* **Math** chooses how formulas are written (next section).
* **Progress.** A bar shows how far the conversion is; a long conversion also lists its steps. The first time estimates are deliberately high.

### The command line

```sh
cargo run -p pdf2md-core --bin pdf2md-cli -- book.pdf out/
cargo run -p pdf2md-core --bin pdf2md-cli -- book.pdf out/ 10 12            # only PDF pages 10 to 12
cargo run -p pdf2md-core --bin pdf2md-cli -- --math standard book.pdf out/  # formulas as $…$ and $$…$$
```

Converting into a folder that already holds the book replaces it in place and keeps your corrections and notes.

### An eBook

An EPUB is converted too, from the app's list or with `pdf2md-cli book.epub <output-folder>`; it needs `unzip`. An eBook says what its headings, lists, links and footnotes are, so nothing is guessed from places on a page. Its math is kept exactly where the eBook holds it as MathML or carries the LaTeX it was made from; an equation the eBook holds only as a picture stays a picture. The book has a file for each chapter of the eBook's contents and no page markers, unless the eBook marks the printed pages. An eBook beside a PDF of the same name gets a folder of its own, `<name> (eBook)`.

### A course as a book

A folder of a course's material becomes one book, a file for each PDF:

```sh
cargo run -p pdf2md-core --bin pdf2md-cli -- --course "My Course Downloads" "My Course"
```

For a course of MIT OpenCourseWare, `tools/ocw-download.py <address of the course> "My Course Downloads"` fetches such a folder. The folder holds pages of the course's site saved as HTML (`syllabus.html`, `lecture-notes.html`, `assignments.html` …) and, for each page that lists PDFs, a subfolder with those PDFs (`Lecture Notes/`, `Assignments/` …) under the names the page's links have. A page without PDFs is a file of the book. `topics-covered.html`, if there is one, holds the course's outline as a list: it is the frame of the contents, and the lecture notes are listed under the topic they belong to (by the words of their topics). Each PDF's page markers open that PDF; `book.md` holds the whole course for searching. Command line only for now.

What is said in a course's videos can be part of the book: a caption file (`.webvtt`) in the page's folder, named after the video's page, is written as paragraphs, each headed by its time, which opens the video there. `tools/ocw-download.py` takes the caption files from the course's download package.

A page of your own can be part of the book too, such as notes written for a lecture that has only a video. Put it into the book's folder as a Markdown file whose first line is `<!-- pdf2md:added -->`, named with the number of the file it follows and a letter (`07a-lecture-4-notes.md` after file `07-…`). pdf2md never writes that file. It lists the page in the contents under the file it follows, links the neighbouring files to it, and takes it into `book.md`.

Not every PDF of a course is typeset text. Scanned handwriting is written as the pictures of its pages, with what the page reader made of each folded under it (good for searching, not to be trusted for the formulas). A transcription of your own replaces them: give it the name of the file pdf2md wrote for that PDF and the first line `<!-- pdf2md:added -->`, and pdf2md no longer reads that PDF and never writes over the file. Pages that are pictures of print are read by the page reader (see [scanned books](#three-kinds-of-pdf)), and each page's picture is folded under the text to check it by.

### Math: GitHub or standard

Markdown has no single way to write math, so you choose one. A book is rewritten in the chosen form when you convert it again.

| | Formula in a sentence | Displayed equation | Equation number | Shown by |
|---|---|---|---|---|
| **github** (the default) | ``$`…`$`` | ```` ```math ```` block | text after the equation | GitHub, GitLab, mdBun |
| **standard** | `$…$` | `$$…$$` | `\tag{…}` | mdBun and most other Markdown programs |

The github form exists because GitHub reads what stands between `$` signs as Markdown before it reads it as math, which garbled about one formula in five of the sample book, and because GitHub breaks an equation that has a `\tag` into a column of single symbols.

In the app, typing a reader that is known to understand only the standard form (VS Code, Obsidian, Typora, MarkText, Zettlr, ghostwriter, Joplin, Logseq, pandoc) switches "Math" to standard; you can switch it back. That list comes from those programs' documentation, not from trying each one. On the command line the form is github unless you pass `--math standard`.

**GitHub will not look as good as mdBun.** mdBun typesets formulas itself and brings its own fonts. GitHub leaves the drawing to your browser, which needs a math font of its own: without one, brackets, roots and sums stay the size of a letter. Chrome on Linux looks for "Latin Modern Math" (Arch `otf-latinmodern-math`), and even with it the math looks thinner than in mdBun. Phones mostly have no such font. The page markers do not jump to their page on GitHub either: its PDF viewer opens `book.pdf` at the front and loads a few pages at a time. Read locally, they open the PDF at the page.

## Correcting and annotating a book

No conversion is perfect, and a textbook is something you write in. What you change in the Markdown is kept when you convert the book again, as long as pdf2md can tell it is yours:

* **Equations**: in mdBun, click the equation. By hand: one read from a picture or a scan (it has `<!-- pdf2md:eq … -->` above or behind it), just edit the LaTeX. One built from the PDF's text needs to keep what was converted, or the change is lost: for a displayed equation in a line `<!-- pdf2md:fix LATEX AS CONVERTED -->` above the block, an empty line between; for a formula in a sentence as a fix (below). mdBun writes both.
* **Table cells**: edit the cell where it stands, between the empty lines inside its `<td>`. The title across the top of a table and the note across its foot are not cells: correct words there as you would in the text, with a fix (next point; in mdBun, "Fix text").
* **A whole table** (rows or columns to add or take away): in mdBun, select words in it and press "Table". By hand: change the table and put mdBun's mark on the line right under its `</table>`, `<!-- mdBun:corrected by="you" -->` (or `mdBun:improved`). The table is then kept as it stands, whatever the reading makes of it; take the mark away to give it back to the reading.
* **Program code read from a picture** (it has `<!-- pdf2md:code … -->` above it): edit the text between its fences.
* **The picture under a table**: once the table is right, fold the picture away for good by deleting the word `open` in its `<details open>`, or delete the fold.
* **Wrong words in the text**: wrap the fix so it can be redone, `<span class="fix" data-was="as converted">as in the book</span>`. Where the converted text holds a formula, write its `$` as `&#36;` and its backtick as `&#96;` inside `data-was`, so that a Markdown reader does not take it for a formula there.
* **Changes that improve the book**: a fix or a corrected equation usually makes the text match the book. Where you change what the book says, because it is wrong, mdBun asks and shows the change in purple. That is kept as well: `data-to="improve"` in the fix's tag, and `<!-- mdBun:improved … -->` behind the equation (right behind a formula in a sentence, on the next line under a displayed one).
* **Whose change it is, and what it was**: mdBun writes the name of who made a change with it, and for an equation what the equation was before, so the change can be undone there: `data-by="Ann"` in the tag of a fix or of a note, and `<!-- mdBun:corrected by="Ann" was="…" -->` behind a changed equation (`mdBun:improved` where the change improves the book). All of it is kept as it stands.
* **Your own notes**: a collapsible note or an alert box, placed after the paragraph or equation it belongs to.

  ```markdown
  <details class="mine">
  <summary>✎ My note: why the sign flips</summary>

  Your explanation, with math like $`[A,B]=-[B,A]`$.

  </details>

  > [!WARNING]
  > I think the factor should be $`\frac12`$.
  ```

  A marker inside a sentence can point to a note: `<sup>[✎](#mine-3)</sup>`, with `id="mine-3"` on the note.

Any other edit to the text is lost at the next conversion. A note whose place can no longer be found goes to the end of its chapter; it is never dropped. A note you delete, or a fix you undo, in a chapter's file or in `book.md` stays gone: it is not brought back from the other of the two. Corrections are stored in the book's folder, in `.pdf2md-corrections/` (it goes along when the folder is copied or replaced), and a copy of your notes in `~/.local/share/pdf2md/notes/`. A table read differently by a later conversion takes the corrected cells of its earlier reading along, and the conversion says so: look at them.

**Equations to check.** For ebook-made and scanned books, each displayed equation is read twice, and for ebook-made books a third time by the page reader's recognizer where that is installed (see [scanned books](#three-kinds-of-pdf)); its reading is the one written where the two recognizers differ in more than bold letters. Where no two readings agree (the two recognizers', or one recognizer's two), the equation is listed in `check-equations.md` in the book's folder, biggest differences first. An entry marked **bold?** is one where the two readings set different letters bold. A last group lists equations whose pictures have bold letters while the reading has none. In a scanned book, where the two readings differ in a single symbol, the page reader's recognizer reads the equation's picture twice more and the symbol that three readings agree on is written. An equation you correct drops off the list.

For a PDF that holds its math as text (a TeX book), the page reader's recognizer reads the place of each displayed equation a second time, where it is installed. The PDF's own letters are the check: where the recognizer reads the same letters and signs put together otherwise (an exponent the rules left on the line, a small fraction taken apart), and reads them so twice, its reading is written. Where the two differ in more, the equation stays as built and is listed in `check-equations.md` with the recognizer's reading under it. This makes the first conversion of such a book slower (about a quarter of an hour for 4,000 equations); `PDF2MD_SECOND=0` turns it off.

## Limitations

* **Recognized math is good, not perfect.** A misread formula does not always look broken. Check equations you rely on against the book; the page markers make that one click.
* **Bold letters in recognized math are unsure.** The recognizer mixes up bold and ordinary letters, which matters where a bold letter is a vector. Where the page reader of scanned books is installed, pdf2md measures the strokes of each letter in the equation's picture and sets the letter bold or not as the picture has it; a letter it cannot find in the picture for sure stays as the recognizer read it, so some bold letters are still wrong, mostly in long equations with crowded indices.
* **Articles have been tried on one paper** (two columns, made with TeX). Another journal's layout may need rules of its own.
* **Each new book brings cases not seen before.** pdf2md has been worked through eleven books, an article and five lecture courses. The rules that tell a heading from a line of text, or a formula from prose, are tuned on those.
* **TeX-made PDFs need known math fonts**: Computer Modern, AMS, or fonts named "Math", "Symbol" or "STIX". Other fonts must be added in the source.
* **Pictures are images**, so the labels inside them cannot be searched. A picture made of only one or two strokes is not found.
* **A few formulas of a scan show an error** in place of the formula: ones the recognizer could not finish (5 of Zettili's 23,197). What it writes is otherwise mended so that it can be shown, which does not make it right.
* **Scanned books lose some footnote markers.** A footnote whose marker was not found still stands at the foot of its page and says so. In three scans that was 3 of 119, 0 of 13 and 25 of 156 (the last has many marks set behind formulas).
* **A scanned book's table of contents** is read from poor text, so an entry can keep a misread character. Where it cannot be read at all, the contents are made of the book's own chapter and section headings instead, each on the page of the contents it is printed on. A scan's index is a list in the book's columns, its page numbers linked; where the scan has no text of its own, a line of it can keep a misread word.
* **A shaded box** of the book (an example or exercise set apart) is on a grey panel, as in the book, in any reader that shows HTML. GitHub does not show the panel: there the box is ordinary text, and only its bold heading tells where it begins. A box the book marks with a grey bar down its left side instead (Zangwill's Applications) has that bar and no grey.

## How it works

[`docs/how-it-works.md`](docs/how-it-works.md) has the detail: the layout of the source, what exactly is written, how each kind of PDF is read, and the measurements from the test books. To see what pdf2md makes of a page, `pdf2md-cli --dump book.pdf 10 12` prints every line of PDF pages 10 to 12 with its position, font and scripts.

## Licence

pdf2md is free software under the GNU General Public License, version 3 or later, and comes without any warranty; see [`LICENSE`](LICENSE). Copyright (C) 2026 Colin Keenan.

The programs it runs have licences of their own: poppler (GPL), [texify](https://github.com/VikParuchuri/texify) (code GPL 3, model weights CC BY-SA 4.0), [Tesseract](https://github.com/tesseract-ocr/tesseract) (Apache 2.0) and [marker](https://github.com/datalab-to/marker) (code GPL 3, model weights under a licence that limits who may use them: see [`licenses/marker`](licenses/marker)). None of them is contained in pdf2md; you install them yourself.

The samples in `samples/` are courses of MIT OpenCourseWare and are under its licence, CC BY-NC-SA 4.0, not pdf2md's: see [`samples/README.md`](samples/README.md).

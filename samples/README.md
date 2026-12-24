# Samples

Two courses of MIT OpenCourseWare as pdf2md writes them, each made from the course's pages and PDFs with `tools/ocw-download.py` and `pdf2md-cli --course` (see [A course as a book](../MANUAL.md#a-course-as-a-book)).

To read one as intended, clone this repository and open its folder with [mdBun](https://github.com/colinkeenan/mdBun), for instance `md pdf2md/samples/mit-quantum-theory-1`. GitHub shows them less well; there, start at a folder's `00-contents.md`.

## Quantum Theory I

[`mit-quantum-theory-1`](mit-quantum-theory-1) is [8.321 Quantum Theory I, Fall 2017](https://ocw.mit.edu/courses/8-321-quantum-theory-i-fall-2017/), taught by Prof. Senthil Todadri, with lecture notes prepared by Andrew Turner, the course's teaching assistant: 24 lectures and 4 recitations in notes, 12 problem sets and 4 exams.

What was changed:

* The 44 PDFs in `pdf/` are MIT's, unchanged.
* The Markdown files are those PDFs and the course's pages as converted by pdf2md, which changes their form and tries not to change what they say. A conversion makes mistakes; every page marker opens the PDF at that page to check against.
* 41 places were then changed by hand. Each is marked in its file with who changed it ("Claude", an AI model, at the request of pdf2md's author) and what stood there before. 21 are equations the conversion had got wrong, corrected to match the PDF. 20 are places (15 equations, 5 pieces of text) where the notes themselves seemed to have a slip; mdBun shows those in purple, with what the PDF has under the pointer.

## Relativistic Quantum Field Theory I

[`mit-relativistic-quantum-field-theory-1`](mit-relativistic-quantum-field-theory-1) is [8.323 Relativistic Quantum Field Theory I, Spring 2023](https://ocw.mit.edu/courses/8-323-relativistic-quantum-field-theory-i-spring-2023/), taught by Prof. Hong Liu. The course has recordings of its 26 lectures and no lecture notes; its 9 recitations and 12 problem sets with solutions are PDFs.

What was changed, and what was added:

* The 33 PDFs in `pdf/` are MIT's, unchanged, and the Markdown made of them is pdf2md's conversion, as above. 33 places in it were changed by hand, marked as above: 17 to match the PDF (13 equations, 4 pieces of text) and 16 where the original seemed to have a slip (6 equations, 10 pieces of text).
* **The transcript** of each lecture is MIT's own caption file of the recording, written as paragraphs. Each is headed by its time, which opens the video there.
* **The 26 "Lecture N Notes" are not MIT's.** They were written by Claude, an AI model, at the request of pdf2md's author: the equations read from the blackboard in the recording, the text between them rewritten from the transcript, with notes where something was added or differs from the board. Each says so at its top. The figures `images/notes-lec….svg` were redrawn by Claude from the blackboard (each file holds the TikZ it was made from), and the piece of the recording's picture each was redrawn from, `images/notes-lec….png`, is folded under it to compare. Nobody who teaches the subject has checked these notes: they will have mistakes that the lectures do not, and the recording, a click away at every time mark, is what to trust.

## Licence

MIT OpenCourseWare publishes both courses under the [Creative Commons Attribution-NonCommercial-ShareAlike 4.0 licence](https://creativecommons.org/licenses/by-nc-sa/4.0/) (CC BY-NC-SA 4.0). Everything in these two folders is under that licence too, the conversions and the added lecture notes included, and not under pdf2md's: you may copy and change it, with credit to MIT OpenCourseWare and the courses' authors, not for commercial use, and under the same licence.

MIT, the courses' teachers and the authors of their notes have not looked at these conversions or at the added notes, and do not endorse them or pdf2md.

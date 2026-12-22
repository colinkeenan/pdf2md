# Sample

[`mit-quantum-theory-1`](mit-quantum-theory-1) is a course of MIT OpenCourseWare as pdf2md writes it: [8.321 Quantum Theory I, Fall 2017](https://ocw.mit.edu/courses/8-321-quantum-theory-i-fall-2017/), taught by Prof. Senthil Todadri, with lecture notes prepared by Andrew Turner, the course's teaching assistant. It was made from the course's pages and its 44 PDFs with `tools/ocw-download.py` and `pdf2md-cli --course` (see [A course as a book](../README.md#a-course-as-a-book)).

To read it as intended, clone this repository and open the folder with [mdBun](https://github.com/colinkeenan/mdBun): `md pdf2md/samples/mit-quantum-theory-1`. GitHub shows it less well; there, start at [`00-contents.md`](mit-quantum-theory-1/00-contents.md).

## Licence

MIT OpenCourseWare publishes the course under the [Creative Commons Attribution-NonCommercial-ShareAlike 4.0 licence](https://creativecommons.org/licenses/by-nc-sa/4.0/) (CC BY-NC-SA 4.0). The sample is under that licence too, not under pdf2md's: you may copy and change it, with credit to MIT OpenCourseWare and the course's authors, not for commercial use, and under the same licence.

What was changed:

* The PDFs in `pdf/` are MIT's, unchanged.
* The Markdown files are those PDFs and the course's pages as converted by pdf2md, which changes their form and tries not to change what they say. A conversion makes mistakes; every page marker opens the PDF at that page to check against.
* 41 places were then changed by hand. Each is marked in its file with who changed it ("Claude", an AI model, at the request of pdf2md's author) and what stood there before. 21 are equations the conversion had got wrong, corrected to match the PDF. 20 are places (15 equations, 5 pieces of text) where the notes themselves seemed to have a slip; mdBun shows those in purple, with what the PDF has under the pointer.

MIT, the course's teachers and the notes' author have not looked at this conversion, and do not endorse it or pdf2md.

#!/usr/bin/env python3
"""Which letters of an equation picture's reading are bold: by the picture.

The recognizers are unsure of bold: they set a figure bold beside a bold
letter, miss a bold nabla or Greek letter, give a whole index the weight
of its letter. The picture shows it: the strokes of a bold letter are
thicker than those of the same letter set ordinary.

`bold_by_strokes(img, tex)` lays the reading out roughly (each letter's
place and size, in ems), matches the letters to the picture's pieces of
ink, measures how thick each piece's strokes are, and writes the reading
anew where a letter's strokes say other than the reading: bold where
they are thick, not bold where they are thin, upright where a letter
that is not bold stands upright. It says nothing where it cannot be
sure: a letter without a piece of its own, a row whose letters and
pieces do not come out one to one, a piece between the two measures, a
neighbour whose piece may have been taken for the letter's.

The measures were counted on the pictures of one book (Sakurai's Modern
Quantum Mechanics, an eBook's pictures with capitals 12 pixels high):
pictures of another size are left alone.
"""

import re

import cv2
import numpy as np
from scipy.optimize import linear_sum_assignment

LW = dict(a=.5, b=.5, c=.44, d=.5, e=.44, f=.3, g=.5, h=.5, i=.28, j=.28, k=.44, l=.28, m=.72, n=.5, o=.5, p=.5, q=.5, r=.39, s=.39, t=.28, u=.5, v=.44, w=.67, x=.44, y=.44, z=.39,
          A=.61, B=.61, C=.67, D=.72, E=.61, F=.61, G=.72, H=.72, I=.33, J=.44, K=.67, L=.56, M=.83, N=.67, O=.72, P=.61, Q=.72, R=.61, S=.5, T=.56, U=.72, V=.61, W=.83, X=.61, Y=.56, Z=.56)
GREEK = set("alpha beta gamma delta epsilon varepsilon zeta eta theta vartheta iota kappa lambda mu nu xi pi varpi rho varrho sigma varsigma tau upsilon phi varphi chi psi omega Gamma Delta Theta Lambda Xi Pi Sigma Upsilon Phi Psi Omega".split())
LETTERLIKE = {"hbar": .5, "ell": .42, "partial": .53, "nabla": .72, "infty": 1.0, "imath": .28, "jmath": .28, "Re": .7, "Im": .7, "aleph": .6, "wp": .6, "emptyset": .5, "dagger": .44, "ddagger": .44, "prime": .28}
BIN = {"+": .78, "times": .78, "pm": .78, "mp": .78, "otimes": .78, "oplus": .78, "cup": .67, "cap": .67, "wedge": .67, "vee": .67, "star": .5, "ast": .5, "div": .78, "circ": .5, "bullet": .5}
REL = {"<": .78, ">": .78, "propto": .78, "in": .67, "notin": .67, "subset": .78, "supset": .78, "leq": .78, "le": .78, "geq": .78, "ge": .78, "ll": 1.0, "gg": 1.0, "perp": .78, "parallel": .5, "neq": .78, "ne": .78}
# (signs of thin strokes or small pieces: they take room, and no piece of the picture is looked for)
REL_THIN = {"=": .78, "equiv": .78, "approx": .78, "sim": .78, "simeq": .78, "cong": .78, "doteq": .78, "to": 1.0, "rightarrow": 1.0, "leftarrow": 1.0, "Rightarrow": 1.0, "Leftarrow": 1.0, "leftrightarrow": 1.0, "Leftrightarrow": 1.0,
            "longrightarrow": 1.6, "Longrightarrow": 1.6, "longleftarrow": 1.6, "mapsto": 1.0, "implies": 1.6, "iff": 1.6, "rightleftharpoons": 1.0, "uparrow": .5, "downarrow": .5, ":": .28}
BIN_THIN = {"-": .78, "cdot": .28, "setminus": .5}
PUNCT = {",": .28, ";": .28, ".": .28, "!": .33, "?": .44, "ldots": 1.17, "cdots": 1.17, "dots": 1.17, "vdots": .28, "ddots": 1.2, "colon": .28}
OPEN = {"(": .39, "[": .28, "{": .48, "lbrace": .48, "langle": .39, "lvert": .28, "lVert": .5, "lfloor": .44, "lceil": .44, "lbrack": .28}
CLOSE = {")": .39, "]": .28, "}": .48, "rbrace": .48, "rangle": .39, "rvert": .28, "rVert": .5, "rfloor": .44, "rceil": .44, "rbrack": .28}
BAR = {"|": .28, "vert": .28, "mid": .28, "Vert": .5, "/": .5, "backslash": .5}
BIGOP = {"int": .6, "oint": .6, "sum": 1.05, "prod": .95, "iint": 1.0, "bigoplus": 1.1, "bigotimes": 1.1, "bigcup": .85, "bigcap": .85}
FUNC = "sin cos tan cot sec csc sinh cosh tanh coth exp log ln lim det dim ker max min sup inf arg deg Pr gcd hom mod Tr tr".split()
ACCENT = "hat vec tilde bar dot ddot dddot widehat widetilde overline underline check breve acute grave mathring overrightarrow overleftarrow overleftrightarrow".split()
BOLDCMD = "mathbf boldsymbol pmb bm mathbit textbf".split()
FONTCMD = "mathrm mathit mathsf mathtt mathnormal mathcal mathscr mathfrak mathbb text textrm textit operatorname operatorname* mbox hbox textnormal".split()
SPACE = {",": .17, ";": .28, ":": .22, "!": -.17, " ": .33, "quad": 1.0, "qquad": 2.0, "enspace": .5, "enskip": .5, "thinspace": .17, "medspace": .22, "thickspace": .28, "negthinspace": -.17}
IGNORE = "left right big Big bigg Bigg bigl bigr Bigl Bigr biggl biggr Biggl Biggr bigm Bigm displaystyle textstyle scriptstyle scriptscriptstyle limits nolimits nonumber rm it bf cal middle allowbreak notag".split()

# How high a glyph's ink is (in ems of its size) and where its middle is over the baseline: by the letter's kind.
def shape(name, kind):
    if kind == "tall":
        return (1.0, -0.25)
    if kind == "big":
        return (1.4, -0.25)
    if kind in ("sign", "arrow"):
        return (0.5, -0.25)
    if len(name) == 1:
        if name in "acemnorsuvwxz":
            return (0.46, -0.23)
        if name in "gpqy":
            return (0.68, -0.12)
        if name in "fj":
            return (0.9, -0.23)
        if name == "i":
            return (0.46, -0.23)
        if name == "t":
            return (0.6, -0.3)
        return (0.68, -0.34)
    if name in ("alpha", "epsilon", "varepsilon", "iota", "kappa", "nu", "pi", "sigma", "tau", "upsilon", "omega", "varpi", "infty", "imath"):
        return (0.46, -0.23)
    if name in ("gamma", "eta", "mu", "rho", "chi", "varrho"):
        return (0.68, -0.12)
    if name in ("beta", "zeta", "xi", "phi", "psi", "varphi"):
        return (0.9, -0.23)
    return (0.68, -0.34)


ARROWS = set("to rightarrow leftarrow Rightarrow Leftarrow leftrightarrow Leftrightarrow mapsto rightleftharpoons".split())
TOK = re.compile(r"\\[a-zA-Z]+\*?|\\.|\S", re.S)


class Unsupported(Exception):
    pass


def tokens(src):
    return [(m.group(0), m.start(), m.end()) for m in TOK.finditer(src)]


class Parser:
    """A reading as boxes: each glyph with where it stands (in ems), from a rough layout."""

    def __init__(self, src, display=True):
        self.src, self.toks, self.i, self.display = src, tokens(src), 0, display
        self.glyphs = []  # dicts: x0 x1 y s kind name bold tok toggle text

    def peek(self):
        return self.toks[self.i][0] if self.i < len(self.toks) else None

    def group(self, st):
        """One argument: a group in braces, or a single token."""
        if self.peek() == "{":
            self.i += 1
            return self.seq(st, "}")
        return self.atom(st)

    def seq(self, st, close=None):
        """A run of atoms up to `close`; returns its width. st: x, y, s, bold, text, font"""
        x0 = st["x"]
        prev = None  # class of the last atom: for the room around signs
        while self.i < len(self.toks):
            t = self.peek()
            if t == close or (close == "\\right" and t == "\\right"):
                self.i += 1
                break
            if t in ("&", "\\\\", "\\cr") or (t == "\\end"):
                if close is None or close == "ROW":
                    break
                raise Unsupported("row break inside a group")
            if t == "}":
                raise Unsupported("unbalanced }")
            cls = self.atom(st, prev)
            prev = cls if cls else prev
        return st["x"] - x0

    def emit(self, st, kind, name, w, toggle=False, tok=None):
        w *= st.get("wide", 1.0)
        hh, yy = shape(name, kind)
        g = dict(x0=st["x"], x1=st["x"] + w * st["s"], y=st["y"] + yy * st["s"], h=hh * st["s"], s=st["s"], kind=kind, name=name, bold=bool(st.get("bold")), tok=tok, toggle=toggle and not st.get("text") and not st.get("font"))
        self.glyphs.append(g)
        st["x"] += w * st["s"]
        return g

    def scripts(self, st, base_x0):
        """Indices and exponents behind an atom: both begin where it ends."""
        widths = [0.0]
        seen = False
        while self.peek() in ("_", "^", "'"):
            t = self.peek()
            self.i += 1
            sub = dict(st)
            sub["s"] = st["s"] * (0.7 if st["s"] > 0.75 else 0.72)
            if t == "'":
                sub["y"] = st["y"] - 0.4 * st["s"]
                n = 1
                while self.peek() == "'":
                    self.i += 1
                    n += 1
                st["x"] += 0.26 * n * st["s"]
                continue
            sub["y"] = st["y"] + (0.2 if t == "_" else -0.42) * st["s"]
            sub["x"] = st["x"]
            w = self.group(sub)
            widths.append(sub["x"] - st["x"])
            seen = True
        if seen:
            st["x"] += max(widths) + 0.05 * st["s"]

    def atom(self, st, prev=None):
        t, a, b = self.toks[self.i]
        self.i += 1
        cls = "ord"
        x_before = st["x"]
        name = t[1:] if t.startswith("\\") else t
        if t == "{":
            inner = dict(st)
            self.seq(inner, "}")
            st["x"] = inner["x"]
        elif t.startswith("\\") and name in BOLDCMD:
            inner = dict(st, bold=True)
            if name == "textbf":
                inner["text"] = True
            self.group(inner)
            st["x"] = inner["x"]
        elif t in ("\\rm", "\\it", "\\cal", "\\sf", "\\tt"):
            # (words and letters of another face: not letters that are bold or not)
            st["font"] = t[1:]
            return None
        elif t == "\\bf":
            st["bold"] = True
            return None
        elif t.startswith("\\") and name in FONTCMD:
            inner = dict(st)
            if name in ("mathcal", "mathscr", "mathfrak", "mathbb"):
                inner["font"] = name
                inner["wide"] = 1.45 if name == "mathscr" else 1.1
            elif name in ("mathit", "mathnormal"):
                pass
            else:
                inner["text"] = True
            self.group(inner)
            st["x"] = inner["x"]
        elif t.startswith("\\") and name in ACCENT:
            inner = dict(st)
            self.group(inner)
            st["x"] = inner["x"]
        elif t.startswith("\\") and name in ("frac", "dfrac", "tfrac", "binom", "dbinom", "tbinom"):
            small = name in ("tfrac", "tbinom") or st["s"] < 0.99 or not self.display
            s = st["s"] * (0.7 if small else 1.0)
            if "binom" in name:
                self.emit(st, "tall", "(", .39)
            num = dict(st, s=s, y=st["y"] - (0.45 if small else 0.68) * st["s"])
            g0 = len(self.glyphs)
            wn = self.group(num)
            wn = num["x"] - st["x"]
            g1 = len(self.glyphs)
            den = dict(st, s=s, y=st["y"] + (0.35 if small else 0.69) * st["s"])
            self.group(den)
            wd = den["x"] - st["x"]
            g2 = len(self.glyphs)
            w = max(wn, wd)
            for g in self.glyphs[g0:g1]:
                g["x0"] += (w - wn) / 2
                g["x1"] += (w - wn) / 2
            for g in self.glyphs[g1:g2]:
                g["x0"] += (w - wd) / 2
                g["x1"] += (w - wd) / 2
            st["x"] += w + 0.12 * st["s"]
            if "binom" in name:
                self.emit(st, "tall", ")", .39)
        elif t.startswith("\\") and name == "sqrt":
            if self.peek() == "[":
                while self.i < len(self.toks) and self.toks[self.i][0] != "]":
                    self.i += 1
                self.i += 1
            self.emit(st, "maybe", "sqrt", .6)
            inner = dict(st)
            self.group(inner)
            st["x"] = inner["x"] + 0.05 * st["s"]
        elif t.startswith("\\") and name in ("stackrel", "overset", "underset"):
            up = dict(st, s=st["s"] * 0.7, y=st["y"] + (0.6 if name == "underset" else -0.75) * st["s"])
            g0 = len(self.glyphs)
            self.group(up)
            wu = up["x"] - st["x"]
            g1 = len(self.glyphs)
            base = dict(st)
            self.group(base)
            wb = base["x"] - st["x"]
            w = max(wu, wb)
            for g in self.glyphs[g0:g1]:
                g["x0"] += (w - wu) / 2
                g["x1"] += (w - wu) / 2
            for g in self.glyphs[g1:]:
                g["x0"] += (w - wb) / 2
                g["x1"] += (w - wb) / 2
            st["x"] += w
            cls = "rel"
        elif t.startswith("\\") and name in ("underbrace", "overbrace", "boxed", "phantom", "vphantom", "hphantom", "smash", "cancel", "not"):
            if name in ("phantom", "hphantom", "vphantom"):
                raise Unsupported(name)
            inner = dict(st)
            self.group(inner)
            st["x"] = inner["x"]
        elif t.startswith("\\") and name in ("begin", "end", "tag", "label", "hline", "color", "textcolor", "substack", "xrightarrow", "xleftarrow", "rule", "hspace", "vspace", "kern", "mkern", "raisebox", "pmod", "bmod"):
            raise Unsupported(name)
        elif t.startswith("\\") and name in IGNORE:
            return None
        elif t.startswith("\\") and name in SPACE:
            st["x"] += SPACE[name] * st["s"]
            return None
        elif t == "~":
            st["x"] += 0.33 * st["s"]
            return None
        elif t.startswith("\\") and name in FUNC:
            x_op0 = st["x"]
            for ch in name:
                self.emit(st, "letter", ch, LW.get(ch, .5), toggle=False)
            cls = "op"
            # (in a displayed line the limit stands under "lim", "max", "min", "sup", "inf")
            if name in ("lim", "max", "min", "sup", "inf", "det", "Pr", "gcd") and st["s"] > 0.99 and self.display and self.peek() == "_":
                self.i += 1
                x_op1 = st["x"]
                sub = dict(st, s=st["s"] * 0.7, y=st["y"] + 0.75 * st["s"], x=x_op0)
                g0 = len(self.glyphs)
                self.group(sub)
                w = sub["x"] - x_op0
                shift = ((x_op1 - x_op0) - w) / 2
                for g in self.glyphs[g0:]:
                    g["x0"] += shift
                    g["x1"] += shift
                if shift < 0:
                    # (a limit wider than the word: the word is centred over it)
                    for g in self.glyphs[g0 - len(name):g0]:
                        g["x0"] -= shift
                        g["x1"] -= shift
                    for g in self.glyphs[g0:]:
                        g["x0"] -= shift
                        g["x1"] -= shift
                    st["x"] = x_op0 + w
            st["x"] += 0.17 * st["s"]
        elif t.startswith("\\") and name in GREEK:
            self.emit(st, "letter", name, .58 if name[0].islower() else .68, toggle=True, tok=(a, b))
        elif t.startswith("\\") and name in LETTERLIKE:
            self.emit(st, "letter", name, LETTERLIKE[name], toggle=name == "nabla", tok=(a, b))
        elif t.startswith("\\") and name in BIGOP:
            big = st["s"] > 0.99 and self.display
            self.emit(st, "big", name, BIGOP[name] * (1.4 if big and name in ("sum", "prod") else 1.0))
            # limits over and under a sum, behind an integral
            if name in ("sum", "prod", "bigoplus", "bigotimes", "bigcup", "bigcap") and big:
                x_op0, x_op1 = self.glyphs[-1]["x0"], self.glyphs[-1]["x1"]
                while self.peek() in ("_", "^") or self.peek() in ("\\limits", "\\nolimits"):
                    tt = self.peek()
                    self.i += 1
                    if tt.startswith("\\"):
                        continue
                    sub = dict(st, s=st["s"] * 0.7, y=st["y"] + (1.25 if tt == "_" else -1.3) * st["s"], x=x_op0)
                    g0 = len(self.glyphs)
                    self.group(sub)
                    w = sub["x"] - x_op0
                    shift = ((x_op1 - x_op0) - w) / 2
                    for g in self.glyphs[g0:]:
                        g["x0"] += shift
                        g["x1"] += shift
                    st["x"] = max(st["x"], x_op0 + max(w, x_op1 - x_op0) if shift < 0 else st["x"])
            cls = "op"
            st["x"] += 0.17 * st["s"]
        elif name in BIN or name in BIN_THIN:
            thin = name in BIN_THIN
            w = (BIN_THIN if thin else BIN)[name]
            binary = prev in ("ord", "close") and st["s"] > 0.75
            if binary:
                st["x"] += 0.22 * st["s"]
            self.emit(st, "thin" if thin else "sign", name, w)
            if binary:
                st["x"] += 0.22 * st["s"]
            cls = "bin"
        elif name in REL or name in REL_THIN:
            thin = name in REL_THIN
            w = (REL_THIN if thin else REL)[name]
            sp = 0.28 * st["s"] if st["s"] > 0.75 else 0.0
            st["x"] += sp
            self.emit(st, "arrow" if name in ARROWS else "thin" if thin else "sign", name, w)
            st["x"] += sp
            cls = "rel"
        elif name in PUNCT:
            self.emit(st, "thin", name, PUNCT[name])
            st["x"] += 0.17 * st["s"] if st["s"] > 0.75 else 0
            cls = "punct"
        elif name in OPEN or name in CLOSE or name in BAR:
            w = (OPEN.get(name) or CLOSE.get(name) or BAR.get(name))
            self.emit(st, "tall", name, w)
            cls = "open" if name in OPEN else "close" if name in CLOSE else "ord"
        elif len(t) == 1 and t.isalpha() and t.isascii():
            self.emit(st, "letter", t, LW.get(t, .5) + (0.0 if st.get("text") else 0.02), toggle=True, tok=(a, b))
        elif len(t) == 1 and t.isdigit():
            self.emit(st, "letter", t, .5, toggle=True, tok=(a, b))
        elif t in ("_", "^", "'"):
            self.i -= 1
            self.scripts(st, st["x"])
            return prev
        elif t == '"' or t == "`":
            self.emit(st, "thin", t, .4)
        elif t.startswith("\\") and len(name) == 1 and not name.isalpha():
            # an escaped sign: \%, \&, \#, \$, \_
            self.emit(st, "letter", name, .6)
        elif t == "*":
            self.emit(st, "sign", "ast", .5)
        else:
            raise Unsupported("unknown " + t)
        if self.peek() in ("_", "^", "'"):
            self.scripts(st, x_before)
        return cls


def layout(src, display=True):
    """The glyphs of a one-line reading with their places, or the rows of a reading set in rows (each a list of glyphs)."""
    body = src.strip()
    # (rows: of an equation set in lines, also where a recognizer writes them as an array)
    m = re.fullmatch(r"\\begin\{(aligned|split|gathered|align\*?|array)\}(?:\{[a-z| ]*\})?(.*)\\end\{\1\}", body, re.S)
    rows_src = [(body, 0)]
    if m:
        inner, off = m.group(2), m.start(2)
        rows_src, depth, start = [], 0, 0
        for f in re.finditer(r"\\\\(\[[^\]]*\])?|[{}]|\\begin\{|\\end\{", inner):
            if f.group(0) == "{" or f.group(0) == "\\begin{":
                depth += 1
            elif f.group(0) == "}" or f.group(0) == "\\end{":
                depth -= 1
            elif depth == 0:
                rows_src.append((inner[start:f.start()], off + start))
                start = f.end()
        rows_src.append((inner[start:], off + start))
        rows_src = [(r, o) for r, o in rows_src if r.strip()]
    rows = []
    for text, off in rows_src:
        p = Parser(text, display)
        st = dict(x=0.0, y=0.0, s=1.0, bold=False)
        while p.i < len(p.toks):
            p.seq(st, "ROW")
            if p.i < len(p.toks):
                if p.toks[p.i][0] == "&":
                    p.i += 1
                    st["x"] += 0.0
                    continue
                raise Unsupported("row break")
        for g in p.glyphs:
            if g["tok"]:
                g["tok"] = (g["tok"][0] + off, g["tok"][1] + off)
        rows.append(p.glyphs)
    return rows


# ---------------------------------------------------------------------------
# The picture's pieces

# (a pixel lighter than this is paper: pieces of ink hang together through the pixels darker than it)
LIGHT = 205
# The size of the letters the measures were counted on (pixels to the em, by the letters' heights as `shape`
# has them: 18 on the whole): rows set much smaller or larger are left alone.
EM_RANGE = (15.5, 21.0)


def pieces(img, Z=4):
    """The picture's pieces of ink (each with its place in the picture's pixels, its ink and how deep in the ink
    each of its points lies, enlarged Z times), and the picture's size."""
    g = np.array(img.convert("L"))
    # (white around the picture: a letter at its edge has paper beyond it, and its strokes are measured so)
    PAD = 3
    big = cv2.resize(cv2.copyMakeBorder(g, PAD, PAD, PAD, PAD, cv2.BORDER_CONSTANT, value=255), None, fx=Z, fy=Z, interpolation=cv2.INTER_CUBIC)
    ink = (big < 128).astype(np.uint8)
    n, labels, stats, _ = cv2.connectedComponentsWithStats((big < LIGHT).astype(np.uint8), 8)
    dt = cv2.distanceTransform(ink, cv2.DIST_L2, cv2.DIST_MASK_PRECISE)
    out = []
    for k in range(1, n):
        x, y, w, h, area = (int(v) for v in stats[k])
        piece = (labels[y : y + h, x : x + w] == k) & (ink[y : y + h, x : x + w] > 0)
        if piece.sum() < 12:
            continue
        out.append(dict(x0=x / Z - PAD, x1=(x + w) / Z - PAD, y0=y / Z - PAD, y1=(y + h) / Z - PAD, w=w / Z, h=h / Z, ink=piece, dt=dt[y : y + h, x : x + w], Z=Z))
    return out, g.shape


def rows_of(ps, height):
    """The picture's pieces by lines of an equation set in rows: bands of ink apart by a clear gap."""
    if not ps:
        return []
    prof = np.zeros(int(height) + 2)
    for p in ps:
        a = max(0, int(round(p["y0"])))
        prof[a : max(a + 1, int(round(p["y1"])))] = 1
    bands, start = [], None
    for y, v in enumerate(prof):
        if v and start is None:
            start = y
        if not v and start is not None:
            bands.append((start, y))
            start = None
    return bands


# Latin letters that lean when set italic and stand when set upright, by the measure of `features` (counted on
# the letters of Sakurai's pictures: the others — x, v, w, y, A, V, X, c, e — look the same to it)
SLANTED = set("BCDEFGHIJKLPRTUZabdklmnpqrtuz") | set("Sgfhjs")
# (plain below, bold from) by kind of letter: in the size of the line, and as an index or exponent. Counted on
# the pictures of Sakurai's book whose readings agree with their bold strokes (pixels at 96 to the inch).
LIMITS = {"lower": ((1.28, 1.38), (1.08, 1.30)), "upper": ((1.30, 1.50), (1.08, 1.30)), "digit": ((1.40, None), (1.15, None)), "greek": ((1.15, 1.42), (1.02, 1.30)), "Greek": ((1.32, 1.55), (1.10, 1.40))}


# How thick each letter's strokes are when it is not bold and stands in the size of the line (the measure of
# `features`): the middle value over the pictures of Sakurai's book. (Most of its nablas are bold and read as
# not: the nabla's value is that of the thinner ones.)
PLAIN = {
    "0": 1.25, "1": 1.23, "2": 1.21, "3": 1.20, "4": 1.29, "5": 1.22, "6": 1.23, "7": 1.12, "8": 1.23, "9": 1.22,
    "A": 1.24, "B": 1.24, "C": 1.22, "D": 1.22, "E": 1.22, "F": 1.24, "G": 1.20, "H": 1.26, "I": 1.19, "J": 1.21,
    "K": 1.28, "L": 1.24, "N": 1.28, "P": 1.26, "R": 1.19, "S": 1.21, "T": 1.17, "U": 1.19, "V": 1.27, "W": 1.31,
    "X": 1.27, "Y": 1.26, "Z": 1.24, "a": 1.22, "b": 1.16, "c": 1.00, "d": 1.21, "e": 1.02, "f": 1.16, "g": 1.03,
    "h": 1.16, "j": 0.97, "k": 1.18, "l": 1.14, "m": 1.22, "n": 1.20, "p": 1.20, "q": 1.19, "r": 1.20, "s": 0.97,
    "t": 1.21, "u": 1.20, "v": 1.12, "w": 1.14, "x": 1.17, "y": 1.18, "z": 1.15, "Delta": 1.23, "Gamma": 1.27, "Lambda": 1.26,
    "Omega": 1.27, "Phi": 1.29, "Pi": 1.26, "Psi": 1.25, "Theta": 1.22, "Upsilon": 1.21, "alpha": 1.15, "beta": 0.99, "chi": 0.99, "delta": 0.98,
    "eta": 1.02, "gamma": 0.95, "kappa": 0.99, "lambda": 1.14, "mu": 1.17, "nabla": 1.32, "nu": 1.13, "omega": 0.99, "phi": 0.96, "pi": 1.10,
    "psi": 0.99, "rho": 1.11, "sigma": 0.96, "tau": 1.09, "theta": 1.26, "varepsilon": 0.93, "xi": 1.00, "zeta": 1.09,
}


def is_bold(name, f, h, cut=False, small=None, em=18.2):
    """Bold (True), not (False), or not to be told (None), by how thick a piece's strokes are on the whole (an
    ordinary letter's stems may be thick, its other strokes are thin), for a piece `h` pixels high in a row
    whose letters are `em` pixels to the em (by their heights). `cut`: the piece is one of two letters that
    touch, cut apart, and may hold a little of the other. `small`: the reading has the letter as an index."""
    _, mid, slant = f
    kind = "digit" if name.isdigit() else ("Greek" if name[0].isupper() else "greek") if len(name) > 1 else "upper" if name.isupper() else "lower"
    # (in the size of the line, or smaller: by the piece's height against the height the letter has in a row of
    # this size — an index is seven tenths of that)
    part = h / (shape(name, "letter")[0] * em)
    main = part >= 0.8
    if part < 0.5:
        return None
    # (the size the reading gives the letter and the size of its piece are to agree: an index is no letter of
    # the line; a piece between the two sizes is neither)
    if small is not None and kind != "digit":
        if small == main or (part > 0.78 if small else part < 0.82):
            return None
    # (an index's strokes vary with its place in the picture: only letters of the line go by their own measure)
    usual = PLAIN.get(name) if main else None
    if usual is not None:
        # (by the letter's own ordinary strokes: a figure's vary more, and it is never made bold here)
        if kind == "digit":
            plain, bold = usual + 0.20, None
        elif cut:
            plain, bold = usual + 0.04, None
        else:
            plain, bold = usual + 0.09, usual + 0.24
        # (a piece with strokes far thinner than the letter's own is not that letter: a bar, a sign)
        if mid < usual - 0.2:
            return None
    else:
        plain, bold = LIMITS[kind][0 if main else 1]
        if cut:
            plain, bold = plain - 0.12, None
    if bold is not None and mid >= bold:
        # (a Latin letter set bold stands upright: a thick leaning one is not told)
        return None if kind in ("lower", "upper") and slant >= 0.2 else True
    return False if mid < plain else None


def row_em(sizes):
    """The size of a row's letters from what each letter's height makes it: the value most of them are near (a
    letter that touches its hat or its index is a taller piece, one of another cut than `shape` has a lower
    one), and of two such values the one nearer the size the measures were counted at."""
    if not sizes:
        return 0.0
    usual = sum(EM_RANGE) / 2
    best = max(sizes, key=lambda c: (sum(1 for x in sizes if abs(x - c) <= 0.05 * c), -abs(c - usual)))
    return float(np.median([x for x in sizes if abs(x - best) <= 0.05 * best]))


def letterlike(p):
    return p["h"] >= 5.2 and p["w"] < 2.6 * p["h"] and p["w"] >= 1.2 and not (p["h"] > 22)


def match(glyphs, ps):
    """Glyphs of one row matched to the pieces of that row: each glyph to the piece that stands where the glyph
    should and is of its height, no piece to two glyphs. Returns (pairs glyph index -> piece index, the em in
    pixels, how far each pair is apart, where each glyph should stand in the picture)."""
    want = [i for i, g in enumerate(glyphs) if g["kind"] in ("letter", "sign", "tall", "big", "maybe", "arrow")]
    have = [j for j, p in enumerate(ps) if letterlike(p) or p["h"] > 22]
    if len(want) < 1 or len(have) < 1:
        return {}, 0.0, {}, {}
    gx0 = min(glyphs[i]["x0"] for i in want)
    gx1 = max(glyphs[i]["x1"] for i in want)
    px0 = min(ps[j]["x0"] for j in have)
    px1 = max(ps[j]["x1"] for j in have)
    if gx1 - gx0 <= 0:
        return {}, 0.0, {}, {}
    em = (px1 - px0) / (gx1 - gx0)
    # where each glyph should be in the picture: first by the whole width, then by the pairs found
    gc = np.array([(glyphs[i]["x0"] + glyphs[i]["x1"]) / 2 for i in want])
    gy = np.array([glyphs[i]["y"] for i in want])
    gh = np.array([glyphs[i]["h"] for i in want])
    ph = np.array([ps[j]["h"] for j in have])
    pc = np.array([(ps[j]["x0"] + ps[j]["x1"]) / 2 for j in have])
    py = np.array([(ps[j]["y0"] + ps[j]["y1"]) / 2 for j in have])
    fx = px0 + (gc - gx0) * em
    y_off = np.median(py) - np.median(gy) * em
    pairs, res = {}, {}
    for it in range(4):
        fy = gy * em + y_off
        dx = (fx[:, None] - pc[None, :]) / em
        dy = (fy[:, None] - py[None, :]) / em
        dh = (gh[:, None] * em - ph[None, :]) / em
        cost = np.abs(dx) + 0.6 * np.abs(dy) * (it > 0) + 0.9 * np.abs(dh) * (np.array([glyphs[i]["kind"] == "letter" for i in want])[:, None])
        # kinds: a bracket is tall and narrow, a letter is not
        for a, i in enumerate(want):
            k = glyphs[i]["kind"]
            for b, j in enumerate(have):
                p = ps[j]
                narrow_tall = p["h"] >= 12.5 and p["w"] <= 0.42 * p["h"]
                if k == "tall" and not narrow_tall:
                    cost[a, b] += 0.35
                if k == "letter" and narrow_tall and glyphs[i]["name"] not in ("l", "1", "I", "i", "j", "f", "t"):
                    cost[a, b] += 0.35
                if k == "big" and p["h"] < 12:
                    cost[a, b] += 0.5
                if k not in ("big", "tall") and p["h"] > 22:
                    cost[a, b] += 0.5
                # (an arrow is wide and low, and nothing else is)
                if (k == "arrow") != (p["w"] >= 1.5 * p["h"] and p["w"] >= 11):
                    cost[a, b] += 0.4
        LIMIT = 0.9 if it == 0 else 0.6
        n, m = cost.shape
        padded = np.full((n + m, n + m), LIMIT)
        padded[:n, :m] = cost
        padded[n:, m:] = 0
        r, c = linear_sum_assignment(padded)
        pairs = {want[a]: have[b] for a, b in zip(r, c) if a < n and b < m and cost[a, b] < LIMIT}
        res = {want[a]: float(cost[a, b]) for a, b in zip(r, c) if a < n and b < m and cost[a, b] < LIMIT}
        if len(pairs) < 2:
            break
        # the places as the pairs give them: straight between neighbouring pairs
        ia = np.array([np.where(np.array(want) == i)[0][0] for i in pairs])
        order = np.argsort(gc[ia])
        xs, ys_ = gc[ia][order], np.array([(ps[pairs[want[k]]]["x0"] + ps[pairs[want[k]]]["x1"]) / 2 for k in ia])[order]
        # (smoothed: each pair's shift is the median of those around it)
        shift = ys_ - (px0 + (xs - gx0) * em)
        sm = np.array([np.median(shift[max(0, k - 2) : k + 3]) for k in range(len(shift))])
        fx = px0 + (gc - gx0) * em + np.interp(gc, xs, sm)
        y_off = float(np.median([py[np.where(np.array(have) == pairs[i])[0][0]] - glyphs[i]["y"] * em for i in pairs]))
    where = {want[a]: (float(fx[a]), float(gy[a] * em + y_off)) for a in range(len(want))}
    return pairs, em, res, where


def features(ink, dt, Z):
    """(thick strokes, strokes on the whole, slant) of a piece of ink enlarged Z times."""
    d = dt[ink]
    if d.size < 12:
        return None
    thick = 2 * float(np.percentile(d, 93)) / Z
    mid = 2 * float(np.mean(d[d >= np.percentile(d, 60)])) / Z
    ys, xs = np.nonzero(ink)
    h = ink.shape[0]
    best = (0.0, -1.0)
    for sl in np.arange(-0.1, 0.5, 0.05):
        xx = np.round(xs + sl * (ys - h / 2)).astype(int)
        xx -= xx.min()
        prof = np.bincount(xx).astype(float)
        score = float((prof**2).sum())
        if score > best[1]:
            best = (float(sl), score)
    return thick, mid, best[0]


def part_thick(p, xa, xb):
    """The strokes of a piece between two places across (in the picture's pixels), as `features` gives them, and
    how high the ink is there: one letter of two that touch."""
    Z = p["Z"]
    a, b = int(round((xa - p["x0"]) * Z)), int(round((xb - p["x0"]) * Z))
    a, b = max(0, a), min(p["ink"].shape[1], b)
    if b - a < 3:
        return None
    f = features(p["ink"][:, a:b], p["dt"][:, a:b], Z)
    rows = np.nonzero(p["ink"][:, a:b].any(axis=1))[0]
    return None if f is None or not len(rows) else f + ((rows[-1] - rows[0] + 1) / Z,)


def cut_between(p, xa, xb):
    """Where to cut a piece between two letters that should stand at xa and xb: the column with the least ink between them."""
    Z = p["Z"]
    a, b = int(round((xa - p["x0"]) * Z)), int(round((xb - p["x0"]) * Z))
    a, b = max(1, a), min(p["ink"].shape[1] - 1, b)
    if b - a < 2:
        return (xa + xb) / 2
    prof = p["ink"][:, a:b].sum(axis=0)
    return p["x0"] + (a + int(np.argmin(prof))) / Z


def bold_letters(src, img, display=True):
    """What the picture says of each letter of a reading that can be bold: for each its place in the reading
    (`tok`), whether the reading has it bold (`bold`) and whether the picture has (`seen`: None where that is
    not to be told; `roman`: not bold and upright). With them the size of each row's letters (the em, in pixels), and how each row's
    glyphs and pieces came out: (glyphs without a piece, pieces without a glyph, glyphs)."""
    rows = layout(src, display)
    ps, size_of_picture = pieces(img)
    bands = rows_of([p for p in ps if p["h"] >= 3], size_of_picture[0])
    if len(rows) == 1:
        groups = [ps]
    else:
        # the rows of the reading and the lines of the picture, one to one (lines that stand close are joined: fractions make bands of their own)
        lines = merge_bands(bands, len(rows))
        if lines is None:
            raise Unsupported("rows of the picture")
        groups = [[p for p in ps if (p["y0"] + p["y1"]) / 2 >= a and (p["y0"] + p["y1"]) / 2 < b] for a, b in lines]
    out, ems, fits = [], [], []
    for glyphs, group in zip(rows, groups):
        pairs, em, res, where = match(glyphs, group)
        # (the size of the row's letters: by their heights, which the room between them does not change)
        tall = [group[j]["h"] / glyphs[i]["h"] for i, j in pairs.items() if glyphs[i]["kind"] == "letter" and glyphs[i]["s"] >= 0.9]
        ems.append(row_em(tall))
        # (… or, in a row without one, by the room its glyphs take)
        size_em = ems[-1] or 1.14 * em
        # letters that touch are one piece of ink: a glyph without a piece that should stand inside the piece of
        # another shares it, and the piece is cut between them where it has the least ink
        thick = {i: features(group[j]["ink"], group[j]["dt"], group[j]["Z"]) for i, j in pairs.items()}
        size = {i: (group[j]["w"], group[j]["h"]) for i, j in pairs.items()}
        # (how far each piece's middle is from where its glyph should stand, up or down, in ems)
        off = {i: abs((group[j]["y0"] + group[j]["y1"]) / 2 - where[i][1]) / em for i, j in pairs.items() if em > 0}
        share, cut, taken = {}, set(), set(pairs.values())
        for i, g in enumerate(glyphs):
            if i in pairs or i not in where or g["kind"] not in ("letter", "sign", "tall"):
                continue
            x, y = where[i]
            for j, p in enumerate(group):
                if p["x0"] - 0.1 * em <= x <= p["x1"] + 0.1 * em and p["y0"] - 0.35 * em <= y <= p["y1"] + 0.35 * em and p["w"] >= 0.55 * em and letterlike(p):
                    # (the piece is as wide as its letters together)
                    owners = share.get(j, []) + [i] + [k for k, jj in pairs.items() if jj == j]
                    if p["w"] >= 0.8 * em * sum(glyphs[k]["x1"] - glyphs[k]["x0"] for k in owners):
                        share.setdefault(j, []).append(i)
                        break
        for j, extra in share.items():
            p = group[j]
            owners = sorted(extra + [i for i, jj in pairs.items() if jj == j], key=lambda i: where[i][0])
            taken.add(j)
            cuts = [p["x0"]] + [cut_between(p, where[a][0], where[b][0]) for a, b in zip(owners, owners[1:])] + [p["x1"]]
            # (a letter that touches only its own prime, or a bracket or bar, is cut from it and is a piece of its
            # own: their strokes are thin, and none of them makes it look bold)
            alone = sum(1 for i in owners if glyphs[i]["name"] != "prime" and glyphs[i]["kind"] != "tall") == 1
            if not alone:
                cut.update(owners)
            for i, xa, xb in zip(owners, cuts, cuts[1:]):
                t = part_thick(p, xa, xb)
                if t is None:
                    thick.pop(i, None)
                else:
                    thick[i] = t[:3]
                    size[i] = (xb - xa, t[3])
                    if not alone:
                        res[i] = max(res.get(i, 0.0), 0.3)
                    elif i not in res:
                        res[i], off[i] = 0.3, 0.0
        # pairs that cross: two glyphs one after the other on the line whose pieces stand the other way round
        crossed = set()
        own = sorted((i for i in pairs if i not in cut), key=lambda i: glyphs[i]["x0"])
        for a in range(len(own)):
            for b in range(a + 1, len(own)):
                i, k = own[a], own[b]
                if glyphs[k]["x0"] >= glyphs[i]["x1"] - 0.05 and group[pairs[k]]["x1"] <= group[pairs[i]]["x0"] + 0.5:
                    crossed.update((i, k))
        # how well the row was matched: glyphs without a piece, letter-sized pieces without a glyph
        lost = sum(1 for i, g in enumerate(glyphs) if g["kind"] in ("letter", "sign", "tall", "big", "arrow") and i not in thick and g["name"] not in ("prime", "|", "vert", "mid", "infty"))
        # (a low wide piece is no letter: the two strokes of an "=" that stand close)
        loose = [j for j, p in enumerate(group) if letterlike(p) and p["h"] >= 6.0 and p["w"] >= 2.6 and not (p["w"] >= 1.8 * p["h"] and p["h"] < 9) and j not in taken]
        spare = len(loose)
        fits.append((lost, spare, len(glyphs)))
        # (the same about a letter: no glyph without a piece and no piece without a glyph within two ems and a half)
        gone_at = [(g["x0"] + g["x1"]) / 2 for i, g in enumerate(glyphs) if g["kind"] in ("letter", "sign", "tall", "big", "arrow") and i not in thick and g["name"] not in ("prime", "|", "vert", "mid", "infty")]
        spare_at = [(group[j]["x0"] + group[j]["x1"]) / 2 for j in loose]
        for i, g in enumerate(glyphs):
            if not g["toggle"]:
                continue
            t = thick.get(i)
            adv = (g["x1"] - g["x0"]) * em
            # (why a letter is not told, for looking into the rule: no piece, a piece of another height, far
            # from its place, crossed with a neighbour's, too wide or narrow, a small index, between the measures)
            why = None
            if t is None or i not in size:
                why = "piece"
            elif abs(size[i][1] - g["h"] * size_em) > 0.3 * g["h"] * size_em:
                why = "height"
            elif res.get(i, 1) > (0.6 if not lost and not spare else 0.4) or i not in cut and off.get(i, 1) > 0.16:
                why = "place"
            elif i in crossed:
                why = "crossed"
            elif i not in cut and not 0.4 * adv <= size[i][0] <= 1.4 * adv + 1.5:
                why = "width"
            elif g["s"] < 0.6:
                why = "small"
            # (what its piece says where the piece is not surely the letter's: `maybe`)
            maybe = is_bold(g["name"], t, size[i][1], i in cut, g["s"] < 0.9, size_em) if why not in ("piece", "small") else None
            seen = maybe if why is None else None
            if why is None and seen is None:
                why = "cut" if i in cut else "measure"
            roman = False
            if seen is False and g["bold"] and len(g["name"]) == 1 and g["name"].isalpha() and g["name"] in SLANTED:
                # (a letter that is not bold and stands upright is an upright one)
                roman = t[2] <= 0.05
            out.append(dict(at=i, row=len(fits) - 1, tok=g["tok"], name=g["name"], bold=g["bold"], seen=seen, maybe=maybe, roman=roman, why=why, near=i in where and not any(abs(x - (g["x0"] + g["x1"]) / 2) <= 2.5 for x in gone_at) and not any(abs(x - where[i][0]) <= 2.5 * em for x in spare_at), res=res.get(i), off=off.get(i), thick=None if t is None else t[0], mid=None if t is None else t[1], slant=None if t is None else t[2], s=g["s"], hw=size.get(i)))
        # a letter matched to its neighbour's piece: where a letter is found not bold, no piece with bold strokes
        # stands by it on a glyph that is not bold (or on none); where one is found bold, no bold letter by it
        # has thin strokes or no piece
        mine = [l for l in out if l["row"] == len(fits) - 1]
        state = {l["at"]: l for l in mine}

        def heavy(f, h):
            return f is not None and f[1] >= (1.30 if h < 9.6 else 1.46)

        mid_x = lambda i: (glyphs[i]["x0"] + glyphs[i]["x1"]) / 2
        orphans = [(p["x0"] + p["x1"]) / 2 for j, p in enumerate(group) if j not in taken and letterlike(p) and p["h"] <= 16.5 and heavy(features(p["ink"], p["dt"], p["Z"]), p["h"])]
        for l in mine:
            if l["seen"] is None or l["seen"] == l["bold"]:
                continue
            i, doubt = l["at"], False
            near = [k for k, g in enumerate(glyphs) if k != i and abs(mid_x(k) - mid_x(i)) <= 1.5 and g["kind"] in ("letter", "sign", "tall", "arrow")]
            if not l["seen"]:
                for k in near:
                    o = state.get(k)
                    bold_there = o["seen"] if o is not None and o["seen"] is not None else glyphs[k]["bold"] and o is not None
                    if not bold_there and k in thick and k in size and heavy(thick[k], size[k][1]):
                        doubt = True
                if i in where and any(abs(x - where[i][0]) <= 1.5 * em for x in orphans):
                    doubt = True
            else:
                for k in near:
                    o = state.get(k)
                    if o is not None and o["bold"] and (o["seen"] is False or k not in thick or o["seen"] is None and thick[k][1] <= 1.1):
                        doubt = True
            if doubt:
                l["doubt"] = True
        for l in mine:
            if l.pop("doubt", False):
                l["seen"], l["roman"], l["why"] = None, False, "neighbour"
        # a word of an index ("eff", "tot") is of one kind: where one of its letters is not bold and none is seen
        # bold, none is, and it stands upright unless one of them is seen to lean
        k = 0
        while k < len(mine):
            m = k
            while m + 1 < len(mine) and mine[m + 1]["at"] == mine[m]["at"] + 1 and mine[m + 1]["s"] == mine[k]["s"] and not src[mine[m]["tok"][1] : mine[m + 1]["tok"][0]].strip():
                m += 1
            run = mine[k : m + 1]
            k = m + 1
            if len(run) < 2 or run[0]["s"] >= 0.9 or not all(len(l["name"]) == 1 and l["name"].islower() and l["bold"] for l in run):
                continue
            if any(l["seen"] is False for l in run) and not any(l["seen"] for l in run):
                leans = any(l["seen"] is False and not l["roman"] and l["name"] in SLANTED for l in run)
                for l in run:
                    l["seen"], l["roman"] = False, not leans
    return out, ems, fits


def merge_bands(bands, n):
    """n lines from the bands of ink: the widest gaps part them."""
    if len(bands) < n:
        return None
    gaps = sorted(range(len(bands) - 1), key=lambda k: bands[k + 1][0] - bands[k][1], reverse=True)[: n - 1]
    cuts = sorted(gaps)
    lines, start = [], bands[0][0]
    for k in cuts:
        lines.append((start, (bands[k][1] + bands[k + 1][0]) / 2))
        start = (bands[k][1] + bands[k + 1][0]) / 2
    lines.append((start, bands[-1][1] + 1))
    return lines


def rewrite(src, letters):
    """The reading with each letter bold as `letters` says (those with seen not None and unlike the reading)."""
    flips = [l for l in letters if l["seen"] is not None and l["seen"] != l["bold"]]
    if not flips:
        return src
    want = {tuple(l["tok"]): l["seen"] for l in flips}
    roman = {tuple(l["tok"]) for l in flips if l.get("roman")}
    # every letter's bold as it is to be, then the reading written anew: bold commands out, each bold letter in its own
    state = {tuple(l["tok"]): (want.get(tuple(l["tok"]), l["bold"])) for l in letters}
    out, i = [], 0
    toks = tokens(src)
    # the bold commands that hold a letter which is no longer bold go (the others stay as they are, with all they
    # hold); the braces of "\\mathbf{…}" go with them, unless the group is an index or exponent or what a command
    # before it takes
    gone = sorted(tuple(l["tok"]) for l in flips if not l["seen"])
    skip, kept = set(), []
    for k, (t, a, b) in enumerate(toks):
        if t in ("\\mathbf", "\\boldsymbol", "\\pmb", "\\bm", "\\mathbit", "\\bf"):
            # (what it holds: its group, or for "\\bf" the rest of the group it stands in)
            depth, m = (0, k + 1) if t != "\\bf" else (1, k + 1)
            grouped = t != "\\bf" and k + 1 < len(toks) and toks[k + 1][0] == "{"
            if t != "\\bf" and not grouped:
                m = k + 1
            else:
                while m < len(toks):
                    depth += (toks[m][0] == "{") - (toks[m][0] == "}")
                    if depth == 0:
                        break
                    m += 1
            end = toks[m][2] if m < len(toks) else len(src)
            if not any(a <= x and y <= end for x, y in gone):
                kept.append((a, end))
                continue
            skip.add(k)
            if grouped and m < len(toks) and not (k > 0 and (toks[k - 1][0] in ("^", "_") or re.fullmatch(r"\\[a-zA-Z]+", toks[k - 1][0]))):
                skip.update((k + 1, m))
    state = {tok: v for tok, v in state.items() if not any(a <= tok[0] and tok[1] <= b for a, b in kept)}

    def put(text):
        # (a letter after a command's name stands apart from it)
        if text and out and text[0].isalpha() and re.search(r"\\[a-zA-Z]+$", "".join(out[-3:])):
            out.append(" ")
        out.append(text)

    for k, (t, a, b) in enumerate(toks):
        if k in skip:
            put(src[i:a])
            i = b
            if t.startswith("\\"):
                while i < len(src) and src[i] == " ":
                    i += 1
        elif (a, b) in state and state[(a, b)]:
            put(src[i:a])
            put(("\\boldsymbol" if t.startswith("\\") else "\\mathbf") + "{" + t + "}")
            i = b
        elif (a, b) in roman:
            put(src[i:a])
            put("\\mathrm{" + t + "}")
            i = b
    put(src[i:])
    s = "".join(out)
    # ("\mathbf{X}\mathbf{Y}" is "\mathbf{XY}"; a group left around one bold letter is that letter, unless a
    # command or an index sign takes the group)
    for _ in range(4):
        s = re.sub(r"(?<![_^a-zA-Z])\{(\\mathbf\{[A-Za-z0-9]+\}|\\boldsymbol\{\\[A-Za-z]+\})\}(?![_^'])", r"\1", s)
        s = re.sub(r"\\(mathbf|mathrm)\{([A-Za-z0-9]+)\}\\\1\{([A-Za-z0-9]+)\}", r"\\\1{\2\3}", s)
        s = re.sub(r"\\mathrm\{([A-Za-z]+)\} +\\mathrm\{([A-Za-z]+)\}", r"\\mathrm{\1\2}", s)
    return s


def bold_by_strokes(img, tex):
    """The reading `tex` of the picture `img` with its letters bold as the picture's strokes show them, or None
    where nothing is to be changed (or nothing can be told)."""
    try:
        letters, ems, fits = bold_letters(tex, img)
    except Exception:  # (a reading the layout does not know: left as it is)
        return None
    for l in letters:
        lost, spare, n = fits[l["row"]]
        # (a letter is trusted in a row whose glyphs and the picture's pieces come out one to one, or nearly;
        # in another row where they do so around the letter and its piece stands well in its place; and where
        # the row's letters are of the size the measures were counted at)
        row = not spare and lost <= 1 + n // 10
        if not EM_RANGE[0] <= ems[l["row"]] <= EM_RANGE[1]:
            l["seen"] = l["maybe"] = None
        elif not (row or l["near"] and (l["res"] or 1) <= 0.25):
            l["seen"] = None
    # A letter that is not surely placed goes with the same letter of the same size elsewhere in the picture:
    # where the reading is found wrong about that letter there, in the way the piece taken for this one says
    # it is wrong here, and no such letter of the picture is told the other way. (A recognizer that takes a
    # plain phi for a bold one does so all through a formula.)
    told = {}
    for l in letters:
        if l["seen"] is not None:
            told.setdefault((l["name"], l["s"] >= 0.9), []).append(l)
    for l in letters:
        like = told.get((l["name"], l["s"] >= 0.9), [])
        if l["seen"] is None and l["maybe"] is not None and l["maybe"] != l["bold"] and any(o["seen"] != o["bold"] for o in like) and all(o["seen"] == l["maybe"] for o in like):
            l["seen"], l["roman"] = l["maybe"], not l["maybe"] and all(o["roman"] for o in like)
    new = rewrite(tex, letters)
    return new if new != tex else None


def self_test():
    """The writing anew, on readings with the letters' verdicts given (python math_bold.py --test)."""

    def written(src, verdicts):
        # verdicts: for each letter or command of the reading that is named, in order: (bold in the reading, seen, upright)
        letters, count = [], {}
        for t, a, b in tokens(src):
            n = count.get(t, 0)
            count[t] = n + 1
            v = verdicts.get(f"{t}#{n}") or verdicts.get(t)
            if v:
                letters.append(dict(tok=(a, b), bold=v[0], seen=v[1], roman=len(v) > 2 and v[2]))
        return rewrite(src, letters)

    cases = [
        # a letter that is not bold leaves its group; the command before it keeps a blank or a brace
        (r"\mathbf{j}={\frac{\rho\nabla\mathbf{S}}{m}}.", {"j": (True, True), "S": (True, False)}, r"\mathbf{j}={\frac{\rho\nabla{S}}{m}}."),
        (r"m\mathbf{g}z", {"g": (True, False)}, "mgz"),
        # an index keeps its braces; what is not told stays as it was
        (r"\Psi(\mathbf{x_{1}},\mathbf{x_{2}})", {"x": (True, True), "1": (True, False), "2": (True, None)}, r"\Psi(\mathbf{x}_{1},\mathbf{x_{2}})"),
        # bold where the picture has it: Latin upright, Greek and the nabla as symbols
        (r"(\hat{x},\hat{y})", {"x": (False, True), "y": (False, True)}, r"(\hat{\mathbf{x}},\hat{\mathbf{y}})"),
        (r"\nabla \times {\bf A}=\sigma", {"\\nabla": (False, True), "A": (True, True), "\\sigma": (False, True)}, r"\boldsymbol{\nabla} \times {\bf A}=\boldsymbol{\sigma}"),
        # upright letters that are not bold; neighbours are one group
        (r"\mathbf{S}\mathbf{G}{\hat{\mathbf{x}}}", {"S": (True, False, True), "G": (True, False, True), "x": (True, True)}, r"\mathrm{SG}{\hat{\mathbf{x}}}"),
        (r"b_{\bf k}\equiv a_{1{\bf k}}", {"k#0": (True, False, True), "k#1": (True, True)}, r"b_{\mathrm{k}}\equiv a_{1{\bf k}}"),
        # a bold group that keeps all its letters is not touched
        (r"( \boldsymbol{\nabla} \boldsymbol{\Upsilon} )", {"\\Upsilon": (True, False)}, r"( \boldsymbol{\nabla} \Upsilon )"),
        (r"{\bf x\cdot p} y", {"x": (True, True), "p": (True, False)}, r"{\mathbf{x}\cdot p} y"),
    ]
    for src, verdicts, want in cases:
        got = written(src, verdicts)
        assert got == want, (src, got, want)
    # the layout: a letter of an index is smaller and lower, a bold group's letters are bold, rows are rows
    (row,) = layout(r"\mathbf{x}_{1}+\frac{a}{b}")
    x, one = row[0], row[1]
    assert x["bold"] and x["toggle"] and one["s"] < x["s"] and one["y"] > x["y"] and one["x0"] >= x["x1"] - 1e-9
    assert len(layout(r"\begin{aligned} a &= b \\ &= c \end{aligned}")) == 2
    print("ok")


if __name__ == "__main__":
    # math_bold.py PICTURE.png 'READING': the reading as the picture's strokes have it; math_bold.py --test
    import sys

    if sys.argv[1:] == ["--test"]:
        self_test()
    else:
        from PIL import Image

        print(bold_by_strokes(Image.open(sys.argv[1]), sys.argv[2]) or sys.argv[2])

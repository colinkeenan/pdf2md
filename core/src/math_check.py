#!/usr/bin/env python3
"""A second opinion on equation pictures, from another recognizer.

    math_check.py PICTURES CACHE

PICTURES holds NAME.png, CACHE the readings math_ocr.py made of them
(NAME.tex, NAME.second). Each picture is read once more by the recognizer
of the page reader (surya, in the environment of scanned books), which
errs in other places than the math recognizer does:

    NAME.surya   what it read, as it gave it (kept: the choice below is
                 made anew each time, from the three readings)
    NAME.best    the reading to write, where it is not NAME.tex
    NAME.surya3  its second reading, of the picture enlarged more, where
                 the math recognizer did not bear the first out
    NAME.agree   "ok", or "check N": no two readings are the same
                 formula, and N symbols differ
    NAME.ell     the rule for italic l's has been applied to the reading
                 written (`ells_by_picture`)
    NAME.strokes the rule for bold letters has been applied to the reading
                 written (`bold_by_strokes` in math_bold.py); with the
                 reading as it was before and as the rule left it

The choice: where the two recognizers read the same formula, bold letters
and ways of writing aside, the reading whose matrices are whole (no empty
row, rows of one length), then the one with more bold letters (each
misses some; neither invents them). Otherwise the other recognizer's
reading: on symbols it is right far more often (l for I, a prime, a nabla
read as a bold V). Such an equation is listed to check unless the math
recognizer's second reading says the same, or the other recognizer reads
the same formula again from the picture enlarged more.
"""

import json
import os
import re
import sys
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import math_ocr as m  # noqa: E402  (canonical, difference, clean, fix, plausible, bold_by_picture)

from PIL import Image  # noqa: E402

BATCH = 32
# Which rules the choice was made by, on the second line of NAME.agree: a
# choice made by older rules is made again (keep in step with ocr.rs).
RULES = "rules 8"
# The rule for italic l's (`ells_by_picture`), in NAME.ell: applied once to
# the reading chosen, whatever chose it (keep in step with ocr.rs).
ELL_RULE = "ell 1"
# The rule for bold letters (`bold_by_strokes` in math_bold.py), in
# NAME.strokes: applied once to the reading chosen (keep in step with ocr.rs).
STROKE_RULE = "strokes 2"


def chosen_by_these_rules(dst: Path, name: str) -> bool:
    agree = dst / f"{name}.agree"
    return agree.exists() and agree.read_text().splitlines()[1:2] == [RULES]


def tell(what: str, n: int, total: int):
    print(f"  {what} {n}/{total}", file=sys.stderr, flush=True)


def prepared(path, scale: int = 2) -> Image.Image:
    """The picture enlarged on a white ground: as the recognizer reads a
    block of a page."""
    img = Image.open(path).convert("RGB")
    img = img.resize((img.width * scale, img.height * scale), Image.LANCZOS)
    out = Image.new("RGB", (img.width + 40, img.height + 40), "white")
    out.paste(img, (20, 20))
    return out


# a sign the page reader left between its formulas: it leads the next one
SIGN = r"(?:[=+<>≈≃≡∝-]|\\(?:approx|simeq|equiv|propto|sim|le|ge|ne)(?![a-zA-Z]))"
TOKEN = re.compile(r"\\[a-zA-Z]+|\\.|.", re.S)


def group_at(t: str, k: int):
    """The group that begins at `k` (spaces before it aside): what is in
    its braces, or the one command or sign; and where it ends. None at the
    end of the formula, or where a brace is not closed."""
    while k < len(t) and t[k].isspace():
        k += 1
    if k >= len(t):
        return None
    if t[k] != "{":
        tok = TOKEN.match(t, k)
        return tok.group(0), tok.end()
    depth, j = 0, k
    while j < len(t):
        if t[j] == "\\":
            j += 2
            continue
        if t[j] == "{":
            depth += 1
        elif t[j] == "}":
            depth -= 1
            if depth == 0:
                return t[k + 1 : j], j + 1
        j += 1
    return None


# commands that take what stands behind them
TAKES = r"\\(?:vec|hat|bar|tilde|dot|ddot|[td]?frac|sqrt|overline|underline|widehat|widetilde|mathbf|mathrm|mathcal|mathbb|mathit|mathsf|mathscr|mathfrak|boldsymbol|bm|text|left|right|[bB]igg?[lrm]?|not|operatorname|overrightarrow|overleftarrow|stackrel|overset|underset|binom|begin|end)"


def on_and_on(t: str) -> bool:
    """A reading that ends in the same thing written over and over: the
    recognizer astray, to its limit."""
    t = t.rstrip()
    if m.REPEAT.search(t):
        return True
    # (… or a few things in turn, four times and more, up to its end)
    turn = re.search(r"(\S.{5,79}?)(?:\s*\1){3,}.{0,80}$", t[-800:], re.S)
    return turn is not None


def finished(t: str) -> str:
    """A reading that the recognizer broke off, closed so that it can be
    typeset: without the command it ended on (one that takes what comes
    behind it, an exponent's sign, a lone backslash), its braces and its
    rows closed. Where it stopped in the middle of a group or of rows,
    dots stand for what is missing. A fraction that ends the formula with
    its upper half alone is no fraction: the recognizer's way of ending
    a row of formulas set beside each other."""
    if on_and_on(t):
        return t
    # (two indices on one letter: the second on its own)
    t = re.sub(r"(?<!\\)([_^])(\s*(?:\{(?:[^{}]|\{[^{}]*\})*\}|[A-Za-z0-9]))\s*(?=\1)", r"\1\2{}", t)
    whole = t.rstrip()
    while True:
        t = t.rstrip()
        slashes = len(t) - len(t.rstrip("\\"))
        end = re.search(TAKES + r"$|\\(begin|end)\s*\{[^{}]*$|(?<!\\)[\^_]$", t)
        if slashes % 2:
            t = t[:-1]
        elif end:
            t = t[: end.start()]
        else:
            break
    # (… a lone backslash is a space it set at the end: nothing is missing)
    cut = len(t) < len(whole) - 1
    depth, k = 0, 0
    while k < len(t):
        if t[k] == "\\":
            k += 2
            continue
        depth += (t[k] == "{") - (t[k] == "}")
        if depth < 0:
            return t
        k += 1
    stack = []
    for e in re.finditer(r"\\(begin|end)\{([^}]*)\}", t):
        if e.group(1) == "begin":
            stack.append(e.group(2))
        elif not stack:
            return t
        else:
            stack.pop()
    if depth or (stack and cut):
        t += " \\cdots" + "}" * depth
    # (a fraction's upper half with nothing behind it)
    for f in reversed(list(re.finditer(r"\\[td]?frac(?![a-zA-Z])", t))):
        top = group_at(t, f.end())
        rest = t[top[1] :].strip() if top else "x"
        if not rest and not t[: f.start()].strip() and not stack:
            t = top[0]
        elif not rest or rest.startswith("}"):
            t = t[: top[1]] + "{}" + t[top[1] :]
    return t + "".join(" \\end{" + name + "}" for name in reversed(stack))


def mended(t: str) -> str:
    """What the page reader's recognizer leaves open, closed where there is
    one way to: rows it began and did not end, an environment ended by
    another one's name, a bar "taken at" (\\right| with no \\left)."""
    stack, cuts = [], []
    for e in re.finditer(r"\\(begin|end)\{([^}]*)\}", t):
        if e.group(1) == "begin":
            stack.append(e.group(2))
        elif not stack:
            return t
        else:
            name = stack.pop()
            if name != e.group(2):
                cuts.append((e.start(2), e.end(2), name))
    for a, b, name in reversed(cuts):
        t = t[:a] + name + t[b:]
    if stack == ["aligned"] and t.startswith("\\begin{aligned}"):
        t += " \\end{aligned}"
    # (a group is what stands in braces, or in a cell of rows)
    frames, adds = [[0, 0]], []
    for tok in re.finditer(r"\\[a-zA-Z]+|\\.|[{}&]", t, re.S):
        w = tok.group(0)
        if w == "{":
            frames.append([tok.end(), 0])
        elif w == "}":
            if len(frames) == 1:
                return t
            adds.extend([(tok.start(), " \\right.")] * frames.pop()[1])
        elif w == "\\left":
            frames[-1][1] += 1
        elif w == "\\right":
            if frames[-1][1] > 0:
                frames[-1][1] -= 1
            else:
                adds.append((frames[-1][0], "\\left. "))
        elif w in ("&", "\\\\", "\\begin", "\\end") and frames[-1][1] == 0:
            at = tok.end()
            if w in ("\\begin", "\\end"):
                # (behind the environment's name, and the columns of an array)
                name = group_at(t, at)
                at = name[1] if name else at
                cols = group_at(t, at) if name and name[0] == "array" and w == "\\begin" else None
                at = cols[1] if cols else at
            frames[-1][0] = at
    if len(frames) == 1 and "\\\\" not in t:
        adds.extend([(len(t), " \\right.")] * frames[0][1])
    for at, what in sorted(adds, key=lambda x: -x[0]):
        t = t[:at] + what + t[at:]
    return t


def as_latex(raw: str, whole: bool = False):
    """What the page reader gave for a formula, as LaTeX; None where it is
    no formula (plain words, or marked up as text). `whole`: a formula it
    broke off is closed (see `finished`), not given up."""
    raw = raw.strip()
    if not raw or "<math" not in raw:
        return None
    # (words set off as text, a struck or underlined piece: not its formula)
    if re.search(r"<(u|b|i|sub|sup|del)\b", raw):
        return None
    # Its lines; in a line, formulas with a few words between them ("… or
    # …", "… and …", "where …"), which are text in the formula. A sign left
    # between two formulas ("=" at the head of a line) leads the next one.
    lines, pieces, lead = [], [], ""

    def close():
        # (formulas with nothing between them are the lines of one)
        if any(p.startswith("\\text{") for p in pieces):
            lines.append(" \\quad ".join(pieces))
        else:
            lines.extend(pieces)
        pieces.clear()

    for part in re.split(r"(<math[^>]*>.*?</math>)", raw, flags=re.S):
        inner = re.fullmatch(r"<math[^>]*>(.*?)</math>", part, re.S)
        if inner:
            p = re.sub(r"<br\s*/?>|\s+", " ", inner.group(1))
            p = re.sub(r"\\label\{[^{}]*\}", "", p)
            p = p.replace("\\begin{split}", "\\begin{aligned}").replace("\\end{split}", "\\end{aligned}")
            p = re.sub(r"\\mbox(?![a-zA-Z])", r"\\text", p)
            p = m.fix(m.clean(p.strip()))
            p = mended(finished(p) if whole else p)
            if p:
                pieces.append(lead + p)
                lead = ""
            continue
        for i, words in enumerate(re.split(r"<br\s*/?>|\n", part)):
            if i > 0:
                close()
            words = words.strip()
            if not words:
                continue
            if re.fullmatch(r"[.,;:]+", words):
                if pieces:
                    pieces[-1] += words
                continue
            sign = re.fullmatch(r"(.*?)\s*(" + SIGN + r")", words, re.S)
            if sign:
                words = sign.group(1).strip()
            text = ""
            if words:
                # (a sentence, or figures outside a formula: not one formula)
                if len(words.split()) > 5 or not re.fullmatch(r"[A-Za-z ,.;:()\"-]+", words) or words.count('"') % 2:
                    return None
                text = "\\text{" + words + "}"
            if sign:
                lead += (text + " " if text else "") + sign.group(2) + " "
            else:
                pieces.append(text)
    close()
    if not lines or lead:
        return None
    t = lines[0] if len(lines) == 1 else m.as_block(lines)
    t = rows_closed(t)
    return t if m.plausible(t) else None


def rows_closed(t: str) -> str:
    """A bracket sized with \\left that closes in another row of the
    formula (or another cell) cannot be typeset: such a formula's brackets
    are written plain, at their own size."""
    if "\\\\" not in t and "&" not in t:
        return t
    # (rows inside rows, a matrix or cases in a line: left as they are)
    if re.search(r"\\begin\{(array|cases|[a-zA-Z]*matrix)\}", t):
        return t
    for row in re.split(r"\\\\|&", t):
        if len(re.findall(r"\\left(?![a-zA-Z])", row)) != len(re.findall(r"\\right(?![a-zA-Z])", row)):
            t = re.sub(r"\\(left|right)\s*\.", "", t)
            return re.sub(r"\\(left|right)(?![a-zA-Z])", "", t)
    return t


# ways of writing one thing, on top of what `canonical` takes for the same
SAME = [
    (r"\\mathscr", r"\\mathcal"),
    (r"\\star", "*"),
    (r"\\ast", "*"),
    (r"\\geqq?", r"\\ge"),
    (r"\\leqq?", r"\\le"),
    (r"\\neq", r"\\ne"),
    (r"\\varepsilon", r"\\epsilon"),
    (r"\\varphi", r"\\phi"),
    (r"\\xrightarrow", r"\\to"),
    (r"\\longrightarrow", r"\\to"),
    (r"\\(overset|mathop|limits|nolimits|mathsf|mathit|mathtt|textrm|textit|textsf)", ""),
    (r"\\dagger", "†"),
    (r"\\cdot", "·"),
    (r"\\(vert|mid)", "|"),
    (r"\\lbrack", "["),
    (r"\\rbrack", "]"),
    (r"\\(lim|max|min|sin|cos|tan|exp|log|ln|det|sup|inf|arg|dim|sinh|cosh|tanh|cot|sec|csc)", r"\1"),
]
BOLD = r"\\(mathbf|boldsymbol|bf|mathbit|pmb)(?![a-zA-Z])"


def labels_beside(t: str) -> str:
    """A label set over or under a sign, as an exponent or index of it:
    \\stackrel{a}{b} and \\overset{a}{b} are b^{a}, \\underset{a}{b} is
    b_{a}, \\xrightarrow[a]{b} is \\to_{a}^{b}."""
    found = list(re.finditer(r"\\(stackrel|overset|underset|xrightarrow)(?![a-zA-Z])", t))
    # (from the last: one inside another's label comes first)
    for f in reversed(found):
        k, under = f.end(), None
        if f.group(1) == "xrightarrow":
            low = re.compile(r"\s*\[([^\[\]]*)\]").match(t, k)
            if low:
                under, k = low.group(1), low.end()
            over = group_at(t, k)
            if over is None:
                continue
            new = "\\to" + ("_{" + under + "}" if under else "") + ("^{" + over[0] + "}" if over[0].strip() else "")
            t = t[: f.start()] + new + " " + t[over[1] :]
            continue
        label = group_at(t, k)
        base = group_at(t, label[1]) if label else None
        if base is None:
            continue
        t = t[: f.start()] + "{" + base[0] + "}" + ("_" if f.group(1) == "underset" else "^") + "{" + label[0] + "}" + t[base[1] :]
    return t


def loose_symbols(t: str, braces: bool = False) -> list:
    """The symbols of a reading, one by one, without its bold and without
    the ways of writing that differ between recognizers (see `loose`)."""
    t = re.sub(BOLD, "", t).replace('"', "")
    t = labels_beside(t)
    # (a matrix in its brackets, cases behind their brace; an array around
    # rows, with its columns: rows all the same)
    for name, (a, b) in {"pmatrix": "()", "bmatrix": "[]", "vmatrix": "||", "Bmatrix": ("\\{", "\\}"), "cases": ("\\{", ""), "matrix": ("", "")}.items():
        t = t.replace("\\begin{" + name + "}", a + "\\begin{array}").replace("\\end{" + name + "}", "\\end{array}" + b)
    for f in reversed(list(re.finditer(r"\\begin\{array\}", t))):
        cols = group_at(t, f.end())
        t = t[: f.start()] + " " + t[cols[1] if cols and t[f.end() :].lstrip().startswith("{") else f.end() :]
    t = t.replace("\\end{array}", " ")
    t = re.sub(r"\\not\s*\\in(?![a-zA-Z])", r"\\notin", t)
    t = re.sub(r"\\not\s*=", r"\\ne ", t)
    # (primes and an exponent in one group: "x^{\prime 2}" is "x'^{2}")
    t = re.sub(r"\^\s*\{\s*((?:\\prime\s*)+)([^{}]*[^{}\s][^{}]*)\}", lambda f: "'" * f.group(1).count("prime") + "^{" + f.group(2) + "}", t)
    # (a long arrow and a short one)
    t = re.sub(r"\\long(?=(left|right|maps)[a-z]*(?![a-zA-Z]))", r"\\", t)
    t = re.sub(r"\\Long(left|right)(?=[a-z]*arrow(?![a-zA-Z]))", lambda f: "\\" + f.group(1).capitalize(), t)
    # (an exponent before an index, or after it: the same)
    group = r"(\{[^{}]*\}|\\[a-zA-Z]+|[^\\{}\s])"
    t = re.sub(r"\^\s*" + group + r"\s*_\s*" + group, r"_\2^\1", t)
    for a, b in SAME:
        # (a command's name ends where its letters end)
        t = re.sub(a + (r"(?![a-zA-Z])" if a[-1].isalpha() or (a.endswith(")") and not a.endswith("$)")) else ""), b, t)
    return [tok for tok in m.canonical(t, braces) if tok not in ".,;"]


def loose(t: str) -> str:
    """A reading without its bold and without the ways of writing that
    differ between recognizers: letters and signs in order. A prime and an
    index on one letter in either order; "lim", "max" as words or commands;
    a label over an arrow as its exponent; rows in an array or not."""
    s = "".join(loose_symbols(t))
    # ("x'_i" and "x_i'": the same)
    s = s.replace("\\prime", "'")
    s = re.sub(r"('+)(_[A-Za-z0-9]|_\\[a-zA-Z]+)", r"\2\1", s)
    return s.replace("*", "")


def primed_sums(t: str):
    """For each sum sign of a reading: where it stands with its limits, and
    whether it has a prime (a sum that leaves terms out)."""
    out = []
    for f in re.finditer(r"\\sum(?![a-zA-Z])", t):
        k, primed = f.end(), False
        while True:
            # (the prime may hang on an empty group behind the limits)
            step = re.compile(r"\s*(?:\\(?:no)?limits)?\s*(?:\{\s*\}\s*(?=\^|'))?([_^'])").match(t, k)
            if not step:
                break
            if step.group(1) == "'":
                primed, k = True, step.end()
                continue
            limit = group_at(t, step.end())
            if limit is None:
                break
            if step.group(1) == "^" and re.fullmatch(r"\s*(\\prime\s*|')+", limit[0]):
                primed = True
            k = limit[1]
        # (or on the group the sum stands in with its limits)
        if t[: f.start()].rstrip().endswith("{") and re.match(r"\s*\}\s*'", t[k:]):
            primed = True
        out.append((f.start(), k, primed))
    return out


def with_sum_primes(first: str, second: str, other: str) -> str:
    """The other recognizer drops the prime of a sum sign, each time it
    reads the picture. Where the math recognizer read one twice, on the
    same sum of as many, the other reading's sum has it too."""
    mine, theirs = primed_sums(first), primed_sums(other)
    marks = [p for _, _, p in mine]
    if not any(marks) or len(theirs) != len(mine) or [p for _, _, p in primed_sums(second)] != marks:
        return other
    for (a, b, has), want in reversed(list(zip(theirs, marks))):
        if want and not has:
            other = other[:a] + "{" + other[a:b] + "}'" + other[b:]
    return other


def bolds(t: str) -> int:
    return len(re.findall(BOLD, t))


def misshapen(t: str) -> int:
    """How many arrays and matrices of a reading are not whole: rows of
    unequal length, more cells in a row than columns, or a row with
    nothing in it (the math recognizer writes "{{}}&{{}}" rows into a
    matrix now and then). Single empty cells are no fault: a diagonal
    matrix is printed with them."""
    n = 0
    for a in re.finditer(r"\\begin\{(array|[a-zA-Z]*matrix)\}(\{[^{}]*\})?(.*?)\\end\{\1\}", t, re.S):
        body = a.group(3)
        if "\\begin{" in body:
            continue
        rows = re.split(r"\\\\(?:\[[^\]]*\])?", body)
        if rows and not re.sub(r"[{}\s]", "", rows[-1]):
            rows = rows[:-1]
        cells = [r.split("&") for r in rows]
        blank = [all(not re.sub(r"[{}\s]|\\(?:quad|qquad|,|;|!)", "", c) for c in r) for r in cells]
        columns = len(re.findall(r"[lcr]", a.group(2) or ""))
        if len({len(r) for r in cells}) > 1 or any(blank) or (columns and max(map(len, cells), default=0) > columns):
            n += 1
    return n


def choose(first: str, second: str, other):
    """(the reading to write, or None for the first; how many symbols are in
    doubt: 0 when two recognizers agree)."""
    if other is None:
        n = m.difference(first, second) if second else 0
        # (the same formula twice, its matrix whole only the second time)
        whole = second and n == 0 and misshapen(first) and not misshapen(second)
        return (second if whole else None), n
    lo = loose(other)
    if loose(first) == lo:
        # (of readings that are the same formula, one whose matrix is whole
        # comes before one with an empty row or rows of unequal length)
        # (… where it has the bold letters too: rows of unequal length in
        # a set of lines do no harm, lost bold letters do)
        if misshapen(first):
            for t in (second, other):
                if t and loose(t) == lo and not misshapen(t) and bolds(t) >= bolds(first):
                    return t, 0
        return (other if bolds(other) > bolds(first) and misshapen(other) <= misshapen(first) else None), 0
    if second and loose(second) == lo:
        if misshapen(other) != misshapen(second):
            return (other if misshapen(other) < misshapen(second) else second), 0
        return (other if bolds(other) >= bolds(second) else second), 0
    return other, max(1, m.difference(first, other))


def text_lines(img: Image.Image) -> int:
    """How many lines of an equation a picture shows: its bands of ink a
    full line high, between bands at least 3 pixels high that are blank
    or all but blank. (Two lines set close have a comma's tail or a
    bracket's two strokes in the band between them, and 4 pixels of it
    where `rows` of the math recognizer's script asks for 5.) A lower
    band, the limits under a sum or a row of dots, is no line."""
    g = img.convert("L")
    w, h = g.size
    px = g.load()
    faint = [sum(px[x, y] < 160 for x in range(w)) <= 2 for y in range(h)]
    cuts, y = [], 0
    while y < h:
        if faint[y]:
            y0 = y
            while y < h and faint[y]:
                y += 1
            if y0 > 0 and y < h and y - y0 >= 3:
                cuts.append((y0 + y) // 2)
        else:
            y += 1
    bounds = [0] + cuts + [h]
    return sum(b - a >= m.FULL_LINE for a, b in zip(bounds, bounds[1:]))


def rows_of(t: str):
    """The lines of a reading that is a set of lines and nothing else
    (one block of rows; the rows of a matrix inside a line are not
    lines); None for a reading of one line."""
    f = re.fullmatch(r"\\begin\{(aligned|split|gathered|array|align\*?)\}(?:\{[^{}]*\})?(.*)\\end\{\1\}", t.strip(), re.S)
    if not f:
        return None
    body = f.group(2)
    rows, depth, start, i = [], 0, 0, 0
    while i < len(body):
        if body.startswith("\\begin{", i):
            depth += 1
        elif body.startswith("\\end{", i):
            depth -= 1
            if depth < 0:
                return None
        elif body.startswith("\\\\", i):
            if depth == 0:
                rows.append(body[start:i])
                start = i + 2
            i += 2
            continue
        elif body[i] == "\\":
            i += 2
            continue
        i += 1
    rows.append(body[start:])
    rows = [r.replace("&", " ") for r in rows if r.replace("&", "").strip()]
    return rows if len(rows) >= 2 else None


def line_ends(t: str):
    """Where a line of the formula `t` can end: before each piece of it
    that stands in no braces, in no bracket sized with \\left, in no
    matrix, and is not the index, the exponent or the argument of the
    piece before."""
    depth, i = 0, 0
    while i < len(t):
        c = t[i]
        f = re.compile(r"\\([a-zA-Z]+|.)", re.S).match(t, i)
        name = f.group(1) if f else ""
        if name in ("right", "end"):
            depth -= 1
        if i > 0 and depth == 0 and c not in "{}_^'& \n" and t[:i].rstrip()[-1:] not in ("_", "^", ""):
            yield i
        if name in ("left", "begin"):
            depth += 1
        elif name == "right":
            # (the bracket it closes with is its own)
            g = re.compile(r"\s*(\\[a-zA-Z]+|\\.|.)", re.S).match(t, f.end())
            i = g.end() if g else f.end()
            continue
        elif name == "end":
            g = re.compile(r"\{[^{}]*\}").match(t, f.end())
            i = g.end() if g else f.end()
            continue
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
        i = f.end() if f else i + 1


def in_lines(t: str, rows):
    """`t`, a reading in one line, cut into lines as `rows` are, the lines
    of another reading of the same picture: each line ends where what
    stands before it says most nearly what the other reading's lines up
    to there say (of places that say the same, the last: a comma stays on
    its line). None if a line then differs from the other reading's by
    more than a symbol in seven."""
    import difflib

    def apart(a: list, b: list) -> int:
        ops = difflib.SequenceMatcher(None, a, b, autojunk=False).get_opcodes()
        return sum(max(i2 - i1, j2 - j1) for op, i1, i2, j1, j2 in ops if op != "equal")

    def symbols(x: str) -> list:
        # (symbols, not letters: a command's name is one of them; a prime
        # before an index or after it, as in `loose`)
        found = []
        for s in loose_symbols(x):
            if s == "*":
                continue
            found.append("'" if s == "\\prime" else s)
            k = len(found) - 3
            if k >= 0 and found[k + 1] == "_" and found[k] == "'":
                while k >= 0 and found[k] == "'":
                    k -= 1
                primes = found[k + 1 : -2]
                found[k + 1 :] = found[-2:] + primes
        return found

    places = [(p, symbols(t[:p])) for p in line_ends(t)]
    cuts = []
    for j in range(1, len(rows)):
        said = symbols(" ".join(rows[:j]))
        later = [(apart(head, said), -p) for p, head in places if not cuts or p > cuts[-1]]
        if not later:
            return None
        cuts.append(-min(later)[1])
    space = r"(?:\\q?quad(?![a-zA-Z])|\\[ ,;:!]|~|\s)+"
    lines = []
    for a, b in zip([0] + cuts, cuts + [len(t)]):
        lines.append(re.sub("^" + space + "|" + space + "$", "", t[a:b]))
    for line, row in zip(lines, rows):
        said = symbols(row)
        if not line or apart(symbols(line), said) > max(2, 0.15 * len(said)) or not m.plausible(line):
            return None
    return m.as_block(lines)


STOP = re.compile(r"\s*(?:\\text\{\s*[.,;]\s*\}|[.,;])\s*(?:</math>)?\s*$")


def ends_in_mark(img: Image.Image) -> bool:
    """Does the picture end in a comma or a full stop: is its last piece
    (the dark columns at its right end, up to the first blank one) no
    wider than 4 pixels, no higher than 8, in one piece, and in the lower
    half of the line? The last letter, bracket or figure is larger or
    stands higher, and so does the 2 of a small fraction."""
    g = img.convert("L")
    w, h = g.size
    px = g.load()
    dark = [[y for y in range(h) if px[x, y] < 128] for x in range(w)]
    rows = [y for col in dark for y in col]
    x = w - 1
    while x >= 0 and not dark[x]:
        x -= 1
    if x < 0:
        return False
    piece, x1 = [], x
    while x >= 0 and dark[x]:
        piece.extend(dark[x])
        x -= 1
    top, height = min(rows), max(rows) - min(rows) + 1
    # (in one piece from top to bottom: the dot of an index i stands apart)
    whole = len(set(piece)) == max(piece) - min(piece) + 1
    return x1 - x <= 4 and max(piece) - min(piece) < 8 and min(piece) - top >= 0.45 * height and whole


def without_unseen_stop(img: Image.Image, written: str, raw: str):
    """A comma or full stop at the end of a reading that the picture does
    not show: the math recognizer ends a formula with one where the
    picture has a faint speck at its edge, or nothing (a formula in a
    sentence then had "1/2, particle", or a full stop in mid-sentence).
    Taken off where the other recognizer read none either and the picture
    does not end in a small low mark (`ends_in_mark`); formulas of one
    line only, without rows or cases, whose end is the end of the picture.
    None where the reading stays."""
    if not STOP.search(written) or STOP.search(raw.strip()) or "\\begin" in written or "\\\\" in written:
        return None
    if ends_in_mark(img):
        return None
    # (and the space set before it, "\\ ." or "\\,")
    cut = re.sub(r"(?:\\[ ,;:!]|\\q?quad(?![a-zA-Z])|~|\s)+$", "", re.sub(r"(?:\\text\{\s*[.,;]\s*\}|[.,;])\s*$", "", written) + " ")
    return cut if cut.strip() and m.plausible(cut) else None


def thin_pieces(img: Image.Image):
    """The pieces of ink of an equation picture that may be a letter like
    l or I, a digit 1 or a bracket: (x, y, width, height, ink weights
    0..1 of the piece alone), in the picture's own pixels. None without
    OpenCV."""
    try:
        import cv2
        import numpy as np
    except ImportError:
        return None
    a = 255 - np.array(img.convert("L")).astype(np.int32)
    n, labels, stats, _ = cv2.connectedComponentsWithStats((a > 60).astype(np.uint8), 8)
    out = []
    for k in range(1, n):
        x, y, w, h, _ = (int(v) for v in stats[k])
        if h >= 6 and w <= 0.7 * h:
            ink = np.where(labels[y : y + h, x : x + w] == k, a[y : y + h, x : x + w], 0) / 255.0
            out.append((x, y, w, h, ink))
    return out


def stem_shape(ink):
    """Of a thin piece of ink: how far its top rows and its bottom rows
    reach left and right of the (slanting) stem through its middle rows,
    how far it leans over its height (+: its top to the right), and the
    width of its widest middle row. In pixels."""
    import numpy as np

    h, w = ink.shape
    ys, xs = np.arange(h), np.arange(w)
    centre = (ink * xs).sum(1) / (ink.sum(1) + 1e-6)
    mid = slice(h // 4, h - h // 4)
    a, b = np.polyfit(ys[mid], centre[mid], 1)
    reach = []
    end = max(1, h // 6)
    for rows in (range(0, end + 1), range(h - 1 - end, h)):
        left = right = 0.0
        for y in rows:
            c = a * y + b
            for x in range(w):
                v = ink[y, x]
                if v > 0.2:
                    left, right = max(left, (c - x) * v), max(right, (x - c) * v)
        reach += [left, right]
    widest = max(ink[y].sum() for y in range(h // 4, h - h // 4))
    return reach + [-a * (h - 1), widest]


def ell_or_eye(piece):
    """"l" for a piece shaped like an italic l (a slanting stroke with a
    small serif at its top left and a hook to the right at its foot), "I"
    for an italic capital I (serifs to both sides at top and foot), "?"
    for another slanting stroke, None for what is no slanting stroke of a
    letter's height (an upright 1, a bar, a bracket, a wider letter).
    Measured on the books' equation pictures at 96 dpi, where a script l
    is 8 pixels high: the two recognizers read such an l as I, 1 or J."""
    x, y, w, h, ink = piece
    if not (7 <= h <= 13 and 2 <= w <= 0.65 * h):
        return None
    top_left, top_right, foot_left, foot_right, lean, widest = stem_shape(ink)
    if widest > 2.2 or lean < 1.0:
        return None
    if top_right <= 0.2 and foot_left <= 0.2 and foot_right >= 0.3 and top_left >= 0.15:
        return "l"
    if min(top_right, foot_left) >= 0.25 and min(top_left, foot_right) >= 0.2:
        return "I"
    return "?"


# a bare letter I of a formula (not in a bold, upright or text group)
BARE_I = re.compile(r"(?<![\\a-zA-Z])I(?![a-zA-Z])")
# a superscript (I), (1) or (l): ^{(l)}, ^(l)
SCRIPT_PAREN = re.compile(r"(\^\s*\{?\s*\(\s*)(I|1|l)(\s*\)\s*\}?)")
UPRIGHT_GROUP = re.compile(r"\\(?:mathbf|mathrm|text|textrm|textbf|boldsymbol|bm|pmb|operatorname|mathsf|mathtt|bf|rm)(?![a-zA-Z])")


def in_upright_group(t: str, at: int) -> bool:
    """Is the character at `at` inside the braces of \\mathbf{…},
    \\mathrm{…}, \\text{…} or the like (where an I is a Roman numeral or
    an upright letter)?"""
    depth, groups = 0, []
    pending = False
    i = 0
    while i < at:
        g = UPRIGHT_GROUP.match(t, i)
        if g:
            pending = True
            i = g.end()
            continue
        c = t[i]
        if c == "\\":
            i += 2
            continue
        if c == "{":
            depth += 1
            if pending:
                groups.append(depth)
            pending = False
        elif c == "}":
            if groups and groups[-1] == depth:
                groups.pop()
            depth -= 1
        elif not c.isspace():
            pending = False
        i += 1
    return bool(groups)


def ells_by_picture(img: Image.Image, t: str):
    """The reading with the italic l's of the picture that it gives as I or
    1 written as l again, or None where it stays. Two cases, both decided
    by the shapes of the letters in the picture (`ell_or_eye`):

    - a superscript in brackets, b^{(I)} or C_k^{(1)}: where every letter
      that stands between brackets in the picture is an l, and there are
      as many as the reading has such superscripts;
    - a bare I, P_I: where the picture has no piece shaped like an I and
      at least as many shaped like an l as the reading has l's and I's.

    The interaction-picture U_I, an I_1 and the like keep their I: the
    picture shows the serifs."""
    pieces = thin_pieces(img)
    if not pieces:
        return None
    kinds = [ell_or_eye(p) for p in pieces]
    out = t

    # (a piece between two brackets: a thin piece left of it and one right
    # of it, as high as it at least, no more than 3 pixels away; or one of
    # them, the other run into the letter before it, for a piece of a
    # script's size level with the top of its bracket)
    def bracketed(i):
        x, y, w, h, _ = pieces[i]
        left = right = level = False
        for j, (x2, y2, w2, h2, _) in enumerate(pieces):
            if j == i or h2 < h or y2 > y + 1 or y2 + h2 < y + h - 1 or w2 > 0.5 * h2:
                continue
            near = False
            if 0 <= x - (x2 + w2) <= 3:
                left = near = True
            if 0 <= x2 - (x + w) <= 3:
                right = near = True
            if near and y - y2 <= 2:
                level = True
        return (left and right) or ((left or right) and level and h <= 9)

    inside = [kinds[i] for i in range(len(pieces)) if 6 <= pieces[i][3] <= 13 and bracketed(i)]
    scripts = [m_ for m_ in SCRIPT_PAREN.finditer(out)]
    wrong = [s for s in scripts if s.group(2) != "l"]
    if wrong and inside and all(k == "l" for k in inside) and len(inside) >= len(scripts):
        out = SCRIPT_PAREN.sub(lambda s: s.group(1) + "l" + s.group(3), out)

    bare = [b for b in BARE_I.finditer(out) if not in_upright_group(out, b.start())]
    if bare and "I" not in kinds:
        ells = len([b for b in re.finditer(r"(?<![\\a-zA-Z])l(?![a-zA-Z])", out) if not in_upright_group(out, b.start())])
        if kinds.count("l") >= ells + len(bare):
            for b in reversed(bare):
                out = out[: b.start()] + "l" + out[b.end() :]
    return out if out != t else None


def with_seen_stop(img: Image.Image, written: str, raw: str):
    """The full stop or comma at the end of a formula that the other
    recognizer read and the reading written lacks, where the picture ends
    in such a mark (`ends_in_mark`): the math recognizer drops it now and
    then ("l = 0, 1, 2, …." came out without its full stop). None where
    the reading stays."""
    if "\\begin{array}" in written:
        return None
    # (what it ends in, behind closing braces and the end of its rows)
    tail = re.sub(r"(?:\s|\}|\\end\{[a-z]+\*?\}|\\\\)+$", "", written)
    # (three stops are an ellipsis, not its full stop)
    if re.search(r"[.,;:]$", tail) and not re.search(r"(?<!\.)\.\.\.$", tail):
        return None
    end = re.search(r"([.,;])\s*(?:</math>)?\s*$", raw.strip())
    if not end or raw.strip().endswith("...</math>") or not ends_in_mark(img):
        return None
    stop = end.group(1)
    # (inside a last row or an aligned block: before its \end)
    closing = re.search(r"\s*\\end\{(?:aligned|split|gathered|align\*?)\}\s*$", written)
    if closing:
        return written[: closing.start()] + stop + "\n" + written[closing.start() :].lstrip()
    return written + stop


def set_in_lines(img: Image.Image, written: str, readings):
    """A formula of several lines written as one line, set in its lines
    again: the picture shows as many lines as another reading of it has
    (`readings`: all readings of the picture), and the reading written can
    be cut as that one is. Where both recognizers read the same formula,
    the lines of the one are lost with the choice of the other; and the
    math recognizer runs lines together that stand close, or that hold
    matrices. None where there is nothing to mend."""
    if rows_of(written) is not None:
        return None
    seen = None
    for other in readings:
        rows = rows_of(other) if other else None
        if rows is None:
            continue
        if seen is None:
            seen = text_lines(img)
        if len(rows) != seen:
            continue
        cut = in_lines(written, rows)
        if cut is not None:
            return cut
    return None


def page_reader(state: dict):
    """The page reader's recognizer, loaded when first needed."""
    if "rec" not in state:
        from surya.foundation import FoundationPredictor
        from surya.recognition import RecognitionPredictor

        tell("loading", 0, 1)
        state["rec"] = RecognitionPredictor(FoundationPredictor())
        state["rec"].disable_tqdm = True
        tell("loading", 1, 1)
    return state["rec"]


def code_lines(raw: str):
    """The lines of program text in what the recognizer gave (it may mark
    the ends of lines with <br>)."""
    import html

    t = html.unescape(re.sub(r"<br\s*/?>", "\n", raw))
    return [line.strip() for line in t.splitlines() if line.strip()]


def set_in(img: Image.Image, lines):
    """The lines of program text, each set in as far as it is in the
    picture (the recognizer gives them all from the margin; in some
    languages the indent is part of the program). Program text is set in
    type of one width: the lines stand at one pitch, and each is as wide
    as its letters are many. Where the picture does not bear that out
    (an empty line in it, a line read short), the lines stay as read."""
    g = img.convert("L")
    w, h = g.size
    px = g.load()
    dark = [[x for x in range(w) if px[x, y] < 190] for y in range(h)]
    rows = [y for y in range(h) if dark[y]]
    if not rows or len(lines) < 2:
        return lines
    top, pitch = rows[0], (rows[-1] + 1 - rows[0]) / len(lines)
    edges = []
    for i in range(len(lines)):
        # (the middle of the line's height: clear of its neighbours)
        a = int(top + (i + 0.25) * pitch)
        b = max(a + 1, int(top + (i + 0.75) * pitch))
        xs = [x for y in range(a, min(b, h)) for x in dark[y]]
        if not xs:
            return lines
        edges.append((min(xs), max(xs) + 1))
    widths = sorted((r - l) / len(t) for (l, r), t in zip(edges, lines) if len(t) >= 8)
    if not widths:
        return lines
    cw = widths[len(widths) // 2]
    if any(abs((r - l) - len(t) * cw) > max(1.5 * cw, 0.1 * len(t) * cw) for (l, r), t in zip(edges, lines)):
        return lines
    left = min(l for l, _ in edges)
    ins = [round((l - left) / cw) for l, _ in edges]
    return [" " * n + t for n, t in zip(ins, lines)] if max(ins) <= 40 else lines


def read_code(files, dst, state: dict):
    """Program code (what the plain-text reader gave stands in NAME.tex
    under "%CODE"): the page reader's recognizer reads such text far
    better — the plain reader takes named characters like \\[Psi] apart.
    Its reading is written to NAME.best where it is program text too and
    about as long as the plain reader's; what it gave is kept as
    NAME.surya-code, so each picture is read once."""
    if not files:
        return
    rec = page_reader(state)
    better = 0
    for n, f in enumerate(files):
        plain = (dst / f"{f.stem}.tex").read_text().split("\n", 1)[1]
        size = len(re.sub(r"\s", "", plain))
        raw = ""
        for scale in (2, 3):
            img = prepared(f, scale)
            p = rec(images=[img], bboxes=[[[0, 0, img.width, img.height]]], task_names=["block_without_boxes"], math_mode=False, max_tokens=1024)[0]
            raw = "\n".join(line.text for line in p.text_lines)
            lines = code_lines(raw)
            text = "\n".join(lines)
            got = len(re.sub(r"\s", "", text))
            if not re.search(r"</?[a-z]+\d?>", text) and m.looks_like_code(text) and m.balanced(text) and 0.8 * size <= got <= 1.25 * size:
                (dst / f"{f.stem}.best").write_text("%CODE\n" + "\n".join(set_in(Image.open(f), lines)) + "\n")
                better += 1
                break
        (dst / f"{f.stem}.surya-code").write_text(raw + "\n")
        tell("comparing", n + 1, len(files))
    print(f"  {better} of {len(files)} pieces of program code are written as the page reader's recognizer read them", file=sys.stderr, flush=True)


def read(files, dst, ext: str, scale: int, state: dict):
    """Read the pictures with the page reader's recognizer, enlarged
    `scale` times; what it gives is kept as NAME.`ext`."""
    if not files:
        return
    rec = page_reader(state)
    tell("comparing", 0, len(files))
    for i in range(0, len(files), BATCH):
        part = files[i : i + BATCH]
        imgs = [prepared(f, scale) for f in part]
        preds = rec(
            images=imgs,
            bboxes=[[[0, 0, im.width, im.height]] for im in imgs],
            task_names=["block_without_boxes"] * len(imgs),
            math_mode=True,
            max_tokens=1024,
        )
        for f, p in zip(part, preds):
            (dst / f"{f.stem}.{ext}").write_text(" ".join(line.text for line in p.text_lines) + "\n")
        tell("comparing", min(i + BATCH, len(files)), len(files))


# ---------------------------------------------------------------------------
# Equations of a scanned book: the page reader read each on its page, the
# math recognizer read its picture, and where the two differ the page
# reader's recognizer reads the picture alone, twice (enlarged two and
# three times). Symbol by symbol the three are heard.

# The rules the vote is made by, on the first line of NAME.vote (keep in
# step with ocr.rs).
VOTE = "vote 1"

# One symbol that the page reader gives on its page and the math
# recognizer gives otherwise, where the math recognizer is right nearly
# every time (counted on two books, 2,500 equations compared with their
# pages by hand: 80 of 86, 15 of 15, 12 of 12, 20 of 20, 12 of 12, 7 of
# 7): taken without the vote. (before, as read, to take)
PAIRS = [
    ("_", "i", "j"),
    ("_", "l", "I"),
    ("", "\\approx", "\\simeq"),
    ("\\hat", "\\rho", "p"),
    ("\\hat", "\\jmath", "J"),
    ("", "\\mathring", "\\dot"),
]


# Names the comparison writes for other names of the same sign (see
# `canonical` and `SAME`): they are commands too, when `apart` looks for
# the name a run of letters begins with.
WRITTEN = {"\\to", "\\mathcal", "\\frac", "\\int", "\\Longrightarrow", "\\ge", "\\le", "\\ne", "\\epsilon", "\\phi", "\\theta", "\\vec", "\\dots", "\\B", "\\notin", "\\Rightarrow", "\\Leftarrow"}


def apart(symbols: list, names: set) -> list:
    """The comparison's symbols with each command by itself: it takes the
    spaces out before it cuts, so a command and the letters behind it
    come as one ("\\hatA", "\\tof"). `names`: the commands the readings
    are written with."""
    out = []
    for tok in symbols:
        if tok.startswith("\\") and len(tok) > 2 and tok not in names:
            head = max((n for n in names if tok.startswith(n)), key=len, default=None)
            if head:
                out.append(head)
                out.extend(tok[len(head) :])
                continue
        out.append(tok)
    return out


def symbol_places(t: str, symbol: str) -> list:
    """Where a symbol stands in a reading as it is written: each letter,
    figure or sign, each command by its whole name."""
    return [f.span() for f in re.finditer(r"\\[a-zA-Z]+|\\.|\S", t) if f.group(0) == symbol]


def voted(first: str, second: str, others: list):
    """The first reading with the single symbols replaced that the vote
    goes against: those the second reading and both readings of the
    picture alone give otherwise, at the same place, and the pairs of
    `PAIRS`. Only one symbol for one: a symbol the first reading has and
    the others miss stays (they miss more than they see: an arrow over a
    letter, a minus sign), and so does a run of symbols read another way.
    None where nothing is replaced, or where a place cannot be told in
    the reading as written."""
    import difflib

    names = set(WRITTEN)
    for t in [first, second] + [o for o in others if o]:
        names.update(re.findall(r"\\[a-zA-Z]+", t))
    symbols = lambda t: apart(loose_symbols(t), names)
    f, s = symbols(first), symbols(second)
    if not f or not s:
        return None

    def hunks(b):
        return {(i1, i2): tuple(b[j1:j2]) for op, i1, i2, j1, j2 in difflib.SequenceMatcher(None, f, b, autojunk=False).get_opcodes() if op != "equal"}

    seen = [hunks(symbols(o)) for o in others if o]
    edits = []
    for (i1, i2), to in sorted(hunks(s).items()):
        if i2 - i1 != 1 or len(to) != 1:
            continue
        was, to = f[i1], to[0]
        before = f[i1 - 1] if i1 else ""
        after = f[i2] if i2 < len(f) else ""
        paired = any(w == was and t == to and (not b or b == before) for b, w, t in PAIRS)
        # ("i → f", from the first state to the last: an i)
        if paired and was == "i" and after in ("\\to", "\\rightarrow"):
            paired = False
        agreed = len(seen) >= 2 and all(h.get((i1, i2)) == (to,) for h in seen)
        # (one sign, a wide and a narrow form of it: as the first reading has it)
        same = any({was, to} == pair for pair in ({"\\widetilde", "\\tilde"}, {"\\widehat", "\\hat"}, {"\\overline", "\\bar"}, {"\\Longrightarrow", "\\Rightarrow"}, {"\\Longleftarrow", "\\Leftarrow"}))
        if not (paired or agreed) or same:
            continue
        # (the place in the reading as written: the symbol's nth standing)
        nth = f[:i1].count(was)
        places = symbol_places(first, was)
        if len(places) != f.count(was) or not re.fullmatch(r"\\[a-zA-Z]+|[^\\\s{}&]", to):
            return None
        edits.append((places[nth], to))
    if not edits:
        return None
    out = first
    for (a, b), to in reversed(edits):
        # (a command's name ends where its letters end)
        gap = " " if to[-1].isalpha() and to.startswith("\\") and out[b : b + 1].isalpha() else ""
        out = out[:a] + to + gap + out[b:]
    return out


def vote(src: Path, dst: Path):
    """For each picture NAME.png of an equation whose two readings differ
    (NAME.verify says "check"): NAME.vote, with the rules on its first
    line, "ok" or "check N" on its second (how many symbols the reading
    now written and the second one still differ in), and under them the
    reading to write where it is not the first."""
    files = []
    for f in sorted(src.glob("*.png")):
        tex, verify, done = dst / f"{f.stem}.tex", dst / f"{f.stem}.verify", dst / f"{f.stem}.vote"
        if not tex.exists() or tex.read_text().startswith("%") or not verify.exists() or not verify.read_text().startswith("check"):
            continue
        if done.exists() and done.read_text().splitlines()[:1] == [VOTE]:
            continue
        files.append(f)
    if not files:
        return
    state = {}
    read([f for f in files if not (dst / f"{f.stem}.surya").exists()], dst, "surya", 2, state)
    read([f for f in files if not (dst / f"{f.stem}.surya3").exists()], dst, "surya3", 3, state)
    changed = 0
    for f in files:
        first = (dst / f"{f.stem}.tex").read_text().strip()
        s = dst / f"{f.stem}.second"
        second = s.read_text().strip() if s.exists() else ""
        others = [as_latex((dst / f"{f.stem}.{ext}").read_text()) if (dst / f"{f.stem}.{ext}").exists() else None for ext in ("surya", "surya3")]
        best = voted(first, second, others) if second else None
        n = m.difference(best or first, second) if second else 0
        (dst / f"{f.stem}.vote").write_text(VOTE + "\n" + ("ok\n" if n == 0 else f"check {n}\n") + (best + "\n" if best else ""))
        changed += best is not None
    print(f"  {changed} of {len(files)} equations read differently by the two readers have symbols taken by the vote of three readings", file=sys.stderr, flush=True)


# ---------------------------------------------------------------------------
# Equations built from the letters of a PDF's page (a TeX book): a second
# reading, by the recognizer, of the place on the page each was built from.

PLACES = "places 17"
# pixels of a cut-out for each pixel of the page reader's measure (it has
# 1.5 to a point: 216 dots to the inch, twice the size of an ebook's pictures)
ZOOM = 2.0


def tidy(t: str) -> str:
    """The ways of writing in which the LaTeX built by rule differs from a
    recognizer's: a space before a bracket (which made "u ( x )" at a
    line's end look like an equation's number), the ångström, the
    variants of Greek letters (the page's letter is the one that counts),
    a root sign left bare, dots, a bullet in front."""
    # (a forced space first: "\ |" must not become the double bar "\|")
    t = re.sub(r"(?<!\\)((?:\\\\)*)\\\s", r"\1 ", t)
    t = re.sub(r"\s+(?=[()\[\]|,.;:!])", "", t)
    t = t.replace("˚ A", "Å").replace("˚A", "Å")
    t = re.sub(r"\\mathring\s*\{?\s*A\s*\}?", "Å", t)
    t = re.sub(r"\\text\s*\{\s*Å\s*\}", "Å", t)
    t = t.replace("ℑ", "\\Im ").replace("ℜ", "\\Re ")
    t = re.sub(r"\\var(phi|epsilon|theta|rho)(?![a-zA-Z])", r"\\\1", t)
    t = re.sub(r"\\surd(?![a-zA-Z])", r"\\sqrt", t)
    t = re.sub(r"\.\s*\.\s*\.", r"\\dots ", t)
    t = re.sub(r"^\s*(\\bullet|•)\s*", "", t)
    # (a letter with a stroke through it, as the rules write it and as a
    # recognizer does)
    t = re.sub(r"\{\s*([^{}]+?)\s*\\!\\!\\!/\s*\}", r"\\not \1 ", t)
    t = re.sub(r"\\(slashed|cancel)(?![a-zA-Z])", r"\\not", t)
    # (… and as it writes it without the braces: "\partial \!\!\!/", two
    # or three steps back)
    t = re.sub(r"(\\[a-zA-Z]+|[A-Za-z])\s*(?:\\!\s*){2,3}/", r"\\not \1 ", t)
    # (… which is the page's to say: the recognizer often reads p̸ as p.
    # Not the stroke of a sign: "=" and "≠" are two formulas)
    t = re.sub(r"\\not\s*\{?\s*(?=[A-Za-z]|\\(?:alpha|beta|gamma|delta|epsilon|varepsilon|partial|nabla|sigma|pi|mu|nu|kappa|lambda|xi|eta|zeta|theta|rho|tau|phi|varphi|chi|psi|omega|ell|Gamma|Delta|Sigma|Pi|Phi|Psi|Omega|Lambda)(?![a-zA-Z]))", " ", t)
    # (the 1 with a doubled stem, as a sign and by its commands)
    t = re.sub(r"\\(mathbb|mathbbm|mathds)\s*(\{\s*1\s*\}|1)", "𝟙", t)
    # (… which the recognizer often reads as a plain 1: the page's to say)
    t = t.replace("𝟙", "1")
    # (a Greek capital as a letter and by its name)
    for letter, name in zip("ΓΔΘΛΞΠΣΥΦΨΩ", ("Gamma", "Delta", "Theta", "Lambda", "Xi", "Pi", "Sigma", "Upsilon", "Phi", "Psi", "Omega")):
        t = t.replace(letter, "\\" + name + " ")
    # (a bar in the middle of a bracket, as tall as the bracket or not)
    t = re.sub(r"\\middle(?![a-zA-Z])", "", t)
    # (so is the stroke through the stem of a d, which it reads as d)
    t = t.replace("đ", "d")
    # (a prime before the index "parallel" or after it: the same, and told
    # here, before that index is written as two bars)
    t = re.sub(r"((?:\^\s*\{\s*(?:\\prime\s*)+\}|')+)\s*(_\s*\{?\s*\\(?:parallel|perp)\s*\}?)", r"\2\1", t)
    # (the double bar of a norm, three ways; three integral signs, two; a
    # heavy dot between two vectors and a light one)
    # (… not the bar of a ket that begins a row: "\\\\ |b>" is a row's end
    # and a bar)
    t = re.sub(r"\\parallel(?![a-zA-Z])|(?<!\\)((?:\\\\)*)\\\||\\Vert(?![a-zA-Z])|\\lVert(?![a-zA-Z])|\\rVert(?![a-zA-Z])", lambda f: (f.group(1) or "") + "||", t)
    # (a colon by its command; an angle bracket written "<" or ">" behind
    # a size: "\\right>" closes a ket)
    t = re.sub(r"\\colon(?![a-zA-Z])", ":", t)
    t = re.sub(r"(\\(?:left|right|big|Big|bigg|Bigg)[lrm]?)\s*>", r"\1\\rangle ", t)
    t = re.sub(r"(\\(?:left|right|big|Big|bigg|Bigg)[lrm]?)\s*<", r"\1\\langle ", t)
    t = re.sub(r"\\iiint(?![a-zA-Z])", r"\\int\\int\\int ", t)
    t = re.sub(r"\\bullet(?![a-zA-Z])", r"\\cdot ", t)
    # (a wide accent and a narrow one; the sun's sign in two sizes; "it
    # follows" in two spellings; the ohm sign for Ω; a frame around the
    # whole, which the rules do not draw)
    t = re.sub(r"\\wide(tilde|hat)(?![a-zA-Z])", r"\\\1", t)
    t = re.sub(r"\\overline(?![a-zA-Z])", r"\\bar", t)
    t = re.sub(r"\\bigodot(?![a-zA-Z])", r"\\odot", t)
    t = re.sub(r"\\implies(?![a-zA-Z])", r"\\Rightarrow ", t)
    t = re.sub(r"\\impliedby(?![a-zA-Z])", r"\\Leftarrow ", t)
    t = re.sub(r"\\iff(?![a-zA-Z])", r"\\Leftrightarrow ", t)
    t = t.replace("\u2126", "\\Omega ")
    t = re.sub(r"\\boxed(?![a-zA-Z])", " ", t)
    # (bold by another command, which the comparison does not count: the
    # PDF's font says what is bold; a brace by its name)
    t = re.sub(r"\\bm(?![a-zA-Z])", " ", t)
    t = re.sub(r"\\lbrace(?![a-zA-Z])", r"\\{", t)
    t = re.sub(r"\\rbrace(?![a-zA-Z])", r"\\}", t)
    # (a row of "and so on" under a matrix, one in each column: how many
    # there are, the recognizer does not count)
    t = re.sub(r"(?:\\(?:dots|cdots|ldots)(?![a-zA-Z])\s*&?\s*){2,}", r"\\dots ", t)
    # (a script letter is the page's to say: the recognizer reads 𝒜 as A;
    # so is a Fraktur one, which it also reads as a script letter)
    # (a blank in its place: "\\mu}\\mathfrak{D}" must not become "\\muD")
    t = re.sub(r"\\(mathcal|cal|mathscr|mathfrak|frak)(?![a-zA-Z])", " ", t)
    return re.sub(r"\\(quad|qquad)(?![a-zA-Z])", " ", t)


# what says how a formula's signs stand to each other, and is no sign itself
STRUCTURE = {"^", "_", "\\frac", "\\beginarray", "\\endarray", "\\hline", "\\B", "\\over", ".", ",", ";", "\\begin", "\\end"}


def signs(t: str):
    """The letters and signs of a formula, each with how often it occurs:
    brackets and bars too, but not what only orders them (an exponent's
    "^", a fraction's command, the rows of an array)."""
    import collections

    return collections.Counter(tok for tok in m.canonical(tidy(t)) if tok not in STRUCTURE)


COLUMNS = r"\\begin\{(pmatrix|bmatrix|Bmatrix|vmatrix|Vmatrix|matrix|smallmatrix|cases|array)\}"


def shape(t: str):
    """The matrices, cases and arrays of a formula: of each, how many rows
    and how many cell marks. And how many fractions it has whose two
    halves are fractions themselves. The recognizer reads two rows of
    fractions between brackets as one such fraction of fractions: a
    reading with other matrices than the rules built, or more of those
    fractions, is not taken unseen."""
    grids = []
    for f in re.finditer(COLUMNS, t):
        end = t.find("\\end{" + f.group(1) + "}", f.end())
        body = t[f.end() : end if end > 0 else len(t)]
        grids.append((body.count("\\\\") + 1, body.count("&")))
    fraction = r"\\[td]?frac(?![a-zA-Z])"

    def leads(half: str) -> bool:
        # (a half that is a fraction: with its sign, in its brackets)
        return re.match(r"[\s\-+({\[]*(\\left\s*[(\[]\s*)?" + fraction, half) is not None

    stacked = 0
    for f in re.finditer(fraction, t):
        top = group_at(t, f.end())
        under = group_at(t, top[1]) if top else None
        stacked += bool(top and under and leads(top[0]) and leads(under[0]))
    return sorted(grids), stacked


def marks(t: str):
    """What only the page can say of a formula's letters, and the comparison
    does not count: script letters, a stroke through a letter, which of its
    two shapes a Greek letter has. A reading that has other marks than the
    rules' formula is not written in its place: the marks would be lost."""
    t = re.sub(r"\{\s*([^{}]+?)\s*\\!\\!\\!/\s*\}", r"\\not \1 ", t)
    t = re.sub(r"\\not\s*\{?\s*=", "", t)
    count = lambda pattern: len(re.findall(pattern, t))
    out = {
        "doubled": len(re.findall(r"\\(mathbb|mathbbm|mathds)\s*(\{\s*1\s*\}|1)|𝟙", t)),
        "script": count(r"\\(mathcal|cal|mathscr)(?![a-zA-Z])"),
        "fraktur": count(r"\\(mathfrak|frak)(?![a-zA-Z])"),
        "stroke": count(r"\\(slashed|cancel|not)(?![a-zA-Z])") + t.count("đ"),
    }
    for letter in ("phi", "epsilon", "theta", "rho"):
        out[letter] = count(r"\\var" + letter + r"(?![a-zA-Z])")
    return out


def with_shapes(rule: str, other: str) -> str:
    """The recognizer's reading with each Greek letter in the shape the
    page has it, where the rules' formula has the letter in one shape
    only: which of the two it is, the PDF names and the recognizer guesses."""
    for letter in ("phi", "epsilon", "theta", "rho"):
        curly, plain = r"\\var" + letter + r"(?![a-zA-Z])", r"\\" + letter + r"(?![a-zA-Z])"
        has_curly, has_plain = re.search(curly, rule) is not None, re.search(plain, rule) is not None
        if has_plain and not has_curly:
            other = re.sub(curly, lambda _: "\\" + letter, other)
        elif has_curly and not has_plain:
            other = re.sub(plain, lambda _: "\\var" + letter, other)
    return other


def same_formula(a: str, b: str) -> bool:
    try:
        return loose(tidy(a)) == loose(tidy(b))
    except Exception:
        return False


STROKED = r"\{\s*(\\[a-zA-Z]+|[A-Za-z])\s*\\!\\!\\!/\s*\}|\\not\s*\{?\s*(?:\\(?:partial|nabla|epsilon|varepsilon|[A-Za-z]{2,})(?![a-zA-Z])|[A-Za-z])\s*\}?"


def strokes_blind(rule: str, other: str) -> bool:
    """The same formula but for the letters that the page has with a stroke
    through them: the recognizer reads e̸ as φ, ∂̸ as a script J, p̸ as p.
    The PDF names the letter and its stroke, so whatever one letter the
    reading has in such a place counts for it."""
    if not re.search(STROKED, rule):
        return False
    try:
        mine = loose(tidy(re.sub(STROKED, " § ", rule)))
        its = loose(tidy(other))
    except Exception:
        return False
    one = r"(?:\\not)?(?:\\[a-zA-Z]+|[A-Za-z])/?"
    return re.fullmatch(re.escape(mine).replace("§", one), its) is not None


def row_closed(rule: str, other: str) -> bool:
    """The same formula, but that the recognizer closed a bracket which the
    page closes in the equation's next row (or opened one that its row
    before had opened): the rules' row has that bracket open, and the
    reading has one more at its end (its beginning) and nothing else."""
    try:
        mine, its = loose(tidy(rule)), loose(tidy(other))
    except Exception:
        return False
    for a, b in ("()", "[]"):
        if mine.count(a) > mine.count(b) and its == mine + b:
            return True
        if mine.count(b) > mine.count(a) and its == a + mine:
            return True
    return False


def columns_as_fractions(t: str) -> str:
    """A formula with each column of two rows between brackets written as
    the recognizer misreads it: a fraction between those brackets."""
    brackets = {"pmatrix": ("(", ")"), "bmatrix": ("[", "]"), "Bmatrix": ("\\{", "\\}"), "vmatrix": ("|", "|"), "matrix": ("", "")}

    def one(f):
        rows = f.group(2).split("\\\\")
        if len(rows) != 2 or "&" in f.group(2) or "\\begin" in f.group(2):
            return f.group(0)
        a, b = brackets[f.group(1)]
        return a + "\\frac{" + rows[0].strip() + "}{" + rows[1].strip() + "}" + b

    return re.sub(r"\\begin\{([pbBv]?matrix)\}(.*?)\\end\{\1\}", one, t, flags=re.S)


def agree(rule: str, other: str) -> bool:
    """Did the recognizer read the formula the rules built? Also where it
    read their columns of two rows as fractions, its known misreading (the
    rules, which have the rows from the page, are right); and where it
    wrote a system set between two braces as cases, which have only the
    left one."""
    if same_formula(rule, other) or same_formula(columns_as_fractions(rule), other) or strokes_blind(rule, other) or row_closed(rule, other):
        return True
    # (a product typed with a full stop, "e^{-ip.x}", which the recognizer
    # reads as a raised dot: the page's character is the rules' to say)
    typed = re.sub(r"(?<=[A-Za-z}])\s*\.\s*(?=[A-Za-z\\])", r" \\cdot ", rule)
    if typed != rule and same_formula(typed, other):
        return True
    if "\\begin{cases}" not in other:
        return False
    # (… between two braces drawn by the rules, or as a matrix in braces)
    as_cases = rule.replace("\\begin{Bmatrix}", "\\begin{cases}").replace("\\end{Bmatrix}", "\\end{cases}")
    return same_formula(re.sub(r"\\right\s*\\\}", "", rule), other) or same_formula(as_cases, other)


# What takes how many things after it: an exponent or index one, a root
# one, a fraction two, an accent one. (`grouped`)
ARGUMENTS = {"\\frac": 2, "\\binom": 2, "\\sqrt": 1, "\\hat": 1, "\\bar": 1, "\\vec": 1, "\\tilde": 1, "\\dot": 1, "\\ddot": 1, "\\dddot": 1, "\\check": 1, "\\breve": 1,
             "\\acute": 1, "\\grave": 1, "\\mathring": 1, "\\underline": 1, "\\overbrace": 1, "\\underbrace": 1, "\\overleftarrow": 1, "\\overleftrightarrow": 1, "\\not": 1, "^": 1, "_": 1}


def grouped(t: str) -> str:
    """A formula's letters and signs in order, as `loose` gives them, with
    what stands inside what: each exponent, index, root, accent and half
    of a fraction with its extent in marks, "x^⟦ab⟧c". `loose` drops every
    brace, so "x^{a}b" and "x^{ab}" are one formula to it, and so are a
    root over one letter and over three: it compares two readers of
    pictures, which err in letters. Here the rules' formula is compared,
    and where the rules err is in how far an exponent or a root reaches."""
    names = set(WRITTEN) | set(ARGUMENTS) | set(re.findall(r"\\[a-zA-Z]+", t)) | {"\\B"}
    toks = ["'" if x == "\\prime" else x for x in apart(loose_symbols(t, braces=True), names)]
    pos = 0

    def item() -> str:
        nonlocal pos
        if pos >= len(toks):
            return ""
        x = toks[pos]
        pos += 1
        if x == "{":
            return row(True)
        if x == "}":
            pos -= 1
            return ""
        if x == "\\sqrt" and pos < len(toks) and toks[pos] == "[":
            end = pos
            while end < len(toks) and toks[end] != "]":
                end += 1
            degree = "".join(toks[pos + 1 : end])
            pos = end + 1
            return "\\sqrt[" + degree + "]⟦" + item() + "⟧"
        if x in ARGUMENTS:
            return x + "".join("⟦" + item() + "⟧" for _ in range(ARGUMENTS[x]))
        return x

    def row(inner: bool) -> str:
        nonlocal pos
        out = []
        while pos < len(toks):
            if toks[pos] == "}":
                pos += 1
                if inner:
                    break
                continue
            out.append(item())
        return "".join(out)

    s = row(False)
    # (a conjugate's star, which `loose` drops; a prime written as an
    # exponent; an index and a prime, an exponent and an index on one
    # thing: in either order)
    s = s.replace("^⟦*⟧", "").replace("*", "")
    s = re.sub(r"\^⟦('+)⟧", r"\1", s)
    s = re.sub(r"('+)(_⟦[^⟦⟧]*⟧)", r"\2\1", s)
    return re.sub(r"(\^⟦[^⟦⟧]*⟧)(_⟦[^⟦⟧]*⟧)", r"\2\1", s)


def same_grouped(a: str, b: str) -> bool:
    try:
        return grouped(tidy(a)) == grouped(tidy(b))
    except Exception:
        return False


GREEK = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi pi rho sigma tau upsilon phi chi psi omega Gamma Delta Theta Lambda Xi Pi Sigma Upsilon Phi Psi Omega ell imath jmath hbar"
LETTER = re.compile(r"[A-Za-z0-9]|\\(?:" + GREEK.replace(" ", "|") + r")")
DOTS = {"\\dot", "\\ddot", "\\dddot"}


def lettered(rule: str, other: str) -> str:
    """A reading of a place's picture with the PDF's letters: where it has
    one letter or figure for another that the rules' formula has at that
    place, the rules' is written. The PDF names its letters; a reader of
    pictures guesses at them ("v" for Zangwill's υ in 319 places of the
    equations judged by hand, "c" for e, "l" for 1 — and in one place of
    all those was the reader's letter the page's). So with the dots over
    a letter, one, two or three: they are glyphs the PDF has, and both
    readers count the three of a third derivative as two. Not signs,
    brackets or what a formula is built of: those the rules get wrong
    too."""
    import difflib

    names = set(WRITTEN) | DOTS
    for t in (rule, other):
        names.update(re.findall(r"\\[a-zA-Z]+", t))
    try:
        mine, its = apart(loose_symbols(tidy(rule)), names), apart(loose_symbols(other), names)
    except Exception:
        return other
    edits = []
    for op, i1, i2, j1, j2 in difflib.SequenceMatcher(None, its, mine, autojunk=False).get_opcodes():
        if op != "replace" or i2 - i1 != j2 - j1:
            continue
        for k in range(i2 - i1):
            was, to = its[i1 + k], mine[j1 + k]
            if was == to or not ((LETTER.fullmatch(was) and LETTER.fullmatch(to)) or (was in DOTS and to in DOTS)):
                continue
            where = symbol_places(other, was)
            if len(where) != its.count(was):
                return other
            edits.append((where[its[: i1 + k].count(was)], to))
    out = other
    for (a, b), to in sorted(edits, reverse=True):
        # (a command's name ends where its letters end)
        gap = " " if to[-1].isalpha() and to.startswith("\\") and out[b : b + 1].isalpha() else ""
        out = out[:a] + to + gap + out[b:]
    return out


ACCENTS = set("\\dot \\ddot \\dddot \\hat \\tilde \\vec \\check \\breve \\acute \\grave \\mathring \\bar \\underline".split())
LABELS = r"\\(?:substack|underset|overset|stackrel|underbrace|overbrace)(?![a-zA-Z])|\\x(?:right|left)arrow\s*\["
DELIMS = set("( ) [ ] | \\{ \\} \\langle \\rangle".split())
ADDED = DELIMS | {"\\sqrt", "\\dots", "'", "\\prime"}


def pieces(t: str):
    """The letters and signs of a formula, each with how often it occurs,
    as `signs` counts them, but each command by itself (`apart`)."""
    import collections

    names = set(WRITTEN) | ACCENTS | set(re.findall(r"\\[a-zA-Z]+", t))
    return collections.Counter(tok for tok in apart(m.canonical(tidy(t)), names) if tok not in STRUCTURE)


def as_formula(raw: str) -> str:
    """The third reader's answer as a formula alone: without the display
    marks around it and without the equation's number."""
    t = raw.strip()
    t = re.sub(r"^\\\[|\\\]$", "", t).strip()
    t = re.sub(r"^\$\$?|\$\$?$", "", t).strip()
    return re.sub(r"\\tag\s*\{[^{}]*\}", "", t).strip()


def shows(rule: str, read: str) -> bool:
    """Does a reading show the formula the rules built, down to what
    stands inside what? Where the two are the same formula to `agree` by
    their letters and signs in order, the exponents, roots and fractions
    must reach as far in both; where `agree` passes a known misreading
    (columns read as fractions, a stroke through a letter), that is
    enough. And a formula that is the same in its grouping is the same,
    whatever `loose` makes of how its indices are written
    ("L^{\\nu}{}_{\\mu}" and "L_{\\ \\mu}^{\\nu}")."""
    if same_grouped(rule, read) or same_grouped(columns_as_fractions(rule), read):
        return True
    return agree(rule, read) and not same_formula(rule, read) and not same_formula(columns_as_fractions(rule), read)


def may_take(rule: str, taken: str) -> bool:
    """May a reading that two readers of different families agree on be
    written in place of the rules' formula? Counted on the equations
    judged by hand (295 corrected, 657 confirmed), and each kind of
    change looked at against the pictures:

    * the same letters and figures, each as often: a letter the rules
      lack or have too many is a word of the text beside the place
      ("and", "as"), or a limit both readers invent ("∑_i^i");
    * the same accents: both readers take a speck over a letter for a dot
      and an underline for a bar;
    * the same labels over and under (`\\underset`, `\\underbrace`, an
      arrow's label below it): the rules place those by where they stand;
    * no sign lost but a bracket or bar, none gained but a bracket, a bar,
      a root sign, dots or a prime: those are drawn or pieced together,
      and the rules lose them; a minus, an equals sign, a box are glyphs
      the PDF names;
    * what only the page can say (`marks`), the stars, the matrices and
      the fractions of fractions as in a reading taken before."""
    try:
        mine, its = pieces(rule), pieces(taken)
    except Exception:
        return False
    gone, new = mine - its, its - mine
    if any(k in ACCENTS or LETTER.fullmatch(k) for k in list(gone) + list(new)):
        return False
    if any(k not in DELIMS for k in gone) or any(k not in ADDED for k in new):
        return False
    if len(re.findall(LABELS, rule)) != len(re.findall(LABELS, taken)):
        return False
    stars = lambda t: len(re.findall(r"\*|\\(?:ast|star)(?![a-zA-Z])", t))
    if marks(rule) != marks(taken) or stars(rule) != stars(taken):
        return False
    depth = 0
    for c in re.sub(r"\\[{}]", "", taken):
        depth += (c == "{") - (c == "}")
        if depth < 0:
            return False
    (grids, stacked), (its_grids, its_stacked) = shape(rule), shape(taken)
    return depth == 0 and grids == its_grids and its_stacked <= stacked


def third(rule: str, readings, read: str):
    """The verdict on a place where the page reader's recognizer read
    another formula than the rules built, with a third reader's reading of
    the same picture (PaddleOCR-VL: of another family, it errs in other
    places). `readings`: the recognizer's, at its two sizes, each with
    whether it had to be closed.

      same   the third reader shows the rules' formula (`shows`), its
             letters taken from the PDF (`lettered`)
      take   it shows another formula, a reading of the recognizer shows
             that formula too, down to what stands inside what, and it
             may be taken (`may_take`): that reading, with the PDF's
             letters — never the third reader's own LaTeX
      check  anything else"""
    if not read.strip():
        return "check", ""
    read = lettered(rule, read)
    if shows(rule, read):
        return "same", ""
    for reading, closed in readings:
        if not reading or closed:
            continue
        reading = lettered(rule, with_shapes(rule, reading))
        if same_formula(read, reading) and same_grouped(read, reading) and may_take(rule, reading):
            return "take", reading
    return "check", ""


def page_picture(pdf: str, page: int, state: dict) -> Image.Image:
    """A page of the PDF as a picture, at the size the cut-outs are made
    (the last few pages are kept: equations come page by page)."""
    import subprocess
    import tempfile

    kept = state.setdefault("pages", {})
    if page not in kept:
        if len(kept) >= 4:
            kept.clear()
        with tempfile.TemporaryDirectory() as tmp:
            stem = os.path.join(tmp, "p")
            subprocess.run(["pdftoppm", "-r", str(72 * 1.5 * ZOOM), "-f", str(page), "-l", str(page), "-singlefile", "-png", pdf, stem], check=True, capture_output=True)
            kept[page] = Image.open(stem + ".png").convert("RGB")
    return kept[page]


def cut_out(pdf: str, job, state: dict, scale: float = 1.0) -> Image.Image:
    """The place of an equation on its page, on a white ground."""
    page = page_picture(pdf, job["page"], state)
    x0, y0, x1, y1 = (v * ZOOM for v in job["area"])
    edge = 8
    img = page.crop((max(0, int(x0 - edge)), max(0, int(y0 - edge)), min(page.width, int(x1 + edge)), min(page.height, int(y1 + edge))))
    if scale != 1.0:
        img = img.resize((max(1, int(img.width * scale)), max(1, int(img.height * scale))), Image.LANCZOS)
    out = Image.new("RGB", (img.width + 40, img.height + 40), "white")
    out.paste(img, (20, 20))
    return out


def read_places(pdf: str, jobs, dst, ext: str, scale: float, state: dict):
    """Read the places of these equations; what the recognizer gives is
    kept as KEY.`ext`. The widest go together: a batch takes as long as
    its largest picture."""
    if not jobs:
        return
    rec = page_reader(state)
    done = 0
    tell("comparing", 0, len(jobs))
    # (a few pages at a time, so each page is drawn once; within that by
    # length: a batch takes as long as its longest formula, and no longer
    # than the LaTeX the rules built says it can be — the recognizer now
    # and then writes the columns of an array on and on, to its limit)
    order = sorted(jobs, key=lambda j: (j["page"] // 8, len(j["rule"])))
    for i in range(0, len(order), BATCH):
        part = order[i : i + BATCH]
        imgs = [cut_out(pdf, j, state, scale) for j in part]
        limit = min(1024, 96 + max(len(j["rule"]) for j in part))
        preds = rec(images=imgs, bboxes=[[[0, 0, im.width, im.height]] for im in imgs], task_names=["block_without_boxes"] * len(imgs), math_mode=True, max_tokens=limit)
        for j, p in zip(part, preds):
            (dst / f"{j['key']}.{ext}").write_text(" ".join(line.text for line in p.text_lines) + "\n")
        done += len(part)
        tell("comparing", done, len(jobs))


# The glyphs of a page as the PDF has them, by word (`pdftotext -bbox`),
# in the units of the places (the converter's, 1.5 to a point).
WORD_BOX = re.compile(r'<word xMin="([\d.]+)" yMin="([\d.]+)" xMax="([\d.]+)" yMax="([\d.]+)">(.*?)</word>')
GREEK_NAMES = {"α": "alpha", "β": "beta", "γ": "gamma", "δ": "delta", "ε": "epsilon", "ζ": "zeta", "η": "eta", "θ": "theta", "ι": "iota", "κ": "kappa", "λ": "lambda", "μ": "mu", "µ": "mu", "ν": "nu", "ξ": "xi", "π": "pi", "ρ": "rho", "σ": "sigma", "τ": "tau", "υ": "upsilon", "φ": "phi", "ϕ": "phi", "χ": "chi", "ψ": "psi", "ω": "omega", "Γ": "Gamma", "Δ": "Delta", "Θ": "Theta", "Λ": "Lambda", "Ξ": "Xi", "Π": "Pi", "Σ": "Sigma", "Φ": "Phi", "Ψ": "Psi", "Ω": "Omega", "∇": "nabla", "∂": "partial"}
BIG_SIGNS = re.compile(r"\\(int|iint|iiint|oint|sum|prod|left|right|big|Big|bigg|Bigg|sqrt|begin\{[pbvBV]?matrix|begin\{cases)")
EQ_NUMBER = re.compile(r"^\(?[A-Z]?\d+(\.\d+)*[a-z]?\)?[.,;:]?$")
PROSE_WORD = re.compile(r"[(\[]?[^\W\d_’'\-]{3,}[)\].,;:]*")
LONG_WORD = re.compile(r"[(\[]?[^\W\d_’'\-]{5,}[)\].,;:]*")
FUNCTION_WORDS = {"sinh", "cosh", "tanh", "coth", "sech", "csch", "arcsin", "arccos", "arctan", "limsup", "liminf"}


def page_words(pdf: str, page: int, state: dict) -> list:
    words = state.setdefault("words", {})
    if page not in words:
        import html
        import subprocess
        out = subprocess.run(["pdftotext", "-bbox", "-f", str(page), "-l", str(page), pdf, "-"], capture_output=True, text=True).stdout
        words[page] = [(float(a) * 1.5, float(b) * 1.5, float(c) * 1.5, float(d) * 1.5, html.unescape(t)) for a, b, c, d, t in WORD_BOX.findall(out)]
    return words[page]


def glyph_kind(c: str):
    """What a glyph counts as: a letter or figure as itself, a Greek letter
    by its name, a sign the PDF does not name (a big sign's or a tall
    bracket's piece, mostly) as BIG; other signs are not counted."""
    if c.isascii() and c.isalnum():
        return c
    if c in GREEK_NAMES:
        return GREEK_NAMES[c]
    if ord(c) < 32 or 0xE000 <= ord(c) <= 0xF8FF or c in "∫∑∏∮":
        return "BIG"
    return None


def formula_kinds(t: str):
    from collections import Counter
    c = Counter()
    c["BIG"] = len(BIG_SIGNS.findall(t))
    t = re.sub(r"\\(text|operatorname|mathrm|mathbf|mathcal|mathscr|boldsymbol|hat|vec|bar|tilde|dot|ddot)\b", "", t)
    for name in re.findall(r"\\([a-zA-Z]+)", t):
        if name in GREEK_NAMES.values():
            c[name] += 1
        if name == "hbar":
            c["h"] += 1
    for ch in re.sub(r"\\[a-zA-Z]+", "", t):
        if ch.isascii() and ch.isalnum():
            c[ch] += 1
    return c


def beside(pdf: str, job, areas: list, state: dict) -> list:
    """The PDF's glyphs right at the edge of an equation's place (within 3
    units: 1.5 to a point) that its formula lacks: a place the rules cut
    too small — an integral sign beside it, a limit over it, the end of a
    bracket — whose picture both readers then read as the rules built it.
    Not the words of a sentence beside it (a line of the page with two
    words of three letters or one of five), not an equation's number, not
    a glyph nearer to another place, and not one the formula has: each kind
    (a letter, a figure, a Greek letter, a sign the PDF does not name) is
    counted inside the place and beside it, and only what the formula has
    fewer of is lacking. Each as (glyphs, side)."""
    from collections import Counter
    x0, y0, x1, y1 = job["area"]
    words = page_words(pdf, job["page"], state)
    centre_in = lambda w, a: a[0] <= (w[0] + w[2]) / 2 <= a[2] and a[1] <= (w[1] + w[3]) / 2 <= a[3]
    others = [a for k, p, a in areas if p == job["page"] and k != job["key"]]
    inside = Counter(k for w in words if centre_in(w, job["area"]) for k in map(glyph_kind, w[4]) if k)
    has = formula_kinds(job["rule"])
    dist = lambda b, q: max(q[0] - b[2], b[0] - q[2], 0) + max(q[1] - b[3], b[1] - q[3], 0)
    out = []
    for w in words:
        if centre_in(w, job["area"]) or any(centre_in(w, a) for a in others):
            continue
        h = w[3] - w[1]
        level = min(w[3], y1) - max(w[1], y0) > 0.3 * h
        under = min(w[2], x1) - max(w[0], x0) > 0
        if level and 0 <= x0 - w[2] <= 3:
            side = "left of"
        elif level and 0 <= w[0] - x1 <= 3:
            side = "right of"
        elif under and 0 <= y0 - w[3] <= 3:
            side = "over"
        elif under and 0 <= w[1] - y1 <= 3:
            side = "under"
        else:
            continue
        t = w[4]
        if EQ_NUMBER.match(t) or PROSE_WORD.fullmatch(t):
            continue
        line = [o for o in words if min(o[3], w[3]) - max(o[1], w[1]) > 0 and not centre_in(o, job["area"])]
        if sum(1 for o in line if PROSE_WORD.fullmatch(o[4])) >= 2 or any(LONG_WORD.fullmatch(o[4]) and o[4].strip("()[].,;:").lower() not in FUNCTION_WORDS for o in line):
            continue
        if any(dist(w, q) <= dist(w, job["area"]) for q in others):
            continue
        kinds = [k for k in map(glyph_kind, t) if k]
        if not kinds:
            continue
        need = Counter(k for k in kinds if k != "BIG")
        if ("BIG" in kinds and has["BIG"] == 0) or any(has[k] < inside[k] + need[k] for k in need):
            out.append((t, side))
    return out


def told_beside(found: list) -> str:
    """The glyphs beside a place, as the list of equations to check says it."""
    said = []
    for t, side in found:
        named = "".join(c for c in t if glyph_kind(c) not in (None, "BIG"))
        what = f"“{named}”" if named else "a sign the PDF does not name (an integral's or a bracket's piece)"
        if f"{what} {side} it" not in said:
            said.append(f"{what} {side} it")
    return "; ".join(said)


def places(pdf: str, jobs_file: str, dst: Path):
    """The second reading of equations built from a page's letters. Each
    line of the jobs: key, page, the area (four numbers), a stamp (the
    rules' version and a print of the LaTeX built), that LaTeX.

    Written for each, KEY.second: the verdict, the stamp, and the
    recognizer's LaTeX.
      same   the recognizer read the formula the rules built
      take   it read the same letters and signs in another order (an
             exponent that the rules left on the line, a small fraction's
             halves), with the same matrices and no more fractions of
             fractions, the same script letters, strokes and shapes of
             Greek letters (which only the page can say), and
             read them so twice: its reading is the formula
             Also where the rules' formula holds a glyph the PDF does
             not name ("\ufffd"), and the recognizer reads the place twice
             the same: there the PDF's letters are not the surer ones
      check  the readings differ in more than that, or its two readings
             differ: to be looked at. A reading that the recognizer
             broke off is listed closed (see `finished`), so that it
             can be typeset
      unread it gave no formula (words, or nothing)
      edge   read as the rules built it (or taken), but the PDF has glyphs
             right beside the place that the formula lacks (`beside`): the
             place may be cut too small. Written with them, as said in the
             list of equations to check

    A place left to check is shown to a third reader, where one is
    installed (`math_confirm.py --read`, in its own environment, between
    two runs of this): the first run lays the place's picture out in the
    folder PDF2MD_THIRD names, the second finds KEY.paddle and settles
    what it can (`third`): "same" where the third reader shows the rules'
    formula, "take" where it and the recognizer show one other formula
    that may be taken."""
    jobs = []
    for line in open(jobs_file, encoding="utf-8"):
        f = line.rstrip("\n").split("\t")
        if len(f) >= 8:
            jobs.append({"key": f[0], "page": int(f[1]), "area": [float(x) for x in f[2:6]], "stamp": f[6], "rule": f[7]})
    # (every place of the PDF, PDF2MD_AREAS: the glyphs beside one place
    # may be another's)
    areas = []
    if os.environ.get("PDF2MD_AREAS") and Path(os.environ["PDF2MD_AREAS"]).exists():
        for line in open(os.environ["PDF2MD_AREAS"], encoding="utf-8"):
            f = line.rstrip("\n").split("\t")
            if len(f) >= 6:
                areas.append((f[0], int(f[1]), [float(x) for x in f[2:6]]))
    else:
        areas = [(j["key"], j["page"], j["area"]) for j in jobs]
    state = {}
    read_places(pdf, [j for j in jobs if not (dst / f"{j['key']}.surya").exists()], dst, "surya", 1.0, state)

    def reading(j, ext):
        f = dst / f"{j['key']}.{ext}"
        return as_latex(f.read_text(), whole=True) if f.exists() else None

    # (where it reads other than the rules built: once more, larger)
    differs = [j for j in jobs if (o := reading(j, "surya")) is not None and not agree(j["rule"], o)]
    read_places(pdf, [j for j in differs if not (dst / f"{j['key']}.surya3").exists()], dst, "surya3", 1.5, state)
    counts = {"same": 0, "take": 0, "check": 0, "unread": 0, "confirmed": 0, "agreed": 0}
    # PDF2MD_THIRD: where to lay out the pictures of the places a third
    # reader is to see (it runs in an environment of its own, after this)
    pending = Path(os.environ["PDF2MD_THIRD"]) if os.environ.get("PDF2MD_THIRD") else None
    for j in jobs:
        other = reading(j, "surya")
        # (one thing written on and on, "+ \\mu + \\mu + …" for a row of
        # drawn diagrams, is no reading)
        if other is not None and on_and_on(other):
            other = None
        if other is not None:
            other = with_shapes(j["rule"], other)
        if other is None:
            verdict = "unread"
        elif agree(j["rule"], other):
            verdict = "same"
        else:
            again = reading(j, "surya3")
            # (a reading that had to be closed is shown, never taken)
            broken = as_latex((dst / f"{j['key']}.surya").read_text()) is None
            twice = again is not None and not broken and same_formula(other, again)
            (grids, stacked), (other_grids, other_stacked) = shape(j["rule"]), shape(other)
            if "\ufffd" in j["rule"]:
                # (a glyph the PDF does not name: its letters are not the
                # surer ones here. The recognizer's reading, read twice the
                # same and about as long, is the formula)
                mine, its = sum(signs(j["rule"]).values()), sum(signs(other).values())
                verdict = "take" if twice and 0.6 * mine <= its <= 1.6 * mine else "check"
            else:
                verdict = "take" if twice and signs(j["rule"]) == signs(other) and marks(j["rule"]) == marks(other) and grids == other_grids and other_stacked <= stacked else "check"
                # (what the two could not settle goes to a third reader, of
                # another family: its reading of the place, where it has
                # been shown it; else the place's picture is laid out for it)
                seen = dst / f"{j['key']}.paddle"
                if verdict == "check" and seen.exists():
                    again_raw = dst / f"{j['key']}.surya3"
                    again_closed = again_raw.exists() and as_latex(again_raw.read_text()) is None
                    how, taken = third(j["rule"], [(other, broken), (again and with_shapes(j["rule"], again), again_closed)], as_formula(seen.read_text()))
                    if how == "same":
                        verdict = "same"
                        counts["confirmed"] += 1
                    elif how == "take":
                        verdict, other = "take", taken
                        counts["agreed"] += 1
                elif verdict == "check" and pending is not None:
                    pending.mkdir(parents=True, exist_ok=True)
                    cut_out(pdf, j, state).save(pending / f"{j['key']}.png")
        # (read as the rules built it, or as one reading of the two agrees,
        # where the PDF has more right beside the place than the formula
        # holds: the place may be cut too small, and the readers saw only
        # what is in it)
        if verdict in ("same", "take") and "\ufffd" not in j["rule"]:
            found = beside(pdf, j, areas, state)
            if found:
                verdict, other = "edge", told_beside(found)
        counts[verdict] = counts.get(verdict, 0) + 1
        (dst / f"{j['key']}.second").write_text(f"{verdict}\n{j['stamp']}\n{other or ''}\n")
    third_said = f" (the third reader confirmed {counts['confirmed']} and bore out {counts['agreed']} readings)" if counts["confirmed"] + counts["agreed"] else ""
    print(f"  {len(jobs)} equations built from the page's letters: {counts['same']} read the same by the recognizer, {counts['take']} written as it read them, {counts['check'] + counts.get('edge', 0)} listed to check{f" ({counts['edge']} for glyphs beside their place)" if counts.get('edge') else ''}, {counts['unread']} not read{third_said}", file=sys.stderr, flush=True)


def main():
    if len(sys.argv) > 4 and sys.argv[1] == "--places":
        return places(sys.argv[2], sys.argv[3], Path(sys.argv[4]))
    if len(sys.argv) > 3 and sys.argv[1] == "--vote":
        return vote(Path(sys.argv[2]), Path(sys.argv[3]))
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    files = sorted(src.glob("*.png"))
    math = []
    for f in files:
        tex = dst / f"{f.stem}.tex"
        if tex.exists() and not tex.read_text().startswith("%"):
            math.append(f)
    state = {}
    code = [f for f in files if (dst / f"{f.stem}.tex").exists() and (dst / f"{f.stem}.tex").read_text().startswith("%CODE\n")]
    read_code([f for f in code if not (dst / f"{f.stem}.surya-code").exists()], dst, state)
    read([f for f in math if not (dst / f"{f.stem}.surya").exists()], dst, "surya", 2, state)
    # (the readings chosen by these rules already are kept: some of them
    # were chosen once more since, by hand or by a later look at the page)
    made = {f for f in math if chosen_by_these_rules(dst, f.stem)}
    after_choice = [f for f in math if f in made]
    math = [f for f in math if f not in made]

    def readings(f):
        first = (dst / f"{f.stem}.tex").read_text().strip()
        s = dst / f"{f.stem}.second"
        second = s.read_text().strip() if s.exists() else ""
        other = as_latex((dst / f"{f.stem}.surya").read_text())
        if other is not None:
            # (the picture has no bold letter: nor has this reading of it)
            other = m.bold_by_picture(Image.open(f), other)[0]
            other = with_sum_primes(first, second, other)
        return first, second, other

    # Where the math recognizer does not bear the other one out, the other
    # one reads the picture again, larger: reading the same formula twice
    # is as good a sign (9 of 9 right in a sample checked by eye).
    chosen = {f: (readings(f), None) for f in math}
    again = []
    for f in math:
        (first, second, other), _ = chosen[f]
        if other is not None and choose(first, second, other)[1] > 0 and not (dst / f"{f.stem}.surya3").exists():
            again.append(f)
    read(again, dst, "surya3", 3, state)
    changed = doubtful = 0
    for f in math:
        (first, second, other), _ = chosen[f]
        best, n = choose(first, second, other)
        third = dst / f"{f.stem}.surya3"
        if n > 0 and other is not None and third.exists():
            larger = as_latex(third.read_text())
            if larger is not None:
                larger = with_sum_primes(first, second, larger)
            if larger is not None and loose(larger) == loose(other):
                n = 0
            elif larger is not None:
                # (its two readings differ: one of them may be what the
                # math recognizer read, and then that is the formula)
                again = choose(first, second, larger)
                if again[1] == 0:
                    best, n = again
        # (lines of the picture that the reading chosen runs together)
        lined = set_in_lines(Image.open(f), best or first, [first, other, as_latex(third.read_text()) if third.exists() else None])
        if lined is not None:
            best = lined
        # (a comma or full stop only the math recognizer read)
        bare = without_unseen_stop(Image.open(f), best or first, (dst / f"{f.stem}.surya").read_text())
        if bare is not None:
            best = bare
        # (a full stop or comma only the other recognizer read, the picture shows)
        seen = with_seen_stop(Image.open(f), best or first, (dst / f"{f.stem}.surya").read_text())
        if seen is not None:
            best = seen
        target = dst / f"{f.stem}.best"
        if best is None:
            if target.exists():
                target.unlink()
        else:
            target.write_text(best + "\n")
            changed += 1
        (dst / f"{f.stem}.agree").write_text(("ok\n" if n == 0 else f"check {n}\n") + RULES + "\n")
        doubtful += n > 0
    print(f"  {changed} of {len(math)} equations are written as the page reader's recognizer read them; {doubtful} are listed to check (no two readings agree)", file=sys.stderr, flush=True)
    # (an italic l the readings give as I or 1: the picture shows its shape)
    ells = 0
    for f in math + after_choice:
        written = dst / f"{f.stem}.best"
        t = written.read_text().strip() if written.exists() else (dst / f"{f.stem}.tex").read_text().strip()
        ell = ells_by_picture(Image.open(f), t)
        if ell is not None:
            written.write_text(ell + "\n")
            ells += 1
        (dst / f"{f.stem}.ell").write_text(ELL_RULE + "\n")
    if ells:
        print(f"  {ells} equations had an italic l read as I or 1: l again", file=sys.stderr, flush=True)
    # (letters the readings set bold and the picture does not, or the other
    # way round: the strokes of each letter's piece of the picture show it)
    try:
        import math_bold
    except ImportError:  # (its libraries are not here: the readings stay)
        return
    bolds = 0
    for f in math + after_choice:
        written = dst / f"{f.stem}.best"
        t = written.read_text().strip() if written.exists() else (dst / f"{f.stem}.tex").read_text().strip()
        # (the rule starts from the reading as it was before the rule: the
        # mark keeps that reading and what the rule made of it, so a later
        # version of the rule does not start from an earlier one's work)
        mark = dst / f"{f.stem}.strokes"
        before = t
        if mark.exists():
            try:
                was, made = (json.loads(x) for x in mark.read_text().split("\n")[1:3])
                if made == t:
                    before = was
            except ValueError:  # (a mark without the readings)
                pass
        bold = math_bold.bold_by_strokes(Image.open(f), before)
        after = before if bold is None else bold
        if after != t:
            written.write_text(after + "\n")
        bolds += bold is not None
        mark.write_text(STROKE_RULE + "\n" + json.dumps(before) + "\n" + json.dumps(after) + "\n")
    if bolds:
        print(f"  {bolds} equations had letters bold that the picture has not, or the other way round: as the picture has them", file=sys.stderr, flush=True)


if __name__ == "__main__":
    main()

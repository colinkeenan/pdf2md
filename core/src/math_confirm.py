#!/usr/bin/env python3
"""A third reader, of another family, to confirm doubtful equations.

    math_confirm.py PENDING CACHE
    math_confirm.py --read PENDING CACHE   (only read: CACHE/NAME.paddle)

PENDING holds, for each equation the two readings differ in: NAME.png (its
picture), NAME.tex (the reading that is written) and NAME.stamp (a mark of
that reading). Each picture is read by PaddleOCR-VL in its formula mode: a
small vision-language model, made by other people from other data than the
recognizers that read the equation before, so that it errs in other places.
Where it shows the same formula as the reading written, that reading is
confirmed and need not be checked by a person.

Where it shows another formula, and one of the readings made before (the
page reader's recognizer on the equation's own picture, at two sizes; the
math recognizer) shows that same formula, two readers of different
families agree against the reading written: that earlier reading is taken
in its place (the reader's own LaTeX is never written). Not where the
reading taken would lose an equation number that the reading written
holds. Where nothing bears it out, the equation stays on the list.

    CACHE/NAME.paddle   what it read, as it gave it (kept: read once)
    CACHE/NAME.confirm  line 1: the rule (CONFIRM), line 2: "ok", "take"
                        or "differs", line 3: the stamp of the reading
                        compared, from line 4: the reading to take

On the 3,022 equations of two scanned books judged by hand, its agreement
with the reading written was not the hand's verdict in 1.6 % of the cases;
the agreement of the page reader with itself, from a larger picture, in
4.6 %. Of the 461 the hand had changed, the reading taken is the hand's
in 101 (and 46 readings it had left as they were are changed). It runs in an environment of its own (it needs a newer
`transformers` than the page reader bears): see the README.
"""

import os
import re
import sys
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

# Which reader and comparison a confirmation was made by, on the first line
# of NAME.confirm (keep in step with ocr.rs).
CONFIRM = "paddle 3"
MODEL = "PaddlePaddle/PaddleOCR-VL-1.8"


def as_formula(raw: str) -> str:
    """The reader's answer as a formula alone: without the display marks
    around it and without the equation's number."""
    t = raw.strip()
    t = re.sub(r"^\\\[|\\\]$", "", t).strip()
    t = re.sub(r"^\$\$?|\$\$?$", "", t).strip()
    t = re.sub(r"\\tag\s*\{[^{}]*\}", "", t)
    return t.strip()


def without_number(t: str) -> str:
    return re.sub(r"\s*\\qquad\s*\\text\{\([^)]*\)\}\s*$", "", t.strip())


NUMBER = re.compile(r"\(\s*(?:[A-Z]\s*\.\s*\d+|\d+(?:\s*\.\s*\d+)+)\s*[a-z]?\s*\)")


def numbers(t: str) -> list:
    """The equation numbers that stand in a reading: "(2.331)", "(B.16)"."""
    return sorted(re.sub(r"\s+", "", n) for n in NUMBER.findall(t))


def balanced(t: str) -> bool:
    depth = 0
    for c in re.sub(r"\\[{}]", "", t):
        depth += (c == "{") - (c == "}")
        if depth < 0:
            return False
    return depth == 0


def earlier_readings(cache: Path, name: str, mc) -> list:
    """What the other recognizers read of this picture, as LaTeX."""
    out = []
    for ext in ("surya", "surya3"):
        p = cache / f"{name}.{ext}"
        if p.exists():
            try:
                t = mc.as_latex(p.read_text())
            except Exception:
                t = None
            if isinstance(t, str) and t.strip():
                out.append(t.strip())
    for ext in ("second", "tex"):
        p = cache / f"{name}.{ext}"
        if p.exists():
            t = p.read_text().strip()
            if t and not t.startswith("%"):
                out.append(t)
    return out


def seen(t: str):
    """What the comparison of two readings passes over, and a reader must
    still show for its reading to confirm another: how many conjugate stars
    ("*", \\ast, \\star) and how many strokes through a letter (\\not,
    \\slashed, "p\\!\\!\\!/") a reading has. The comparison is built to
    tolerate how readers differ in writing a formula, and drops both: a
    reading that had lost the strokes of "a̸a̸" was confirmed by one that
    had them."""
    t = t.replace("\\operatorname*", "\\operatorname")
    stars = len(re.findall(r"\*|\\(?:ast|star)(?![a-zA-Z])", t))
    strokes = len(re.findall(r"\\(?:slashed|cancel)(?![a-zA-Z])|\\not(?![a-zA-Z])(?!\s*\{?\s*(?:=|\\in(?![a-zA-Z])))|\\!\\!\\!?/|đ", t))
    return stars, strokes


def verdict(written: str, read: str, earlier: list, mc):
    """("ok" | "take" | "differs", the reading to take)."""
    if mc.same_formula(written, read) and seen(written) == seen(read):
        return "ok", ""
    for r in earlier:
        if mc.same_formula(read, r) and seen(read) == seen(r) and not (mc.same_formula(written, r) and seen(written) == seen(r)) and balanced(r) and numbers(r) == numbers(written):
            return "take", r
    return "differs", ""


def main():
    # --read: the pictures are read and nothing is judged here (the places
    # of a PDF that holds text: `math_check.py` judges them, by the PDF's
    # letters). A picture it cannot read gets an empty reading, so that
    # it is not laid out again at every conversion.
    only_read = len(sys.argv) > 3 and sys.argv[1] == "--read"
    pending, cache = (Path(sys.argv[2]), Path(sys.argv[3])) if only_read else (Path(sys.argv[1]), Path(sys.argv[2]))
    files = sorted(pending.glob("*.png"))
    todo = [f for f in files if not (cache / f"{f.stem}.paddle").exists()]
    if todo:
        print(f"loading {MODEL}", file=sys.stderr, flush=True)
        import torch
        from PIL import Image
        from transformers import AutoModelForImageTextToText, AutoProcessor

        device = "cuda" if torch.cuda.is_available() else "cpu"
        dtype = torch.bfloat16 if device == "cuda" and torch.cuda.is_bf16_supported() else torch.float32
        model = AutoModelForImageTextToText.from_pretrained(MODEL, dtype=dtype).to(device).eval()
        processor = AutoProcessor.from_pretrained(MODEL)
        size = {"shortest_edge": processor.image_processor.size["shortest_edge"], "longest_edge": 1280 * 28 * 28}
        for n, f in enumerate(todo):
            if n % 20 == 0:
                print(f"checking {n}/{len(todo)}", file=sys.stderr, flush=True)
            try:
                image = Image.open(f).convert("RGB")
                messages = [{"role": "user", "content": [{"type": "image", "image": image}, {"type": "text", "text": "Formula Recognition:"}]}]
                inputs = processor.apply_chat_template(messages, add_generation_prompt=True, tokenize=True, return_dict=True, return_tensors="pt", processor_kwargs={"images_kwargs": {"size": size}}).to(model.device)
                with torch.no_grad():
                    ids = model.generate(**inputs, max_new_tokens=768)[0, inputs["input_ids"].shape[-1]:].tolist()
                if ids[-1:] == [processor.tokenizer.eos_token_id]:
                    ids.pop()
                (cache / f"{f.stem}.paddle").write_text(processor.decode(ids))
            except Exception as e:  # (one picture it cannot read: that equation stays unconfirmed)
                print(f"{f.stem}: {e!r}"[:200], file=sys.stderr, flush=True)
                if only_read:
                    (cache / f"{f.stem}.paddle").write_text("")
        print(f"checking {len(todo)}/{len(todo)}", file=sys.stderr, flush=True)
    if only_read:
        return
    # the comparison is the converter's own, of two readings of one picture
    import math_check as mc

    for f in files:
        read = cache / f"{f.stem}.paddle"
        written = pending / f"{f.stem}.tex"
        stamp = pending / f"{f.stem}.stamp"
        if not (read.exists() and written.exists() and stamp.exists()):
            continue
        w = without_number(written.read_text())
        how, taken = verdict(w, as_formula(read.read_text()), [without_number(r) for r in earlier_readings(cache, f.stem, mc)], mc)
        (cache / f"{f.stem}.confirm").write_text(f"{CONFIRM}\n{how}\n{stamp.read_text().strip()}\n{taken}\n")


if __name__ == "__main__":
    main()

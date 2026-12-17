#!/usr/bin/env python3
"""A third reader, of another family, to confirm doubtful equations.

    math_confirm.py PENDING CACHE

PENDING holds, for each equation the two readings differ in: NAME.png (its
picture), NAME.tex (the reading that is written) and NAME.stamp (a mark of
that reading). Each picture is read by PaddleOCR-VL in its formula mode: a
small vision-language model, made by other people from other data than the
recognizers that read the equation before, so that it errs in other places.
Where it shows the same formula as the reading written, that reading is
confirmed and need not be checked by a person. Nothing is ever changed by
it: where it shows something else, the equation stays on the list.

    CACHE/NAME.paddle   what it read, as it gave it (kept: read once)
    CACHE/NAME.confirm  line 1: the rule (CONFIRM), line 2: "ok" or
                        "differs", line 3: the stamp of the reading compared

On the 3,022 equations of two scanned books judged by hand, its agreement
with the reading written was not the hand's verdict in 1.6 % of the cases;
the agreement of the page reader with itself, from a larger picture, in
4.6 %. It runs in an environment of its own (it needs a newer
`transformers` than the page reader bears): see the README.
"""

import os
import re
import sys
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

# Which reader and comparison a confirmation was made by, on the first line
# of NAME.confirm (keep in step with ocr.rs).
CONFIRM = "paddle 1"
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


def main():
    pending, cache = Path(sys.argv[1]), Path(sys.argv[2])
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
        print(f"checking {len(todo)}/{len(todo)}", file=sys.stderr, flush=True)
    # the comparison is the converter's own, of two readings of one picture
    import math_check as mc

    for f in files:
        read = cache / f"{f.stem}.paddle"
        written = pending / f"{f.stem}.tex"
        stamp = pending / f"{f.stem}.stamp"
        if not (read.exists() and written.exists() and stamp.exists()):
            continue
        same = mc.same_formula(without_number(written.read_text()), as_formula(read.read_text()))
        (cache / f"{f.stem}.confirm").write_text(f"{CONFIRM}\n{'ok' if same else 'differs'}\n{stamp.read_text().strip()}\n")


if __name__ == "__main__":
    main()

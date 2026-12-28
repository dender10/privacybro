"""Local person ranges for plain text. No OCR or disk I/O for the input."""
import json
import re
import struct
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from people import People

# Match the full-document tokenization evaluated in P042. Keep names on a
# single line and keep combining marks attached to their original letter.
WORD = re.compile(r"[^\W_][\w\u0300-\u036f]*(?:['’ʼ-][^\W_][\w\u0300-\u036f]*)*|[^\s]")
GAP = re.compile(r"[ \u00a0\u2009\u202f]+")
WINDOW_LIMIT = 8


def person_ranges(model, text):
    words = list(WORD.finditer(text))
    if not words:
        return []
    units = [0]
    for char in text:
        units.append(units[-1] + 1 + (ord(char) > 65535))
    encoded = model.tokenizer.encode([w.group() for w in words], is_pretokenized=True)
    # Bound CPU time on large drafts. Unconfirmed words keep their Rust tier.
    # Use the most central observation for words shared by adjacent windows.
    scores = {}
    for enc in [encoded, *encoded.overflowing[:WINDOW_LIMIT - 1]]:
        inputs = {k: np.array([v], dtype=np.int64) for k, v in
                  [('input_ids', enc.ids), ('attention_mask', enc.attention_mask)]}
        logits = model.session.run(None, inputs)[0][0]
        exp = np.exp(logits - logits.max(axis=1, keepdims=True))
        probs = exp[:, model.person] / exp.sum(axis=1, keepdims=True)
        previous = None
        for i, j in enumerate(enc.word_ids):
            if j is not None and j != previous:
                distance = min(i, len(probs) - 1 - i)
                if j not in scores or scores[j][0] < distance:
                    begin, inside = probs[i]
                    scores[j] = distance, float(begin + inside), begin > inside
            previous = j

    ranges = []
    end = None
    for j, token in enumerate(words):
        _, confidence, begins = scores.get(j, (0, 0, False))
        if confidence < 0.50 or not any(c.isalnum() for c in token.group()):
            continue
        if end is not None and not begins and GAP.fullmatch(text[end:token.start()]):
            ranges[-1][1] = units[token.end()]
        else:
            ranges.append([units[token.start()], units[token.end()]])
        end = token.end()
    return ranges


def serve():
    model = People()
    model.load()
    model.tokenizer.enable_truncation(max_length=512, stride=48)
    stream = sys.stdin.buffer
    while header := stream.read(4):
        size, = struct.unpack("<I", header)
        if not 0 < size <= 400_000:
            return
        # Do not retain a previous document between requests.
        print(json.dumps(person_ranges(model, stream.read(size).decode('utf8'))), flush=True)


if __name__ == '__main__':
    try:
        serve()
    except Exception:
        # Closing the private pipe makes the caller keep the original matches.
        sys.exit(1)


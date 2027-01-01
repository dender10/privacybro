"""Local person ranges for plain text. No OCR or disk I/O for the input."""
from bisect import bisect_left
import json
import os
import re
import struct
import sys
from pathlib import Path

os.environ['OMP_THREAD_LIMIT'] = '2'
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from people import People

# Match the full-document tokenization evaluated in P042. Keep names on a
# single line and keep combining marks attached to their original letter.
WORD = re.compile(r"[^\W_][\w\u0300-\u036f]*(?:['’ʼ-][^\W_][\w\u0300-\u036f]*)*|[^\s]")
GAP = re.compile(r"[ \u00a0\u2009\u202f]+")
WINDOW_LIMIT = 8


def relevant_words(words, units, candidates):
    # Preserve the neighbouring decisions that could merge a name across
    # whitespace. Every overlapping window still competes for each word.
    starts = [units[w.start()] for w in words]
    needed = set()
    for start, end in candidates:
        first = bisect_left(starts, start)
        stop = bisect_left(starts, end)
        needed.update(range(max(0, first-1), min(len(words), stop+1)))
    return needed


def person_ranges(model, text, candidates=None):
    words = list(WORD.finditer(text))
    if not words:
        return []
    units = [0]
    for char in text:
        units.append(units[-1] + 1 + (ord(char) > 65535))
    encoded = model.tokenizer.encode([w.group() for w in words], is_pretokenized=True)
    # Bound CPU time on large drafts. Unconfirmed words keep their Rust tier.
    # Use the most central observation for words shared by adjacent windows.
    needed = relevant_words(words, units, candidates) if candidates and encoded.overflowing else None
    scores = {}
    for enc in [encoded, *encoded.overflowing[:WINDOW_LIMIT - 1]]:
        if needed is not None and needed.isdisjoint(enc.word_ids):
            continue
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


def text_request(model, data):
    candidates = None
    if data.startswith(b"\0"):
        count, = struct.unpack_from("<I", data, 1)
        offset = 5 + 8*count
        if offset >= len(data):
            raise ValueError("Invalid range table")
        candidates = list(struct.iter_unpack("<II", data[5:offset]))
        data = data[offset:]
    if model.session is None:
        model.load(threads=text_threads())
    model.tokenizer.enable_truncation(max_length=512, stride=48)
    try:
        return person_ranges(model, data.decode("utf8"), candidates)
    finally:
        model.tokenizer.enable_truncation(max_length=96)


def text_threads():
    return min(4, max(1, (os.cpu_count() or 2)//2))


def serve():
    # One process, one tokenizer and one session. The Rust slot serializes
    # requests. Valid UTF-8 and NUL-prefixed ranges cannot start with 0x89.
    model = People()
    images = None
    stream = sys.stdin.buffer
    while header := stream.read(4):
        size, = struct.unpack("<I", header)
        if size > 100_000_000:
            return
        data = stream.read(size)
        if len(data) != size:
            return
        # Private PNG tags cannot start UTF-8. The worker receives no profile
        # values, only the general-name and supplemental-reading flags.
        tag = data[0] if size and data[1:8] == b"PNG\r\n\x1a\n" else 0
        personal = tag in (0x88, 0x8A)
        profile_retry = tag in (0x8A, 0x8B)
        if personal or profile_retry:
            data = b"\x89" + data[1:]
        if size == 0 or data.startswith(b"\x89PNG\r\n\x1a\n"):
            if images is None:
                from ocr import ImageScanner
                images = ImageScanner()
            result = images.request(data, None if personal else model, profile_retry) if size else True
        elif size <= 1_200_005:
            result = text_request(model, data)
        else:
            return
        print(json.dumps(result, ensure_ascii=True), flush=True)
        del data, result


if __name__ == '__main__':
    try:
        serve()
    except Exception:
        # Closing the private pipe makes the caller keep the original matches.
        sys.exit(1)


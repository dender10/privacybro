"""Local token scores only. Rust decides which names to suggest."""
import json
from pathlib import Path
from time import perf_counter

import numpy as np

MODEL = Path(__file__).resolve().parent / "ner"


class People:
    def __init__(self, folder=MODEL):
        self.folder = folder
        self.session = None
        self.unavailable = False

    def load(self, threads=2):
        from tokenizers import Tokenizer
        import onnxruntime as ort

        labels = json.loads((self.folder / "config.json").read_text(encoding="utf8"))["label2id"]
        self.person = [labels["B-PER"], labels["I-PER"]]
        options = ort.SessionOptions()
        options.intra_op_num_threads = threads
        options.inter_op_num_threads = 1
        options.log_severity_level = 3
        session = ort.InferenceSession(str(self.folder / "model_quantized.onnx"),
                                       sess_options=options, providers=["CPUExecutionProvider"])
        # Delay allocating the vocabulary until the temporary graph has
        # been released. Publish only a fully initialized session.
        self.tokenizer = Tokenizer.from_file(str(self.folder / "tokenizer.json"))
        self.tokenizer.enable_truncation(max_length=96)
        self.session = session

    def score(self, lines, cache=None):
        """Bound work on large screens. Unscored words still go through Rust rules."""
        if self.unavailable:
            return "rules", 0, 0
        start = perf_counter()
        setup_ms = 0
        budget = 2048
        used = False
        try:
            for words in lines:
                # Include neighbouring words as context for each possible name.
                for offset in range(0, len(words), 20):
                    group = words[offset:offset+20]
                    tokens = [w["text"] for w in group]
                    if not any(any(c.isupper() for c in s[:3]) and "@" not in s for s in tokens):
                        continue
                    if self.session is None:
                        self.load()
                        setup_ms = round((perf_counter()-start)*1000)
                    enc = self.tokenizer.encode(tokens, is_pretokenized=True)
                    budget -= len(enc.ids)
                    if budget < 0:
                        return "partial", setup_ms, round((perf_counter()-start)*1000)-setup_ms
                    # Charge the same token budget even for a reused group.
                    key = tuple(tokens)
                    if cache is not None and key in cache:
                        for index, probability in cache[key]:
                            group[index]["person"] = probability
                        used = True
                        continue
                    inputs = {"input_ids": np.array([enc.ids], dtype=np.int64),
                              "attention_mask": np.array([enc.attention_mask], dtype=np.int64)}
                    logits = self.session.run(None, inputs)[0][0]
                    exp = np.exp(logits - logits.max(axis=1, keepdims=True))
                    person = exp[:, self.person].sum(axis=1) / exp.sum(axis=1)
                    # The model labels the first subtoken of each OCR word.
                    previous = None
                    scores = []
                    for index, probability in zip(enc.word_ids, person):
                        if index is not None and index != previous:
                            group[index]["person"] = round(float(probability), 4)
                            scores.append((index, group[index]["person"]))
                        previous = index
                    if cache is not None:
                        cache[key] = scores
                    used = True
            return ("model" if used else "idle"), setup_ms, round((perf_counter()-start)*1000)-setup_ms
        except Exception:
            # Optional model failures must never discard an OCR result or log user text.
            self.unavailable = True
            for line in lines:
                for word in line:
                    word.pop("person", None)
            return "rules", 0, 0

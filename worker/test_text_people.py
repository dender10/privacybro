"""Text-only tests. No clipboard, network or real documents."""
import json
from pathlib import Path
import unittest

import numpy as np
from tokenizers import Tokenizer

from text_people import WINDOW_LIMIT, person_ranges, text_request
from people import MODEL, People

ROOT = Path(__file__).resolve().parents[1]


class Stub:
    """Exercise the actual overlapping tokenizer with deterministic scores."""
    person = (1, 2)

    def __init__(self):
        self.tokenizer = Tokenizer.from_file(str(MODEL / "tokenizer.json"))
        self.tokenizer.enable_truncation(max_length=512, stride=48)
        self.session = self
        self.calls = 0

    def run(self, _, inputs):
        self.calls += 1
        ids = inputs["input_ids"][0]
        scores = np.zeros((1, len(ids), 3))
        scores[:, :, 2] = 10
        return [scores]


class TestTextPeople(unittest.TestCase):
    def test_offsets_and_line_boundaries(self):
        self.assertEqual(person_ranges(Stub(), "🟢 Zoë Li\r\nAva Lee"), [[3, 9], [11, 18]])

    def test_overlap_preserves_absolute_positions(self):
        model = Stub()
        text = "hello\n" * 610
        spans = person_ranges(model, text)
        self.assertGreater(model.calls, 1)
        self.assertEqual(spans, [[i, i + 5] for i in range(0, len(text), 6)])

    def test_upper_bound_on_inference(self):
        model = Stub()
        spans = person_ranges(model, "hello\n" * 6000)
        self.assertEqual(model.calls, WINDOW_LIMIT)
        self.assertLess(len(spans), 6000)
        self.assertEqual(spans[0], [0, 5])

    def test_shared_tokenizer_alternates_windows_after_errors(self):
        model = Stub()
        model.tokenizer.enable_truncation(max_length=96)
        for _ in range(2):
            self.assertEqual(text_request(model, "🟢 Zoë Li".encode()), [[3, 9]])
            self.assertEqual(model.tokenizer.truncation["max_length"], 96)
        with self.assertRaises(UnicodeDecodeError):
            text_request(model, b"\xff")
        self.assertEqual(model.tokenizer.truncation["max_length"], 96)

    def test_frozen_full_document_person_ranges(self):
        # Verify the text adapter independently of the Rust promotion filter.
        model = People()
        model.load()
        model.tokenizer.enable_truncation(max_length=512, stride=48)
        baseline = ROOT / "PrivacyBro-Text-P042" / "predictions.json"
        rows = json.loads(baseline.read_bytes())
        self.assertEqual(len(rows), 180)
        for row in rows:
            folder = ROOT / ("PrivacyBro-Text-" + row["suite"])
            text = (folder / row["file"]).read_bytes().decode("utf8")
            expected = [span[:2] for span in row["outputs"]["AI"]]
            self.assertEqual(person_ranges(model, text), expected, row["file"])


if __name__ == "__main__":
    unittest.main()


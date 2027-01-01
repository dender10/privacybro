"""Dataset integrity and text feature tests, run after scripts/p060.py."""
import csv
import unittest
import numpy as np
from p060 import SPLITS, label_box, label_span, read, root
from p060_text import Document


class ContextTests(unittest.TestCase):
    def test_offsets_and_evidence(self):
        doc=Document("🌊 Name: Iris\r\niris@example.org")
        start=len("🌊 Name: ".encode("utf-16-le"))//2
        f=doc.features(start,start+4)
        self.assertEqual((f["letters"],f["nearby_label"],f["nearby_email"]),(4,1,1))
        with self.assertRaises(ValueError):
            doc.features(1,5)

    def test_candidate_source_is_not_an_input(self):
        doc=Document("Blue Lake")
        _,active,features=next(doc.candidates([]))
        _,proposed,other=next(doc.candidates([dict(start=0,end=9,kind="name")]))
        self.assertNotEqual(active,proposed)
        self.assertEqual(features, other)
        self.assertTrue(all(type(v) is int for v in features.values()))

    def test_partial_matches_are_not_negatives(self):
        labels=[dict(start=0,end=9,kind="name")]
        self.assertEqual(label_span((0,9),labels,True)[0],1)
        self.assertIsNone(label_span((1,9),labels,True)[0])
        self.assertIsNone(label_span((25,29),labels,False)[0])
        fields=[("name",np.array([20,25]),np.array([10,10]))]
        self.assertIsNone(label_box((20,10,25,11),fields,False)[0])
        self.assertEqual(label_box((20,10,26,11),fields,False)[0],1)
        self.assertIsNone(label_box((20,10,26,11),fields*2,False)[0])
        self.assertEqual(label_box((20,10,26,11),[],True)[0],0)

    def test_challenge_is_a_slice_not_an_extra_feature(self):
        from p060_data import load, load_challenge
        for split in SPLITS:
            x, y, header = load("screens", split)
            small_x, small_y, small_header = load_challenge(split)
            self.assertEqual(header, small_header)
            self.assertLess(len(small_x), len(x))
            self.assertEqual(y.sum(), small_y.sum())
            self.assertTrue((small_y==0).any())
            self.assertTrue(np.array_equal(small_x[small_y==1], x[y==1]))

    def test_output_contract(self):
        summary=read(root/"summary.json")
        self.assertEqual(summary["verified"],dict(screens=413,texts=540))
        for dataset in ["screens","text"]:
            base=root/dataset
            sources=set()
            groups=set()
            for split in SPLITS:
                stats=summary[dataset]["splits"][split]
                with (base/(split+".csv")).open(encoding="utf8") as f:
                    reader=csv.reader(f)
                    columns=next(reader)
                    self.assertEqual(columns,["label",*summary[dataset]["features"]])
                    self.assertFalse(set(columns) & {"file","group","suite","split","source_id",
                        "tier","kind","text","value","p059_proposed","historical_overlap","bounds"})
                    values=[list(map(int,r)) for r in reader]
                with (base/(split+".audit.csv")).open(encoding="utf8") as f:
                    audit=list(csv.DictReader(f))
                self.assertEqual(len(values),stats["rows"])
                self.assertEqual(len(values),len(audit))
                self.assertEqual({r[0] for r in values},{0,1})
                self.assertEqual(sum(r[0] for r in values),stats["names"])
                self.assertTrue(all(len(r)==len(columns) for r in values))
                ids={r["source_id"] for r in audit}
                families=set(stats["groups"])
                self.assertTrue(ids.isdisjoint(sources))
                self.assertTrue(families.isdisjoint(groups))
                self.assertTrue(all(r["group"] in families for r in audit))
                sources.update(ids)
                groups.update(families)

if __name__=="__main__":
    unittest.main()

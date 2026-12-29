"""Run the local scanner on the frozen P046 screenshots."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

ROOT = Path("PrivacyBro-Scenes")
MANIFEST = "166bd8f4850d9130d6910f2c7bd7479d8e3dd97da23d20d346d9e1e77701f26b"
BASELINE = "e89a771d2966c73976a6069a1dd0d5cfe9bf415e9fbfcb75da3793a33ae92da0"


def arguments():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--after", action="store_true", help="Use the post-change files")
    parser.add_argument("--verify", action="store_true", help="Compare without writing")
    return parser.parse_args()


def read(name, digest=None):
    data = (ROOT / name).read_bytes()
    if digest and hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"Frozen file changed: {name}")
    return data


def fixtures():
    hashes = json.loads(read("Frozen.json", MANIFEST))
    for name, digest in hashes.items():
        read(name, digest)
    return json.loads(read("targets.json")), json.loads(read("predictions.json", BASELINE))


def validate(pages, predictions):
    names = [page["file"] for page in pages]
    assert list(predictions) == names and len(names) == 30
    coords = {"x", "y", "right", "bottom"}
    for masks in predictions.values():
        for mask in masks:
            assert mask.keys() <= coords | {"kind", "tier", "continuation"}
            assert mask["tier"] in {"high", "medium", "low"}
            assert mask["kind"] in {"name", "phone", "card", "iban", "identity", "passport", "email", "tax"}
            for box in (mask, mask.get("continuation")):
                if box is not None:
                    assert box is mask or box.keys() == coords
                    assert all(type(box[k]) is int for k in coords)
                    assert 0 <= box["x"] < box["right"] and 0 <= box["y"] < box["bottom"]


def main():
    args = arguments()
    pages, original = fixtures()
    output = subprocess.check_output([".checks/p046/scan.exe"])
    hits = [json.loads(line) for line in output.splitlines()]
    current = dict(zip((page["file"] for page in pages), hits, strict=True))
    validate(pages, current)
    if args.after and not args.verify:
        (ROOT / "predictions-after.json").write_text(json.dumps(current, indent=2), encoding="utf8")
        print("Recorded", len(pages), "scans")
    else:
        expected = json.loads(read("predictions-after.json")) if args.after else original
        if expected != current:
            raise ValueError("Scanner predictions changed")
        print("Verified", len(pages), "scans")


if __name__ == "__main__":
    main()

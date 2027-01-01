"""Build numeric P060 matrices from the synthetic fixture suites only."""
from collections import Counter, defaultdict
import csv
import hashlib
import json
from pathlib import Path
import re

import numpy as np
import p053
from p060_text import Document
from scan_p060 import cache, root, snapshot

SPLITS = ("train", "validation", "test")
# Split at source level. Similar app roles across clean batches travel together.
FAMILIES = {
    "flights":"departures", "booking":"departures", "schedule":"departures",
    "market":"catalog", "basket":"catalog", "product":"catalog", "menu":"catalog",
    "tracks":"audio", "cinema":"video", "monitor":"metrics", "stats":"metrics",
    "sheet":"metrics", "queue":"files", "storage":"files", "backups":"files",
    "controls":"settings", "dialog":"settings", "devices":"settings",
    "timer":"clock", "news":"article", "reader":"article", "paths":"map", "bike":"map",
    "help":"guide", "reference":"guide", "classes":"learning",
}
VALIDATION = {"metrics","article","settings","audio","Unseen","Stress","P043"}
TEST = {"catalog","converter","events","departures","Frontier","Finale","P050"}


def split(group):
    return "test" if group in TEST else "validation" if group in VALIDATION else "train"


def read(file):
    return json.loads(Path(file).read_bytes())


def sha(file):
    return hashlib.sha256(Path(file).read_bytes()).hexdigest()


def label_span(bounds, labels, proposed):
    a,b = bounds
    hits = [r for r in labels if r["start"]<b and a<r["end"]]
    private = [r for r in hits if r["kind"]!="keep"]
    if private:
        if len(private)==1 and private[0]["kind"]=="name" and (
            private[0]["start"],private[0]["end"])==(a,b):
            return 1,"exact"
        return None,"partial_or_other"
    if any(t["start"]<=a and b<=t["end"] for t in hits):
        return 0,"control"
    # Unmatched suggestions on annotated synthetic texts are benchmark
    # negatives. Ordinary unmarked prose is too ambiguous to label this way.
    return (0,"extra") if proposed else (None,"unverified")


def label_box(bounds, fields, clean):
    if clean:
        return 0,"clean"
    left,top,right,bottom = bounds
    matched=[]
    control=False
    for kind,x,y in fields:
        inside = (x>=left)&(x<right)&(y>=top)&(y<bottom)
        if not inside.any():
            continue
        if kind=="ignore":
            control |= bool(inside.all())
        else:
            matched.append((kind,bool(inside.all())))
    if matched==[("name",True)]:
        return 1,"ink"
    if matched:
        return None,"partial_or_other"
    if control:
        return 0,"control"
    return None,"unverified"


def historical_overlap(b, masks):
    left,top,right,bottom=b
    for m in masks:
        if m["kind"]!="name":
            continue
        area=max(0,min(right,m["right"])-max(left,m["x"]))*max(0,min(bottom,m["bottom"])-max(top,m["y"]))
        if area>0 and 2*area >= (right-left)*(bottom-top):
            return True
    return False


class Dataset:
    def __init__(self, name):
        self.name=name
        self.rows=defaultdict(list)
        self.sources={}
        self.groups={}
        self.excluded=Counter()
        self.features=None

    def source(self, key, group):
        assert key not in self.sources
        self.sources[key]=group

    def add(self, file, features, label, reason, proposed, historical=False):
        if label is None:
            self.excluded[reason]+=1
            return
        if self.features is None:
            self.features=sorted(features)
        assert sorted(features)==self.features and all(type(x) is int for x in features.values())
        group=self.sources[file]
        row=[label]+[features[k] for k in self.features]
        self.rows[split(group)].append((row,file,group,reason,proposed,historical))

    def export(self):
        dest=root/self.name
        dest.mkdir(parents=True,exist_ok=True)
        summary={"excluded":dict(self.excluded),"features":self.features,"splits":{}}
        source_ids={f:i for i,f in enumerate(sorted(self.sources))}
        group_sets=[]
        for s in SPLITS:
            data=self.rows[s]
            groups={g for g in self.sources.values() if split(g)==s}
            group_sets.append(groups)
            assert {d[0][0] for d in data}=={0,1}
            with (dest/(s+".csv")).open("w",encoding="utf8",newline="") as f, (
                    dest/(s+".audit.csv")).open("w",encoding="utf8",newline="") as audit:
                matrix=csv.writer(f,lineterminator="\n")
                info=csv.writer(audit,lineterminator="\n")
                matrix.writerow(["label",*self.features])
                info.writerow(["source_id","group","evidence","p059_proposed","historical_overlap"])
                for row,file,group,reason,proposed,historical in data:
                    matrix.writerow(row)
                    info.writerow([source_ids[file],group,reason,int(proposed),int(historical)])
            summary["splits"][s]=dict(
                sources=sum(g in groups for g in self.sources.values()),
                represented=len({d[1] for d in data}),groups=sorted(groups),rows=len(data),
                names=sum(d[0][0] for d in data),non_names=sum(d[0][0]==0 for d in data),
                evidence=dict(Counter(d[3] for d in data)),
                active_names=sum(bool(d[4] and d[0][0]) for d in data),
                active_non_names=sum(bool(d[4] and not d[0][0]) for d in data),
                historical_negatives=sum(d[5] for d in data))
        assert sum(map(len,group_sets))==len(set.union(*group_sets))
        return summary


def build_text():
    dataset=Dataset("text")
    seen={}
    labels={}
    for sample in read("PrivacyBro-Text-P050/predictions-p051.json"):
        suite, file=sample["suite"],sample["file"]
        base=Path("PrivacyBro-Text-"+suite)
        if suite not in labels:
            labels[suite]={r["file"]:r["labels"] for r in read(base/"targets.json")}
        annotations=labels[suite].pop(file)
        text=(base/file).read_bytes().decode("utf8")
        doc=Document(text)
        # Keep exact template repeats in a single partition even when reused
        # in later releases. Only compare in memory. No text hashes exported.
        parts=[]
        last=0
        for a in sorted(annotations,key=lambda x:x["start"]):
            start=doc.units.index(a["start"])
            end=doc.units.index(a["end"])
            parts.append(text[last:start])
            parts.append("<"+a["kind"]+">")
            last=end
        parts.append(text[last:])
        signature=re.sub(r"\s+"," ",re.sub(r"\d+", "#","".join(parts).casefold())).strip()
        group=seen.setdefault(signature,suite)
        key=suite+"/"+file
        dataset.source(key,group)
        for span,proposed,features in doc.candidates(sample["hits"]):
            label,reason=label_span(span,annotations,proposed)
            dataset.add(key,features,label,reason,proposed)
    assert len(dataset.sources)==540 and not any(labels.values())
    return dataset


def build_screens(scan):
    dataset=Dataset("screens")
    clean={}
    for suite, result in (("Everyday","results"),("P057","results"),("P059","before")):
        folder=Path("PrivacyBro-"+suite)
        old=read(folder/(result+".json"))
        historical=old["rows"] if isinstance(old,dict) else old
        for scene, past in zip(read(folder/"manifest.json"),historical,strict=True):
            assert scene["file"]==past["file"] and not scene["targets"]
            layout=scene["layout"]
            clean[(folder/scene["file"]).as_posix()]=(FAMILIES.get(layout,layout),past["masks"])
    assert len(clean)==260
    fingerprints=set()
    def page(key, group, fields, negatives, past):
        digest=sha(key)
        assert digest not in fingerprints, "Duplicate fixture across suites"
        fingerprints.add(digest)
        dataset.source(key,group)
        for e in scan["rows"][key]["examples"]:
            b=e["bounds"]
            label,reason=label_box(b,fields,negatives)
            dataset.add(key,e["features"],label,reason,e["proposed"],historical_overlap(b,past))
    for key,fields in p053.screens():
        group=key.split("/")[0].removeprefix("PrivacyBro-")
        page(key,"Probes" if group==".checks" else group,fields,False,[])
    for key,(group,past) in clean.items():
        page(key,group,[],True,past)
    assert dataset.sources.keys()==scan["rows"].keys() and len(dataset.sources)==413
    return dataset


if __name__=="__main__":
    scan=read(cache/"numeric.json")
    assert scan["source"]==snapshot() and scan["extractor"]==sha("scripts/p060_features.rs")
    screens=build_screens(scan)
    texts=build_text()
    times=[r["feature_ms"] for r in scan["rows"].values()]
    result=dict(version="P060",screens=screens.export(),text=texts.export(),
                offline_ms=dict(median=float(np.median(times)),p95=float(np.percentile(times,95))),
                verified=dict(screens=len(times),texts=scan["text_count"]))
    (root/"summary.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8",newline="\n")
    for mode in ["screens","text"]:
        for name,stats in result[mode]["splits"].items():
            print(mode,name,{k:v for k,v in stats.items() if k!="groups"})
    print(result["offline_ms"])

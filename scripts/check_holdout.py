"""Score the fixed fictional holdout using only mask coordinates."""
import os, sys, json, subprocess, hashlib
from collections import Counter
from pathlib import Path
import numpy as np

folder = Path(__file__).resolve().parents[1] / "PrivacyBro-Holdout"
raw = (folder / "targets.json").read_bytes()
pages = json.loads(raw)
assert sorted(p.name for p in folder.glob("*.png")) == [p["file"] for p in pages]
harness = Path(sys.argv[1]).resolve()
env = dict(os.environ, PB_HOLDOUT="1", RUST_MIN_STACK="8388608")
env["PATH"] = str(harness.parent.parent) + os.pathsep + env["PATH"]
result = subprocess.run([harness, "sample_boxes", "--ignored", "--nocapture", "--test-threads=1"],
                        env=env, text=True, stdout=subprocess.PIPE, check=True)
pred = [json.loads(s.split("PBBOX ")[1]) for s in result.stdout.splitlines() if "PBBOX " in s]
assert len(pred) == len(pages) == 8
stats = {k:Counter() for k in ("name","email","phone","card","iban")}
total = Counter()
rows, details = [], []
def summary(name,c):
    return f"| {name} | {c['full']} | {c['partial']} | {c['missed']} | {c['all']} |"
for page, masks in zip(pages, pred):
    record = Counter()
    touched = set()
    details.append("\n## "+page["file"]+"\n")
    for index,t in enumerate(page["targets"],1):
        ys, xs = [], []
        for y,l,r in t["ink"]:
            ys.extend([y]*(r-l))
            xs.extend(range(l,r))
        x,y = np.array(xs), np.array(ys)
        cover = np.zeros(len(x),bool)
        any_kind = cover.copy()
        optional = cover.copy()
        for n,m in enumerate(masks):
            for box in [m]+([m["continuation"]] if "continuation" in m else []):
                hit=(x>=box["x"]) & (x<box["right"]) & (y>=box["y"]) & (y<box["bottom"])
                if m["tier"]!="low":
                    any_kind |= hit
                if m["kind"]==t["kind"] and hit.any():
                    touched.add(n)
                    optional |= hit
                    if m["tier"]!="low":
                        cover |= hit
        status="full" if cover.all() else "partial" if cover.any() else "missed"
        t['result']=status
        t['visible']=int((~any_kind).sum())
        if status!='full':
            print(page['file'],index,status,'uncovered by any mask',t['visible'])
        for c in [stats[t["kind"]],record,total]:
            c[status]+=1
            c["all"]+=1
            c["optional"]+=int(optional.all())
            c["any"]+=int(any_kind.all())
        if status!="full":
            details.append(f"- Target {index}, {t['kind']} at {t['boxes'][0][:2]} was {status}. {int((~cover).sum())} of {len(x)} reference pixels uncovered. All suggestions cover it: {bool(optional.all())}.")
    page['masks']=masks
    for n,m in enumerate(masks):
        m['extra']=n not in touched
        if n not in touched:
            total["extras"]+=1
            total["selected"]+=int(m["tier"]!="low")
            details.append(f"- Unmatched {m['kind']} at ({m['x']}, {m['y']}), {m['tier']} priority.")
    rows.append(summary(page["file"],record))
    details.append(f"\n{len(masks)} suggestions, {len(masks)-len(touched)} unmatched, {sum(m['tier']=='low' for m in masks)} unchecked.")
header="| Layout | Full | Partial | Missed | Total |\n|---|---:|---:|---:|---:|"
report = ["# PrivacyBro | Fresh layout benchmark", "",
          "These synthetic layouts were created and labelled before the first scan. The detector was unchanged. A repeated occurrence counts separately. A wrapped address counts once.", "",
          header,*rows,summary("Total",total),"",header.replace("Layout","Type"),
          *[summary(k,v) for k,v in stats.items()],"",
          f"Unmatched suggestions: {total['extras']} ({total['selected']} selected). Fully covered by any selected category: {total['any']}. Fully covered by the correct category if all suggestions are checked: {total['optional']}.",
          "", "The native scanner returned coordinates only. Full coverage requires every reference pixel inside a default-selected mask of the correct category. Reference pixels differ by more than 32 in at least one RGB channel between the browser screenshots with targets visible and hidden, within the rounded text rectangles. An unmatched suggestion touches no same-category target ink. The score does not measure spelling, excess mask area, export or performance on real private screenshots. The control has no targets.", "",
          "Answer key SHA-256 "+hashlib.sha256(raw).hexdigest(), *details]
text="\n".join(report)+"\n"
(folder/"RESULTS.md").write_text(text,encoding="utf8")
print(text)

# Local, self-contained comparison. No OCR strings, scripts or images fetched.
import base64
for page in pages:
    page['src']='data:image/png;base64,'+base64.b64encode((folder/page['file']).read_bytes()).decode()
    for t in page['targets']:
        del t['ink']
html="""<!doctype html><meta charset=utf-8><title>PrivacyBro • Layout check</title>
<style>
body{margin:0;background:#f1f4f6;color:#142b3e;font:16px Segoe UI,Arial}
header{padding:20px 4%;background:white;border-bottom:1px solid #d9e1e7}
h1{font-size:22px;margin:0 0 12px}select,button{padding:8px;font:inherit;border:1px solid #bcccd6;border-radius:6px;background:white}
label{margin-left:20px}main{margin:20px auto;width:92%}section{overflow:auto;padding:6px}
figure{margin:0;position:relative;max-width:100%;box-shadow:0 4px 14px #12233820}
img{width:100%;display:block}i{position:absolute;outline:2px solid var(--tone);background:color-mix(in srgb,var(--tone) 12%,transparent)}
aside{line-height:1.7}button{cursor:pointer}p{margin-bottom:8px}
</style><header><h1>PrivacyBro &nbsp; / &nbsp; Fresh layouts</h1>
<select aria-label="Screenshot"></select>
<label><input id="actual" type=checkbox checked>Detected masks</label>
<label><input id="gaps" type=checkbox checked>Incomplete targets</label>
<label><input id="key" type=checkbox>All targets</label>
<label><input id="zoom" type=checkbox>Actual size</label></header>
<main><aside></aside><section><figure></figure></section></main>
<script>
const pages=DATA, q=s=>document.querySelector(s), sel=q('select')
pages.forEach((p,i)=>sel.add(new Option(p.file,i)))
function show(){
 const p=pages[sel.selectedIndex], fig=q('figure'), misses=p.targets.filter(t=>t.result!=='full')
 fig.style.width=p.width+'px'; fig.style.maxWidth=q('#zoom').checked?'none':'100%'
 fig.innerHTML='<img alt="Synthetic screenshot" src="'+p.src+'">'
 function box([x,y,r,b],color,title){
  const el=document.createElement('i');el.title=title
  el.style.cssText='--tone:'+color+';left:'+x*100/p.width+'%;top:'+y*100/p.height+'%;width:'+(r-x)*100/p.width+'%;height:'+(b-y)*100/p.height+'%'
  fig.append(el)
 }
 if(q('#actual').checked)for(const m of p.masks)for(const b of [m,m.continuation].filter(Boolean))
  box([b.x,b.y,b.right,b.bottom],m.extra?'#df7300':'#009582',m.kind+' · '+m.tier)
 for(const t of p.targets)if(q('#key').checked||(q('#gaps').checked&&t.result!=='full'))
  for(const b of t.boxes)box(b,t.result==='full'?'#546aff':'#e11d48',t.kind+' · '+t.result)
 q('aside').textContent=(p.targets.length?(p.targets.length-misses.length)+' of '+p.targets.length+' fully covered':'Control with no targets')+'  ·  '+p.masks.filter(m=>m.extra).length+' unmatched. Green = matched mask, orange = unmatched, red = incomplete target, blue = covered target.'
 for(const t of misses){let d=document.createElement('div');d.textContent=t.kind+' · '+t.result+' · '+t.value+' · '+t.visible+' ink pixels left exposed';q('aside').append(d)}
}
document.onchange=show;show()
</script>"""
(folder/'Review.html').write_text(html.replace('DATA',json.dumps(pages)),encoding='utf8')

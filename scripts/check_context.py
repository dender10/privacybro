"""Score the fixed fictional holdout using only mask coordinates."""
import os, sys, json, subprocess, hashlib
from collections import Counter
from pathlib import Path
import numpy as np

unseen = "--unseen" in sys.argv[2:]
finale = "--finale" in sys.argv[2:]
stress = finale or "--stress" in sys.argv[2:]
challenge = stress or "--challenge" in sys.argv[2:]
identity = "--identity" in sys.argv[2:]
dense = "--complex" in sys.argv[2:]
folder = Path(__file__).resolve().parents[1] / ("PrivacyBro-Complex" if dense else "PrivacyBro-Unseen" if unseen else "PrivacyBro-Context")
regression = "--regression" in sys.argv[2:]
if challenge:
    assert not (dense or unseen)
    folder = folder.parent / "PrivacyBro-Challenge"
if identity:
    assert not (challenge or dense or unseen)
    folder = folder.parent / "PrivacyBro-Identity"
if stress:
    folder = folder.parent / ("PrivacyBro-Finale" if finale else "PrivacyBro-Stress")
    frozen = json.loads((folder/"Frozen.json").read_text())
    for path in [folder/"targets.json", *folder.glob("*.png")]:
        assert hashlib.sha256(path.read_bytes()).hexdigest() == frozen[path.as_posix().split("/")[-1]]
output = folder / "After" if regression else folder
output.mkdir(exist_ok=True)
raw = (folder / "targets.json").read_bytes()
if challenge and not stress and hashlib.sha256(raw).hexdigest() != "44d2856324728a9d43e8edc0416b62c13be6aee45c76da74349ae034abb56ce4":
    sys.exit("Challenge key changed. Check the original fixtures before comparing.")
pages = json.loads(raw)
assert sorted(p.name for p in folder.glob("*.png")) == [p["file"] for p in pages]
harness = Path(sys.argv[1]).resolve()
env = dict(os.environ, PB_CONTEXT_SET="1", RUST_MIN_STACK="8388608")
env["PATH"] = str(harness.parent.parent) + os.pathsep + env["PATH"]
env.pop("PB_UNSEEN", None)
env.pop("PB_COMPLEX", None)
env.pop("PB_CHALLENGE", None)
env.pop("PB_IDENTITY", None)
env.pop("PB_STRESS", None)
env.pop("PB_FINALE", None)
env.pop("PB_HOLDOUT", None)
if finale: env["PB_FINALE"]="1"
if stress: env["PB_STRESS"]="1"
if identity: env["PB_IDENTITY"]="1"
if challenge: env["PB_CHALLENGE"]="1"
if dense: env["PB_COMPLEX"]="1"
if unseen: env["PB_UNSEEN"]="1"
result = subprocess.run([harness, "sample_boxes", "--ignored", "--nocapture", "--test-threads=1"],
                        env=env, text=True, stdout=subprocess.PIPE, check=True)
pred = [json.loads(s.split("PBBOX ")[1]) for s in result.stdout.splitlines() if "PBBOX " in s]
assert len(pred) == len(pages) == 10
stats = {k:Counter() for k in ("name","email","phone","card","iban","tax")}
if stress:
    stats.update(passport=Counter(), identity=Counter())
    assert all({t["kind"] for t in p["targets"]} == set(stats) | {"ignore"} for p in pages)
if identity:
    stats = {k:Counter() for k in ("passport","identity","tax","iban")}
total = Counter()
controls=Counter()
roles = {role: Counter() for role in ("original", "similar", "damaged", "soft")}
complete = Counter()
checks=[]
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
        all_kinds = cover.copy()
        for n,m in enumerate(masks):
            for box in [m]+([m["continuation"]] if "continuation" in m else []):
                hit=(x>=box["x"]) & (x<box["right"]) & (y>=box["y"]) & (y<box["bottom"])
                all_kinds |= hit
                if m["tier"]!="low":
                    any_kind |= hit
                if m["kind"]==t["kind"] and hit.any():
                    touched.add(n)
                    optional |= hit
                    if m["tier"]!="low":
                        cover |= hit
        if t["kind"]=="ignore":
            if challenge:
                t["review"] = not bool(all_kinds.any())
            controls["count"]+=1
            controls["hit"]+=int(any_kind.any())
            controls["optional"]+=int(all_kinds.any())
            t["result"]="overmasked" if any_kind.any() else "clear"
            if any_kind.any(): details.append(f"- Control {index} at {t['boxes'][0][:2]} was masked.")
            checks.append((page['file'],t['value'],'visible',t['result']))
            continue
        status="full" if cover.all() else "partial" if cover.any() else "missed"
        if challenge:
            for c in (roles[t["role"]], roles.setdefault(t["role"]+" "+t["kind"], Counter())):
                c["all"] += 1
                c["full"] += int(cover.all())
                c["optional"] += int(optional.all())
                c["any"] += int(any_kind.all())
                c["all_kinds"] += int(all_kinds.all())
            t["review"] = bool(optional.all())
            t["any_review"] = bool(all_kinds.all())
            t["review_visible"] = int((~all_kinds).sum())
        t['result']=status
        note = status+' / '+str(int((~any_kind).sum()))+' pixels exposed'
        if challenge:
            note += ' / '+t['role']+' / with suggestions: '+('full' if t['review'] else 'incomplete')
        checks.append((page['file'],t['value'],t['kind'],note))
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
    page['controls']=[t for t in page['targets'] if t["kind"]=="ignore"]
    page['targets']=[t for t in page['targets'] if t["kind"]!="ignore"]
    page['masks']=masks
    if challenge and page['targets']:
        complete["count"] += 1
        complete["default"] += int(all(t["visible"] == 0 for t in page["targets"]))
        complete["review"] += int(all(t["any_review"] for t in page["targets"]))
    for n,m in enumerate(masks):
        m['extra']=n not in touched
        if n not in touched:
            total["extras"]+=1
            total["selected"]+=int(m["tier"]!="low")
            details.append(f"- Unmatched {m['kind']} at ({m['x']}, {m['y']}), {m['tier']} priority.")
    rows.append(summary(page["file"],record))
    details.append(f"\n{len(masks)} suggestions, {len(masks)-len(touched)} unmatched, {sum(m['tier']=='low' for m in masks)} unchecked.")
header="| Layout | Full | Partial | Missed | Total |\n|---|---:|---:|---:|---:|"
report = ["# PrivacyBro | Context benchmark", "",
          "These synthetic layouts were created and labelled before the first scan. The detector was unchanged. A repeated occurrence counts separately. A wrapped address counts once.", "",
          header,*rows,summary("Total",total),"",header.replace("Layout","Type"),
          *[summary(k,v) for k,v in stats.items()],"",
          f"Unmatched suggestions: {total['extras']} ({total['selected']} selected). Fully covered by any selected category: {total['any']}. Fully covered by the correct category if all suggestions are checked: {total['optional']}.",
          "", "The native scanner returned coordinates only. Full coverage requires every reference pixel inside a default-selected mask of the correct category. Reference pixels differ by more than 32 in at least one RGB channel between the browser screenshots with targets visible and hidden, within the rounded text rectangles. An unmatched suggestion touches no same-category target ink. The score does not measure spelling, excess mask area, export or performance on real private screenshots. The last two screens contain only controls.", "",
          f"Controls left entirely visible: {controls['count']-controls['hit']} of {controls['count']}. Controls are scored separately from sensitive targets. Each unchecked suggestion is excluded from default masking.", "",
          "Answer key SHA-256 "+hashlib.sha256(raw).hexdigest(), *details]
if regression:
    report[0] += " after spatial changes"
    report[2] = "These are known regression images. The detector was tuned after the initial scan. One wrapped address counts once."
if dense: report[0] = "# PrivacyBro | Complex layouts" + (" after layout changes" if regression else "")
if unseen: report[0] = "# PrivacyBro | Unseen layouts" + (" after numeric context changes" if regression else "")
if challenge:
    report[0] = "# PrivacyBro | Mixed contact challenge" + (" after updates" if regression else "")
    report[2] = "Ten synthetic bilingual layouts. One contains only controls. Printed errors simulate damaged copies. Soft text tests actual OCR under blur. The remaining fields are clearly printed originals or similar, distinct contacts."
    report = [s.replace("The last two screens contain only controls.", "Screen 10 contains only controls.") for s in report]
    table = ["## Recovery by printed condition", "",
             "| Condition | Count | Correct default | Correct with suggestions | Any default | Any with suggestions |",
             "|---|---:|---:|---:|---:|---:|"]
    for k,c in roles.items():
        table.append(f"| {k} | {c['all']} | {c['full']} | {c['optional']} | {c['any']} | {c['all_kinds']} |")
    table += ["", "Correct requires matching categories. Any counts full ink coverage by any category. With suggestions includes unchecked masks and simulates accepting every suggestion.",
              f"All sensitive ink covered on {complete['default']}/{complete['count']} positive screens by default and {complete['review']}/{complete['count']} with all suggestions. Controls touched with every suggestion enabled: {controls['optional']}/{controls['count']}.",
              "", "A covered field can still have the wrong category. Review manually before sharing. These results describe the ten constructed cases only.", ""]
    report[3:3] = table
if identity:
    report[0] = "# PrivacyBro | Personal IDs and IBANs" + (" after updates" if regression else " baseline")
    report[2] = "Ten fabricated bilingual layouts. Order and device IDs should remain visible, even when the digits match a personal identifier. No document or account is real."
    report = [s.replace("The last two screens contain only controls.", "Screen 10 contains only controls.") for s in report]
if stress:
    report[0] = "# PrivacyBro | Eight-category stress test" + (" after updates" if regression else " · first pass")
    report[2] = "Ten fictional bilingual layouts. All eight categories appear on every screen. Damaged copies contain deliberately printed errors. Soft copies use small blurred text. Similar contacts represent distinct people. Operational IDs and IPs should remain visible.\n"
    report = [s.replace("Screen 10 contains only controls.", "Every screen includes controls.") for s in report]
    report[3:3] = ["| Category | Total | Selected | Including unchecked |","|---|---:|---:|---:|",
        *[f"| {k} | {c['all']} | {c['full']} | {c['optional']} |" for k,c in stats.items()],""]
if finale:
    report[0] = report[0].replace("Eight-category stress test", "Final layout challenge")
text="\n".join(report)+"\n"
(output/"RESULTS.md").write_text(text,encoding="utf8")
print(text)
import csv
with (output/'Audit.csv').open('w',encoding='utf-8-sig',newline='') as f:
    writer=csv.writer(f)
    writer.writerow(['File','Printed value','Expected','Result'])
    for name,v,kind,status in checks:
        writer.writerow([name,"'"+v,kind,status])

# Local, self-contained comparison. No OCR strings, scripts or images fetched.
import base64
for page in pages:
    page['src']='data:image/png;base64,'+base64.b64encode((folder/page['file']).read_bytes()).decode()
    for t in page['targets']+page['controls']:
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
</style><header><h1>PrivacyBro &nbsp; / &nbsp; Context benchmark</h1>
<select aria-label="Screenshot"></select>
<label><input id="actual" type=checkbox checked>Suggestions</label>
<label><input id="gaps" type=checkbox checked>Incomplete targets</label>
<label><input id="key" type=checkbox>All expected regions</label>
<label><input id="zoom" type=checkbox>Actual size</label></header>
<main><aside></aside><section><figure></figure></section></main>
<script>
const pages=DATA, q=s=>document.querySelector(s), sel=q('select')
if(pages.some(p=>p.targets.some(t=>'review' in t))){
 const toggle=document.createElement('label')
 toggle.innerHTML='<input type="checkbox" id="review">Include unchecked masks in score'
 sel.after(toggle)
}
pages.forEach((p,i)=>sel.add(new Option(p.file,i)))
function show(){
 const p=pages[sel.selectedIndex], fig=q('figure')
 const reviewing=q('#review')?.checked
 const full=t=>reviewing?t.review:t.result==='full'
 const misses=p.targets.filter(t=>!full(t))
 fig.style.width=p.width+'px'; fig.style.maxWidth=q('#zoom').checked?'none':'100%'
 fig.innerHTML='<img alt="Synthetic screenshot" src="'+p.src+'">'
 function box([x,y,r,b],color,title){
  const el=document.createElement('i');el.title=title
  el.style.cssText='--tone:'+color+';left:'+x*100/p.width+'%;top:'+y*100/p.height+'%;width:'+(r-x)*100/p.width+'%;height:'+(b-y)*100/p.height+'%'
  if(title.endsWith('low'))el.style.outlineStyle='dashed';fig.append(el)
 }
 if(q('#actual').checked)for(const m of p.masks)for(const b of [m,m.continuation].filter(Boolean))
  box([b.x,b.y,b.right,b.bottom],m.extra?'#df7300':'#009582',m.kind+' · '+m.tier)
 for(const t of p.targets)if(q('#key').checked||(q('#gaps').checked&&!full(t)))
  for(const b of t.boxes)box(b,full(t)?'#546aff':'#e11d48',t.kind+' · '+(full(t)?'covered':'incomplete'))
 q('aside').textContent=(p.targets.length?(p.targets.length-misses.length)+' of '+p.targets.length+' fully covered':'Control with no targets')+'  ·  '+p.masks.filter(m=>m.extra).length+' unmatched. Green = matched mask, orange = unmatched, red = incomplete target, blue = covered target, violet = clear control. Dashed suggestions start unchecked.'
 for(const t of p.controls){
   const clear=reviewing?t.review:t.result==='clear'
   if(q('#key').checked||(q('#gaps').checked&&!clear))for(const b of t.boxes)box(b,clear?'#7c3aed':'#e11d48','Keep visible')
   if(!clear){let d=document.createElement('div');d.textContent='Should stay visible · '+t.value;q('aside').append(d)}
 }
 for(const t of misses){
   const d=document.createElement('div')
   const state=reviewing?'incomplete':t.review?'covered if checked':t.result
   d.textContent=[t.role,t.kind,state,t.value,(reviewing?t.review_visible:t.visible)+' ink pixels left exposed'].filter(Boolean).join(' · ')
   q('aside').append(d)
 }
}
document.onchange=show;show()
</script>"""
if regression:
    html=html.replace("Context benchmark","Context benchmark · After updates")
if challenge:
    html=html.replace("Context benchmark","Mixed contact challenge")
if stress: html=html.replace("Mixed contact challenge","Eight-category stress test")
if finale: html=html.replace("Eight-category stress test","Final layout challenge")
if identity: html=html.replace("Context benchmark","Personal IDs and IBANs")
if dense: html=html.replace("Context benchmark","Complex layouts")
if unseen: html=html.replace("Context benchmark","Unseen layouts")
(output/'Review.html').write_text(html.replace('DATA',json.dumps(pages)),encoding='utf8')

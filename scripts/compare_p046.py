"""Build the local visual comparison from the saved P046 predictions."""
import json
from PIL import Image

from run_p046 import ROOT, fixtures, read, validate
from score_p046 import load_values, measure, value_pixels


def scenes():
    pages, before = fixtures()
    after = json.loads(read("predictions-after.json"))
    for dataset in (before, after):
        validate(pages, dataset)
    for page, annotated in zip(pages, load_values(pages), strict=True):
        file = page["file"]
        with Image.open(ROOT / file) as png:
            fields = [(t["kind"], *value_pixels(annotated, t, *png.size))
                      for t in annotated["targets"]]
        sides = []
        for dataset in (before, after):
            masks = dataset[file]
            scores = []
            for include_low in (False, True):
                chosen = [m for m in masks if include_low or m["tier"] != "low"]
                c, _ = measure(fields, chosen)
                scores.append({k: c[k] for k in ("targets", "full", "controls", "clear",
                                                "extra", "visible_ink", "pass")})
            sides.append(dict(masks=masks, scores=scores))
        yield dict(**page, sides=sides)


HTML = """<!doctype html>
<html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>PrivacyBro · P046 screenshot comparison</title>
<style>
*{box-sizing:border-box}body{font:16px/1.45 "Segoe UI",sans-serif;color:#15313b;background:#f2f5f6;margin:auto;padding:22px;max-width:1580px}
small{font-size:.85rem;letter-spacing:.05em;color:#47616d;font-weight:600}h1{margin:4px 0 14px;line-height:1.2;font-size:1.75rem}
nav,.tools,.legend{display:flex;gap:10px;flex-wrap:wrap;align-items:center}
select,button{max-width:100%;font:inherit;border:1px solid #becdd1;border-radius:6px;background:white;padding:7px;color:inherit}
button{cursor:pointer;min-width:44px}button:hover{background:#e6eff1}#scene{flex:1;min-width:145px}
label,input{cursor:pointer;accent-color:#176554}input{width:16px;height:16px;vertical-align:middle}
.tools{margin:14px 0}.legend{font-size:.92rem;margin:10px 0 17px}
.legend span:before{content:"";display:inline-block;height:10px;width:17px;border:2px solid var(--c);margin-right:5px;vertical-align:middle}
.legend #low:before{border-style:dashed}.legend #mask:before{background:var(--c)}
main{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:15px}
article{background:white;border-radius:12px;padding:12px;border:1px solid #d7e2e6;min-width:0}
h2{font-size:1.12rem;margin:0}p{font-size:.95rem;margin:7px 0}canvas{display:block;width:100%;max-width:1120px;margin:auto}
main.stack{display:block;max-width:1150px;margin:auto}main.stack article{margin-bottom:15px}
b{color:#206e63}details{margin-top:8px;font-size:.92rem}summary{cursor:pointer}footer{color:#46606a;max-width:1000px}
@media(max-width:860px){body{padding:10px}main{grid-template-columns:1fr}}
</style>
<small>PRIVACYBRO　/　P046　/　30 FICTIONAL SCREENSHOTS</small>
<h1>What changed in screenshot detection?</h1>
<nav>
<button id="prev" aria-label="Previous screenshot">←</button>
<select id="scene" aria-label="Screenshot"></select>
<button id="next" aria-label="Next screenshot">→</button>
<select id="mode" aria-label="Selection"><option>Default masks</option><option>All suggestions</option><option>Original image</option></select>
</nav>
<div class="tools">
<label><input type="checkbox" id="guides" checked> Answer key</label>
<label><input type="checkbox" id="optional" checked> Show low-confidence regions</label>
<label><input type="checkbox" id="stack"> Stack at full width</label>
</div>
<div class="legend">
<span style="--c:#008ad7">Sensitive field</span>
<span style="--c:#ec8300">Harmless control</span>
<span id="low" style="--c:#a82fbc">Low confidence</span>
<span id="mask" style="--c:#111827">Masked</span>
</div>
<main>
<article><h2>Before · P045</h2><p></p><canvas></canvas><details><summary></summary><ol></ol></details></article>
<article><h2>After · P046</h2><p></p><canvas></canvas><details><summary></summary><ol></ol></details></article>
</main>
<footer>
<p id="key"></p>
<p>Default masks leave low-confidence regions visible. All suggestions checks those regions too.
Coverage requires all lettering to be masked under the expected category. Visible ink counts sensitive pixels outside any mask, regardless of category. Scores use the separate value-only ink layer. The outlines show field rectangles.</p>
<p>These views simulate the recorded masks on the original PNGs. Keep this file next to the 30 screenshots. <a href="AFTER.md">Read the full scorecard</a>.</p>
</footer>
<script>
const data=__SCENES__
const $=id=>document.getElementById(id)
const menu=$('scene')
data.forEach(({file,title},i)=>menu.add(new Option(file+' · '+title,i)))
const kind=k=>k==='ignore'?'control':k
let active
function paint(){
  const row=data[menu.selectedIndex]
  const mode=$('mode').selectedIndex
  $('key').textContent='Fields in answer-key order — '+row.targets.map(t=>kind(t.kind)).join(' · ')
  document.querySelector('main').classList.toggle('stack',$('stack').checked)
  const image=new Image()
  active=image
  image.onload=()=>{
    if(image!==active)return
    document.querySelectorAll('article').forEach((panel,i)=>{
      const {masks,scores}=row.sides[i]
      const score=scores[mode]
      const low=masks.filter(m=>m.tier==='low')
      const canvas=panel.querySelector('canvas')
      canvas.width=image.width
      canvas.height=image.height
      const c=canvas.getContext('2d')
      c.drawImage(image,0,0)
      const boxes=(m,fn)=>[m,m.continuation].filter(Boolean).forEach(b=>fn(b.x,b.y,b.right-b.x,b.bottom-b.y))
      if(mode!==2){
        c.fillStyle='#111827'
        for(const m of masks){
          if(mode===0&&m.tier==='low')continue
          boxes(m,(...rect)=>c.fillRect(...rect))
        }
      }
      c.lineWidth=3
      if($('guides').checked)for(const t of row.targets){
        c.strokeStyle=t.kind==='ignore'?'#ec8300':'#008ad7'
        for(const [x,y,r,b] of t.boxes)c.strokeRect(x-2,y-2,r-x+4,b-y+4)
      }
      if($('optional').checked&&mode!==2){
        c.setLineDash([8,5])
        c.strokeStyle='#a82fbc'
        for(const m of low)boxes(m,(...rect)=>c.strokeRect(...rect))
      }
      panel.querySelector('p').textContent=mode===2?'Original image · no masks shown':
        (score.targets?score.full+'/'+score.targets+' covered':'No sensitive fields')+
        ' · '+score.clear+'/'+score.controls+' controls clear · '+score.extra+' extra masks · '+
        score.visible_ink+' visible ink pixels'
      panel.querySelector('summary').textContent=masks.length+' detections · '+low.length+' low confidence'
      panel.querySelector('ol').replaceChildren(...masks.map(m=>{
        const li=document.createElement('li')
        li.textContent=m.kind+' · '+m.tier+' · ('+m.x+', '+m.y+') to ('+m.right+', '+m.bottom+')'
        return li
      }))
    })
    document.body.dataset.loaded=row.file+'/'+mode
  }
  image.onerror=()=>{if(image===active)$('key').textContent='Could not load '+row.file+'. Keep the PNGs beside this file.'}
  image.src=row.file
}
$('prev').onclick=()=>{menu.selectedIndex=(menu.selectedIndex+data.length-1)%data.length;paint()}
$('next').onclick=()=>{menu.selectedIndex=(menu.selectedIndex+1)%data.length;paint()}
document.querySelectorAll('select,input').forEach(el=>el.onchange=paint)
paint()
</script></html>
"""

if __name__ == "__main__":
    rows = json.dumps(list(scenes()), separators=(",", ":")).replace("<", r"\u003c")
    (ROOT / "COMPARE.html").write_text(HTML.replace("__SCENES__", rows), encoding="utf8")


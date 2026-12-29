import fs from 'node:fs'
import assert from 'node:assert/strict'
const dir='PrivacyBro-Text-P050/'
const read=f=>fs.readFileSync(dir+f,'utf8')
const predictions=JSON.parse(read('predictions.json'))
const data=JSON.parse(read('targets.json')).map(({file,title,lang,labels},i)=>{
 assert.equal(file,predictions[i].file)
 return {file,title,lang,labels,hits:predictions[i].hits,text:read(file)}
})
const html=`<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'">
<title>P050 · Text review</title>
<style>
body{background:#f2f5f7;color:#182b39;font:16px/1.55 'Segoe UI',sans-serif;max-width:1100px;margin:auto;padding:4vw}small{font-weight:700;letter-spacing:2px;color:#09675d}h1{margin:.2em 0;font-size:2rem}nav,section{display:flex;flex-wrap:wrap;gap:12px;align-items:center;margin:20px 0}
button,select{font:inherit;border:1px solid #b7c6cc;color:inherit;padding:8px;background:white;border-radius:6px;max-width:100%}button{cursor:pointer;background:#164758;color:white}section{align-items:stretch}article{background:white;padding:22px;flex:1 1 280px;min-width:0;border-radius:12px}h2{font-size:18px;margin:0 0 12px}pre{white-space:pre-wrap;overflow-wrap:anywhere;font:17px/1.9 Consolas,monospace}mark{color:inherit;background:#bde9df;border-radius:2px}.keep{background:#ffdfa8}.low{background:#e9d6ff}#status{font-weight:600}a{color:#165971}</style>
<small>PRIVACYBRO / P050 / 120 FICTIONAL TEXTS</small>
<h1>Which details would be shared?</h1>
<p>Default masks hide 139 of 161 fields fully. Enabling every suggestion hides 149, but also masks 57 harmless fields. Hover over a highlight for its category.</p>
<nav><button id="prev" aria-label="Previous">←</button><select id="doc" aria-label="Text"></select><button id="next" aria-label="Next">→</button><select id="mode" aria-label="Selection"><option>Default masks</option><option>All suggestions</option></select></nav>
<div id="status"></div>
<section><article><h2>Answer key</h2><mark>Sensitive</mark> · <mark class="keep">Keep visible</mark><pre id="gold"></pre></article>
<article><h2>Scanner</h2><mark>Default</mark> · <mark class="low">Optional</mark><pre id="scan"></pre></article></section>
<article><h2>Redacted preview</h2><pre id="out"></pre></article>
<p>Preview uses the saved ranges. Optional highlights stay visible above in both modes. Results come from a synthetic challenge set without independent human review. <a href="RESULTS.md">Full scorecard</a></p>
<script>
const data=${JSON.stringify(data).replaceAll('<','\\u003c')}
const el=id=>document.getElementById(id),menu=el('doc')
data.forEach(d=>menu.add(new Option(d.file.slice(0,3)+' · '+d.lang+' · '+d.title)))
function paint(id,text,matches){
 const p=el(id);p.replaceChildren();let cursor=0
 for(const h of matches){
  const m=document.createElement('mark')
  m.className=h.kind==='keep'?'keep':h.tier==='low'?'low':''
  m.title=h.kind+(h.tier?' · '+h.tier:'')
  m.textContent=text.slice(h.start,h.end)
  p.append(text.slice(cursor,h.start),m);cursor=h.end
 }
 p.append(text.slice(cursor))
}
function show(){
 const {text,hits,labels}=data[menu.selectedIndex]
 const chosen=hits.filter(h=>el('mode').selectedIndex||h.tier!=='low')
 const targets=labels.filter(t=>t.kind!=='keep')
 const overlap=(h,t)=>Math.max(0,Math.min(h.end,t.end)-Math.max(h.start,t.start))
 const exact=targets.filter(t=>chosen.some(h=>h.start===t.start&&h.end===t.end&&h.kind===t.kind)).length
 const exposed=targets.filter(t=>chosen.reduce((n,h)=>n+overlap(h,t),0)<t.end-t.start).length
 const extra=chosen.filter(h=>!targets.some(t=>overlap(h,t))).length
 el('status').textContent=exact+' of '+targets.length+' exact · '+exposed+' exposed · '+extra+' extra masks'
 paint('gold',text,labels);paint('scan',text,hits)
 el('out').textContent=chosen.reverse().reduce((s,h)=>s.slice(0,h.start)+'████'+s.slice(h.end),text)
}
menu.onchange=el('mode').onchange=show
for(const [id,step] of [['prev',-1],['next',1]])el(id).onclick=()=>{menu.selectedIndex=(menu.selectedIndex+step+data.length)%data.length;show()}
show()
</script></html>`
fs.writeFileSync(dir+'REVIEW.html',html)

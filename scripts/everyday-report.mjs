// Generate a self-contained local reviewer beside the synthetic PNGs. Never embed OCR values.
import fs from 'node:fs'
import assert from 'node:assert/strict'

const dir='PrivacyBro-Everyday/'
const read=name=>JSON.parse(fs.readFileSync(dir+name,'utf8'))
const manifest=read('manifest.json')
const results=read('results.json')
const after=read('p056.json')
assert.equal(after.length,manifest.length)
assert.equal(manifest.length,60)
assert.equal(results.length,manifest.length)
const rows=manifest.map((m,i)=>{
  assert.equal(m.file,results[i].file)
  assert.equal(m.targets.length,0)
  assert.match(m.file,/^[a-z0-9-]+\.png$/)
  assert.equal(after[i].file,m.file)
  return {...m,masks:results[i].masks,after:after[i].masks}
})
const defaults=r=>r.masks.filter(m=>m.tier!=='low').length
const summary=group=>[
  group.length,
  group.filter(defaults).length,
  group.filter(r=>r.masks.length).length,
  group.reduce((n,r)=>n+defaults(r),0),
  group.reduce((n,r)=>n+r.masks.length-defaults(r),0)
]
const [n,q,a,def,extra]=summary(rows)
const [,newQ,newA,newDef,newExtra]=summary(rows.map(r=>({...r,masks:r.after})))
const groups=['surface','language','theme','layout']
const report=[
  '# Everyday screenshot benchmark',
  '',
  'Each of 30 synthetic tasks has an English and a Ukrainian version. These are 15 layout families with two tasks each. The 60 screens contain no private data. All predicted masks count as false positives. A wrapped detection counts once.',
  '',
  'Quick Review selects high and medium confidence masks. Automatic applies those plus all low confidence suggestions. An affected screen has at least one selected mask in that mode.',
  '',
  '| Metric | P055 | P056 |',
  '|---|---:|---:|',
  '| Quick Review affected screens | '+q+' | '+newQ+' |',
  '| Automatic affected screens | '+a+' | '+newA+' |',
  '| Default masks | '+def+' | '+newDef+' |',
  '| Optional suggestions | '+extra+' | '+newExtra+' |',
  '',
  '## P055 breakdown',
  '',
  '| Group | Screens | Quick Review affected | Automatic affected | Default masks | Optional masks |',
  '|---|---:|---:|---:|---:|---:|',
  '| All | '+summary(rows).join(' | ')+' |',
]
for(const k of groups) {
  for(const v of new Set(rows.map(r=>r[k]))) {
    report.push('| '+v+' | '+summary(rows.filter(r=>r[k]===v)).join(' | ')+' |')
  }
}
const masks=rows.flatMap(r=>r.masks)
report.push('','## P055 false detections by type','','| Type | High | Medium | Low |','|---|---:|---:|---:|')
for(const k of new Set(masks.map(m=>m.kind))) {
  report.push('| '+k+' | '+['high','medium','low'].map(t=>masks.filter(m=>m.kind===k&&m.tier===t).length).join(' | ')+' |')
}
report.push('','## P055 individual results','','| Screenshot | Default | Optional |','|---|---:|---:|')
for(const r of rows) report.push('| ['+r.file+']('+r.file+') | '+defaults(r)+' | '+(r.masks.length-defaults(r))+' |')
report.push('','## Reproduction and scope','',
  'Open [index.html](index.html) locally for the interactive gallery. The manifest gives image hashes, dimensions, theme, language, layout family and expected masks. Results contain categories, confidence tiers, geometry and model status. Recognized strings are excluded.',
  '',
  'From the project root with the project dependencies installed, use the Windows commands below. The frozen PNGs are the reference. Rendering with another browser version or font set may produce different pixels. The scanner verifies the hashes first. The negative-only check compares against p056.json. The original P055 baseline stays in results.json. To include the original 153 screenshots and 540 texts, run scripts/p056.py with the same Python interpreter.',
  '','```powershell','.venv/Scripts/python.exe -B -X utf8 scripts/everyday.py','node scripts/everyday-report.mjs','```','',
  'To reproduce the fixtures, run `node scripts/everyday.mjs` with Edge in a clean copy. They use locally authored HTML, CSS and Lucide icons. No live apps, browser history, real accounts or network requests are needed. The language label indicates the main interface language. Translation screens contain both languages.',
  '',
  'Treat these counts as regression data. Related layouts, shared content, theme choices and synthetic examples limit generalization. Screens with no private information cannot measure recall.','','')
fs.writeFileSync(dir+'README.md',report.join('\n').trimEnd()+'\n')

function marks(r){
  return r.masks.map(m=>{
    const optional=m.tier==='low'
    const label=m.kind+' · '+m.tier
    return [m,m.continuation].filter(Boolean).map(b=>
      `<span title="${label}" class="box ${optional?'optional':''}" style="left:${100*b.x/r.width}%;top:${100*b.y/r.height}%;width:${100*(b.right-b.x)/r.width}%;height:${100*(b.bottom-b.y)/r.height}%"></span>`
    ).join('')
  }).join('')
}
const title=r=>r.slug[0].toUpperCase()+r.slug.slice(1)+' · '+r.language.toUpperCase()
const cards=rows.sort((a,b)=>b.masks.length-a.masks.length).map(r=>
  `<article data-surface="${r.surface}" data-lang="${r.language}" data-n="${r.masks.length}" data-q="${defaults(r)}">
  <div class="caption"><div><strong>${title(r)}</strong><small>${r.surface==='web'?'Website':'App'} · ${r.theme} · ${r.width} × ${r.height}</small></div>
  <div class="num">P055　${r.masks.length}　→　P056　${r.after.length}</div></div>
  <button aria-label="Enlarge ${title(r)}"><img src="${r.file}" width="${r.width}" height="${r.height}" alt="${title(r)}"><span class="old">${marks(r)}</span><span class="new">${marks({...r,masks:r.after})}</span></button></article>`
).join('')
const html=`<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Everyday screenshots · PrivacyBro</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#f4f5f9;color:#172136;font:16px/1.45 "Segoe UI",sans-serif}
main,header{max-width:1420px;margin:auto;padding:2vw 4vw}
header{padding-top:38px;padding-bottom:18px}h1{letter-spacing:-.04em;font-size:clamp(26px,4vw,48px);margin:6px 0}
small{display:block;color:#5a6576}b{color:#17565e;letter-spacing:.12em;font-size:12px}
.stats,nav,.caption{display:flex;gap:18px;flex-wrap:wrap;align-items:center}
.stats{margin:26px 0 8px;gap:6vw}.stats strong{display:block;font-size:28px}
section{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(480px,100%),1fr));gap:22px;align-items:start}
article,dialog{background:white;border:1px solid #d7dce6;border-radius:12px;overflow:hidden;box-shadow:0 2px 3px #17365808}
.caption{padding:14px 18px;justify-content:space-between;gap:6px}
.num{font-size:14px;color:#475367;font-variant-numeric:tabular-nums}
button{cursor:zoom-in;position:relative;display:block;border:none;padding:0;background:none;width:100%}
img{width:100%;height:auto;display:block}.box{position:absolute;outline:2px solid #ec2965;background:#ff286a25;box-shadow:0 0 0 3px #fff8}
.optional{outline:2px dashed #ed9907;background:#ffbf3030}
.hide .box,.quick .optional,body:not(.after) .new,.after .old{display:none}
select,dialog button.close{font:inherit;border-radius:7px;border:1px solid #ced5e2;padding:7px 10px;background:white;color:inherit}
nav{gap:10px;margin-bottom:12px}output{margin-left:auto}
dialog{position:fixed;max-width:96vw;max-height:94vh;padding:0;overflow:auto}
dialog::backdrop{background:#0f1936c9}dialog button{cursor:zoom-out}dialog button.close{width:auto;cursor:pointer}
dialog img{max-height:80vh;width:auto;max-width:90vw}
</style>
<header><b>PRIVACYBRO　/　LOCAL TEST RESULTS</b><h1>Everyday screenshots</h1>
60 synthetic screens with no private data. Every highlighted area is a false detection. Counts compare P055 → P056.
<div class="stats"><div><strong>${q} → ${newQ}</strong>Quick Review affected</div><div><strong>${a} → ${newA}</strong>Automatic affected</div><div><strong style="color:#bc1753">${def} → ${newDef}</strong>Default masks · solid</div><div><strong style="color:#915900">${extra} → ${newExtra}</strong>Optional masks · dashed</div></div></header>
<main><nav>
<select aria-label="Detection filter" id="show"><option value="all">All screenshots</option><option value="hit">Any detection</option><option value="selected">Default mask</option><option value="extra">Optional suggestion</option><option value="clear">No detections</option></select>
<select aria-label="Language" id="lang"><option value="">Both languages</option><option value="en">English</option><option value="uk">Ukrainian</option></select>
<select aria-label="Surface" id="surface"><option value="">Apps and websites</option><option value="app">Apps</option><option value="web">Websites</option></select>
<select aria-label="Overlays" id="overlay"><option value="">P055 · All masks</option><option value="after">P056 · All masks</option><option value="quick">P055 · Defaults only</option><option value="hide">Original images</option></select>
<output></output></nav><p>Filter by the original P055 results, then switch overlays to compare. Click a screenshot to enlarge it. Hover over a box to inspect its category and confidence.</p>
<section>${cards}</section></main>
<dialog aria-label="Screenshot detail"></dialog>
<script>
const dialog=document.querySelector('dialog')
const cards=[...document.querySelectorAll('article')]
function update(){
  const [show,lang,surface,overlay]=[...document.querySelectorAll('select')].map(el=>el.value)
  document.body.className=overlay
  let visible=0
  for(const card of cards){
    const d=card.dataset
    const ok={all:true,hit:+d.n>0,selected:+d.q>0,extra:+d.n>+d.q,clear:+d.n===0}[show]
    card.hidden=!ok||(lang&&lang!==d.lang)||(surface&&surface!==d.surface)
    if(!card.hidden) visible++
  }
  document.querySelector('output').textContent=visible+' of '+cards.length
}
document.addEventListener('change',update)
for(const card of cards)card.querySelector('button').onclick=()=>{
  dialog.innerHTML=card.innerHTML
  dialog.querySelector('.caption').insertAdjacentHTML('beforeend','<button class="close">Close</button>')
  dialog.showModal()
}
dialog.onclick=()=>dialog.close()
update()
</script></html>`
fs.writeFileSync(dir+'index.html',html)
fs.copyFileSync('node_modules/lucide/LICENSE',dir+'Lucide-LICENSE.txt')
console.log('Gallery verified against',n,'rows with',def,'default and',extra,'optional masks')

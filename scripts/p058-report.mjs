// Offline before/after viewer. Only geometry from the two scanner runs is drawn.
import {readFileSync, writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const fresh=process.argv.includes('--p059')
const dir=fresh?'PrivacyBro-P059/':'PrivacyBro-P057/'
const prior=fresh?'P058':'P057', next=fresh?'P059':'P058'
const load=file=>JSON.parse(readFileSync(dir+file,'utf8'))
const before=fresh?load('before.json').rows:load('results.json'), after=fresh?load('after.json').rows:load('p058.json')
const rows=load('manifest.json').map((r,i)=>{
  assert.match(r.file,/^[a-z0-9-]+\.png$/)
  assert.equal(r.targets.length,0)
  for(const run of [before,after]){
    assert.equal(run[i].file,r.file)
    assert.equal(run[i].ner,'model')
  }
  return {...r,pre:before[i].masks,post:after[i].masks}
}).sort((a,b)=>b.pre.length-a.pre.length)
assert.equal(rows.length,100)
const metrics=key=>{
  const all=rows.flatMap(r=>r[key])
  return [all.length,rows.filter(r=>r[key].length).length,all.filter(m=>m.tier!=='low').length,
    rows.filter(r=>r[key].some(m=>m.tier!=='low')).length]
}
const old=metrics('pre'), current=metrics('post')
const label=['False positives','Affected screens','Default masks','Quick Review affected']
const cards=rows.map((r,i)=>{
  const title=r.file.slice(0,3)+' · '+r.layout+' · '+r.language.toUpperCase()+' · '+r.surface
  const marks=key=>r[key].map(m=>[m,m.continuation].filter(Boolean).map(b=>
    `<i class="${key} ${m.tier}" title="${m.kind} · ${m.tier}" style="left:${100*b.x/r.width}%;top:${100*b.y/r.height}%;width:${100*(b.right-b.x)/r.width}%;height:${100*(b.bottom-b.y)/r.height}%"></i>`
  ).join('')).join('')
  return `<article data-split="${r.split||''}" data-hit="${!!r.pre.length}" data-lang="${r.language}" data-type="${r.surface}">
    <header><strong>${title}</strong><span>${r.pre.length} → ${r.post.length} flags</span></header>
    <button aria-label="Inspect ${title}"><img width="${r.width}" height="${r.height}" src="${r.file}" alt="${title}">${marks('pre')}${marks('post')}</button></article>`
}).join('')
writeFileSync(dir+(fresh?'index.html':'p058.html'),`<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>PrivacyBro · ${prior} to ${next}</title>
<style>
*{box-sizing:border-box}body{margin:auto;max-width:1500px;padding:4vw;background:#f4f6fa;color:#122340;font:16px/1.5 "Segoe UI",sans-serif}
b{letter-spacing:.1em;font-size:12px;color:#07695c}h1{margin:6px 0;font-size:clamp(28px,4vw,50px);letter-spacing:-.04em}
p{max-width:76ch;color:#4e5e73}section{display:grid;gap:20px;grid-template-columns:repeat(auto-fit,minmax(min(500px,100%),1fr))}
aside,nav,header,form{display:flex;align-items:center;gap:14px;flex-wrap:wrap}
aside{gap:4vw;margin:25px 0}aside strong{display:block;font-size:29px}em{font-style:normal;color:#007568}
header,form{justify-content:space-between;padding:14px}article,dialog{background:white;border:1px solid #dae1ec;border-radius:12px;overflow:hidden}
header span{color:#556579}nav{margin:18px 0}select,button{font:inherit;cursor:pointer;background:white;color:inherit;border:1px solid #bac8db;padding:7px 12px;border-radius:7px}
output{margin-left:auto}button:has(img){position:relative;display:block;width:100%;padding:0;cursor:zoom-in;border:none}img{display:block;width:100%;height:auto}
i{display:block;position:absolute;outline:2px solid #d51e51;background:#f6004c25;box-shadow:0 0 0 3px #fff9}
.low{outline:2px dashed #cc7000;background:#fc920825}.before .post,.after .pre{display:none}
dialog{padding:0;max-height:96vh;max-width:96vw;overflow:auto}dialog::backdrop{background:#061532bb}dialog img{width:auto;max-width:94vw;max-height:74vh}
dialog button:has(img){cursor:pointer}dialog header{padding-top:0}
</style><body class="before">
<b>PRIVACYBRO　/　${prior} → ${next}</b>
<h1>Everyday screenshots</h1>
<p>100 synthetic screens without private data. Solid boxes show masks selected in Quick Review. Dashed boxes show optional suggestions. ${fresh?'80 development screens and 20 screens on layouts reserved for evaluation.':'These screens guided development.'} Measure missed details on the separate labeled set.</p>
<aside>${label.map((l,i)=>`<div><strong>${old[i]} → <em>${current[i]}</em></strong>${l}</div>`).join('')}</aside>
<nav><select id="version" aria-label="Version"><option value="before">${prior} · Before</option><option value="after">${next} · After</option></select>
<select id="filter" aria-label="Filter"><option value="">All screenshots</option><option value="true">Flagged in ${prior}</option><option value="false">Clean in ${prior}</option></select>
<select id="lang" aria-label="Language"><option value="">Both languages</option><option value="en">English</option><option value="uk">Ukrainian</option></select>
<select id="surface" aria-label="Surface"><option value="">All surfaces</option><option value="app">Apps</option><option value="web">Websites</option></select><select id="split" aria-label="Sample" ${fresh?'':'hidden'}><option value="">All samples</option><option value="dev">Development</option><option value="holdout">Held out</option></select><output></output></nav>
<p>Open a screenshot to switch between the scans.</p><section>${cards}</section>
<dialog><form method="dialog"><button type="button" id="toggle"></button><button>Close</button></form><div></div></dialog>
<script>
const $=id=>document.getElementById(id)
const modal=document.querySelector('dialog')
function update(){
  document.body.className=$('version').value
  const before=$('version').value==='before'
  $('toggle').textContent=before?'Show ${next} · After':'Show ${prior} · Before'
  let n=0, flags=0
  for(const c of document.querySelectorAll('article')){
    const d=c.dataset
    c.hidden=[['filter',d.hit],['split',d.split],['lang',d.lang],['surface',d.type]].some(([id,v])=>$(id).value && $(id).value!==v)
    if(!c.hidden){n++;flags+=c.querySelectorAll(before?'.pre':'.post').length}
  }
  document.querySelector('output').textContent=n+' screens · '+flags+' boxes'
}
document.addEventListener('change',update)
function flip(){$('version').value=$('version').value==='before'?'after':'before';update()}
$('toggle').onclick=flip
for(const c of document.querySelectorAll('article'))c.querySelector('button').onclick=()=>{
  modal.querySelector('div').innerHTML=c.innerHTML
  modal.querySelector('div button').onclick=flip
  modal.showModal()
}
update()
</script></body></html>`)
console.log(prior,old,next,current)

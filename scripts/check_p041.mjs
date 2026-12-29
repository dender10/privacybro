import fs from 'node:fs'
import {createHash} from 'node:crypto'
import {execFileSync} from 'node:child_process'
import assert from 'node:assert/strict'
import {validSpan, selections, redact} from '../ui/text.ts'
import {checkPreviews} from './check_text_previews.mjs'

const suites={
  P050:{hash:'b277553069bf4b949df00cc10c4fdd66ec54c417f8d6a769e3030005599f7d0c',bounds:[0,40,80,100,120]},
  P041:{hash:'96b27b471f5ccd9717093305a2a4e9b64a18f1497e24af409950c4051763a31b',bounds:[0,20,41,61,80,100,120]},
  P043:{hash:'f472a44de02eb3ee5f54bb33ee8ef9d4b626b24eff48facb374bd0e18ca437ae',bounds:[0,25,50,70,80,100,120]},
  P044:{hash:'e8c9ff7f2b2fdc1466cc49e85c86a92926889277945f3768881b9f546dd44731',bounds:[0,40,80,100,120]}
}
const suite=Object.keys(suites).find(id=>process.argv.includes('--'+id.toLowerCase())) ?? 'P041'
const dir='PrivacyBro-Text-'+suite+'/'
const read=file=>fs.readFileSync(dir+file,'utf8')
const hash=file=>createHash('sha256').update(read(file)).digest('hex')
assert.equal(hash('Frozen.json'),suites[suite].hash)
for(const [file,digest] of Object.entries(JSON.parse(read('Frozen.json'))))
  assert.equal(hash(file),digest,file)
const key=JSON.parse(read('targets.json'))
assert.equal(key.length,120)
const scans=execFileSync('.checks/p039/scan.exe',['--'+suite.toLowerCase()],{encoding:'utf8'})
  .trim().split(/\r?\n/).map(line=>JSON.parse(line))
assert.equal(scans.length,key.length)

export async function checkTextOutputs(page) {
  await checkPreviews(page,key,read,scans,true)
}

// A target can be fully covered even when its category or edges are wrong.
const overlap=(a,b)=>a.start<b.end && b.start<a.end
const same=(a,b)=>a.start===b.start && a.end===b.end && a.kind===b.kind
function outcome(target,hits) {
  if(hits.some(h=>same(target,h))) return 'exact'
  const covered=hits.reduce((sum,h)=>sum+Math.max(0,
    Math.min(target.end,h.end)-Math.max(target.start,h.start)),0)
  if(!covered) return 'visible'
  if(covered<target.end-target.start) return 'partial'
  return hits.some(h=>h.start===target.start && h.end===target.end) ? 'wrong kind' : 'fully masked with different boundaries'
}

function score(text,items,labels,all) {
  const hits=items.filter(h=>all || h.enabled)
  const targets=labels.filter(t=>t.kind!=='keep')
  const controls=labels.filter(t=>t.kind==='keep')
  const errors=targets.map(t=>({...t,result:outcome(t,hits)}))
  const count=state=>errors.filter(t=>t.result===state).length
  const extra=hits.filter(h=>!targets.some(t=>overlap(t,h)))
  const clear=controls.filter(t=>!hits.some(h=>overlap(t,h))).length
  // Independent check of substitution and untouched text for each mode.
  let expected=text
  for(const h of [...hits].reverse())
    expected=expected.slice(0,h.start)+'████'+expected.slice(h.end)
  assert(redact(text,items.map(h=>({...h,enabled:all || h.enabled})))===expected)
  const exact=count('exact'), visible=count('visible'), partial=count('partial')
  return {n:targets.length,exact,visible,partial,hidden:targets.length-visible-partial,
    wrong:count('wrong kind'),hits:hits.length,extra:extra.length,clear,controls:controls.length,
    perfect:+(exact===targets.length && hits.length===exact),clean:+(!targets.length&&!hits.length),
    negatives:+!targets.length,exposedDocs:+(visible+partial>0),errors,extras:extra}
}

const rows=key.map(({file,lang,title,labels},i)=>{
  const text=read(file),items=selections(text,scans[i])
  for(const spans of [items,labels])
    for(const [j,s] of spans.entries())
      assert(validSpan(text,s) && (!j || s.start>=spans[j-1].end),file)
  return {file,lang,title,default:score(text,items,labels,false),all:score(text,items,labels,true)}
})
const modes=['default','all']
const table=(header,body)=>[header, header.map(()=>'---'), ...body]
  .map(cells=>'| '+cells.join(' | ')+' |').join('\n')
const pct=(n,d)=>(100*n/d).toFixed(1)+'%'
const totals=modes.map(mode=>{
  const sum=f=>rows.reduce((s,row)=>s+row[mode][f],0)
  const n=sum('n'), exact=sum('exact')
  return [mode,exact+'/'+n,pct(exact,n),pct(exact,sum('hits')),sum('hidden'),
    sum('wrong'),sum('partial'),sum('visible'),sum('exposedDocs'),sum('extra'),
    sum('clear')+'/'+sum('controls'),sum('perfect')+'/'+key.length,sum('clean')+'/'+sum('negatives')]
})
const summary=table(['Selection','Exact','Recall','Precision','Fully hidden','Wrong kind only',
  'Partial','Visible','Documents with exposure','Extra','Controls clear','Perfect','Clean negatives'],totals)

const categories=[...new Set(rows.flatMap(r=>r.default.errors.map(t=>t.kind)))]
const categoryTable=table(['Type','Targets','Default exact','All exact','Default fully hidden',
  'Default partial','Default visible','All partial','All visible','Extra default / all'],categories.map(kind=>{
  const [d,a]=modes.map(mode=>rows.flatMap(r=>r[mode].errors).filter(t=>t.kind===kind))
  const count=(ts,s)=>ts.filter(t=>t.result===s).length
  return [kind,d.length,count(d,'exact'),count(a,'exact'),
    d.length-count(d,'visible')-count(d,'partial'),count(d,'partial'),count(d,'visible'),
    count(a,'partial'),count(a,'visible'),modes.map(m=>rows.flatMap(r=>r[m].extras)
      .filter(h=>h.kind===kind).length).join(' / ')]
}))
const sections=suite==='P044' || suite==='P050'
  ? ['Unfamiliar names','Contact and document numbers','Payments','Negative controls']
  : ['Correspondence','Identity and tax','Payments','Structured records','Longer threads','Negative controls']
const {bounds}=suites[suite]
const groups=table(['Set','Documents','Targets','Default exact','All exact','Default exposures','Extra default / all'],
  [...sections,'EN','UK','MIX'].map((name,i)=>{
    const group=i>=sections.length?rows.filter(r=>r.lang===name):rows.slice(bounds[i],bounds[i+1])
    const sum=(f,m='default')=>group.reduce((s,r)=>s+r[m][f],0)
    return [name,group.length,sum('n'),sum('exact'),sum('exact','all'),sum('visible')+sum('partial'),
      sum('extra')+' / '+sum('extra','all')]
  }))
const perFile=table(['File','Scenario','Language','Targets','Exact default / all','Visible default / all',
  'Partial default / all','Extra default / all'],rows.map(r=>[
    '['+r.file.slice(0,3)+']('+r.file+')',r.title,r.lang,r.default.n,
    ...['exact','visible','partial','extra'].map(f=>r.default[f]+' / '+r.all[f])
  ]))
const span=t=>t.kind+' '+t.start+'–'+t.end
const details=rows.flatMap((r,i)=>{
  const notes=[]
  r.default.errors.forEach((t,j)=>{
    if(t.result==='exact') return
    const predictions=scans[i].filter(h=>overlap(t,h)).map(h=>span(h)+' ('+h.tier+')')
    notes.push(span(t)+' → '+t.result+' / '+r.all.errors[j].result+
      (predictions.length?' via '+predictions.join(', '):''))
  })
  for(const h of r.all.extras) notes.push('extra '+span(h)+' ('+h.tier+')')
  return notes.length?['- ['+r.file+']('+r.file+') · '+notes.join(' · ')]:[]
}).join('\n')
const report=['# '+suite+' · Unseen text benchmark',
  '120 fictional documents scored with frozen UTF-16 labels. Each occurrence counts separately. Default uses high and medium confidence. All adds the unchecked low-confidence suggestions.',
  summary,
  'Exact requires the correct category and both boundaries. Precision divides exact matches by predictions. Fully hidden includes complete coverage with a different category or different boundaries. Partial and visible distinguish some exposure from full exposure. Extra predictions do not overlap any sensitive target. Controls clear counts labelled items untouched by any selected prediction. Perfect means every prediction matches the answer key exactly.',
  '## By category',categoryTable,'## By scenario and language',groups,
  'The last three rows regroup the same documents by language. UK denotes Ukrainian.',
  '## Per document',perFile,'## Differences from the key',
  'Each target shows default / all. Positions start at zero and exclude the end. A low-tier extra is unchecked by default.',details,
  '## Limits',
  'All 240 direct replacement comparisons passed against independently applied substitutions. These checks verify the selected ranges. They cannot detect an unlabelled secret. The author of these fictional cases knew the earlier failure modes. The answer key has no independent human review. This is a challenge set, so percentages do not predict typical user outcomes.',''].join('\n\n')
console.log(summary+'\n'+categoryTable+'\n'+groups)
if(process.argv.includes('--record')) {
  fs.writeFileSync(dir+'RESULTS.md',report,{flag:'wx'})
  fs.writeFileSync(dir+'predictions.json',JSON.stringify(rows.map(({file},i)=>({file,hits:scans[i]})),null,2),{flag:'wx'})
} else if(process.argv.includes('--verify')) {
  assert(report===read('RESULTS.md'),'Report changed')
  assert.deepEqual(scans,JSON.parse(read('predictions.json')).map(r=>r.hits))
  console.log('Repeat run matched the frozen report and predictions.')
}


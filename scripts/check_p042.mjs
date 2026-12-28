// Run the production Rust scanner (including the private local AI worker).
// Compare value-free spans with P042's frozen pre-implementation experiment.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import fs from 'node:fs'
import {redact, selections, validSpan} from '../ui/text.ts'

const p043=process.argv.includes('--p043')
const dir=p043?'PrivacyBro-Text-P043/':'PrivacyBro-Text-P042/'
const read=f=>fs.readFileSync(f,'utf8')
const baseline=p043 ? [
  ...JSON.parse(read('PrivacyBro-Text-P042/predictions-after.json')),
  ...JSON.parse(read(dir+'predictions.json')).map(d=>({...d,suite:'P043'}))
] : JSON.parse(read(dir+'predictions.json'))
const restore=([start,end,kind])=>({start,end,kind})
const same=(a,b)=>a.start===b.start && a.end===b.end && a.kind===b.kind
const overlap=(a,b)=>a.start<b.end && b.start<a.end
const rows=[], audit=[]
const sets=[['P039',30,[]],['P040',30,['--p040']],['P041',120,['--p041']]]
if(p043) sets.push(['P043',120,['--p043']])
const scan=args=>execFileSync('.checks/p039/scan.exe',args,{encoding:'utf8'})
  .trim().split(/\r?\n/).map(line=>JSON.parse(line))
const coverage=(h,hits)=>hits.reduce((n,m)=>n+Math.max(0,Math.min(m.end,h.end)-Math.max(m.start,h.start)),0)
function score(labels,hits) {
  const targets=labels.filter(h=>h.kind!=='keep')
  const controls=labels.filter(h=>h.kind==='keep')
  const exact=targets.filter(h=>hits.some(m=>same(m,h))).length
  const extra=hits.filter(h=>!targets.some(t=>overlap(h,t))).length
  const clear=controls.filter(t=>!hits.some(h=>overlap(t,h))).length
  const hidden=targets.filter(t=>coverage(t,hits)===t.end-t.start).length
  const visible=targets.filter(t=>!coverage(t,hits)).length
  const perfect=+(exact===targets.length && exact===hits.length)
  return {n:targets.length,hits:hits.length,exact,extra,hidden,visible,
    partial:targets.length-hidden-visible,exposed:+(hidden!==targets.length),
    controls:controls.length,clear,perfect,negative:+!targets.length,
    clean:+(!targets.length && !hits.length)}
}
for(const [suite,count,args] of sets){
  const base='PrivacyBro-Text-'+suite+'/'
  const manifest=JSON.parse(read(base+'Frozen.json'))
  for(const [file,hash] of Object.entries(manifest))
    assert.equal(createHash('sha256').update(read(base+file)).digest('hex'),hash)
  const docs=JSON.parse(read(base+'targets.json'))
  const after=scan(args), noAI=scan([...args,'--rules-only'])
  assert.equal(after.length,count)
  assert.equal(noAI.length,count)
  assert.equal(docs.length,count)
  for(const [i,{file,labels,title}] of docs.entries()){
    const text=read(base+file)
    const old=baseline[rows.length]
    assert(old.suite===suite && old.file===file && manifest[file])
    const items=selections(text,after[i])
    assert.equal(items.length,noAI[i].length)
    let promoted=0
    for(const [j,h] of items.entries()){
      const original=noAI[i][j]
      assert(same(h,original) && validSpan(text,h))
      if(j) assert(items[j-1].end<=h.start)
      if(h.tier!==original.tier){
        assert(original.tier==='low' && h.tier==='medium' && h.kind==='name')
        promoted++
      }
    }
    for(const enabled of [false,true]){
      const selected=items.filter(h=>enabled||h.enabled)
      const expected=[...selected].reverse().reduce(
        (s,h)=>s.slice(0,h.start)+'████'+s.slice(h.end),text)
      assert(redact(text,items.map(h=>({...h,enabled:enabled||h.enabled})))===expected,file)
    }
    const modes={
      before:p043?old.hits.filter(h=>h.tier!=='low'):old.outputs.Rules.map(restore),
      numeric:noAI[i].filter(h=>h.tier!=='low'),
      after:items.filter(h=>h.enabled),
      allBefore:p043?old.hits:old.outputs['Rules with suggestions'].map(restore),
      allAfter:items
    }
    // Verify each individual target. A net gain can hide a lost detection.
    for(const t of labels.filter(t=>t.kind!=='keep')){
      for(const [before,now] of [[modes.before,modes.after],[modes.allBefore,modes.allAfter]]){
        if(before.some(h=>same(h,t))) assert(now.some(h=>same(h,t)),suite+'/'+file+' lost exact match')
        for(let p=t.start;p<t.end;p++){
          if(before.some(h=>h.start<=p && p<h.end))
            assert(now.some(h=>h.start<=p && p<h.end),suite+'/'+file+' lost coverage')
        }
      }
    }
    const scores=Object.fromEntries(Object.entries(modes).map(([k,v])=>[k,score(labels,v)]))
    rows.push({suite,file,title,labels,modes,scores,promoted})
    audit.push({suite,file,hits:after[i]})
  }
}
assert.equal(rows.length,p043?300:180)
const percent=(n,d)=>(100*n/d).toFixed(1)+'%'
function table(head,lines){
  return [head,head.map(()=>'---'),...lines].map(l=>'| '+l.join(' | ')+' |').join('\n')
}
function summary(group){
  const body=[]
  for(const [mode,name] of Object.entries({before:'Before',numeric:'Scoring only',after:'After',allBefore:'All before',allAfter:'All after'})){
    const sum=k=>group.reduce((n,r)=>n+r.scores[mode][k],0)
    body.push([name,sum('exact')+'/'+sum('n'),percent(sum('exact'),sum('hits')),percent(sum('exact'),sum('n')),
      sum('hidden'),sum('partial'),sum('visible'),sum('extra'),sum('clear')+'/'+sum('controls'),
      sum('exposed'),sum('perfect')+'/'+group.length,sum('clean')+'/'+sum('negative')])
  }
  return table(['Mode','Exact','Precision','Recall','Hidden','Partial','Visible','Extra','Controls clear','Docs exposed','Perfect','Clean negatives'],body)
}
function types(group){
  return table(['Category','Targets','Before exact','After exact','Before extra','After extra'],
    ['name','email','phone','tax','identity','passport','iban','card'].map(kind=>{
      const targets=group.flatMap(r=>r.labels.filter(t=>t.kind===kind)).length
      const counts=['before','after'].map(mode=>{
        let exact=0,extra=0
        for(const r of group){
          for(const h of r.modes[mode].filter(h=>h.kind===kind)){
            if(r.labels.some(t=>same(t,h))) exact++
            if(!r.labels.some(t=>t.kind!=='keep'&&overlap(t,h))) extra++
          }
        }
        return {exact,extra}
      })
      return [kind,targets,counts[0].exact,counts[1].exact,counts[0].extra,counts[1].extra]
    }))
}
const challenge=rows.filter(r=>r.suite===(p043?'P043':'P041'))
const report=[p043?'# P043 · Numerical context and name boundaries':'# P042 · Implemented AI confirmation and numerical context scoring',
  p043?'Before uses the saved P042 production predictions and the original P043 baseline. Scoring only disables optional AI confirmation. All includes all suggestions. See the [original P043 results](RESULTS.md).':'The default now uses local number context and exact model confirmation of optional names. Scoring only simulates model failure. All includes unchecked suggestions. The before columns use the [frozen comparison](RESULTS.md).',
  p043?'## All 300 documents':'## All 180 documents',summary(rows),types(rows),
  p043?'## P043 challenge set':'## P041 challenge set',summary(challenge),types(challenge),
  p043?'## Earlier 180 documents':'## P039 and P040 regression sets',summary(rows.filter(r=>!challenge.includes(r))),
  '## Verification',
  'Checked original hashes and every labelled occurrence in both modes. No previously exact target was lost and no previously covered part of a target was exposed. The only AI changes were '+rows.reduce((n,r)=>n+r.promoted,0)+' optional names promoted to medium. Checked all '+(rows.length*2)+' TypeScript replacements. Predictions contain offsets, kinds and tiers only.',
  'Precision divides correct boundaries and categories by predictions. Recall divides the same count by targets. Extra counts predictions outside every sensitive span. Hidden includes complete coverage regardless of category. Exposed documents have at least one visible or partially visible target. Perfect documents have exactly the labelled predictions.',
  'These are known synthetic examples used during development. New data and independent human review are still needed.',
  '## Default selection by document',
  table(['File','Scenario','Targets','Exact before / after','Extra before / after','AI confirmations'],
    rows.map(r=>['['+r.suite+'/'+r.file+'](../PrivacyBro-Text-'+r.suite+'/'+r.file+')',r.title,r.scores.before.n,
    ...['exact','extra'].map(k=>r.scores.before[k]+' / '+r.scores.after[k]),r.promoted])),''].join('\n\n')
console.log(report.split('## Default selection')[0])
const files={'AFTER.md':report,'predictions-after.json':JSON.stringify(audit,null,2)+'\n'}
for(const [file,data] of Object.entries(files)){
  if(process.argv.includes('--record'))fs.writeFileSync(dir+file,data,{flag:'wx'})
  if(process.argv.includes('--verify'))assert(read(dir+file)===data,file+' changed')
}


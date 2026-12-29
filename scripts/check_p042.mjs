// Run the production Rust scanner (including the private local AI worker).
// Compare value-free spans with each milestone's frozen baseline.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import fs from 'node:fs'
import {redact, selections, validSpan} from '../ui/text.ts'

const p043=process.argv.includes('--p043')
const p051=process.argv.includes('--p051')
const p049=p051 || process.argv.includes('--p049')
const p048=p049 || process.argv.includes('--p048')
const p044=p048 || process.argv.includes('--p044')
assert(!(p043 && p044),'Choose one milestone')
const suite=p044?'P044':p043?'P043':'P042'
const dir='PrivacyBro-Text-'+suite+'/'
const read=f=>fs.readFileSync(f,'utf8')
function frozen(file,hash) {
  const data=read(file)
  if(hash) assert.equal(createHash('sha256').update(data).digest('hex'),hash,file)
  return JSON.parse(data)
}
const previous=p044?'P043':'P042'
const saved=frozen(dir+'predictions.json',p044 && '47014c308dfc57d30fea02b9d2273aa87fffea74ad76245a7ac417035e7a27ed')
const baseline=p051 ? [
  ...frozen(dir+'predictions-p049.json','eef96567fa9ef54079e2c16e893a816366d9949a2662898f69755188ab01c722'),
  ...frozen('PrivacyBro-Text-P050/predictions.json','7c4e4e6d03054e08661e66aef6308434c50d310453462de4c81ed00823831b9d').map(d=>({...d,suite:'P050'}))
] : p049 ? frozen(dir+'predictions-p048.json','6c11fb63221a9425530867e04ddfa2416f7863f9639d0e47f8e1ac60d4cb8371') : p048 ? frozen(dir+'predictions-after.json','0145f2611f0fa3483a0ca10b4a364519c2089f8037f0c453fce27fdc358cdfa3') : p043 || p044 ? [
  ...frozen('PrivacyBro-Text-'+previous+'/predictions-after.json',p044 && '5ea6aa57ff2e8310aac496507cb7580a339b5c00012cc30f9b2688737d51c249'),
  ...saved.map(d=>({...d,suite}))
] : saved
const manifests={
  P050:'b277553069bf4b949df00cc10c4fdd66ec54c417f8d6a769e3030005599f7d0c',
  P039:'d82cc14e27a2acc3290e563e8ba7e79461a49c73e29ddf9677b33c5280f7667a',
  P040:'5fe833d02e9141fcefbe919f82a8a309424989a2dfa9f7b5a9b54a4bfd86b300',
  P041:'96b27b471f5ccd9717093305a2a4e9b64a18f1497e24af409950c4051763a31b',
  P043:'f472a44de02eb3ee5f54bb33ee8ef9d4b626b24eff48facb374bd0e18ca437ae',
  P044:'e8c9ff7f2b2fdc1466cc49e85c86a92926889277945f3768881b9f546dd44731'
}
const restore=([start,end,kind])=>({start,end,kind})
const same=(a,b)=>a.start===b.start && a.end===b.end && a.kind===b.kind
const overlap=(a,b)=>a.start<b.end && b.start<a.end
const rows=[], audit=[]
const sets=[['P039',30,[]],['P040',30,['--p040']],['P041',120,['--p041']]]
if(p043 || p044) sets.push(['P043',120,['--p043']])
if(p044) sets.push(['P044',120,['--p044']])
if(p051) sets.push(['P050',120,['--p050']])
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
  const manifest=frozen(base+'Frozen.json',p044 && manifests[suite])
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
    if(process.argv.includes('--baseline')) assert.deepEqual(after[i],old.hits,suite+'/'+file)
    const items=selections(text,after[i])
    // Confirmed names take priority. Only unconfirmed low names may be
    // removed from the rule pass. Compare positions, never array indices.
    const retained=noAI[i].filter(h=>{
      if(items.some(m=>same(m,h))) return true
      assert(p049 && h.kind==='name' && h.tier==='low')
      return false
    })
    assert.equal(items.length,retained.length)
    let promoted=0
    for(const [j,h] of items.entries()){
      const original=retained[j]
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
      before:old.hits?old.hits.filter(h=>h.tier!=='low'):old.outputs.Rules.map(restore),
      numeric:noAI[i].filter(h=>h.tier!=='low'),
      after:items.filter(h=>h.enabled),
      allBefore:old.hits ?? old.outputs['Rules with suggestions'].map(restore),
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
    if(p049 && !p051) {
      assert.deepEqual(modes.after.map(({kind,start,end,tier})=>({kind,start,end,tier})),
        modes.before.map(({kind,start,end,tier})=>({kind,start,end,tier})),suite+'/'+file+' default changed')
      for(const h of modes.allBefore) if(labels.some(t=>t.kind!=='keep' && overlap(h,t)))
        assert(modes.allAfter.some(m=>same(m,h)),suite+'/'+file+' target overlap lost')
    }
    const scores=Object.fromEntries(Object.entries(modes).map(([k,v])=>[k,score(labels,v)]))
    rows.push({suite,file,title,labels,modes,scores,promoted})
    audit.push({suite,file,hits:after[i]})
  }
}
assert.equal(rows.length,p051?540:p044?420:p043?300:180)
assert.equal(rows.length,baseline.length)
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
const challenge=rows.filter(r=>r.suite===(p051?'P050':p044?'P044':p043?'P043':'P041'))
const earlier=rows.filter(r=>!challenge.includes(r))
function changes(group) {
  const diff=k=>group.reduce((n,r)=>n+r.scores.after[k]-r.scores.before[k],0)
  const unchecked=(base,all)=>group.reduce((n,r)=>n+r.scores[all].extra-r.scores[base].extra,0)
  let demoted=0
  for(const {labels,modes} of group){
    for(const h of modes.before){
      if(labels.some(t=>t.kind!=='keep' && overlap(t,h))) continue
      if(modes.allAfter.some(m=>m.tier==='low' && same(m,h))) demoted++
    }
  }
  return [diff('exact'),diff('hidden'),diff('extra'),unchecked('before','allBefore'),
    unchecked('after','allAfter'),demoted]
}
function extras(rows,mode,kind){
  return rows.reduce((n,r)=>n+r.modes[mode].filter(h=>h.tier==='low' && h.kind===kind &&
    !r.labels.some(t=>t.kind!=='keep' && overlap(t,h))).length,0)
}
const report=[p051?'# P051 · International names and text suggestions':p049?'# P049 · Text suggestions':p048?'# P048 · Text regression checks':p044?'# P044 · Name detection and numerical context':p043?'# P043 · Numerical context and name boundaries':'# P042 · Implemented AI confirmation and numerical context scoring',
  p051?'Before combines the frozen P049 predictions for the first 420 texts with the P050 baseline for 120 new texts. All includes optional suggestions. Scoring only disables the local model.':
  p049?'P048 is the frozen baseline. All includes unchecked suggestions. Scoring only disables local model confirmation.':
  p048?'Before uses the frozen P044 production predictions reproduced at P047. All includes optional suggestions. Scoring only disables AI confirmation.':
  p044?'Before combines the P043 production results with the [original P044 baseline](RESULTS.md). Scoring only disables optional AI confirmation. All includes unchecked suggestions.':
  p043?'Before uses the saved P042 production predictions and the original P043 baseline. Scoring only disables optional AI confirmation. All includes all suggestions. See the [original P043 results](RESULTS.md).':'The default now uses local number context and exact model confirmation of optional names. Scoring only simulates model failure. All includes unchecked suggestions. The before columns use the [frozen comparison](RESULTS.md).',
  '## All '+rows.length+' documents',summary(rows),types(rows),
  ...(p049?['## Unchecked suggestions outside sensitive spans',
    table(['Category','Before','After'],['name','phone','card'].map(k=>[k,extras(rows,'allBefore',k),extras(rows,'allAfter',k)])),
    p051?'Compared each previously exact target and each covered UTF-16 position in both selection modes.':
    'Checked every default range, category and tier for equality. Every previous suggestion overlapping a target must remain at the same boundaries and category.']:[]),
  p051?'## P050 challenge set':p044?'## P044 challenge set':p043?'## P043 challenge set':'## P041 challenge set',summary(challenge),types(challenge),
  p051?'## Earlier 420 documents':p044?'## Earlier 300 documents':p043?'## Earlier 180 documents':'## P039 and P040 regression sets',summary(earlier),
  ...(p044?[types(earlier),'## Changes to default and unchecked selections',
    table(['Set','Exact change','Hidden change','Extra change','Unchecked extras before','Unchecked extras after','Moved to unchecked'],
      [['All',...changes(rows)],[p051?'P050':'P044',...changes(challenge)],['Earlier',...changes(earlier)]]),
    'Changes are after minus before for default selections. Unchecked extras cover only non-sensitive text. Moved to unchecked counts previously selected extras that remain as suggestions with identical boundaries and category.'
  ]:[]),
  '## Verification',
  'Checked original hashes and every labelled occurrence in both modes. No previously exact target was lost and no previously covered part of a target was exposed. '+(p049?'The local model confirmed '+rows.reduce((n,r)=>n+r.promoted,0)+' optional names before filtering unconfirmed captions.':'The only AI changes were '+rows.reduce((n,r)=>n+r.promoted,0)+' optional names promoted to medium.')+' Checked all '+(rows.length*2)+' TypeScript replacements. Predictions contain offsets, kinds and tiers only.',
  'Precision divides correct boundaries and categories by predictions. Recall divides the same count by targets. Extra counts predictions outside every sensitive span. Hidden includes complete coverage regardless of category. Exposed documents have at least one visible or partially visible target. Perfect documents have exactly the labelled predictions.',
  'These are known synthetic examples used during development. New data and independent human review are still needed.',
  ...(p049?['## Remaining false suggestions by document',
    table(['File','Scenario','Before','After','Remaining categories'],rows.filter(r=>r.scores.allAfter.extra)
      .map(r=>[r.suite+'/'+r.file,r.title,r.scores.allBefore.extra,r.scores.allAfter.extra,
        ['name','phone','card'].filter(k=>extras([r],'allAfter',k)>0).join(', ')]))]:[]),
  ...(p051?['## Remaining incomplete fields',
    table(['File','Type and offsets','Covered units by default','Covered units with suggestions','Length'],
      rows.flatMap(r=>r.labels.filter(t=>t.kind!=='keep'&&!r.modes.after.some(h=>same(h,t)))
        .map(t=>[r.suite+'/'+r.file,t.kind+' '+t.start+'–'+t.end,coverage(t,r.modes.after),coverage(t,r.modes.allAfter),t.end-t.start])))]:[]),
  '## Default selection by document',
  table(['File','Scenario','Targets','Exact before / after','Extra before / after','AI confirmations'],
    rows.map(r=>['['+r.suite+'/'+r.file+'](../PrivacyBro-Text-'+r.suite+'/'+r.file+')',r.title,r.scores.before.n,
    ...['exact','extra'].map(k=>r.scores.before[k]+' / '+r.scores.after[k]),r.promoted])),''].join('\n\n')
console.log(report.split('## Remaining false')[0].split('## Default selection')[0])
if(p049) console.log('All',rows.length,'document checks passed')
const files=p051 ? {'P051.md':report,'predictions-p051.json':JSON.stringify(audit,null,2)+'\n'} : p049 ? {'P049.md':report,'predictions-p049.json':JSON.stringify(audit,null,2)+'\n'} : p048 ? {'P048.md':report,'predictions-p048.json':JSON.stringify(audit,null,2)+'\n'} : {'AFTER.md':report,'predictions-after.json':JSON.stringify(audit,null,2)+'\n'}
const destination=p051?'PrivacyBro-Text-P050/':dir
for(const [file,data] of Object.entries(files)){
  if(process.argv.includes('--record'))fs.writeFileSync(destination+file,data,{flag:'wx'})
  if(process.argv.includes('--verify'))assert(read(destination+file)===data,file+' changed')
}


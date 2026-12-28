import fs from 'node:fs'
import {createHash} from 'node:crypto'
import {execFileSync} from 'node:child_process'
import {selections,redact} from '../ui/text.ts'
import assert from 'node:assert/strict'

const challenge=process.argv.includes('--p040')
const dir=challenge?'PrivacyBro-Text-P040/':'PrivacyBro-Text-P039/'
const read=file=>fs.readFileSync(dir+file,'utf8')
const key=JSON.parse(read('targets.json'))
const frozen=JSON.parse(read('Frozen.json'))
for(const [file,hash] of Object.entries(frozen))
  assert.equal(createHash('sha256').update(read(file)).digest('hex'),hash)
assert.equal(key.length,30)
const scans=execFileSync('.checks/p039/scan.exe',challenge?['--p040']:[],{encoding:'utf8'}).trim().split(/\r?\n/).map(s=>JSON.parse(s))
assert.equal(scans.length,key.length)
const audit=[]
const rows=[], details=[], totals=[], kinds={}
const same=(a,b)=>a.kind===b.kind&&a.start===b.start&&a.end===b.end
const overlap=(a,b)=>a.start<b.end&&a.end>b.start
const sum=field=>totals.reduce((n,m)=>n+m[field],0)
for(const [i,{file,title,labels,lang}] of key.entries()){
 const text=read(file), items=selections(text,scans[i])
 const targets=labels.filter(m=>m.kind!=='keep'), controls=labels.filter(m=>m.kind==='keep')
 audit.push({file,hits:scans[i]})
 const results=[items.filter(m=>m.enabled),items].map((hits,mode)=>{
   const exact=targets.filter(a=>hits.some(b=>same(a,b))).length
   const touched=controls.filter(a=>hits.some(b=>overlap(a,b))).length
   const extra=hits.filter(a=>!targets.some(b=>overlap(a,b))).length
   const covered=targets.filter(a=>hits.some(b=>b.start<=a.start&&b.end>=a.end)).length
   const perfect=+(exact===targets.length&&hits.length===exact)
   const clean=+(!targets.length&&!hits.length)
   const score={exact,covered,touched,extra,perfect,clean,hits:hits.length}
   for(const m of targets){
     const k=kinds[m.kind]??={total:0,d:0,a:0}
     if(!mode) k.total++
     if(hits.some(b=>same(m,b))) k[mode?'a':'d']++
   }
   let expected=text
   for(const h of [...hits].reverse()) expected=expected.slice(0,h.start)+'████'+expected.slice(h.end)
   assert.equal(redact(text,items.map(m=>({...m,enabled:!!mode||m.enabled}))),expected)
   return score
 })
 const [d,a]=results
 totals.push({n:targets.length,c:controls.length,d,a})
 const id=file.slice(0,2)
 rows.push('| ['+id+']('+file+') | '+lang+' | '+title+' | '+targets.length+' | '+d.exact+' | '+a.exact+' | '+d.extra+' / '+a.extra+' |')
 const issues=[]
 for(const t of targets){
   if(items.some(m=>same(m,t)&&m.enabled)) continue
   const h=items.find(m=>overlap(m,t))
   issues.push(t.kind+' '+t.start+'–'+t.end+' → '+(!h?'missed':same(h,t)?'unchecked':h.kind+' '+h.start+'–'+h.end+' ('+h.tier+')'))
 }
 for(const h of items.filter(m=>!targets.some(t=>overlap(m,t))))
   issues.push('extra '+h.kind+' '+h.start+'–'+h.end+' ('+h.tier+')')
 if(issues.length) details.push('- '+id+' · '+issues.join(' · '))
}
const total=(mode,k)=>totals.reduce((n,t)=>n+t[mode][k],0)
const summary=['d','a'].map(mode=>{
 const count=k=>total(mode,k)
 const percent=(n,d)=>(100*n/d).toFixed(1)+'%'
 return '| '+[mode==='d'?'Default':'All suggestions',count('exact')+'/'+sum('n'),percent(count('exact'),sum('n')),percent(count('exact'),count('hits')),count('covered'),count('extra'),sum('c')-count('touched')+'/'+sum('c'),count('perfect')+'/30',count('clean')+'/'+totals.filter(t=>!t.n).length].join(' | ')+' |'
})
const report=[challenge?'# P040 · Plain text regression':'# P039 · Plain text regression','',
'Thirty fictional documents, labelled before the first run. See the [original baseline](RESULTS.md) for the comparison. Open a numbered link below to copy a document. Each repeated occurrence counts separately.','',
'| Selection | Exact | Recall | Precision | Fully covered | Extra | Controls clear | Perfect documents | Clean negatives |',
'|---|---:|---:|---:|---:|---:|---:|---:|---:|',...summary,'',
'Exact requires the correct category and both boundaries. Precision divides exact matches by all predictions. Fully covered counts a target contained in one prediction regardless of category or excess masking. Extra counts predictions with no target overlap. A partial match or wrong category hurts exact precision and recall. A perfect document has exactly the intended predictions. All suggestions includes every low-tier guess, even incorrect ones.','',
'| Category | Targets | Default exact | All exact |','|---|---:|---:|---:|',...Object.entries(kinds).map(([k,v])=>'| '+[k,v.total,v.d,v.a].join(' | ')+' |'),'',
'| File | Language | Scenario | Targets | Default exact | All exact | Extra default / all |','|---|---|---|---:|---:|---:|---:|',...rows,'',
'## Differences from the key','',
...(details.length ? ['Offsets count UTF-16 units from zero, excluding the end. Unchecked means the correct match was available as a suggestion.','',...details] : ['No differences.']),'',
'## Scope','',
challenge?'Files 01–24 mix transcripts, forms, structured exports, banking, identity and correspondence. Files 25–30 are negative controls. The labels cover names as printed, including initials and particles. Controls include operational IDs, places, headings and amounts. Odd files use CRLF, even files LF.':'Files 01–05 cover correspondence, 06–10 finance, 11–15 support, 16–20 applications and employment, 21–25 mixed chat and 26–30 documents without sensitive targets. Addresses are outside the eight categories. File 22 deliberately revisits a previously reported address. Odd files use CRLF, even files LF. Keep controls include dates, amounts, addresses and operational identifiers.','',
'The production TypeScript replacement function matched an independent right-to-left replacement for all 60 outputs. This checks preservation outside predicted ranges, not whether the choices were correct. No clipboard or UI was exercised. These AI-authored cases and labels have no independent human scoring and do not estimate real-world accuracy.',''].join('\n')
console.log(report)
if(challenge && process.argv.includes('--record')) fs.writeFileSync(dir+'predictions-after.json',JSON.stringify(audit,null,2),{flag:'wx'})
if(process.argv.includes('--record')) fs.writeFileSync(dir+'AFTER.md',report,{flag:'wx'})

// Optional end-to-end check against the frozen labels, independent of the
// predicted spans. The browser gets the real detector output for each file.
export async function checkTextOutputs(page) {
  const {checkPreviews} = await import('./check_text_previews.mjs')
  await checkPreviews(page, key, read, scans)
}

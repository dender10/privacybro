// P045. Run from the repository root with one or two Rust test executables.
// node scripts/check_p045.mjs --render
// node scripts/check_p045.mjs <before.exe> <after.exe>
// Only fictional fixture PNGs are generated. Recognition stays inside the worker.
import assert from 'node:assert/strict'
import {spawnSync} from 'node:child_process'
import {comparePixels} from './check_exports.mjs'
import {readFileSync, mkdirSync, readdirSync, writeFileSync} from 'node:fs'
import {delimiter, dirname, resolve} from 'node:path'
import {chromium} from 'playwright-core'

// Each row is a visible label, a synthetic value and its expected category.
// "keep" means no automatic mask may touch the value. An unchecked
// suggestion over it is reported separately, including in the all-on score.
const probes = [
  [
    ['Print job', '415-555-0164', 'keep'],
    ['Desk phone', '415-555-0164', 'phone'],
    ['Copies', '350', 'keep']
  ], [
    ['Код відправлення', '067 555 21 39', 'keep'],
    ['Телефон', '067 555 21 93', 'phone'],
    ['Номер партії', '050 555 72 04', 'keep']
  ], [
    ['Merchant', '4242 4242 4242 4242', 'keep'],
    ['Debit card', '4000 0000 0000 0002', 'card'],
    ['Tax ID', '3804516297', 'tax']
  ], [
    ['Номер переказу', '4111 1111 1111 1111', 'keep'],
    ['Картка', '5555 5555 5555 4444', 'card'],
    ['ID-картка', '008329514', 'identity']
  ], [
    ['Passenger name', 'Elodie van der Velde', 'name'],
    ['Passport', 'AK741285', 'passport'],
    ['Booking reference', '3125550172', 'keep']
  ], [
    ['ПІБ', 'Орися Левицька-Сич', 'name'],
    ['РНОКПП', '3401786529', 'tax'],
    ['Номер заявки', '3401786592', 'keep']
  ], [
    ['Build version', '2026.12.15.02', 'keep'],
    ['Unix timestamp', '1767132840', 'keep'],
    ['File size', '4294967296 bytes', 'keep']
  ], [
    ['Routing key', '2025550145', 'keep'],
    ['Mobile', '2025550154', 'phone'],
    ['Recipient', 'Amira El Khatib', 'name']
  ]
]
const folder = resolve('.checks/p045')
const files = probes.map((_,i)=>String(i+1).padStart(2,'0')+'.png')
export async function render(){
  mkdirSync(folder,{recursive:true})
  const pngs = ()=>readdirSync(folder).filter(f=>f.toLowerCase().endsWith('.png')).sort()
  assert(pngs().every(f=>files.includes(f)),'Unexpected PNG in probe directory')

  // Fixed gold rectangles independent of the scanner. Only compare ink
  // inside each, so white margins around the glyphs do not count as leaks.
  const gold = []
  const browser = await chromium.launch({channel:'msedge',headless:true})
  try {
    const page = await browser.newPage()
    for(const [i,rows] of probes.entries()){
      const {png,targets} = await page.evaluate(rows=>{
        const canvas = document.createElement('canvas')
        canvas.width=750
        canvas.height=220
        const ctx=canvas.getContext('2d',{willReadFrequently:true})
        ctx.fillStyle='#fff'
        ctx.fillRect(0,0,canvas.width,canvas.height)
        ctx.fillStyle='#15263a'
        ctx.font='22px Arial'
        const targets=rows.map(([label,value,kind],j)=>{
          const top=24+j*66
          if(ctx.measureText(label+':').width>255 || ctx.measureText(value).width>395)
            throw Error('Fixture text too wide')
          ctx.textAlign='right'
          ctx.fillText(label+':',276,top+25)
          ctx.textAlign='left'
          ctx.fillText(value,290,top+25)
          const pixels=ctx.getImageData(288,top,410,36).data
          const ink=[]
          for(let k=0;k<pixels.length;k+=4){
            if(pixels[k]<210) ink.push([288+k/4%410,top+Math.floor(k/4/410)])
          }
          if(!ink.length) throw Error('Empty expected region')
          return {kind,ink}
        })
        return {png:canvas.toDataURL('image/png').split(',')[1],targets}
      },rows)
      writeFileSync(resolve(folder,files[i]),Buffer.from(png,'base64'))
      gold.push(targets)
    }
  } finally {
    await browser.close()
  }
  assert.deepEqual(pngs(),files)
  console.log('P045 synthetic screenshots rendered:',files.length)

  return gold
}

function run(executable){
  const exe=resolve(executable)
  const env={...process.env,RUST_MIN_STACK:'8388608'}
  env.PATH=[dirname(dirname(exe)),resolve('src-tauri/target/debug'),process.env.PATH].join(delimiter)
  const result=spawnSync(exe,['--ignored','--exact','worker::tests::p045_boxes','--nocapture','--test-threads=1'],{env,encoding:'utf8'})
  if(result.error) throw result.error
  assert.equal(result.status,0,'Probe scanner failed')
  const scans=result.stdout.split('\n').filter(line=>line.includes('PBBOX '))
    .map(line=>JSON.parse(line.split('PBBOX ')[1]))
  assert.equal(scans.length,probes.length,'Expected p045_boxes output for each fixture')
  for(const scan of scans) for(const mask of scan) assert(!('value' in mask))
  return scans
}

const covers = (mask,[x,y])=>[mask,mask.continuation].some(b=>
  b && b.x<=x && x<b.right && b.y<=y && y<b.bottom)
export function score(gold,scans,all){
  const totals={covered:0,targets:0,partial:0,clear:0,controls:0,extras:0,unrelated:0,low:0}
  for(const [i,scan] of scans.entries()){
    const masks=scan.filter(m=>all || m.tier!=='low')
    totals.low+=scan.filter(m=>m.tier==='low').length
    const matched=new Set()
    const details=[]
    for(const [j,{kind,ink}] of gold[i].entries()){
      const keep=kind==='keep'
      const hits=masks.filter(m=>(keep || m.kind===kind) && ink.some(pt=>covers(m,pt)))
      hits.forEach(m=>matched.add(m))
      if(keep){
        totals.controls++
        if(!hits.length) totals.clear++
        else details.push((j+1)+' control hit by '+hits.map(h=>h.kind).join('+'))
      }else{
        totals.targets++
        if(ink.every(pt=>hits.some(m=>covers(m,pt)))) totals.covered++
        else {
          if(hits.length) totals.partial++
          details.push((j+1)+' '+kind+(hits.length?' partial':' missed'))
        }
      }
    }
    for(const m of masks){
      if(!matched.has(m)){
        totals.unrelated++
        details.push('unmatched '+m.kind)
      }
      if(!gold[i].some(t=>t.kind===m.kind && t.ink.some(pt=>covers(m,pt)))) totals.extras++
    }
    if(details.length) console.log(files[i],details.join(', '))
  }
  console.log(totals)
  return totals
}

// Pass the actual value-free masks to the same editor used for the 85
// original screenshots. Exercise individual checkboxes, including a screen
// with no default selections. The system clipboard is never called.
async function checkEditor(page, scans) {
  let optional=0
  for(const [i,scan] of scans.entries()){
    await page.evaluate(masks=>{
      window.fixtureMasks=masks.map(m=>({...m,value:''}))
      window.original=undefined
    },scan)
    await page.setInputFiles('#file',{name:'probe.png',mimeType:'image/png',
      buffer:readFileSync(resolve(folder,files[i]))})
    await page.waitForSelector('#export:enabled')
    const boxes=page.locator('#list input')
    const expected=scan.map(m=>m.tier!=='low')
    await page.click('#preview')
    async function verify(){
      assert.deepEqual(await boxes.evaluateAll(nodes=>nodes.map(n=>n.checked)),expected)
      await page.evaluate(()=>{ window.saved=window.copied=undefined })
      await page.click('#export')
      await page.click('#copy')
      await page.waitForFunction(()=>!!window.copied)
      await page.evaluate(comparePixels,scan.filter((_,j)=>expected[j]))
    }
    await verify()
    for(const [j,mask] of scan.entries()){
      if(mask.tier!=='low') continue
      await boxes.nth(j).check()
      expected[j]=true
      await verify()
      await boxes.nth(j).uncheck()
      expected[j]=false
      await verify()
      optional++
    }
    await page.click('#clear')
  }
  console.log('Default previews verified:',scans.length,'individual opt-ins and reversals:',optional)
}

export async function checkProbes(args, page){
  assert(args.length===1 || args.length===2,'Pass --render or one or two test executables')
  const gold=await render()
  if(args[0]==='--render') return
  if(args[0]==='--score-stdin'){
    const scans=JSON.parse(readFileSync(0,'utf8'))
    assert.equal(scans.length, gold.length)
    const defaults=score(gold,scans,false)
    const all=score(gold,scans,true)
    assert.equal(defaults.covered,defaults.targets)
    assert.equal(defaults.clear,defaults.controls)
    assert.equal(defaults.extras,0)
    assert.equal(all.unrelated,0)
    return
  }
  for(const [index,exe] of args.entries()){
    const scans=run(exe)
    const name=args.length===1?'Current':index?'After':'Before'
    console.log(name,'defaults')
    const defaults=score(gold,scans,false)
    console.log(name,'all suggestions')
    const all=score(gold,scans,true)
    if(page && index===args.length-1){
      assert.equal(defaults.covered,defaults.targets)
      assert.equal(defaults.clear,defaults.controls)
      assert.equal(defaults.extras,0)
      assert.equal(all.unrelated,0)
      assert.equal(all.low,10)
      await checkEditor(page,scans)
    }
  }
}
if(import.meta.main) await checkProbes(process.argv.slice(2))

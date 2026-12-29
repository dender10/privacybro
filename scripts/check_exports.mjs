import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {execFileSync, spawnSync} from 'node:child_process'
import {readdirSync, readFileSync} from 'node:fs'
import {delimiter, dirname, resolve} from 'node:path'

const suites = [
  ['Samples', 7, null],
  ['Holdout', 8, 'PB_HOLDOUT'],
  ['Context', 10, 'PB_CONTEXT_SET'],
  ['Unseen', 10, 'PB_UNSEEN'],
  ['Complex', 10, 'PB_COMPLEX'],
  ['Challenge', 10, 'PB_CHALLENGE'],
  ['Identity', 10, 'PB_IDENTITY'],
  ['Stress', 10, 'PB_STRESS'],
  ['Finale', 10, 'PB_FINALE']
]

// Run in Edge. Build the expected bitmap with row intervals independently
// of Canvas fillRect, so off-by-one errors at mask edges are visible.
export async function comparePixels(masks) {
  const read = async bytes => {
    const image = await createImageBitmap(new Blob([bytes]))
    const {width, height} = image
    const ctx = new OffscreenCanvas(width,height).getContext('2d')
    ctx.drawImage(image,0,0)
    image.close()
    return ctx.getImageData(0,0,width,height)
  }
  const original = await read(window.original)
  const saved = await read(window.saved)
  const {width, height} = original
  const canvas = document.querySelector('canvas')
  for (const image of [canvas,saved]) {
    if (image.width !== width || image.height !== height) throw Error('Size changed')
  }
  if (window.copied.length !== window.saved.length ||
      !window.copied.every((v,i) => v === window.saved[i])) throw Error('Copy differs')

  const preview = canvas.getContext('2d').getImageData(0,0,width,height)
  const covered = new Uint8Array(width*height)
  for (const mask of masks) {
    for (const box of [mask,mask.continuation]) {
      if (!box) continue
      const {x,y,right,bottom} = box
      if (![x,y,right,bottom].every(Number.isInteger) || x<0 || y<0 ||
          x>=right || y>=bottom || right>width || bottom>height) throw Error('Invalid bounds')
      for (let row=y; row<bottom; row++) covered.fill(1,row*width+x,row*width+right)
    }
  }
  const opaque = [17,24,39,255]
  let masked = 0
  for (let p=0; p<covered.length; p++) {
    masked += covered[p]
    for (let k=0; k<4; k++) {
      const i = 4*p+k
      const expected = covered[p] ? opaque[k] : original.data[i]
      if (saved.data[i] !== expected || preview.data[i] !== expected)
        throw Error('Unexpected pixel at '+(p%width)+','+Math.floor(p/width))
    }
  }
  return {masked, pixels:covered.length}
}

export async function checkExports(page, executable) {
  assert(executable, 'Pass the Rust test executable path from cargo test --no-run')
  const harness = resolve(executable)
  const env = {...process.env, RUST_MIN_STACK:'8388608'}
  env.PATH = dirname(dirname(harness)) + delimiter + process.env.PATH
  for (const [,,flag] of suites) if (flag) delete env[flag]
  const totals = counters()
  const regressions = []
  // P036 sample_boxes removes recognized values before emitting each array.
  // Include order, kind, tier and both rectangles so equal totals cannot hide a swap.
  const baseline = JSON.parse(readFileSync(new URL('./p036-masks.json',import.meta.url),'utf8'))
  const changed = []
  for (const [name,count,flag] of suites) {
    const folder = 'PrivacyBro-'+name
    const files = readdirSync(folder).filter(f=>f.endsWith('.png')).sort()
    assert.equal(files.length,count)
    const output = execFileSync(harness,['sample_boxes','--ignored','--nocapture','--test-threads=1'],
      {encoding:'utf8',env:flag ? {...env,[flag]:'1'} : env})
    const scans = output.split('\n').filter(line=>line.includes('PBBOX '))
      .map(line=>JSON.parse(line.split('PBBOX ')[1]))
    assert.equal(scans.length,count)
    for (const [i,file] of files.entries()) {
      const key = name+'/'+file
      const digest = createHash('sha256').update(JSON.stringify(scans[i])).digest('hex')
      if (digest !== baseline[key]) changed.push(key)
      delete baseline[key]
    }
    // Score the same masks that go through Edge without storing another report.
    const predictions = Object.fromEntries(files.map((file,i)=>[file,scans[i]]))
    const score = spawnSync('.venv/Scripts/python.exe',['-B','scripts/score_exports.py',folder],{
      input:JSON.stringify(predictions), stdio:['pipe','inherit','inherit']
    })
    if (score.error) throw score.error
    if (score.status !== 0) regressions.push(name)
    await checkImages(page,folder,files,scans,totals)
    console.log(name,count,'pixel checks passed')
  }
  const {wrapped,empty,masked,pixels,reviewed,reviewedPixels} = totals
  assert(wrapped && empty && masked && pixels>masked)
  console.log({pixels,masked,wrapped,empty,reviewed,reviewedPixels})
  assert.deepEqual(Object.keys(baseline), [], 'P036 images missing from this run')
  assert.deepEqual(changed, [], 'Mask order, category, tier or region changed since P036')
  console.log('All P036 mask fingerprints and initial selections matched.')
  assert.deepEqual(regressions, [], 'Review the suites with failed answer-key checks')
}

function counters() {
  return {pixels:0,masked:0,wrapped:0,empty:0,reviewed:0,reviewedPixels:0}
}

// The P046 scanner is verified separately. Replay its value-free masks
// through the same editor and independent pixel checks as the older suites.
export async function checkScenes(page) {
  const folder = 'PrivacyBro-Scenes'
  const predictions = JSON.parse(readFileSync(folder+'/predictions-after.json','utf8'))
  const files = readdirSync(folder).filter(f=>f.endsWith('.png')).sort()
  assert.equal(files.length,30)
  assert.deepEqual(Object.keys(predictions),files)
  const totals = counters()
  await checkImages(page,folder,files,Object.values(predictions),totals)
  assert(totals.reviewed && totals.masked && totals.empty && totals.pixels > totals.masked)
  console.log('Scenes',files.length,'pixel checks passed',totals)
}

async function checkImages(page,folder,files,scans,totals) {
  for (const [i,file] of files.entries()) {
    const selected = scans[i].filter(m=>['high','medium'].includes(m.tier))
    if (!selected.length) totals.empty++
    totals.wrapped += selected.filter(m=>m.continuation).length
    await page.evaluate(masks=>{
      window.fixtureMasks = masks.map(m=>({...m,value:''}))
      window.original = window.saved = window.copied = undefined
    }, scans[i])
    await page.setInputFiles('#file',{name:'fixture.png',mimeType:'image/png',
      buffer:readFileSync(folder+'/'+file)})
    await page.waitForFunction(()=>!!window.original)
    await page.waitForSelector('#export:enabled')
    const checked = await page.locator('#list input').evaluateAll(inputs=>inputs.map(i=>i.checked))
    assert.deepEqual(checked,scans[i].map(m=>m.tier !== 'low'),folder+'/'+file)
    await page.click('#preview')
    await page.click('#export')
    await page.click('#copy')
    await page.waitForFunction(()=>!!window.copied)
    const result = await page.evaluate(comparePixels,selected)
    totals.pixels += result.pixels
    totals.masked += result.masked
    if (scans[i].length > selected.length) {
      await page.click('#all')
      assert.equal(await page.locator('#list :checked').count(),scans[i].length)
      await page.evaluate(()=>{ window.saved = window.copied = undefined })
      await page.click('#export')
      await page.click('#copy')
      await page.waitForFunction(()=>!!window.copied)
      const review = await page.evaluate(comparePixels,scans[i])
      totals.reviewed++
      totals.reviewedPixels += review.pixels
    }
    await page.click('#clear')
  }
}

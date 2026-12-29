import assert from 'node:assert/strict'

// Compare against either exact labels or actual default predictions.
// The latter allows a baseline run to check rendering even on detector errors.
export async function checkPreviews(page, key, read, scans, usePredictions=false) {
  await page.click('#textMode')
  let copied=0, optIns=0
  for (const [i,{file,labels,lang}] of key.entries()) {
    const text=read(file)
    const targets=(usePredictions ? scans[i].filter(m=>m.tier!=='low') :
      labels.filter(m=>m.kind!=='keep')).sort((a,b)=>a.start-b.start)
    let expected=text
    for (const {start,end} of [...targets].reverse())
      expected=expected.slice(0,start)+'████'+expected.slice(end)

    await page.click('#languages [lang='+(lang==='UK'?'uk':'en')+']')
    await page.evaluate(({text,matches})=>{
      window.textWrites=[]
      window.scanReceived=false
      window.__TAURI_INTERNALS__.invoke=async (cmd,data)=>{
        if (cmd==='paste_text') return text
        if (cmd==='scan_text' && data.text===text) {
          window.scanReceived=true
          return matches
        }
        if (cmd==='copy_text') {
          window.textWrites.push(data.text)
          return
        }
        throw Error('Unexpected text command or changed draft')
      }
    },{text,matches:scans[i]})
    await page.click('#textPaste')
    await page.click('#textScan')
    await page.waitForSelector('#showRedacted')
    assert(await page.evaluate(()=>window.scanReceived),file)
    const selected=await page.locator('#textList input:checked').evaluateAll(inputs=>
      inputs.map(input=>input.closest('.row').classList[1]))
    assert.deepEqual(selected,targets.map(m=>m.kind),file)
    const optional = scans[i].some(m=>m.tier==='low')
    if (optional) {
      const notice = await page.textContent('#textNotice')
      assert(notice.includes(lang==='UK'?'Невибрані':'Unchecked'),file)
    }
    await page.click('#showRedacted')
    assert((await page.textContent('#passage'))===expected,file+' preview differs')
    assert.equal(await page.evaluate(()=>window.textWrites.length),0,file)
    if (targets.length) {
      await page.click('#copyText')
      assert(await page.evaluate(s=>window.textWrites.length===1 && window.textWrites[0]===s,expected),file+' copy differs')
      copied++
    } else assert(await page.isDisabled('#copyText'),file)
    // Choose one suggestion while leaving any others unchecked, then
    // compare the preview and intercepted clipboard output byte for byte.
    if (optional && usePredictions && (process.argv.includes('--p044') || process.argv.includes('--p050'))) {
      await page.click('#textReview')
      const index=scans[i].findIndex(m=>m.tier==='low')
      const box=page.locator('#textList input').nth(index)
      assert(!(await box.isChecked()),file)
      await box.check()
      const ranges=[...targets,scans[i][index]].sort((a,b)=>b.start-a.start)
      const revised=ranges.reduce((s,m)=>s.slice(0,m.start)+'████'+s.slice(m.end),text)
      await page.click('#showRedacted')
      assert.equal(await page.textContent('#passage'),revised,file)
      await page.click('#copyText')
      assert(await page.evaluate(s=>window.textWrites.at(-1)===s,revised),file)
      optIns++
    }
    await page.click('#textClear')
  }
  console.log('Text previews verified:',key.length,'intercepted copies:',copied,'copy disabled:',key.length-copied,'individual opt-ins:',optIns)
}


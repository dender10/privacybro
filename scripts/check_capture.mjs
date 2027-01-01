import assert from 'node:assert/strict'

// No desktop input or clipboard is used. Exercise the production UI and PNG output.
export async function checkCapture(browser, main, urls) {
  await main.click('#languages [lang=en]')
  await main.click('#captureSettings')
  assert.equal(await main.locator('#workflowForm :checked').inputValue(),'quickReview')
  for (const mode of ['automatic','manual','quickReview']) {
    await main.check('#workflowForm input[value='+mode+']')
    await main.click('#saveWorkflow')
    await main.waitForSelector('#workflowDialog',{state:'hidden'})
    assert.equal(await main.evaluate(()=>window.workflow),mode)
    await main.click('#captureSettings')
  }
  await main.evaluate(()=>window.failSettings=true)
  await main.check('#workflowForm input[value=automatic]')
  await main.click('#saveWorkflow')
  await main.waitForSelector('#workflowError')
  await main.keyboard.press('Escape')
  assert.equal(await main.textContent('#workflowLabel'),'Quick Review')
  await main.evaluate(()=>window.failSettings=false)

  const page = await browser.newPage({viewport:{width:800,height:600}})
  page.setDefaultTimeout(5000)
  const errors = []
  page.on('pageerror', e=>errors.push(e.message))
  await page.route('**/*', route => {
    const url = route.request().url()
    const type = {js:'text/javascript',css:'text/css',html:'text/html',svg:'image/svg+xml'}[url.split('.').at(-1)]
    return urls.has(url) ? route.fulfill({contentType:type,body:urls.get(url)}) : route.abort()
  })
  await page.addInitScript(() => {
    window.failure = location.hash.split('/')[1]
    window.__privacyCapture = true
    window.copies = 0
    window.__TAURI_INTERNALS__ = {invoke:async (cmd,data)=>{
      if (cmd==='capture_preferences') return {mode:location.hash.slice(1).split('/')[0],shortcut:'Ctrl+Shift+S',uk:false}
      if (cmd==='capture_region') {
        window.ready = true
        if (window.failure==='cancel') throw 'cancelled'
        if (window.failure==='capture') throw 'capture'
        const canvas = document.createElement('canvas')
        canvas.width=400
        canvas.height=300
        const g=canvas.getContext('2d')
        g.fillStyle='white'
        g.fillRect(0,0,400,300)
        return (await new Promise(resolve=>canvas.toBlob(resolve))).arrayBuffer()
      }
      if (cmd==='show_preview') return
      if (cmd==='scan') {
        if (window.failure==='scan') throw 'scan'
        if (window.failure==='delay') await new Promise(resolve=>window.resume=resolve)
        return {ner:window.failure==='rules'?'rules':'model',masks:window.failure==='empty'?[]:[
          {x:10,y:10,right:55,bottom:35,tier:'high',kind:'phone',continuation:{x:10,y:50,right:55,bottom:65}},
          {x:80,y:10,right:135,bottom:35,tier:'low',kind:'name'}
        ]}
      }
      if (cmd==='copy_image') {
        window.copies++
        window.png=data
        return
      }
      if (cmd==='edit_capture') {
        if (window.failure==='handoff') {window.failure='';throw 'window'}
        window.edit=data
        return
      }
      if (cmd==='finish_capture') {window.done=true;return}
      throw new Error(cmd)
    }}
  })
  const start = async (mode,failure) => {
    await page.goto('about:blank')
    await page.setViewportSize({width:428,height:374})
    await page.goto('https://privacybro.test/index.html#'+mode+'/'+(failure||''))
    await page.waitForFunction(()=>window.ready)
    assert.equal(await page.locator('#dragBox,#picker,#captureGuide').count(),0)
  }
  const confirm = () => page.evaluate(()=>window.dispatchEvent(new Event('confirm-capture')))
  const pixels = () => page.evaluate(async () => {
    const bitmap = await createImageBitmap(new Blob([window.png],{type:'image/png'}))
    const g = new OffscreenCanvas(400,300).getContext('2d')
    g.drawImage(bitmap,0,0)
    return [[20,20],[20,55],[95,20],[220,90]].map(([x,y])=>Array.from(g.getImageData(x,y,1,1).data))
  })
  const ink=[17,24,39,255], white=[255,255,255,255]
  await start('quickReview')
  await page.waitForSelector('#copyRegion:enabled')
  assert.equal(await page.evaluate(()=>window.copies),0)
  assert(await page.evaluate(()=>document.querySelector('#floating').scrollHeight<=innerHeight))
  await confirm()
  await confirm()
  await page.waitForFunction(()=>window.png)
  assert.equal(await page.evaluate(()=>window.copies),1)
  assert.deepEqual(await pixels(),[ink,ink,white,white])
  await start('automatic')
  await page.waitForFunction(()=>window.png)
  assert.deepEqual(await pixels(),[ink,ink,ink,white])
  for (const mode of ['manual','quickReview']) {
    await start(mode)
    if (mode==='quickReview') await page.click('#thumbnail')
    await page.waitForFunction(()=>window.edit && window.done)
    assert.equal(await page.evaluate(()=>window.copies),0)
  }
  for (const mode of ['manual','quickReview']) {
    await start(mode,'handoff')
    if (mode==='quickReview') await page.click('#editRegion:enabled')
    await page.waitForFunction(()=>document.querySelector('#captureHint').textContent.includes('try again'))
    assert(await page.isVisible('#floating'))
    assert.equal(await page.isDisabled('#copyRegion'),mode==='manual')
    assert.equal(await page.evaluate(()=>!!window.done),false)
    await page.click('#editRegion')
    await page.waitForFunction(()=>window.edit && window.done)
    assert.equal(await page.evaluate(()=>window.copies),0)
  }
  await start('automatic','cancel')
  await page.waitForFunction(()=>window.done)
  assert(await page.isHidden('#floating'))
  assert.equal(await page.evaluate(()=>window.copies),0)
  await start('automatic','capture')
  await page.waitForSelector('#floating')
  assert(await page.isDisabled('#copyRegion'))
  assert(await page.isDisabled('#editRegion'))
  await page.keyboard.press('Escape')
  await page.waitForFunction(()=>window.done)
  assert.equal(await page.evaluate(()=>window.copies),0)
  for (const failure of ['scan','rules','empty','delay']) {
    await start('automatic',failure)
    if (failure==='delay') await page.waitForFunction(()=>window.resume)
    else await page.waitForSelector('#editRegion:enabled')
    await confirm()
    await page.keyboard.press('Escape')
    await page.waitForFunction(()=>window.done)
    await page.evaluate(()=>window.resume?.())
    assert.equal(await page.evaluate(()=>window.copies),0)
  }
  assert.deepEqual(errors,[])
  await page.close()
  console.log('Capture passed: settings, region handoff, preview, confirmation, flattened pixels, edit, cancellation and fallback.')
}

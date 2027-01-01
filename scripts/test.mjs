import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {chromium} from 'playwright-core'
import {readdirSync, readFileSync} from 'node:fs'

execFileSync('.venv/Scripts/python.exe', ['-B','worker/test_ocr.py','-v'], {stdio:'inherit'})

// Isolate the editors in headless Edge. Intercept native commands in memory.
// No server, real clipboard access, or files from outside the frontend build.
const browser = await chromium.launch({channel:'msedge',headless:true})
try {
  const page = await browser.newPage({viewport:{width:1000,height:670}})
  const urls = new Map()
  for (const path of ['index.html','contact.svg',...readdirSync('ui/dist/assets').map(s=>'assets/'+s)]) {
    const body = readFileSync('ui/dist/'+path)
    assert(!body.includes('AI_PROMPTS.md'))
    urls.set('https://privacybro.test/'+path,body)
  }
  await page.route('**/*', route => {
    const url = route.request().url()
    const type = {js:'text/javascript',css:'text/css',html:'text/html',svg:'image/svg+xml'}[url.split('.').at(-1)]
    return urls.has(url) ? route.fulfill({contentType:type,body:urls.get(url)}) : route.abort()
  })
  await page.addInitScript(() => {
    window.__TAURI_INTERNALS__ = { invoke:async (cmd, data) => {
      if (cmd==='get_profile') return window.profile ?? {names:[],phones:[],addresses:[],usernames:[],custom:[],generalNames:false}
      if (cmd==='save_profile') {
        if (window.failSettings) throw 'profile_changed'
        window.profile = data.profile
        return
      }
      if (cmd==='delete_profile') { delete window.profile; return }
      if (cmd==='capture_preferences') return {mode:window.workflow??'quickReview', shortcut:'Ctrl+Shift+S',uk:false}
      if (cmd==='set_workflow') {
        if (window.failSettings) throw 'settings'
        window.workflow = data.mode
        return
      }
      if (cmd==='engine_mode') return window.engineMode || 'balanced'
      if (cmd==='set_engine_mode') {
        if (window.failSettings) throw 'settings'
        window.engineMode = data.mode
        return
      }
      if (cmd==='scan') {
        window.original = data
        if (window.fixtureMasks) return {masks:window.fixtureMasks,ner:'model'}
        if (window.fail) throw 'worker'
        if (window.tax) return {masks:['tax','identity','passport'].map((kind,i)=>({
          x:80,y:80+i*50,right:225,bottom:110+i*50,tier:'high',kind,value:'•••• 0001'
        }))}
        if (window.bank) return {masks:[
          {x:100,y:80,right:450,bottom:110,tier:'medium',kind:'card',value:'•••• 1111'},
          {x:100,y:120,right:490,bottom:150,tier:'high',kind:'iban',value:'•••• 0001'}
        ]}
        return {masks:[
          {x:348,y:250,right:605,bottom:300,continuation:{x:348,y:310,right:460,bottom:324},tier:'high',kind:'email',value:'ada@example.org'},
          {x:200,y:477,right:470,bottom:516,tier:'low',kind:'email',value:'ada@example.org'}
        ]}
      }
      if (cmd==='save_png') window.saved = data
      if (cmd==='copy_image') window.copied = data
      if (cmd==='paste_image') {
        window.nativePasteRequested = true
        return window.original.buffer
      }
      if (cmd==='save_png' || cmd==='copy_image') return true
      throw new Error('Unexpected command')
    }}
  })
  let pageErrors = 0
  page.on('pageerror', () => pageErrors++)
  page.on('dialog', d => d.accept())
  await page.goto('https://privacybro.test/index.html')
  if (process.argv[2] === '--p045-exports') {
    const {checkProbes} = await import('./check_p045.mjs')
    await checkProbes(process.argv.slice(3), page)
  } else if (process.argv[2] === '--p046-exports') {
    const {checkScenes} = await import('./check_exports.mjs')
    await checkScenes(page)
  } else if (process.argv[2] === '--exports') {
    const {checkExports} = await import('./check_exports.mjs')
    await checkExports(page, process.argv[3])
  } else if (process.argv[2] === '--text-exports') {
    const {checkTextOutputs} = await import(['--p041','--p043','--p044','--p050'].some(flag=>process.argv.includes(flag)) ? './check_p041.mjs' : './check_text_benchmark.mjs')
    await checkTextOutputs(page)
  } else {
    await checkProfile(page)
    await checkModes(page)
    const {checkCapture} = await import('./check_capture.mjs')
    await checkCapture(browser, page, urls)
    await checkEditor(page)
    const {checkText} = await import('./check_text.mjs')
    await checkText(page)
  }
  assert.equal(pageErrors,0,'Unexpected editor error')
} finally {
  await browser.close()
}

async function checkProfile(page) {
  await page.click('#languages [lang=en]')
  await page.click('#profileSettings')
  const names = '#profileForm textarea[name=names]'
  const general = '#profileForm input[name=generalNames]'
  await page.waitForFunction(()=>!document.querySelector('#saveProfile').disabled)
  assert.equal(await page.isChecked(general),false)
  assert(await page.evaluate(()=>document.querySelector('#profileForm textarea').dispatchEvent(new Event('paste',{bubbles:true,cancelable:true}))))
  await page.fill(names,'  Sofia Reed  \nСофія Рід\nSofia Reed')
  const addresses = '#profileForm textarea[name=addresses]'
  const custom = '#profileForm textarea[name=custom]'
  await page.fill(addresses,'15 Cedar Lane\n8 Oak Terrace')
  await page.fill(custom,'alpine')
  await page.check(general)
  await page.click('#saveProfile')
  await page.waitForSelector('#profileDialog',{state:'hidden'})
  await page.waitForFunction(()=>document.querySelector('#profileForm textarea').value==='')
  await page.click('#profileSettings')
  await page.waitForFunction(()=>!document.querySelector('#saveProfile').disabled)
  assert.equal(await page.inputValue(names),'Sofia Reed\nСофія Рід')
  assert(await page.isChecked(general))
  assert.equal(await page.inputValue(addresses),'15 Cedar Lane\n8 Oak Terrace')
  assert.equal(await page.inputValue(custom),'alpine')
  await page.fill(names,'unsaved')
  await page.evaluate(()=>window.failSettings=true)
  await page.click('#saveProfile')
  await page.waitForSelector('#profileError')
  assert.match(await page.textContent('#profileError'), /Another window/)
  assert.equal(await page.inputValue(names),'unsaved')
  await page.click('#cancelProfile')
  await page.evaluate(()=>window.failSettings=false)
  await page.click('#languages [lang=uk]')
  await page.click('#profileSettings')
  await page.waitForFunction(()=>!document.querySelector('#saveProfile').disabled)
  assert.match(await page.textContent('#profileTitle'),/Профіль/)
  assert.equal(await page.inputValue(names),'Sofia Reed\nСофія Рід')
  await page.click('#deleteProfile')
  await page.waitForSelector('#profileDialog',{state:'hidden'})
  assert.equal(await page.evaluate(()=>window.profile),undefined)
  await page.reload()
  console.log('Profile settings passed: defaults, edit, reset, failed save, Ukrainian and delete.')
}

async function checkEditor(page) {
  await page.click('#languages [lang=en]')
  await page.click('#sample')
  await page.waitForSelector('#list .row')
  assert.deepEqual(await page.locator('#list small').allTextContents(),['Low confidence'])
  assert.equal(await page.getByRole('checkbox',{name:/Low confidence/}).isChecked(),false)
  assert.equal(await page.locator('#list :checked').count(),1)
  await page.locator('.row').last().click()
  assert.equal(await page.locator('#list :checked').count(),2)
  await page.locator('.row').last().click()
  await page.click('#draw')
  const box = await page.locator('canvas').boundingBox()
  const move = (x,y) => page.mouse.move(box.x+box.width*x/1000,box.y+box.height*y/620)
  await move(310,140)
  await page.mouse.down()
  await move(80,65)
  await page.mouse.up()
  assert.equal(await page.locator('.manual').count(),1)
  await page.click('#preview')
  await page.click('#export')
  await page.click('#copy')
  await page.waitForFunction(() => window.copied !== undefined)
  const result = await page.evaluate(async () => {
    const read = async data => {
      const bitmap = await createImageBitmap(new Blob([data]))
      const c = document.createElement('canvas')
      c.width = bitmap.width
      c.height = bitmap.height
      const ctx = c.getContext('2d')
      ctx.drawImage(bitmap,0,0)
      return ctx.getImageData(0,0,c.width,c.height).data
    }
    const saved = await read(window.saved)
    const original = await read(window.original)
    const preview = document.querySelector('canvas').getContext('2d').getImageData(0,0,1000,620).data
    let errors = 0
    for (let y=0; y<620; y++) for (let x=0; x<1000; x++) {
      const mask = (x>=348 && x<605 && y>=250 && y<300) || (x>=348 && x<460 && y>=310 && y<324)
      const manual = x>=82 && x<308 && y>=67 && y<138
      // Allow pointer coordinates to round at the display scale near manual edges.
      if (!manual && x>=78 && x<=312 && y>=63 && y<=142) continue
      for (let k=0;k<4;k++) {
        const i = 4*(y*1000+x)+k
        const expected = mask || manual ? [17,24,39,255][k] : original[i]
        if (saved[i]!==expected || saved[i]!==preview[i]) errors++
      }
    }
    return [errors, saved.length, window.copied.every((v,i) => v===window.saved[i])]
  })
  assert.deepEqual(result,[0,1000*620*4,true])
  await page.click('#review')
  await page.click('.manual button')
  assert.equal(await page.locator('.manual').count(),0)
  await checkCanvas(page)
  const original = Buffer.from(await page.evaluate(()=>Array.from(window.original)))
  await page.setInputFiles('#file',{name:'synthetic.png',mimeType:'image/png',buffer:original})
  await page.waitForSelector('#export:enabled')
  assert.equal(await page.locator('.row.email').count(),2)
  assert.equal(await page.getAttribute('#review','aria-pressed'),'true')
  assert.equal(await page.locator('#list :checked').count(),1)
  // An unreadable replacement must leave the previous review intact.
  await page.locator('.row').last().click()
  await page.setInputFiles('#file',{name:'invalid.png',mimeType:'image/png',buffer:Buffer.from('invalid')})
  await page.waitForSelector('#export:enabled')
  assert.equal(await page.locator('#list :checked').count(),2)
  // A browser-provided image takes precedence over the native paste command.
  await page.click('#clear')
  await page.evaluate(()=>{
    const clipboardData = new DataTransfer()
    clipboardData.items.add(new File([window.original],'sample.png',{type:'image/png'}))
    document.dispatchEvent(new ClipboardEvent('paste',{clipboardData}))
  })
  await page.waitForSelector('.row.email')
  assert.equal(await page.evaluate(()=>!!window.nativePasteRequested),false)
  assert.equal(await page.locator('#list :checked').count(),1)
  await page.click('#languages [lang=uk]')
  assert.equal(await page.textContent('#export'),'Зберегти PNG')
  assert.deepEqual(await page.locator('#list small').allTextContents(),['Низька впевненість'])
  await page.click('#clear')
  await page.evaluate(()=>window.bank=true)
  await page.click('#sample')
  await page.waitForSelector('.row.iban')
  assert.equal(await page.locator('#list small').count(),0)
  assert.equal(await page.textContent('.row.card strong'),'Банківська картка')
  assert.equal(await page.locator('#list :checked').count(),2)
  await page.click('#languages [lang=en]')
  assert.equal(await page.textContent('.row.card strong'),'Bank card')
  await page.click('.row.card')
  assert.equal(await page.locator('.row.iban :checked').count(),1)
  await page.click('#preview')
  assert.equal((await page.textContent('#list')).includes('0001'),false)
  await page.click('#clear')
  await page.evaluate(()=>window.tax=true)
  await page.click('#sample')
  await page.waitForSelector('.row.tax')
  assert.equal(await page.textContent('.row.tax strong'),'Tax ID')
  assert.equal(await page.textContent('.row.identity strong'),'ID card')
  assert.equal(await page.textContent('.row.passport strong'),'Passport')
  assert.equal(await page.locator('#list :checked').count(),3)
  await page.click('.row.identity')
  assert.equal(await page.locator('.row.passport :checked').count(),1)
  await page.click('#languages [lang=uk]')
  assert.equal(await page.textContent('.row.tax strong'),'ІПН')
  assert.equal(await page.textContent('.row.identity strong'),'ID-картка')
  assert.equal(await page.textContent('.row.passport strong'),'Паспорт')
  await page.click('#clear')
  await page.evaluate(()=>window.fail=true)
  await page.click('#home [data-paste]')
  await page.waitForSelector('#list p')
  assert.equal(await page.evaluate(()=>window.nativePasteRequested),true)
  assert.equal(await page.isEnabled('#draw'),true)
  assert.equal(await page.locator('#list .row').count(),0)
  await page.click('#clear')
  assert.equal(await page.isVisible('#home'),true)
  assert.equal(await page.evaluate(()=>document.querySelector('canvas').width),1)
  console.log('Editor passed: selection, drawing, zoom, resize, preview, PNG, copy, language and OCR fallback.')
}

async function checkCanvas(page) {
  const canvas = page.locator('canvas')
  const width = (await canvas.boundingBox()).width
  await page.click('#plus')
  const box = await canvas.boundingBox()
  assert(box.width > width)
  const move = (x,y) => page.mouse.move(box.x+box.width*x/1000,box.y+box.height*y/620)
  const click = async (x,y) => {
    await move(x,y)
    await page.mouse.down()
    await page.mouse.up()
  }
  // Both boxes belong to the first occurrence. The repeat stays unchecked.
  await click(390,317)
  assert.equal(await page.locator('#list :checked').count(),0)
  await click(390,275)
  assert.equal(await page.locator('.row:first-child :checked').count(),1)
  await move(460,324)
  await page.mouse.down()
  await move(520,355)
  await page.mouse.up()
  await page.click('#preview')
  await click(500,340)
  assert.equal(await page.locator('#list :checked').count(),1)
  assert.deepEqual(await canvas.evaluate(c=>Array.from(c.getContext('2d').getImageData(500,340,1,1).data)),[17,24,39,255])
  await page.keyboard.press('Escape')
  assert.equal(await page.getAttribute('#review','aria-pressed'),'true')
  await page.click('#fit')
  assert.equal((await canvas.boundingBox()).width,width)
  await page.click('#all')
  assert.equal(await page.locator('#list :checked').count(),2)
  await page.click('#preview')
}

async function checkModes(page) {
  await page.click('#languages [lang=en]')
  await page.click('#engineSettings')
  assert.equal(await page.locator('#engineForm :checked').inputValue(),'balanced')
  await page.check('input[value=performance]')
  await page.keyboard.press('Escape')
  await page.click('#engineSettings')
  assert.equal(await page.locator('#engineForm :checked').inputValue(),'balanced')
  for (const mode of ['performance','memorySaver','balanced']) {
    await page.check('input[value='+mode+']')
    await page.click('#saveMode')
    await page.waitForSelector('#engineDialog',{state:'hidden'})
    assert.equal(await page.evaluate(()=>window.engineMode),mode)
    await page.click('#engineSettings')
  }
  await page.evaluate(()=>window.failSettings=true)
  await page.check('input[value=memorySaver]')
  await page.click('#saveMode')
  await page.waitForSelector('#modeError')
  await page.click('#cancelMode')
  assert.equal(await page.textContent('#modeLabel'),'Balanced')
  await page.evaluate(()=>window.failSettings=false)
  await page.click('#languages [lang=uk]')
  await page.click('#engineSettings')
  assert.match(await page.textContent('#engineTitle'),/сканера/)
  await page.click('#cancelMode')
  await page.setViewportSize({width:900,height:600})
  await page.click('#sample')
  await page.waitForSelector('#list .row')
  for (const lang of ['uk','en']) {
    await page.click('#languages [lang='+lang+']')
    assert(await page.evaluate(()=>document.querySelector('header').scrollWidth<=innerWidth))
  }
  await page.setViewportSize({width:1000,height:670})
  await page.reload()
  console.log('Engine settings passed: modes, cancellation, save errors, Ukrainian and compact layout.')
}

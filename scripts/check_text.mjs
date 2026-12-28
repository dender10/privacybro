import assert from 'node:assert/strict'
import {Draft, redact, selections, validSpan, validText} from '../ui/text.ts'

function checkRanges() {
  const draft = new Draft()
  draft.replace(0,0,'same\r\nsame\nsame\r')
  draft.edit('same\nsame\n',0)
  assert.equal(draft.original,'same\nsame\r')
  draft.replace(5,9,'🚀 Іра\r\n')
  assert.equal(draft.original,'same\n🚀 Іра\r\n\r')
  const text = '🚀\r\nabcde'
  assert(!validText('abc\0def'))
  assert(!validSpan(text,{start:1,end:2}))
  assert(!validSpan(text,{start:0,end:3}))
  assert.throws(()=>selections(text,[{kind:'name',tier:'high',start:0,end:10}]))
  const items = selections(text,[
    {kind:'name',tier:'high',start:6,end:9},
    {kind:'email',tier:'low',start:4,end:7},
    {kind:'phone',tier:'medium',start:0,end:2}
  ])
  assert.equal(redact(text,items),'████\r\nab████')
  items[1].enabled = true
  assert.equal(redact(text,items),'████\r\n████')
  items[1].enabled = false
  assert.equal(redact(text,items),'████\r\nab████')
}

// Fabricated fixtures only. WebView2 tests the real Rust matcher separately.
export async function checkText(page) {
  checkRanges()
  const text = '📨 Іра  ada@example.org,\r\n\tada@example.org!\nsecret room <b>safe</b>'
  await page.evaluate(fixture => {
    const native = window.__TAURI_INTERNALS__
    const screenshot = native.invoke
    window.textWrites = []
    native.invoke = async (cmd,data) => {
      if (cmd === 'paste_text') return fixture
      if (cmd === 'copy_text') {
        if (window.copyFails) throw 'clipboard'
        window.textWrites.push(data.text)
        return
      }
      if (cmd === 'scan_text') {
        if (window.delay) await new Promise(resolve=>window.resumeScan = resolve)
        if (window.scanFails) throw 'scan_failed'
        const hits = Array.from(data.text.matchAll(/ada@example\.org/g))
        return hits.map((hit,i)=>({kind:'email',tier:i===0?'high':'low',
          start:hit.index,end:hit.index+hit[0].length}))
      }
      return screenshot(cmd,data)
    }
  },text)
  const click = id => page.click('#'+id)
  const disabled = id => page.isDisabled('#'+id)
  const review = async () => {
    await click('textScan')
    await page.waitForSelector('#showRedacted')
  }
  const select = async value => {
    await page.evaluate(value=>{
      const node = document.getElementById('passage').firstChild
      const start = node.data.indexOf(value)
      if (start<0) throw Error('Missing test range')
      document.getSelection().setBaseAndExtent(node,start+value.length,node,start)
    },value)
    await page.waitForSelector('#textMark:enabled')
  }
  const paste = async text => page.evaluate(text=>{
    const clipboardData = new DataTransfer()
    clipboardData.setData('text/plain',text)
    document.activeElement.dispatchEvent(new ClipboardEvent('paste',{clipboardData,bubbles:true,cancelable:true}))
  },text)

  await page.click('#languages [lang=en]')
  await click('openText')
  assert(await disabled('textScan'))
  await click('textPaste')
  await review()
  assert.equal(await page.locator('#textList .email').count(),2)
  assert.equal(await page.locator('#textList :checked').count(),1)
  assert.equal(await page.locator('#passage b').count(),0)
  assert.equal(await page.textContent('#passage'),text)
  await page.locator('#textList .email .details').last().click()
  assert.equal(await page.evaluate(()=>document.getSelection().toString()),'ada@example.org')
  assert(await page.evaluate(()=>{
    const event = new ClipboardEvent('copy',{bubbles:true,cancelable:true})
    document.getElementById('passage').dispatchEvent(event)
    return event.defaultPrevented
  }))
  await click('textAll')
  await click('textAll')
  await click('showRedacted')
  assert(await disabled('copyText'))
  await page.keyboard.press('Escape')
  await page.locator('#textList input').last().click()
  await select('secret')
  await click('textMark')
  await page.locator('#textList .manual button').first().click()
  assert(await disabled('showRedacted'))
  await select('secret room')
  await click('textMark')
  await select('room <b>')
  await click('textMark')
  await click('showRedacted')
  const expected = '📨 Іра  ada@example.org,\r\n\t████!\n████safe</b>'
  assert.equal(await page.textContent('#passage'),expected)
  assert(!(await page.textContent('#textList')).includes('ada@'))
  assert.equal(await page.evaluate(()=>window.textWrites.length),0)
  await page.evaluate(()=>window.copyFails=true)
  await click('copyText')
  await page.waitForSelector('#copyText:enabled')
  assert.equal(await page.evaluate(()=>window.textWrites.length),0)
  await page.evaluate(()=>window.copyFails=false)
  await click('copyText')
  await page.waitForFunction(()=>window.textWrites.length===1)
  assert.deepEqual(await page.evaluate(()=>window.textWrites),[expected])

  await click('imageMode')
  assert(await page.isVisible('#home'))
  await click('textMode')
  assert.equal(await page.textContent('#passage'),expected)
  await click('textReview')
  await page.locator('#textList .manual button').last().click()
  assert.equal(await page.locator('#textList .manual').count(),1)
  await click('textEdit')
  await page.locator('#draft').press('Control+End')
  await page.keyboard.type('!')
  assert(await disabled('textPreview'))
  assert.equal(await page.locator('#textList input').count(),0)
  await review()
  assert.equal(await page.textContent('#passage'),text+'!')
  await click('textClear')
  await click('imageMode')
  await paste('ada@example.org')
  assert(await page.isVisible('#draft'))
  await page.evaluate(()=>window.delay=true)
  await click('textScan')
  await page.waitForFunction(()=>!!window.resumeScan)
  await page.fill('#draft','replacement')
  await page.evaluate(()=>{ window.delay=false; window.resumeScan() })
  await page.click('#languages [lang=uk]')
  assert(await disabled('textPreview'))
  await page.evaluate(()=>window.scanFails=true)
  await review()
  await select('replacement')
  await click('textMark')
  await click('textPreview')
  assert.equal(await page.textContent('#passage'),'████')
  assert.equal(await page.textContent('#copyText'),'Копіювати результат')
  await click('textClear')
  await page.evaluate(()=>window.scanFails=false)
  await click('textSample')
  await review()
  await page.locator('#textList .email button').first().click()
  await click('textCancel')
  assert.equal(await page.locator('#textList .email').count(),2)
  await click('textClear')
  await page.fill('#draft','a'.repeat(100001))
  assert(await disabled('textScan'))
  await click('textClear')
  await page.fill('#draft','unlabelled')
  await review()
  assert.equal(await page.locator('#textList input').count(),0)
  // Real mouse selection across the single text node, with no detected rows.
  const box = await page.locator('#passage').evaluate(el=>{
    const range = new Range()
    range.selectNodeContents(el)
    const {x,y,width,height} = range.getBoundingClientRect()
    return {x,y:y+height/2,width}
  })
  await page.mouse.move(box.x+1,box.y)
  await page.mouse.down()
  await page.mouse.move(box.x+box.width+2,box.y,{steps:8})
  await page.mouse.up()
  await click('textMark')
  await click('showRedacted')
  assert.equal(await page.textContent('#passage'),'████')
  await click('textEdit')
  await page.locator('#draft').selectText()
  await paste('one\r\ntwo\nthree')
  await review()
  assert.equal(await page.textContent('#passage'),'one\r\ntwo\nthree')
  await page.focus('#passage')
  await page.keyboard.press('Control+a')
  await click('textMark')
  await click('showRedacted')
  assert.equal(await page.textContent('#passage'),'████')
  assert.equal(await page.evaluate(()=>window.textWrites.length),1)
  await click('textClear')
  await click('imageMode')
  console.log('Text editor passed: paste, repeats, ranges, overlap, preview, copy, invalidation, limits and fallback.')
}

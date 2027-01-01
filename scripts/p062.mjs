import { chromium } from 'playwright-core'
import { css, grid, side, table, icon, track } from './p057-kit.mjs'
import fs from 'node:fs'
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'

const topics = [
 ['Field Notes','BookOpen','Reading List','Forest Ecology|Ocean Currents|Desert Plants|Arctic Weather|Wetland Birds|Coral Reefs'],
 ['Frame Studio','Camera','Preset Library','Golden Hour|Silver Grain|Warm Shadows|Soft Daylight|Porcelain Glow|Amber Fade'],
 ['Launch Desk','Rocket','Release Board','Mobile Preview|Search Index|Audio Player|Banner Refresh|Keyboard Shortcuts|Desktop Sync'],
 ['Trail Guide','Map','Walking Routes','Pine Ridge|Maple Valley|Crystal Lake|Sunset Point|Cedar Falls|River Bend'],
 ['Skill Loop','GraduationCap','Course Progress','Visual Design|Music Theory|Creative Writing|Data Science|Modern History|Digital Painting'],
 ['Sound Dock','Headphones','Listening Queue','Quiet Morning|Late Night|Slow Motion|Deep Focus|City Lights|Winter Sun'],
 ['Кухня','CookingPot','Мої рецепти','Гарбузовий суп|Лимонний пиріг|Сирні палички|Яблучний штрудель|Овочеве рагу|Макова випічка'],
 ['Сховище','Cloud','Спільні папки','Робочі матеріали|Літні канікули|Новий проєкт|Зимові свята|Річний звіт|Важливі файли'],
 ['Market Cart','ShoppingBag','Saved Items','Cotton Blanket|Copper Kettle|Stone Vase|Glass Pitcher|Oak Tray|Linen Basket'],
 ['City Calendar','Calendar','Upcoming Events','Spring Market|Garden Workshop|Jazz Festival|Open Cinema|Summer Fair|Winter Carnival']
]
const names = ['Nadia','Felix','Maya','André','Iris','Elias','Leila','Tomas','Юлія','Марко']
const last = ['Romero','Novak','Lindberg','Tanaka','Dubois','Kowalski','Bennett','Mendes','Левченко','Гнатюк']
function render(i) {
 const j=i%10, k=Math.floor(i/10), ua=j===6||j===7, t=(a,b)=>ua?b:a
 const [brand,symbol,title,items]=topics[j]
 const list=items.split('|'), order=list.slice(k%6).concat(list.slice(0,k%6))
 const menu=t(['Overview','My Collection','Recently Added','Favorites','Archive','Settings'],['Огляд','Моя колекція','Нещодавно додані','Обране','Архів','Налаштування'])
 const profile=k%2===1
 const name=ua?names[8+j%2]+' '+last[8+k%3%2]:names[(j+k)%8]+' '+last[(j+2*k)%8]
 const account=profile?'<b data-kind="name">'+name+'</b>　<span data-kind="email">demo'+(i+10)+'@example.org</span>':t('Guest Mode　 ·　 Sign In','Гостьовий режим　 ·　 Увійти')
 const badge='<div class="row">'+icon('CircleUserRound',26)+' '+account+'</div>'
 const rows=order.map((s,n)=>{
  const value=12+(13*i+17*n)%87
  const meta=[value+' min',value+' MB','v2.'+value,(value/10).toFixed(1)+' km',value+'%',n+2+':'+value,value+' хв',value+' МБ','$'+value+'.00','May '+(n+12)][j]
  return [icon(symbol)+' <b>'+s+'</b>',meta,t('Apr ','Кві ')+(22-n),icon(n%2?'Star':'Bookmark'),icon('Ellipsis')]
 })
 const mode=(j+Math.floor(k/2))%5
 const cards=rows.map(([s,m,d],n)=>'<div class="card"><h3>'+s+'</h3><p>'+m+'　 <small>'+d+'</small></p>'+(j===4?track(12+(n*14+i)%86):icon('Star')+'　'+icon('Share2'))+'</div>')
 const body=[
  '<article>'+table([t('Title','Назва'),t('Details','Опис'),t('Updated','Зміни'),'',''],rows)+'</article>',
  grid(cards),
  '<article>'+rows.map(([s,m,d])=>'<div class="row">'+s+'<small class="right">'+d+'</small>'+m+icon('EllipsisVertical')+'</div>').join('')+'</article>',
  '<div class="hero"><h1>'+order[0]+'</h1>'+rows[0][1]+'　 '+icon('Heart')+'</div><br>'+grid(cards.slice(1,5),2),
  grid([t('Recent','Останні'),t('Pinned','Закріплені'),t('Saved','Збережені')].map((s,n)=>'<section><h2>'+s+'</h2>'+cards[n]+'<br>'+cards[n+3]+'</section>'))
 ][mode]
 const content='<h1>'+title+'</h1>'+(mode===2?badge:'')+'<div class="row">'+icon('Search')+t('Search','Пошук')+'<div class="right">'+icon('ListFilter')+' '+t('Filter','Фільтр')+'　 '+icon('LayoutGrid')+'</div></div><br>'+body+(mode===3?badge:'')
 return '<meta charset=utf-8><style>'+css+'[data-kind]{white-space:nowrap} .card{min-height:138px}</style><body class="'+((j+k)%3?'':'dark')+'" style="--size:'+(15+(j+k)%3)+'px"><header>'+icon(symbol)+'<strong>'+brand+'</strong><div class="right">'+(mode===2||mode===3?icon('Bell'):account)+'</div>'+icon('CircleUserRound')+'</header>'+(mode%2?'<nav>'+menu.join('　　 ')+'</nav>':'')+'<main>'+(mode%2?content:side(menu,content))+'</main>'
}
const dir='PrivacyBro-P062/', cache='.checks/p062/'
for(const d of [dir,cache])fs.mkdirSync(d,{recursive:true})
const browser=await chromium.launch({channel:'msedge',args:['--disable-gpu']})
try{
 const page=await browser.newPage()
 const manifest=[]
 for(let i=0;i<100;i++){
  const file=String(i+1).padStart(3,'0')+'.png'
  await page.setViewportSize({width:1220+60*(i%4),height:850})
  await page.setContent(render(i))
  const targets=await page.evaluate(()=>Array.from(document.querySelectorAll('[data-kind]'),e=>{
    const {x,y,width,height}=e.getBoundingClientRect()
    return {kind:e.dataset.kind,x:Math.floor(x),y:Math.floor(y),right:Math.ceil(x+width),bottom:Math.ceil(y+height)}
  }))
  assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
  const png=await page.screenshot({fullPage:true})
  if(targets.length){
   await page.addStyleTag({content:'[data-kind]{visibility:hidden}'})
   await page.screenshot({fullPage:true,path:cache+file})
  }
  fs.writeFileSync(dir+file,png)
  manifest.push({file,targets,sha256:createHash('sha256').update(png).digest('hex')})
 }
 assert.equal(new Set(manifest.map(r=>r.sha256)).size,100)
 fs.writeFileSync(dir+'manifest.json',JSON.stringify(manifest,null,2))
 fs.copyFileSync('node_modules/lucide/LICENSE',dir+'Lucide-LICENSE.txt')
 console.log('100 rendered')
}finally{await browser.close()}

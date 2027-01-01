// Render authored fixtures offline in a blank browser context. No desktop capture.
import {chromium} from 'playwright-core'
import {icons} from 'lucide'
import {createHash} from 'node:crypto'
import fs from 'node:fs'
import assert from 'node:assert/strict'
import {cases} from './everyday-cases.mjs'

const icon = (key,size=19) => `<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">${icons[key].map(([tag,attrs])=>`<${tag} ${Object.entries(attrs).map(([k,v])=>k+'="'+v+'"').join(' ')}/>`).join('')}</svg>`
const css = `
*{box-sizing:border-box}
body{margin:0;color:var(--ink);background:var(--bg);font:var(--size)/1.45 'Segoe UI',sans-serif;--bg:#f5f6f9;--ink:#202633;--card:#fff;--line:#dbe0e8;--dim:#5b6476;--accent:#2257bc;--soft:#e0ebff}
.dark{--bg:#16181d;--ink:#f3f4fa;--card:#22252c;--line:#373c45;--dim:#aeb5c4;--accent:#98baff;--soft:#253758;color-scheme:dark}
svg{vertical-align:middle;flex:none}
header,nav,footer,.row,.bar{display:flex;align-items:center;gap:16px}
header,nav,footer{background:var(--card);padding:12px 20px;border-bottom:1px solid var(--line)}
header{height:52px;font-size:15px}
header>svg:first-child,a,.accent{color:var(--accent)}
nav{color:var(--dim);font-size:.92em;gap:24px;padding:13px 25px}
footer{position:absolute;bottom:0;left:0;right:0;border-top:1px solid var(--line);font-size:.9em}
main{margin:0 auto;padding:22px 30px 26px;max-width:1200px}
h1,h2,h3,p{margin:0 0 14px}
h1{font-size:1.75em;letter-spacing:-.5px}
h2{font-weight:600;font-size:1.25em}
h3{font-size:1.03em}
b,strong{font-weight:600}
small,.dim{color:var(--dim);font-size:.86em}
.right{margin-left:auto}
.grid{display:grid;grid-template-columns:repeat(var(--n,3),minmax(0,1fr));gap:16px}
article,.card{padding:18px;border:1px solid var(--line);border-radius:12px;background:var(--card)}
article{margin-bottom:12px}
button,.chip{display:inline-block;font:inherit;padding:6px 14px;border:0;border-radius:7px;background:var(--soft);color:var(--accent)}
button{background:#2257bc;color:white}
.chip{font-size:.88em}
.row{padding:12px 4px;border-bottom:1px solid var(--line)}
table{width:100%;text-align:left;border-collapse:collapse;font-variant-numeric:tabular-nums}
th,td{border-bottom:1px solid var(--line);padding:11px 13px;white-space:nowrap}
th{color:var(--dim);font-weight:500;font-size:.94em}
td svg{margin-right:9px;color:var(--accent)}
.side{display:grid;grid-template-columns:23% 1fr;gap:28px}
aside{padding-right:20px;border-right:1px solid var(--line)}
aside div{padding:12px 9px;border-radius:6px}
aside div:first-child{background:var(--soft)}
.heat{table-layout:fixed}
.heat th:first-child,.heat td:first-child{width:31%}
.heat td:not(:first-child){background:#f0ae241a;text-align:right;border-left:1px solid var(--line)}
.heat th{text-align:right}
.heat th:first-child{text-align:left}
.heat th b{display:block;font-size:1.35em;color:var(--ink)}
.hero{background:linear-gradient(120deg,#164877,#456cc2 55%,#7397df);padding:32px;border-radius:15px;color:white}
.track{height:6px;border-radius:4px;background:var(--line);overflow:hidden;width:180px}
.track div{height:100%;background:var(--accent)}
`
const grid = (items,n=3)=>`<div class="grid" style="--n:${n}">${items.join('')}</div>`
const table=(headers,rows,cl='')=>`<table class="${cl}"><thead><tr>${headers.map(x=>`<th>${x}</th>`).join('')}</tr></thead><tbody>${rows.map(r=>`<tr>${r.map(x=>`<td>${x}</td>`).join('')}</tr>`).join('')}</tbody></table>`
const side=(menu,html)=>`<div class="side"><aside>${menu.map(x=>`<div>${x}</div>`).join('')}</aside><section>${html}</section></div>`
const track=x=>`<div class="track"><div style="width:${x}%"></div></div>`
const chip=x=>`<span class="chip">${x}</span>`
const right=x=>`<span class="right">${x}</span>`
const layouts=['metrics','settings','files','board','audio','translation','clock','chat','catalog','search','guide','departures','weather','reference','plans']
function screen(i,uk) {
  const [slug,surface,en,ua] = cases[i]
  const [title,topic,...items]=(uk?ua:en).split('|')
  const t=(a,b)=>uk?b:a
  const split=(a,b)=>t(a,b).split('|')
  const odd=i%2===1
  const layout=layouts[Math.floor(i/2)]
  const dark=odd !== (Math.floor(i/2)%2===1)
  const width=[1060,960,1140,1024,900,980,880,920,1120,1040,950,1090,1000,1080,1170][Math.floor(i/2)]
  const size=[15,16,14,16,16,18,16,17,15,16,17,16,16,16,16][Math.floor(i/2)]
  const app=surface==='app'
  const mark=['Activity','Settings','Folder','Columns3','Music','Languages','Clock','MessageSquare','ShoppingBag','Search','BookOpen','MapPin','CloudSun','Code','Layers'][Math.floor(i/2)]
  const header=app?`<header>${icon(mark)}<b>${title}</b>${right('−　　 □　　 ×')}</header>`:
    `<header>${icon('ArrowLeft')}${icon('RotateCw',16)}<div style="flex:1;background:var(--bg);padding:5px 16px;border-radius:25px">${icon('SlidersHorizontal',14)}　${slug}.example / ${uk?'uk':'en'}</div>${icon('Star')}${icon('EllipsisVertical')}</header>
    <nav>${icon(mark,24)}<b style="font-size:1.24em;color:var(--ink)">${title}</b>${t('Home','Головна')}　 ${t('Explore','Огляд')}　 ${t('Help','Допомога')}${right(icon('Search')+'　　 '+icon('Menu'))}</nav>`
  let content = `<h1>${topic}</h1>`
  let footer=''
  switch(layout){
    case 'metrics': {
      const heads=split('Name|CPU|Memory|Disk|Network|GPU','Ім’я|ЦП|Пам’ять|Диск|Мережа|ГП')
      const vals=['','32%','61%','6%','2%','5%']
      content=`<div class="bar" style="margin-bottom:14px">${split('Processes|Performance|Startup|Users|Details|Services','Процеси|Продуктивність|Автозапуск|Користувачі|Подробиці|Служби').join('　　 ')}</div>`+
        table(heads.map((x,k)=>`<b>${vals[k]}</b>${x}`),[],'heat')+
        `<h2 class="accent" style="margin:14px 0 0">${topic} (6)</h2>`+
        table([],items.map((x,j)=>[icon(['Globe','FolderOpen','File','Monitor','ChartPie','Play'][j])+x,
          ['24.2','2.1','0.5','3.9','0.8','0.5'][j]+'%', ['2 404.8','153.5','16.7','245.0','38.4','102.8'][j]+t(' MB',' МБ'),
          ['3.9','0.5','0','0.1','0','0.1'][j]+t(' MB/s',' МБ/с'),(j===0?'0.1':'0')+t(' Mbps',' Мбіт/с'),j===0?'5%':'0%'].map(v=>uk?v.replaceAll('.',','):v)),'heat')
      footer=icon('ChevronUp')+t('Fewer details','Стисло')+right(chip(t('End task','Завершити завдання')))
      break
    }
    case 'settings':
      content=side(split('System|Bluetooth|Network|Personalization|Apps|Accessibility','Система|Bluetooth|Мережа|Персоналізація|Програми|Спеціальні можливості'),content+
        items.map((v,k)=>`<article class="bar">${icon(['SlidersHorizontal','Settings2','Monitor','Sun','AudioLines','Settings'][k])} ${v} ${right(k===0?track(69):k%3===2?chip(t('On','Увімкнено')+'  ●'):k===5?(odd?'120 Hz':'68%'):icon('ChevronRight'))}</article>`).join(''))
      break
    case 'files':
      content=`<article class="bar">${icon('ArrowLeft')} ${icon('ArrowUp')}　${t('This PC','Цей ПК')}　›　${topic}${right(icon('Search'))}</article>`+
        side(split('Home|Gallery|Desktop|Downloads|Documents|Pictures|Music|Videos','Головна|Галерея|Робочий стіл|Завантаження|Документи|Зображення|Музика|Відео'),
          table(split('Name|Modified|Type|Size','Ім’я|Змінено|Тип|Розмір'),items.map((x,k)=>[icon(k<2?'Folder':'FileText')+x,'0'+(k+1)+'.04.2026　14:2'+k,k<2?t('Folder','Папка'):x.split('.').pop().toUpperCase(),['','','129 KB','32 KB','28 417 KB','8 KB'][k]])))
      footer=t('6 items','Елементів 6')+right(icon('LayoutGrid'))
      break
    case 'board':
      content+=grid(split('To do|In progress|Done','До виконання|У роботі|Готово').map((x,k)=>`<section><h3>${x}　2</h3>${items.slice(2*k,2*k+2).map((v,j)=>`<article>${chip(topic)}<h2 style="margin:15px 0 32px">${v}</h2><small>${icon(k===2?'CheckCheck':'ListChecks')}　${k+j}/4　　 ${icon('MessageSquare',16)} ${j+1}</small></article>`).join('')}<div class="dim">＋ ${t('Add card','Додати картку')}</div></section>`))
      break
    case 'audio':
      content=`<div class="bar"><div class="hero" style="background:linear-gradient(145deg,#12323a,#429286,#ffc476)">${icon(odd?'Trees':'AudioLines',80)}</div><div>${t('Playlist','Плейліст')}<h1 style="font-size:34px">${topic}</h1><button>▶　${t('Play all','Відтворити все')}</button></div></div>`+
        table(['#',t('Title','Назва'),t('Album','Альбом'),icon('Clock',16)],items.map((v,k)=>[k+1,v,topic,['3:28','4:41','2:56','4:07','5:19'][k]]))
      footer=icon('SkipBack')+icon('Pause')+icon('SkipForward')+items[0]+right('1:08')+track(32)+'3:28　'+icon('Volume2')
      break
    case 'translation':
      content=`<h2>${chip(t('Text','Текст'))}　${t('Images　　 Documents　　 Websites','Зображення　　 Документи　　 Вебсайти')}</h2>`+
        grid([topic,items[0]].map((s,k)=>`<article><div class="bar accent">${split('English|Ukrainian','Українська|Англійська')[k]} ${icon('ChevronDown')}</div><div style="font-size:25px;margin:32px 0 56px">${s}</div>${icon('Volume2')}　${icon('Copy')}</article>`),2)+
        `<h3>${t('Related words','Схожі слова')}</h3>${items.slice(1).map(chip).join('　')}`
      break
    case 'clock':
      content+=grid(items.map((s,k)=>`<article><div class="bar">${icon('Timer')} ${s}${right('•••')}</div><div style="font-variant-numeric:tabular-nums;font-size:46px;margin:18px 0;text-align:center">00:${['03','05','25','15'][k]}:00</div><center>${chip('▶')}　${icon('RotateCcw')}</center></article>`),2)
      break
    case 'chat':
      content=`<div style="max-width:760px;margin:auto"><div class="bar">${right(chip(topic))}</div><p style="margin:26px 0">${items[0]}</p>`+
        table([items[1],items[5],items[6]],items.slice(2,5).map((v,k)=>[v,odd?['2','1','1.4 s'][k]:['1 MB','64 KB','PDF'][k],odd?[t('None','Немає'),t('None','Немає'),'0.5 s'][k]:[t('Files','Файли'),t('Local','Локально'),t('Folder','Папка')][k]]))+
        `<p class="dim" style="margin:24px 0 60px">${icon('Copy')}　　 ${icon('ThumbsUp')}　　 ${icon('ThumbsDown')}</p><article class="bar dim">＋　${t('Ask a question','Поставте запитання')}${right(icon('Mic'))}</article></div>`
      break
    case 'catalog':
      content+=grid(items.map((s,k)=>`<section class="card"><center style="background:hsl(${k*48+15} 40% 87%);color:hsl(${k*48+15} 35% 32%);border-radius:8px;padding:13px">${icon(odd?['Headphones','Headset','Headphones','Headphones','Headset','AudioLines'][k]:['LampDesk','LampCeiling','Lightbulb','LampWallUp','LampFloor','Lamp'][k],72)}</center><div class="bar" style="margin:10px 0 4px"><strong>${s}</strong>${right(icon('Heart',16))}</div>${uk?(k+2)+' 499 ₴':'$'+(k+2)+'9.99'}　<small>★ 4.${k+3} (${k*35+19})</small></section>`))
      break
    case 'search':
      content=`<div style="max-width:780px;margin:auto"><article class="bar">${icon('Search')} ${topic} ${right(icon('Mic'))}</article><p class="dim">${t('All　　 Images　　 Videos　　 News　　 More','Усі　　 Зображення　　 Відео　　 Новини　　 Більше')}</p>`+
        [0,2,4].map((n,k)=>`<div style="margin-top:26px"><small>${icon('Globe',16)}　${['guide','learn','answers'][k]}.example　›　${slug}</small><div class="accent" style="font-size:21px;margin:5px 0">${items[n]}</div>${items[n+1]}</div>`).join('')+'</div>'
      break
    case 'guide':
      content=`<section class="hero" style="background:linear-gradient(120deg,#195244,#418361);margin-bottom:25px">${icon(odd?'Sprout':'CookingPot',44)} <h1 style="font-family:Georgia;font-size:38px">${topic}</h1>${icon('Clock')}　${odd?10:45} ${t('min','хв')}　　 ${t('Beginner','Для початківців')}</section>`+
        `<div style="display:grid;grid-template-columns:32% 1fr;gap:32px"><article><h2>${t('What you need','Вам знадобиться')}</h2>${items.slice(3).map(s=>`<div class="row">□　${s}</div>`).join('')}</article><section><h2>${t('Steps','Інструкції')}</h2>${items.slice(0,3).map((s,k)=>`<div class="row">${chip(k+1)} ${s}</div>`).join('')}</section></div>`
      break
    case 'departures':
      content=`<h1>${icon(odd?'PlaneLanding':'TrainFront',30)}　${topic}　　 <small>14:35</small></h1>`+
        table(split('Time|Line|Station|Platform|Status','Час|Лінія|Станція|Платформа|Статус').map((v,k)=>odd?split('Time|Flight|From|Gate|Status','Час|Рейс|Звідки|Вихід|Статус')[k]:v),items.map((s,k)=>[['14:40','14:52','15:05','15:20','15:40','15:50'][k],odd?'FX '+(245+k*23):chip('M'+(k+1)),s,odd?'B'+(k+3):k+1,k===1?t('Delayed','Затримка'):t('On time','За розкладом')]))
      break
    case 'weather':
      content=`<div class="hero"><h2>${topic}</h2><div class="bar" style="font-size:54px">${icon(odd?'Sun':'Cloud',70)} ${odd?22:14}° <span style="font-size:22px">${items[0]}</span></div><br>`+
        grid(items.slice(1).map((s,k)=>`<div>${s}<br><b>${['62%',t('12 km/h','12 км/год'),t('1 012 hPa','1 012 гПа'),t('18 km','18 км')][k]}</b></div>`),4)+
        `</div><h2 style="margin-top:24px">${t('Hourly forecast','Погодинний прогноз')}</h2>`+
        grid(Array.from({length:7},(_,k)=>`<center class="card">${k+12}:00<p style="margin:14px">${icon(k<3?'Sun':'CloudSun',26)}</p><b>${[14,15,16,17,17,16,15][k]+(odd?8:0)}°</b></center>`),7)
      break
    case 'reference':
      content=side(items.slice(0,5),content+`<p>${items[5]}</p><h2>${items[4]}</h2><pre style="padding:26px;background:#172437;color:#98e4de;border-radius:12px;line-height:2;font:16px/2 Consolas">${odd?'const label = "Start";\nlabel.length;   // 5\nlabel.toUpperCase();\nlabel.includes("a");':'.grid {\n  display: grid;\n  grid-template-columns: 1fr 2fr;\n  gap: 16px;\n}'}</pre>${chip(t('Copy code','Копіювати код'))}　${t('Live preview','Перегляд') }`)
      break
    case 'plans': {
      const yes=t('Included','Включено')
      const no=t('None','Немає')
      const values=odd?[['100','500','1000'],['50','250','500'],[yes,yes,yes],['8/5','24/7','24/7']]:[['5 GB','100 GB','2 TB'],['1 GB','15 GB','50 GB'],[yes,yes,yes],[no,'30 d','90 d']]
      content+=table(['',...items.slice(0,3).map((s,k)=>`<h2>${s}</h2><b>${uk?[0,99,249][k]+' ₴':'$'+[0,4,12][k]} / ${t('month','місяць')}</b>`)],
        [...items.slice(3).map((s,k)=>[s,...values[k].map(x=>k<2&&odd?x+t(' Mbps',' Мбіт/с'):x)]),['',...items.slice(0,3).map(()=>chip(t('Select','Обрати')))]])
      break
    }
  }
  const html=`<!doctype html><html lang="${uk?'uk':'en'}"><meta charset="utf-8"><style>${css}</style><body class="${dark?'dark':''}" style="--size:${size}px">${header}<main>${content}</main>${footer?`<footer>${footer}</footer>`:''}</body></html>`
  return {slug,layout,surface,theme:dark?'dark':'light',language:uk?'uk':'en',width,html}
}

const dir='PrivacyBro-Everyday/'
const manifest=[]
const browser=await chromium.launch({channel:'msedge',args:['--disable-gpu']})
try {
  const page=await browser.newPage({offline:true})
  for(let i=0;i<cases.length;i++) for(const uk of [false,true]){
    const {html,...info}=screen(i,uk)
    const file=String(i+1).padStart(2,'0')+'-'+info.slug+'-'+info.language+'.png'
    await page.setViewportSize({width:info.width,height:900})
    await page.setContent(html)
    const height=await page.evaluate(async()=>{
      await document.fonts.ready
      return Math.ceil(document.querySelector('main').getBoundingClientRect().bottom+(document.querySelector('footer')?.offsetHeight||0)+12)
    })
    await page.setViewportSize({width:info.width,height})
    assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth && document.documentElement.scrollHeight<=innerHeight),file)
    const png=await page.screenshot()
    const sha256=createHash('sha256').update(png).digest('hex')
    manifest.push({file,...info,height,sha256,targets:[]})
    fs.mkdirSync(dir,{recursive:true})
    if(fs.existsSync(dir+file)) assert.deepEqual(createHash('sha256').update(fs.readFileSync(dir+file)).digest('hex'),sha256,file)
    else fs.writeFileSync(dir+file,png,{flag:'wx'})
  }
} finally { await browser.close() }
assert.equal(new Set(manifest.map(r=>r.sha256)).size,60)
const path=dir+'manifest.json'
if(fs.existsSync(path)) assert.deepEqual(JSON.parse(fs.readFileSync(path,'utf8')),manifest)
else fs.writeFileSync(path,JSON.stringify(manifest,null,2)+'\n',{flag:'wx'})
console.log('Verified 60 unique screenshots with zero expected masks')

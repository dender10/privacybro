import fs from 'node:fs'
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {chromium} from 'playwright-core'
import {scenes} from './p057-cases.mjs'
import {icon,css,grid,table,side,track,chip,right} from './p057-kit.mjs'

const sequence=(n,fn)=>Array.from({length:n},(_,j)=>fn(j)).join('')
const colors=['#2572d4','#789345','#be7647','#9964cd','#248886','#e65d74','#367db6','#ad822e']
const style=css+`
body{font-family:var(--face);font-size:var(--size)}
main{padding:21px 28px 30px}
nav{gap:20px;font-size:14px;padding:12px 22px}
header{height:42px;padding:7px 15px;font-size:14px;background:var(--bg)}
.tab{display:flex;align-items:center;gap:10px;font-size:13px;color:var(--dim)}
.tab:first-child{padding:8px 16px;border-radius:9px 9px 0 0;background:var(--card);color:var(--ink)}
.address{background:var(--bg);border-radius:30px;padding:6px 16px;flex:1}
.toolbar{display:flex;align-items:center;gap:18px;border-bottom:1px solid var(--line);background:var(--card);padding:9px 18px;font-size:14px}
.side,.grid{align-items:start}
aside div{font-size:.95em}
aside div svg{margin-right:10px}
.panel{border-radius:9px;padding:16px;background:var(--card);border:1px solid var(--line)}
.tabular{font-variant-numeric:tabular-nums}
.row:last-child{border-bottom:none}
kbd{background:var(--bg);border:1px solid var(--line);border-radius:4px;padding:4px 7px;font:13px Consolas}
h2{margin:8px 0 12px}
strong{font-weight:650}
.wide{display:grid;grid-template-columns:1.75fr 1fr;gap:26px}
.art{position:relative;border-radius:8px;overflow:hidden}
.art>svg:first-child{display:block;width:100%;height:100%}
.art>span{position:absolute;bottom:8px;right:8px;background:#111d;color:white;border-radius:4px;font-size:12px;padding:3px 7px}
.tags{display:flex;gap:10px;margin-bottom:20px;align-items:center}
.tags b{background:var(--ink);color:var(--card);border-radius:6px;padding:5px 11px}
.tile{display:grid;place-items:center;flex-shrink:0;background:var(--soft);color:var(--accent);border-radius:10px}
.price{font-size:19px;font-weight:600}
.dot{display:inline-block;width:10px;height:10px;margin-right:9px;border-radius:50%}
.sheet td,.sheet th{border:1px solid var(--line);padding:8px 12px;text-align:right}
.sheet td:nth-child(2){text-align:left}
.sheet th,.sheet td:first-child{background:var(--bg)}
.sheet tr:nth-child(3) td:nth-child(4){outline:2px solid #16865b}
.catalog{background:var(--card);border-radius:12px;overflow:hidden}
`
const tile=(symbol,i,size=45)=>`<div class="tile" style="width:${size}px;height:${size}px;color:${colors[i%8]};background:${colors[i%8]}1c">${icon(symbol,Math.round(size*.58))}</div>`
const dot=i=>`<i class="dot" style="background:${colors[i%8]}"></i>`
const row=(a,b)=>`<div class="row">${a}${right(b)}</div>`
const card=html=>`<div class="panel">${html}</div>`
const tags=items=>`<div class="tags"><b>${items[0]}</b>${items.slice(1).map(chip).join('')}</div>`
const symbols=['HardDrive','SlidersHorizontal','Image','Music','Code','Download','Calendar','Table','Printer','Images','Activity','LayoutGrid','MessageSquare','Search','Play','ShoppingBag','Newspaper','Trophy','GraduationCap','TrainFront','MessagesSquare','Coffee','Radio','ShoppingCart','Tv']
function art(seed,h,label=''){
  const hue=[194,265,18,148,214,37,320,181][seed%8]
  const tint=(n,l)=>`hsl(${hue+n} 46% ${l}%)`
  const layer=(base,amp,i)=>`<path d="M0 200 ${sequence(31,k=>'L'+k*12+' '+Math.round(base+amp*Math.sin(.39*k+seed+i)+amp*.46*Math.sin(k*.88+seed)-9*Math.cos(k*7.67)))}V200Z" fill="${tint(17*i,59-i*12)}"/>`
  return `<div class="art" style="height:${h}px"><svg viewBox="0 0 360 200" preserveAspectRatio="xMidYMid slice"><defs><linearGradient id="sky${seed}" x2="0" y2="1"><stop stop-color="${tint(-7,51)}"/><stop offset=".73" stop-color="${tint(34,90)}"/></linearGradient></defs><rect width="360" height="200" fill="url(#sky${seed})"/><circle cx="${74+seed*31%215}" cy="65" r="27" fill="#fff1c2"/>${layer(96,24,0)}${layer(128,17,1)}${layer(164,14,2)}${sequence(15,j=>`<path transform="translate(${(seed*15+j*43)%355} 200) scale(${.3+((seed+j)*11%20)/18})" d="M0 0h22L11 -48Z" fill="${tint(37,19)}"/>`)}</svg>${label?'<span>'+label+'</span>':''}</div>`
}
function chart(seed,h=100){
 const pts=sequence(41,j=>j*10+','+Math.round(48+20*Math.sin(seed+j*.39)+11*Math.sin(j*2.25)+14*Math.cos(seed*12+j*13.72))+' ')
 return `<svg width="100%" height="${h}" viewBox="0 0 400 100" preserveAspectRatio="none" style="color:${colors[seed%8]}">${sequence(5,j=>`<path d="M0 ${20*j}H400" stroke="var(--line)"/>`)}<polygon points="0,100 ${pts}400,100" fill="currentColor" opacity=".16"/><polyline points="${pts}" stroke="currentColor" stroke-width="2" fill="none"/></svg>`
}

function render(scene,index){
 const {layout,brand,title,items:v,web,k,uk,dark}=scene
 const t=(en,ua)=>uk?ua:en, split=(a,b)=>t(a,b).split('|')
 const symbol=symbols[Math.floor(index/4)]
 const width=(web?1136:976)+[0,112,48,176][(k+Math.floor(index/4))%4]
 const size=[15,16,14,16][(k+Math.floor(index/4))%4]
 const tabs=split('New Tab|Reading list|Web search','Нова вкладка|Список читання|Пошук')
 const browser=`<header><div class="tab">${icon(symbol,15)} ${brand}　　 ${icon('X',13)}</div><div class="tab">${icon('Globe',14)} ${tabs[k%3]}　　 ×</div>＋ ${right(index%3===0?chip(t('✦ Ask Atlas','✦ Запитати Atlas')):'')}　−　　 □　　 ×</header><div class="toolbar">${icon('ArrowLeft',16)} ${icon('ArrowRight',16)} ${icon('RotateCw',16)}<div class="address">${icon('SlidersHorizontal',14)}　${layout}.example/${uk?'uk':'en'}/${['explore','home','browse','latest'][k]}</div>${icon('Star',17)} ${icon('Puzzle',17)} ${icon('EllipsisVertical',17)}</div>`
 const menubar=split('File|Edit|View|Tools|Help','Файл|Редагування|Вигляд|Інструменти|Довідка')
 const shell=web?browser+`<nav>${icon(symbol,23)}<strong style="font-size:19px">${brand}</strong>${split('Home|Categories|Explore','Головна|Категорії|Огляд').join('　　 ')}${right(icon('Search'))} ${icon('Globe')} ${uk?'UA':'EN'} ${icon('Menu')}</nav>`:
 `<header>${icon(symbol,17)} ${brand} ${right('−　　　 □　　　 ×')}</header>`+
 (['code','editor','sheet','audio','dialog'].includes(layout)?`<div class="toolbar">${menubar.join('　　 ')} ${right(icon('Undo2')+'　　 '+icon('Redo2'))}</div>`:'')
 const menu=(labels,body)=>side(labels.map((s,j)=>icon(['House','Layers','Folder','Star','Clock','Settings','CircleHelp'][j],16)+s),body)
 const head=`<h1>${title}</h1>`
 const money=n=>uk?n*13+' ₴':'$'+n+'.99'
 const time=j=>(10+j)+':'+['05','15','30','45'][j%4]
 const baseMenu=split('Overview|Library|Folders|Favorites|History|Settings|Help','Огляд|Бібліотека|Папки|Обране|Історія|Налаштування|Довідка')
 let body=''
 switch(layout){
  case 'storage': {
   const amounts=[42,23,15,9,6,33].map((a,j)=>j===0?a-k*3:j===5?a+k*3:a)
   body=menu(split('Storage|System|Apps|Temporary files|Updates|Advanced','Сховище|Система|Програми|Тимчасові файли|Оновлення|Додатково'),head+card(`<h3>${128-amounts[5]} GB / 128 GB</h3><div class="bar" style="gap:2px;overflow:hidden;border-radius:8px">${amounts.map((a,j)=>`<div style="height:22px;width:${a/1.28}%;background:${j===5?'var(--line)':colors[j]}"></div>`).join('')}</div><br>${v.map((s,j)=>row(dot(j)+s,amounts[j]+' GB　　 ›')).join('')}`))
   break
  }
  case 'controls':
   body=menu(split('System|Appearance|Devices|Accessibility|Languages|Advanced','Система|Вигляд|Пристрої|Доступність|Мови|Додатково'),head+v.map((s,j)=>`<article class="bar">${icon(['Settings','SlidersHorizontal','Keyboard','Monitor','Mouse','CircleHelp'][j])} ${s} ${right(j===1?track(45+k*9):j===4?t('Default','Стандартно')+'　⌄':j===5?'›':(k+j)%2?chip(t('On　●','Увімкнено　●')):t('Off　○','Вимкнено　○'))}</article>`).join(''))
   break
  case 'editor':
   body=`<div class="toolbar">${['MousePointer2','Crop','RotateCcw','FlipHorizontal','WandSparkles','Palette','Type','Scan'].map(x=>icon(x)).join('')}${right('87%　−　＋')}</div><br><div class="wide"><div>${art(index,397)}<p class="dim">1920 × 1080 px　　 RGB 8 bit　　 sRGB</p></div>${card(`<h2>${title}</h2>${v.map((s,j)=>`<div class="bar">${s}${right((j*14+3*k)-25)}</div><div style="margin:7px 0 17px">${track(25+14*j)}</div>`).join('')}<button>${t('Apply','Застосувати')}</button>`)}</div>`
   break
  case 'audio':
   body=head+`<div class="bar">${icon('SkipBack')} ${icon('Play')} ${icon('Square')} <kbd>00:02:38.115</kbd>　120 BPM ${right('44.1 kHz　　16 bit')}</div><br>`+grid(v.map((s,j)=>card(`<center><b>${s}</b><p class="dim">${j+1}</p><div class="bar" style="justify-content:center"><div style="height:205px;width:12px;background:var(--line);position:relative;border-radius:6px"><div style="position:absolute;left:-9px;top:${(index*17+j*31)%70+8}%;width:30px;height:16px;border-radius:4px;background:var(--accent)"></div></div><div style="width:23px;height:205px;display:flex;align-items:end;background:var(--bg)"><div style="width:100%;height:${(k*28+j*19)%77+20}%;background:repeating-linear-gradient(0deg,transparent 0 6px,var(--card) 6px 8px),linear-gradient(#f7a13c,#26ba81 42%)"></div></div></div><br>−${j+k}.${j} dB<br><br><kbd>M</kbd> <kbd>S</kbd></center>`)),6)
   break
  case 'code':
   body=menu(['src','components','assets','examples','tests','build'],`<div class="toolbar">${icon('Code')} ${title}　　 ×　　 <small>README.md</small></div><pre style="font:17px/2 Consolas;min-height:365px;padding:22px;background:var(--card)">${v.map((s,j)=>`<span class="dim"> ${j+1}　　 </span><span style="color:${j%2?'var(--accent)':'var(--ink)'}">${s}</span>`).join('\n')}</pre>`)+`<div class="toolbar">⑂ main　　0 errors　　0 warnings${right('Ln 6, Col 1　　 UTF-8　　 LF　　 '+title.split('.').pop().toUpperCase())}</div>`
   break
  case 'queue':
   body=menu(baseMenu,head+card(v.map((s,j)=>row(tile(['CloudDownload','Globe','Package','Folder','FileText','HardDrive'][j],index+j)+`<div><b>${s}</b><br><small>${124+j*43+k} MB　•　${j===0?'3.8 MB/s':j<3?t('Queued','У черзі'):t('Complete','Готово')}</small></div>`,j===0?track(47):j<3?icon('Pause'):icon('CircleCheck'))).join('')))
   break
  case 'calendar': {
   const days=split('Mon|Tue|Wed|Thu|Fri|Sat|Sun','Пн|Вт|Ср|Чт|Пт|Сб|Нд')
   body=`<div class="bar">${head} ${icon('ChevronLeft')}${icon('ChevronRight')}${right(chip(t('Month　⌄','Місяць　⌄')))}</div><div style="display:grid;grid-template-columns:repeat(7,1fr);background:var(--line);gap:1px">${days.map(d=>'<center class="panel">'+d+'</center>').join('')}${sequence(k===1?28:35,j=>{const ev=[[20,27,22,28],[13,21,17,25],[10,12,15,26],[8,21,21,14]][k].indexOf(j+1);return `<div style="min-height:83px;background:var(--card);padding:8px">${j<[31,28,30,30][k]?j+1:''}${ev>=0?'<br>'+chip(v[ev]):''}</div>`})}</div>`
   break
  }
  case 'sheet': {
   const data=v.map((s,j)=>{const q=5+j*3+k,p=11+j*4;return [j+2,s,q,p+'.00',(p*q)+'.00',j%2?'A':'B']})
   body=`<div class="bar">${icon('Save')}　<kbd>Aptos　⌄</kbd> <kbd>11　⌄</kbd>　<b>B</b> <i>I</i> <u>U</u>　${icon('AlignLeft')} ${icon('Grid2x2')} ${right(title)}</div><br><div class="toolbar">C3　　 <i>fx</i>　　 ${data[1][3]}</div>`+table(['','A','B','C','D','E'],[[1,...split('Item|Quantity|Unit price|Total|Group','Товар|Кількість|Ціна|Сума|Група')],...data,[10,t('Total','Разом'),'','',data.reduce((n,r)=>n+Number(r[4]),0)+'.00','']],'sheet')+`<div class="toolbar">◀　▶　　 ${chip(title)}　　 ＋${right('−　　 100%　　 ＋')}</div>`
   break
  }
  case 'dialog':
   body=`<div class="wide" style="grid-template-columns:1fr 1fr;background:#78849444;padding:35px"><div style="width:290px;height:400px;background:white;padding:26px;margin:auto;box-shadow:0 6px 26px #0003">${art(index,135)}<br>${sequence(11,j=>`<div style="margin-bottom:10px;background:#c9cdd5;height:6px;width:${j%4===3?62:100}%"></div>`)}</div>${card(head+sequence(3,j=>row(v[2*j],chip(v[2*j+1]+'　⌄')))+`<br>☑　${v[6]}<br><br><br><div class="bar">${right(t('Cancel','Скасувати'))} <button>${v[7]}</button></div>`)}</div>`
   break
  case 'gallery':
   body=`<div class="bar">${head} ${right(icon('List')+'　　 '+icon('LayoutGrid')+'　　 '+icon('Ellipsis'))}</div>`+grid(v.map((s,j)=>`<div>${art(index+j,156)}${row(s,icon('Heart',16))}</div>`))
   break
  case 'monitor':
   body=menu(['CPU　27%','RAM　62%','Disk　4%','Wi-Fi　3.4 Mbps','GPU　21%'],head+grid(v.slice(0,4).map((s,j)=>card(`<div class="bar">${s}${right(14+7*j+k+'%')}</div>${chart(index+j,106)}`)),2)+`<br>${grid(v.slice(4).map((s,j)=>`<div class="dim">${s}<br><b style="font-size:21px;color:var(--ink)">${[['3.2 / 8 GB','0.7 / 6 GB'],['3.45 ГГц','2 498'],['2 416 713','1 004 524'],['4,1 мс','8,6 ГБ']][k][j]}</b></div>`),2)}`)
   break
  case 'launcher':
   body=menu(baseMenu,head+`<div class="toolbar">${icon('Search')} ${t('Search apps','Пошук програм')}</div><br>`+grid(v.map((s,j)=>card(`<div class="bar">${tile(['Notebook','Calculator','LayoutGrid','Clock','FileText','Palette'][j],index+j,52)}<b>${s}</b></div><br><small>★ 4.${j+1}　　 ${39+j*18} MB</small> ${row(chip(j<2?t('Open','Відкрити'):t('Install','Встановити')),icon('Ellipsis'))}`))))
   break
  case 'chat':
   body=menu(split('New chat|Tools|Library|Explore|Examples|Settings','Новий чат|Інструменти|Бібліотека|Огляд|Приклади|Параметри'),`<div class="bar">${icon('Sparkles')} <b>${t('AI Mode','Режим ШІ')}</b> ⌄ ${right(icon('Share2'))}</div><br><br><div class="bar">${right(chip(title))}</div><br><article style="font-size:18px;line-height:1.7">${v[0]}<br><br>${icon('Copy')}　 ${icon('ThumbsUp')}　 ${icon('ThumbsDown')}</article>${v.slice(1).map(chip).join('　')}<div style="margin-top:65px" class="panel dim">${t('Ask a follow-up','Поставте запитання')}<br><br><div class="bar">＋ ${right(icon('Mic')+'　  '+icon('ArrowUp'))}</div></div>`)
   break
  case 'search':
   body=`<div style="max-width:885px;margin-left:5%"><article class="bar" style="border-radius:35px;font-size:18px">${title}${right('×　　 '+icon('Mic')+'　　 '+icon('Search'))}</article>${tags(split('All|AI Mode|Images|Videos|Shopping|News|Tools','Усі|Режим ШІ|Зображення|Відео|Покупки|Новини|Інструменти'))}<br><h2>${icon('Sparkles')}　${t('AI Overview','Огляд від ШІ')}</h2><p style="font-size:18px;max-width:720px">${v[3]}</p><br>${v.slice(0,3).map((s,j)=>`<p><small>${icon('Globe',15)}　${['learn','reference','guide'][j]}.example　›　${t('Articles','Статті')}　　 ⋮</small><br><a style="font-size:20px">${s}</a></p>`).join('')}</div>`
   break
  case 'video':
   body=`<div class="wide"><section>${art(index,340,'▶　 02:35 / 14:26　　　 ▬▬▬▬▬▬▬　　　　　 HD　　 ⚙　　 □')}<h2>${title}</h2><div class="bar">${tile('Clapperboard',index)}<b>${t('Open Learning','Відкрита освіта')}</b> <button>${t('Subscribe','Підписатись')}</button>${right(chip(icon('ThumbsUp',15)+' 2.4K　 '+icon('Share2',15)))}</div><br>${card(t('84,210 views　 3 weeks ago','84 210 переглядів　 3 тижні тому')+'　　#'+t('education','освіта'))}</section><div>${tags(split('All|Related|Recent','Усі|Схожі|Нові'))}${v.map((s,j)=>`<div style="display:grid;grid-template-columns:42% 1fr;gap:12px;margin:0 0 14px">${art(index+1+j,91,(j+3)+':27')}<div><b>${s}</b><br><small>${t('Learning Channel','Освітній канал')}<br>${j*24+16}K　${j+1} ${t('days ago','дн. тому')}</small></div></div>`).join('')}</div></div>`
   break
  case 'market':
   body=menu(split('All products|Price|Brand|Rating|Color|In stock|Offers','Усі товари|Ціна|Бренд|Рейтинг|Колір|У наявності|Знижки'),head+grid(v.map((s,j)=>`<div class="catalog">${tile(['Backpack','BottleWine','Compass','Shirt','Package','LampDesk','CookingPot','Coffee','Utensils','GlassWater','CupSoda','Archive','Paperclip','BookOpen','Laptop','PenTool','Clock','Folders','Keyboard','Mouse','Camera','Mic','Headphones','Speaker'][k*6+j],index+j,92)}<div style="padding:12px"><b>${s}</b><br><small>★ 4.${9-j} (${124+39*j})</small>${row('<span class="price">'+money(49+j*11)+'</span>',icon('ShoppingCart'))}</div></div>`)))
   break
  case 'article':
   body=`<div style="max-width:940px;margin:auto"><p class="dim">${t('Features','Статті')}　 /　 ${v[3]}　　 •　　 ${4+k} ${t('min read','хв читання')}</p><h1 style="font:700 42px/1.13 Georgia">${title}</h1><p style="font:21px Georgia">${v[0]}</p>${art(index,217)}<br><div class="wide"><div style="font:19px/1.55 Georgia">${v[1]}</div>${card(`<b>${v[2]}</b><br><a>${v[3]}　→</a>`)}</div></div>`
   break
  case 'stats':
   body=head+tags(split('Standings|Matches|News|Statistics','Таблиця|Матчі|Новини|Статистика'))+card(table(split('Rank|Club|Played|Won|Drawn|Lost|Points|Form','Місце|Клуб|Ігри|Перемоги|Нічиї|Поразки|Очки|Форма'),v.map((s,j)=>[j+1,dot(j)+s,20,16-j,2+j%3,2+j-j%3,'<b>'+(50-3*j+j%3)+'</b>',sequence(5,z=>dot((z+j)%3?1:5))])))
   break
  case 'learning':
   body=menu(v.slice(0,5),head+`<div class="bar">${t('Lesson','Урок')} ${k+1} / 5　 ${track((k+1)*20)}</div><br>${art(index,210,'▶　 00:00 / 08:21')}<br>${card(`<h3>${v[5]}</h3>${t('Write a short answer','Напишіть коротку відповідь')}<br><br><button>${t('Check answer','Перевірити')}</button>`)}`)
   break
  case 'booking':
   body=head+`<article class="bar">${icon('MapPin')}　${v[0]}　　 ⇄　　 ${v[1]}　　 ${icon('Calendar')} ${t('Tomorrow','Завтра')} ${right('<button>'+t('Search','Шукати')+'</button>')}</article>`+
    sequence(4,j=>`<article style="display:grid;grid-template-columns:23% 1fr 17% 19%;align-items:center"><b>${icon('TrainFront')}　${v[2+j%2]} ${312+j*9}</b><div style="font-size:20px">${time(j)}　 ──────→　${time(j+3)}<br><small>${v[4+j%2]}</small></div><strong>${money(12+4*j)}</strong><button>${t('Choose','Обрати')}</button></article>`)
   break
  case 'forum':
   body=menu(split('Questions|Tags|Topics|Guides|Popular|About','Запитання|Теги|Теми|Посібники|Популярне|Про сайт'),head+`<p>${chip(v[2])}　${chip(v[3])}　　 <small>${t('Updated 2 days ago','Оновлено 2 дні тому')}</small></p><br><h2>2 ${t('answers','відповіді')}</h2>`+
    v.slice(0,2).map((s,j)=>`<article class="bar"><center>▲<h2>${24-18*j}</h2>▼</center><div><p style="font-size:18px">${s}</p>${j?'':chip(t('✓ Accepted','✓ Прийнято'))}　<small>${t('Reply　　 Share','Відповісти　　 Поділитися')}</small></div></article>`).join(''))
   break
  case 'menu':
   body=`<center><h1 style="font:italic 42px Georgia">${title}</h1><p class="dim">08:00 – 20:00　 •　 ${t('Order at the counter','Замовлення біля каси')}</p></center>`+grid(v.map((s,j)=>`<div class="row" style="padding:22px 8px">${tile(['Coffee','Croissant','Leaf','Utensils','CupSoda','Cake'][j],index+j,73)}<div style="font:21px Georgia">${s}<br><small>${160+j*15} ${k===3?'ml':'g'}</small></div>${right(chip(money(4+j)))}</div>`),2)
   break
  case 'status':
   body=head+`<article class="bar">${icon('CircleCheck')} ${t('All systems operational','Усі системи працюють')} ${right(t('Past 60 days','Останні 60 днів'))}</article>`+
    card(v.map((s,j)=>row('<b>'+s+'</b>',`<span class="bar">${sequence(60,z=>`<i style="display:inline-block;width:6px;height:22px;border-radius:1px;margin-right:2px;background:${z===11+j*3?'#e6aa45':'#28aa83'}"></i>`)}　99.${98-j}%</span>`.replace('class="bar"',''))).join(''))
   break
  case 'product':
   body=`<div class="tags">${t('Catalog　 /　 Featured','Каталог　 /　 Популярне')}　 /　 ${title}</div><div class="wide" style="grid-template-columns:1fr 1fr;gap:44px"><div><center class="panel" style="padding:54px;color:${colors[index%8]}">${icon(['Bike','Fan','Camera','Keyboard'][k],228)}</center><br><div class="bar">${sequence(4,j=>tile(['Bike','Fan','Camera','Keyboard'][k],j+index,58))}</div></div><section>${head}<p>★★★★☆　 4.7　 (1 204)</p><h1>${money(149+k*80)}</h1><button>${icon('ShoppingCart')}　${t('Add to cart','До кошика')}</button><br><br>${sequence(4,j=>row(v[2*j],v[2*j+1]))}</section></div>`
   break
  case 'schedule':
   body=head+tags(split('Today|Tomorrow|Weekend|All events','Сьогодні|Завтра|Вихідні|Усі події'))+grid(v.map((s,j)=>`<section class="panel">${art(index+j,110,45+j*5+' min')}<h2>${s}</h2>${row(chip(time(6+j)),icon('Bell'))}</section>`))
   break
  default: throw Error(layout)
 }
 const face=['Segoe UI','Arial','Segoe UI','Calibri'][k]
 const html=`<!doctype html><html lang="${uk?'uk':'en'}"><meta charset="utf-8"><style>${style}</style><body class="${dark?'dark':''}" style="--face:'${face}';--size:${size}px">${shell}<main>${body}</main></body></html>`
 return {width,html}
}

const root='PrivacyBro-P057/'
const manifest=[]
const hash=data=>createHash('sha256').update(data).digest('hex')
const browser=await chromium.launch({channel:'msedge',args:['--disable-gpu']})
try {
 const page=await browser.newPage({offline:true})
 // Validate every layout before writing any fixture.
 const captures=[]
 for(const [i,scene] of scenes.entries()){
   const {width,html}=render(scene,i)
   const language=scene.uk?'uk':'en',surface=scene.web?'web':'app',theme=scene.dark?'dark':'light'
   const file=String(i+1).padStart(3,'0')+'-'+scene.layout+'-'+language+'.png'
   await page.setViewportSize({width,height:880})
   await page.setContent(html)
   const height=await page.evaluate(async()=>{
     await document.fonts.ready
     return Math.ceil(document.querySelector('main').getBoundingClientRect().bottom)
   })
   await page.setViewportSize({width,height})
   assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth && document.documentElement.scrollHeight<=innerHeight && !document.body.innerText.includes('undefined')),file)
   const png=await page.screenshot()
   manifest.push({file,layout:scene.layout,surface,language,theme,width,height,targets:[],sha256:hash(png)})
   captures.push(png)
   if((i+1)%25===0)console.log('Rendered',i+1)
 }
 assert.equal(new Set(manifest.map(m=>m.sha256)).size,100)
 fs.mkdirSync(root,{recursive:true})
 for(const [i,m] of manifest.entries()){
   if(fs.existsSync(root+m.file))assert.equal(hash(fs.readFileSync(root+m.file)),m.sha256,m.file)
   else fs.writeFileSync(root+m.file,captures[i],{flag:'wx'})
 }
 const path=root+'manifest.json'
 if(fs.existsSync(path))assert.deepEqual(JSON.parse(fs.readFileSync(path,'utf8')),manifest)
 else fs.writeFileSync(path,JSON.stringify(manifest,null,2)+'\n',{flag:'wx'})
}finally{await browser.close()}

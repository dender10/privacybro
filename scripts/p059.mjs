// P059. Five tasks per layout. The last four families are kept out of development.
import {chromium} from 'playwright-core'
import fs from 'node:fs'
import {createHash} from 'node:crypto'
import assert from 'node:assert/strict'
import {icon,css,grid,table,side,track,chip,right} from './p057-kit.mjs'

const families=[
 ['weather','CloudSun','Weather','Погода','Harbor|Долина|Summit|Узбережжя|Old Town','Wind|Humidity|Pressure|Visibility|Dew point|Sunset','Вітер|Вологість|Тиск|Видимість|Точка роси|Захід сонця'],
 ['paths','Map','Trail guide','Путівник','Озера|Forest walks|Водоспади|Coastal paths|Вершини','Pine Ridge|Stone Bridge|River Loop|Wild Meadow|Upper Lake','Сосновий гай|Кам’яний міст|Річкова стежка|Дика лука|Верхнє озеро'],
 ['timer','Clock','Focus','Таймер','Deep work|Читання|Stretch break|Відпочинок|Study session','Focus time|Short break|Long break|Sessions|Sound','Робота|Коротка перерва|Довга перерва|Сеанси|Звук'],
 ['flights','Plane','Departures','Вильоти','Ранкові рейси|Terminal B|Внутрішні рейси|Evening flights|Термінал А','Lisbon|Vienna|Dublin|Prague|London|Rome','Лісабон|Відень|Дублін|Прага|Лондон|Рим'],
 ['fonts','Type','Font manager','Шрифти','Headings|Для плакатів|Body text|Для читання|Monospace','Regular|Medium|Bold|Italic|Light','Звичайний|Середній|Жирний|Курсив|Тонкий'],
 ['help','CircleHelp','Support center','Довідка','Проблеми зі звуком|Browser errors|Пошук файлів|Offline access|Повільне з’єднання','Getting started|Troubleshooting|Installation|Updates|Feedback','Перші кроки|Усунення проблем|Встановлення|Оновлення|Відгуки'],
 ['palette','Palette','Studio','Студія','Sunrise|Зимовий ранок|Wild flowers|Гірське озеро|Night sky','Slate|Cobalt|Moss|Amber|Clay','Графіт|Кобальт|Мох|Бурштин|Глина'],
 ['classes','GraduationCap','Course library','Навчання','Астрономія|Photography|Алгебра|Web design|Механіка','Introduction|Core concepts|Practice|Workshop|Quiz','Вступ|Основні поняття|Практика|Майстерня|Тест'],
 ['files','Folders','Archive utility','Архіватор','Textures|Резервні копії|Sound effects|Підручники|Templates','Images|Audio|Documents|Examples|Resources','Зображення|Аудіо|Документи|Приклади|Ресурси'],
 ['plants','Sprout','Plant care','Садівництво','Трави|Houseplants|Квіти|Vegetables|Догляд навесні','Mint|Basil|Parsley|Rosemary|Thyme','М’ята|Базилік|Петрушка|Розмарин|Чебрець'],
 ['devices','Headphones','Connections','Підключення','Audio devices|Клавіатури|Controllers|Дисплеї|Printers','Office|Studio|Kitchen|Workshop|Living room','Офіс|Студія|Кухня|Майстерня|Вітальня'],
 ['cinema','Clapperboard','Cinema','Кінотеатр','Прем’єри|Family films|Комедії|Adventure|Документальні фільми','Open Sea|Midnight Train|Silent Forest|Free Fall|High Tide','Відкрите море|Нічний потяг|Тихий ліс|Вільне падіння|Приплив'],
 ['backups','HardDrive','Backup','Копіювання','Media library|Навчальні файли|Local archive|Проєкти|Shared assets','Preparing|Reading|Copying|Verifying|Finishing','Підготовка|Читання|Копіювання|Перевірка|Завершення'],
 ['news','Newspaper','Daily bulletin','Огляд новин','Наука|Environment|Технології|City life|Культура','New trails open this weekend|A closer look at the night sky|Summer festivals return|How cities stay cool|The rise of urban gardens','Нові маршрути відкриють на вихідних|Як спостерігати за зорями|Літні фестивалі повертаються|Як міста долають спеку|Чому в містах більшає садів'],
 ['tracks','AudioLines','Player','Програвач','Instrumental|Дощові вечори|Summer drive|Ранкова кава|Ambient','First Light|Open Road|Ocean Breeze|North Wind|Blue Hour','Перше світло|Відкрита дорога|Морський бриз|Північний вітер|Сутінки'],
 ['bike','Bike','Bike share','Велопрокат','Центр|West district|Старе місто|Riverfront|Вокзал','Market Square|City Library|Central Park|South Gate|Museum','Ринкова площа|Міська бібліотека|Центральний парк|Південна брама|Музей'],
 ['converter','Calculator','Unit converter','Конвертер','Length|Маса|Temperature|Об’єм|Speed','Length|Weight|Temperature|Volume|Speed','Довжина|Маса|Температура|Об’єм|Швидкість'],
 ['events','Ticket','Exhibitions','Виставки','Вихідні|Modern art|Для дітей|Local history|Фотографія','City Lights|Garden Room|Paper World|Ancient Seas|Color Theory','Вогні міста|Зимовий сад|Паперовий світ|Давні моря|Теорія кольору'],
 ['reader','BookOpen','Reading list','Читання','Saved articles|Посібники|Tutorials|Дослідження|Field notes','Outdoor skills|Winter camping|Navigation|Weather patterns|Wildlife','Спорядження|Зимовий табір|Орієнтування|Погода|Дика природа'],
 ['basket','ShoppingBag','Order preview','Кошик','Для дому|Office supplies|Для спорту|Travel gear|Аксесуари','Water Bottle|Travel Case|Canvas Bag|Desk Lamp|Paper Clips','Пляшка|Футляр|Сумка|Настільна лампа|Скріпки']
]
const dir='PrivacyBro-P059/'
const hash=buf=>createHash('sha256').update(buf).digest('hex')
const series=(n,f)=>Array.from({length:n},(_,i)=>f(i))
const card=s=>'<section class="card">'+s+'</section>'
const row=(left,r)=>'<div class="row">'+left+right(r)+'</div>'
const big=s=>'<div class="big">'+s+'</div>'
const dim=s=>'<small>'+s+'</small>'
const button=s=>'<button>'+s+'</button>'
const color=['#246c90','#7756bc','#147d66','#a34a30','#2457b5']
const split=s=>s.split('|')
export function render(i) {
 const n=Math.floor(i/5),k=i%5, uk=i%2===1,web=n%2===1
 const [layout,symbol,en,ua,topics,english,ukrainian]=families[n]
 const t=(a,b)=>uk?b:a,brand=t(en,ua),title=split(topics)[k],items=split(t(english,ukrainian))
 const v=items.slice(k).concat(items.slice(0,k)),width=[1040,1200,1120,1280,1080][(k+n)%5]
 const dark=(Math.floor(i/2)+n)%2===1,accent=color[(n+k)%5]
 const nav=split(t('Home|Explore|Favorites|Settings|Help','Головна|Огляд|Обране|Налаштування|Довідка'))
 const bar=(s)=>'<div class="bar">'+s+'</div>'
 const titleBar='<header>'+icon(symbol,25)+'<b>'+brand+'</b>'+right(icon('Search')+'　　　 '+icon('Ellipsis')+'　　　 −　　 □　　 ×')+'</header>'
 const browser='<header>'+icon(symbol)+' '+brand+'　　 ×　　 ＋'+right('−　　　 □　　　 ×')+'</header><nav>'+icon('ArrowLeft')+icon('RotateCw')+'<div class="url">'+icon('Lock',14)+'　 '+layout+'.example/'+t('browse','ua')+'/page-'+(k+1)+'</div>'+icon('Star')+icon('EllipsisVertical')+'</nav><header>'+icon(symbol,25)+'<b>'+brand+'</b>　　 '+nav.slice(0,3).join('　　 ')+right(icon('Search')+'　　 '+t('EN','UA'))+'</header>'
 const rail=s=>side(nav.map((a,j)=>icon(['House','Compass','Heart','Settings','CircleHelp'][j],17)+'　 '+a),s)
 const list=f=>v.map(f).join('')
 const art=(j,ht=114)=>'<div class="art" style="height:'+ht+'px;background:linear-gradient(135deg,'+color[(j+k)%5]+',#152541)">'+icon(symbol,44)+'</div>'
 const map='<div class="map">'+series(5,j=>'<span style="left:'+((j*23+k*7)%77+6)+'%;top:'+((j*31+8)%80+4)+'%">'+(j+1)+'</span>').join('')+'</div>'
 const time=j=>String(10+j+k)+':'+['05','20','30','45','55'][j%5]
 const price=j=>uk?(48+12*j+k)+' ₴':'$'+(4+j+k)+'.50'
 const heading='<h1>'+title+'</h1>'
 const cols=(a,b)=>'<div class="cols">'+a+b+'</div>'
 const label=chip(t('Today','Сьогодні'))+'　 '+t('Tomorrow','Завтра')+'　 '+t('This week','Цього тижня')
 let body
 switch(layout){
 case 'weather':
 body=rail(heading+'<div class="hero">'+icon('CloudSun',58)+big((14+k*3)+'°C')+t('Partly cloudy','Мінлива хмарність')+'</div><br>'+grid(v.map((s,j)=>card(dim(s)+ '<h2>'+[12+k+' km/h','72%','1012 hPa','14 km','8°C','19:24'][items.indexOf(s)]+'</h2>'))))
 break
 case 'paths':
 body=heading+cols(card(list((s,j)=>row('<b>'+(j+1)+'　'+s+'</b>',chip((j+2)+'.'+k+' km')))),map)
 break
 case 'timer':
 body=heading+cols('<center class="card"><div class="dial">'+(20+k)+':00</div>'+button(t('Start','Почати'))+'　　 '+icon('RotateCcw')+'</center>',card(list((s,j)=>row(s,chip([25,5,15,4,t('Bell','Дзвінок')][items.indexOf(s)]+'　⌄')))))
 break
 case 'flights':
 body=heading+label+'<br><br>'+card(table(split(t('Time|Flight|Destination|Gate|Status','Час|Рейс|Напрямок|Вихід|Стан')),v.map((s,j)=>[time(j),'ZT '+(418+k+j*8),'<b>'+s+'</b>','B'+(j+3),chip(j<2?t('Boarding','Посадка'):t('On time','За розкладом'))])))
 break
 case 'fonts':
 body=rail(heading+bar('Segoe UI　⌄　　 22 px　⌄　 '+right(chip(t('Preview','Перегляд'))))+card(list((s,j)=>row(s,'<span style="font: '+(j===3?'italic ':'')+(300+j*100)+' 24px '+['Georgia','Arial','Calibri','Verdana','Consolas'][j]+'">'+t('The sun rises over the river','Сонце сходить над річкою')+'</span>'))))
 break
 case 'help':
 body='<div class="hero">'+heading+icon('Search')+'　'+t('Search the knowledge base','Пошук у базі знань')+'</div><br>'+grid(v.map((s,j)=>card(icon(['Book','Wrench','Download','RefreshCw','MessageCircle'][items.indexOf(s)],26)+'<h3>'+s+'</h3>'+dim((j+4)+t(' articles',' матеріалів'))+right('→'))))
 break
 case 'palette':
 body=heading+bar(icon('Pipette')+'　RGB　⌄　　 HEX'+right(button(t('Export','Експорт'))))+'<br>'+grid(v.map((s,j)=>{const c=['#546573','#3157BA','#678349','#DA9428','#B55C43'][items.indexOf(s)];return card('<div style="background:'+c+';height:210px;border-radius:8px"></div><h3>'+s+'</h3>'+c+right(icon('Copy',16)))}),5)
 break
 case 'classes':
 body=heading+cols(card('<h2>'+t('Course outline','Програма курсу')+'</h2>'+list((s,j)=>row(icon(j<k?'CircleCheck':'CirclePlay')+'　'+s,(8+j*3)+' min'))),card(art(1,190)+row(v[0],button(t('Resume','Продовжити')))+track(k*20+10)))
 break
 case 'files':
 body=bar(icon('FolderOpen')+title+'.zip'+right(button(t('Extract','Розпакувати'))))+'<br>'+table(split(t('Folder|Size|Compressed|Ratio|Files','Папка|Розмір|Стиснуто|Частка|Файлів')),v.map((s,j)=>[icon('Folder')+s,(24+j*7)+' MB',(12+j*3)+' MB',track(50-j),j*11+4+k]))+row(t('Total','Разом'),'190 MB')
 break
 case 'plants':
 body=heading+label+'<br><br>'+grid(v.map((s,j)=>card(art(j,94)+'<h2>'+s+'</h2>'+icon('Droplet',16)+'　'+(60+15*j)+' ml　 '+icon('Sun',16)+'　'+(3+j)+' h')),5)
 break
 case 'devices':
 body=rail(heading+bar('Bluetooth'+right(button(t('Add device','Додати пристрій'))))+'<br>'+card(list((s,j)=>row(icon(symbol)+'　<b>'+s+'</b>　 '+dim(j===0?t('Connected','Підключено'):t('Paired','Збережено')),icon('BatteryMedium')+'　'+(96-j*11)+'%　　 '+icon('ChevronRight')))))
 break
 case 'cinema':
 body=bar(heading+right(label))+'<br>'+card(list((s,j)=>row(art(j,48)+'<b>'+s+'</b>　'+dim((82+3*j)+' min'),series(4,z=>chip(time(j+2*z))).join('　'))))
 break
 case 'backups':
 body=rail(heading+'<div class="hero">'+icon('CloudUpload',36)+big((14+17*k)+'%')+track(14+17*k)+'</div><br>'+card(list((s,j)=>row(icon(j<k?'CircleCheck':'Circle')+'　'+s, j>k?'—':time(j)+'　 '+(52+j)+' MB'))))
 break
 case 'news':
 body=heading+cols(art(k,300),card(list((s,j)=>row('<b>'+s+'</b>',dim(time(j))))))
 break
 case 'tracks':
 body=cols(card(art(1,215)+'<h2>'+title+'</h2>'+bar('01:23 '+track(43)+' 03:15')+'<br><center>'+icon('SkipBack')+'　　　 '+icon('CirclePause',35)+'　　　 '+icon('SkipForward')+'</center>'),card(row(t('Queue','Черга'),icon('Shuffle'))+list((s,j)=>row((j+1)+'　'+icon('Music')+'　'+s,icon('Heart',16)+'　　 '+(2+j)+':24'))))
 break
 case 'bike':
 body=heading+cols(map,card(list((s,j)=>row('<b>'+s+'</b><br>'+dim((j+1)*90+' m'),chip(icon('Bike',16)+'　'+(4*j+k))))))
 break
 case 'converter':{
 const units=[['km','m',1000],['kg','g',1000],['°C','°F',1.8],['L','ml',1000],['m/s','km/h',3.6]][k]
 const num=12+k
 body=side(items.map((s,j)=>j===k?chip(s):s),heading+cols(card(units[0]+'　⌄'+big(num)),card(units[1]+'　⌄'+big(num*units[2]+(k===2?32:0))))+'<br>'+grid(series(12,j=>card('<center>'+(j<9?j+1:['.','0','⌫'][j-9])+'</center>'))))
 break}
 case 'events':
 body=heading+grid(v.map((s,j)=>card(art(j,120)+'<h3>'+s+'</h3>'+dim(time(j)+' – '+time(j+2))+row(price(j),icon('Ticket')))),5)
 break
 case 'reader':
 body=rail(heading+cols(card(list((s,j)=>row(s,dim((3+j*2)+' min')))),card('<h2>'+v[0]+'</h2>'+dim(t('Chapter 1 of 5','Розділ 1 із 5'))+'<p>'+t('Take time to plan the route. Look at the terrain, the local forecast and the available hours of daylight.','Плануйте маршрут заздалегідь. Врахуйте рельєф місцевості, прогноз погоди й тривалість світлового дня.')+'</p>'+art(2,80)+row(track(24),icon('Bookmark')))))
 break
 case 'basket':{
 const total=uk?(360+5*k)+' ₴':'$'+(32+5*k)+'.50'
 body=heading+cols(card(list((s,j)=>row(art(j,42)+s,right(chip('−　1　＋'))+'　'+price(j)))),card('<h2>'+t('Summary','Підсумок')+'</h2>'+row(t('Items','Товарів'),5)+row(t('Delivery','Доставка'),t('Free','Безкоштовно'))+row(t('Total','Разом'),total)+'<br>'+button(t('Continue','Далі'))))
 break}
 }
 assert(body)
 const styles=css+'body{font-family:'+['Arial','Segoe UI','Calibri','Verdana','Segoe UI'][k]+';font-size:'+(15+i%3)+'px}main{padding:25px 32px 38px}h2,h3{margin:14px 0}header{height:48px}.url{flex:1;background:var(--bg);padding:6px 18px;border-radius:20px}nav{padding:7px 20px}.cols{display:grid;gap:24px;grid-template-columns:1fr 1fr;align-items:start}.big{font-size:46px;font-weight:600;margin:12px 0}.art{display:grid;place-items:center;color:white;border-radius:9px}.row .art{min-width:54px}.row svg{max-height:28px}.map{height:370px;position:relative;border-radius:14px;background:repeating-linear-gradient(49deg,transparent 0 53px,white 54px 60px),repeating-linear-gradient(-30deg,#cfe5da 0 84px,#faf6ea 85px 93px)}.map span{position:absolute;background:'+accent+';color:white;padding:6px 12px;border-radius:50%;box-shadow:0 4px 8px #2344}.dial{margin:16px auto 34px;width:218px;aspect-ratio:1;border-radius:50%;border:13px solid '+accent+';border-top-color:var(--soft);font:600 42px/190px Segoe UI}button{background:'+accent+'}p{margin:20px 0}header b{font-size:18px}'
 return {html:'<!doctype html><meta charset="utf-8"><style>'+styles+'</style><body class="'+(dark?'dark':'')+'">'+(web?browser:titleBar)+'<main>'+body+'</main>',width,layout,theme:dark?'dark':'light',language:uk?'uk':'en',surface:web?'web':'app',split:n<16?'dev':'holdout'}
}
async function generate(){
 const browser=await chromium.launch({channel:'msedge',args:['--disable-gpu']})
 try {
 const page=await browser.newPage({offline:true}), shots=[], manifest=[]
 const prior=new Set(['PrivacyBro-P057','PrivacyBro-Everyday'].flatMap(d=>JSON.parse(fs.readFileSync(d+'/manifest.json')).map(r=>r.sha256)))
 for(let i=0;i<100;i++){
  const {html,...info}=render(i)
  const file=String(i+1).padStart(3,'0')+'-'+info.layout+'-'+info.language+'.png'
  await page.setViewportSize({width:info.width,height:920})
  await page.setContent(html)
  const height=await page.evaluate(async()=>{await document.fonts.ready;return Math.ceil(document.querySelector('main').getBoundingClientRect().bottom)})
  await page.setViewportSize({width:info.width,height})
  assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth && document.documentElement.scrollHeight<=innerHeight && !document.body.innerText.includes('undefined')),file)
  const png=await page.screenshot(),sha256=hash(png)
  assert(!prior.has(sha256))
  prior.add(sha256)
  manifest.push({file,...info,height,sha256,targets:[]})
  shots.push(png)
 }
 fs.mkdirSync(dir,{recursive:true})
 function put(file,data){
  if(fs.existsSync(dir+file))assert.equal(hash(fs.readFileSync(dir+file)),hash(data))
  else fs.writeFileSync(dir+file,data,{flag:'wx'})
 }
 manifest.forEach((r,i)=>put(r.file,shots[i]))
 put('manifest.json',JSON.stringify(manifest,null,2)+'\n')
 fs.copyFileSync('node_modules/lucide/LICENSE',dir+'Lucide-LICENSE.txt')
 console.log('Frozen',shots.length,'screens')
 } finally {await browser.close()}
}
if(process.argv.includes('--generate')) await generate()

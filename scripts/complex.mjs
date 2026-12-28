// Local, reproducible OCR input fixtures. No account, live page or screenshot data.
import {chromium} from 'playwright-core'
import {createRequire} from 'node:module'
import {mkdirSync,writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const icons=createRequire(import.meta.url)('lucide')
const folder='PrivacyBro-Complex'
mkdirSync(folder,{recursive:true})
function icon(name,size=18){
  const nodes=icons[name]
  if(!nodes) throw Error(name)
  return '<svg width="'+size+'" height="'+size+'" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">'+nodes.map(([tag,attrs])=>'<'+tag+' '+Object.entries(attrs).map(([k,v])=>k+'="'+v+'"').join(' ')+'/>').join('')+'</svg>'
}
const N=x=>'<span data-kind="name">'+x+'</span>'
const E=x=>'<span data-kind="email">'+x+'</span>'
const P=x=>'<span data-kind="phone">'+x+'</span>'
const av=(s,c='#4166b0',size=40)=>'<div class="avatar" style="background:'+c+';width:'+size+'px;height:'+size+'px;font-size:'+Math.round(size*.38)+'px">'+s+'</div>'
const gap='<div style="flex:1"></div>'
const row=(s,css='')=>'<div class="row" style="'+css+'">'+s+'</div>'
const items=(list,active=0)=>list.map(([id,t,b],i)=>row(icon(id)+t+gap+(b?'<b>'+b+'</b>':''),'padding:11px 14px;border-radius:7px;'+(i===active?'background:#538afa24;color:#245ac1;font-weight:600':''))).join('')
const status=row('<strong>9:41</strong>'+gap+icon('Signal',17)+icon('Wifi',17)+icon('BatteryFull',23),'height:40px;padding:0 24px;gap:7px;font-size:16px')
const home='<div style="width:136px;height:5px;border-radius:4px;background:currentColor;position:absolute;bottom:10px;left:calc(50% - 68px)"></div>'
const base=`
*{box-sizing:border-box}body{margin:0;font:15px "Segoe UI",Arial,sans-serif;color:#202936;line-height:1.42;height:100vh;overflow:hidden}
.row{display:flex;align-items:center;gap:13px}svg,.avatar{flex:none}.avatar{display:grid;place-items:center;border-radius:50%;color:white;font-weight:600}
b,strong{font-weight:600}small{font-size:.87em;color:#697889}h1,h2,h3,p{margin:0}h1{font-size:26px;line-height:1.25;font-weight:600}h2{font-size:20px;font-weight:600}
hr{border:0;border-top:1px solid #e3e6ed;margin:20px 0}.line{border-bottom:1px solid #e2e6eb}
.badge{display:inline-block;font-size:12px;border-radius:6px;padding:4px 9px;font-weight:600;background:#e1f6eb;color:#167048}
.btn{padding:9px 18px;display:inline-flex;align-items:center;justify-content:center;gap:9px;border-radius:8px;border:1px solid #d3d8e0;font-weight:600}
.blue{background:#2968dc;color:white;border:none}.muted{color:#6a7788}.pad{padding:20px 24px}
[data-kind]{white-space:nowrap}
`
const browser=await chromium.launch({channel:'msedge',headless:true})
const manifest=[]
async function snap(id,w,h,body,css='',scale=1,description=''){
 const page=await browser.newPage({viewport:{width:w,height:h},deviceScaleFactor:scale})
 await page.setContent('<!doctype html><meta charset=utf-8><style>'+base+css+'</style><body>'+body+'</body>')
 await page.evaluate(()=>document.fonts.ready)
 const targets=await page.evaluate(()=>[...document.querySelectorAll('[data-kind]')].map(e=>{
   const boxes=[...e.getClientRects()].filter(b=>b.width>0&&b.height>0).map(b=>[b.left,b.top,b.right,b.bottom].map(x=>Math.round(x*devicePixelRatio)))
   return {kind:e.dataset.kind,value:e.textContent,boxes}
 }))
 for(const t of targets){
   assert(t.boxes.length>0)
   for(const [x,y,r,b] of t.boxes)assert(x>=0&&y>=0&&r<=w*scale&&b<=h*scale,id+' clipped '+t.value)
 }
 const file=id+'.png'
 await page.screenshot({path:folder+'/'+file})
 await page.addStyleTag({content:'[data-kind]{visibility:hidden!important}'})
 const blank=await page.screenshot()
 const original=await import('node:fs').then(fs=>fs.readFileSync(folder+'/'+file))
 const ink=await page.evaluate(async ([a,b,targets])=>{
   async function pixels(url){
     const img=new Image();img.src='data:image/png;base64,'+url;await img.decode()
     const canvas=document.createElement('canvas')
     canvas.width=img.width;canvas.height=img.height
     const ctx=canvas.getContext('2d');ctx.drawImage(img,0,0)
     return ctx.getImageData(0,0,img.width,img.height)
   }
   const p=await pixels(a),q=await pixels(b)
   return targets.map(t=>{
     const runs=[]
     for(const [x,y,r,h] of t.boxes) for(let j=y;j<h;j++){
       let start=-1
       for(let i=x;i<=r;i++){
         const k=4*(j*p.width+i)
         const visible=i<r && [0,1,2].some(c=>Math.abs(p.data[k+c]-q.data[k+c])>32)
         if(visible && start<0) start=i
         if(!visible && start>=0){runs.push([j,start,i]);start=-1}
       }
     }
     return runs
   })
 },[original.toString('base64'),blank.toString('base64'),targets])
 targets.forEach((t,i)=>{assert(ink[i].length>0);t.ink=ink[i]})
 manifest.push({file,width:w*scale,height:h*scale,description,targets})
 console.log(file,targets.length)
 await page.close()
}

const B=x=>'<span data-kind="iban">'+x+'</span>'
const C=x=>'<span data-kind="card">'+x+'</span>'
const line=(a,b)=>row('<span class="muted">'+a+'</span>'+gap+b,'padding:10px 0')
const chip=t=>'<span class="badge">'+t+'</span>'
const top=(s)=>row(icon('ChevronLeft',23)+'<h2>'+s+'</h2>'+gap+icon('Ellipsis'),'padding:10px 18px 20px')
const pane='background:white;padding:20px;border-radius:16px'
const T=x=>'<span data-kind="tax">'+x+'</span>'
const X=x=>'<span data-kind="ignore">'+x+'</span>'
const wide=(a,b)=>row('<span style="opacity:.78">'+a+'</span>'+gap+b,'padding:12px 0')
const head=(i,title,tail)=>row(icon(i,24)+'<h2>'+title+'</h2>'+gap+tail,'height:64px;padding:0 26px')
const field=(label,v)=>'<div style="min-width:0"><small>'+label+'</small><div style="border:1px solid #b9c7cf;padding:10px 13px;margin-top:5px;border-radius:5px;background:white">'+v+'</div></div>'
const id='2025550189', uid='0006831954', card='4242424242424242'
function ua(n){
 const digits=n.padStart(25,'0')
 return 'UA'+String(98-Number(BigInt(digits+'301000')%97n)).padStart(2,'0')+digits
}
const grid=(s,cols='1fr 1fr')=>'<div style="display:grid;gap:22px;grid-template-columns:'+cols+'">'+s+'</div>'
const cardBox=(title,s)=>'<section><h2>'+title+'</h2>'+s+'</section>'
const shell='section{background:white;border:1px solid #dddfe6;border-radius:13px;padding:22px}section h2{margin-bottom:16px}body{background:#f6f7fa}main{padding:28px}'
const wrap=(fn,s,n)=>fn(s.slice(0,n)+'<br>'+s.slice(n))

const R=(s,css='')=>row(s,'padding:10px 0;'+css)
const stack=(...xs)=>xs.join('<br>')
const list=(xs)=>xs.map(([a,b])=>line(a,b)).join('')
const nav=(title,entries)=>'<aside><h2>'+title+'</h2><br>'+items(entries,1)+'</aside>'
const title=(a,b)=>R('<h1>'+a+'</h1>'+gap+'<span class="btn blue">'+b+'</span>')
const desk=shell+'aside{padding:24px 14px;background:#142542;color:#eef4fa;min-height:100vh}aside h2{padding:0 14px}aside .row:nth-child(4){background:#34518a!important;color:white!important}section{margin-bottom:16px}p{margin:9px 0}table{border-collapse:collapse;width:100%}th,td{text-align:left;padding:13px 10px;border-bottom:1px solid #dfe5ec}th{font-size:13px;background:#f1f5fa;color:#526480}main{padding:14px 24px 12px 0}small{font-weight:500}'
const table=(labels,rows)=>'<table><tr>'+labels.map(v=>'<th>'+v+'</th>').join('')+'</tr>'+rows.map(r=>'<tr>'+r.map(v=>'<td>'+v+'</td>').join('')+'</tr>').join('')+'</table>'
const badge=(n,c)=>R(av(n.split(' ').map(v=>v[0]).join(''),c,34)+'<b>'+N(n)+'</b>')
const bar=(a,b)=>'<div style="height:8px;background:#e8edf1;border-radius:8px;overflow:hidden;margin:6px 0 13px"><div style="height:100%;width:'+a+'%;background:'+b+'"></div></div>'
const tint='body{background:#111827;color:#e5edf8}section{background:#202b3c;border-color:#394356}small,.muted{color:#abb9ce}hr{border-color:#3d495a}th,td{border-color:#3a4455}th{background:#2b384b;color:#b5c8dc}'
const pop='position:absolute;box-shadow:0 16px 52px #15193232;border-radius:14px;padding:22px;background:white;z-index:3;'
const acct=n=>ua(n).match(/.{1,4}/g).join(' ')
const cardNum='6011 1111 1111 1117'
await snap('01-en-marina',1410,772,grid(nav('Tideway',[['Anchor','Harbour'],['Calendar','Reservations',14],['Users','Visitors'],['Wallet','Payments'],['Settings','Preferences']])+
`<main>${title('Berth planner','+ New stay')}${R(icon('ChevronLeft')+'June 14 – 18, 2027'+icon('ChevronRight')+gap+chip('8 free')+' &nbsp; North pier ▾')}
${grid('<div>'+cardBox('Arriving this afternoon',table(['Berth','Skipper','Contact','Booking ID'],[
['A-04',N('Cora Winters'),P('202-555-0107'),X('2025550107')],['A-11',N('Isaac Bell'),P('+1 646 555 0179'),X('5502839671')],['B-08',N('Mina Patel'),P('212.555.0134'),X('9112657380')],['C-17',N('Noel Price'),P('(310) 555-0168'),X('3105550168')]]))+
cardBox('Occupancy',line('Visitors','78%')+bar(78,'#167e77')+line('Seasonal','91%')+bar(91,'#f29744'))+'</div>'+
cardBox('B-08 · Gannet',chip('Deposit paid')+badge('Mina Patel','#04766d')+E('mp+gannet@example.net')+'<hr><small>Emergency contact</small>'+badge('Ross McBride','#886c49')+P('+1 (415) 555-0108')+'<hr>'+list([['Arrival','14 Jun · 15:30'],['Departure','18 Jun · 11:00'],['Hull length','10.7 m']])+'<br><center class="btn">Open booking</center>'),'1fr 355px')}</main>`,'202px 1fr'),desk,1,'Marina desk with duplicated skipper, contact drawer and booking numbers.')
await snap('02-uk-insurance',1260,765,`${head('Shield','Захист / Страхові справи',icon('Search')+'Пошук за номером'+av('СК'))}
<main>${title('Виплата за страховим випадком','Зберегти')}<br>
${grid('<div>'+cardBox('Дані заявника',grid(field('Прізвище та ім’я',N('Ткачук Мирослава'))+field('РНОКПП',T('6401852397'))+field('Номер поліса',X('6401852397'))+field('Мобільний',P('+380 (00) 601-39-74')))+ '<br>'+field('Електронна пошта',E('m.tkachuk+claim@example.org')))+cardBox('Історія розгляду',list([['09:32 · Заявку створено',chip('Готово')],['10:15 · Перевірка документів',chip('Схвалено')],['11:08 · Передано на оплату','Сьогодні']]))+'</div>'+
'<section style="height:530px"><h2>Прикріплені файли</h2>'+R(icon('FileText')+'Висновок експерта.pdf'+gap+'1,7 МБ')+R(icon('FileText')+'Заява.pdf'+gap+'628 КБ')+'</section>','56% 1fr')}</main>
<div style="${pop}right:38px;top:311px;width:506px;border:1px solid #ddd">${R(icon('Landmark')+'<h2>Реквізити отримувача</h2>'+gap+icon('X'))}
${list([['ПІБ',N('Ткачук Мирослава Іллівна')],['ІПН',T('6401852397')],['IBAN',wrap(B,acct('3810294851'),20)],['Картка',C('4111 1111 1111 1111')]])}<hr>${R('<b>12 850,00 ₴</b>'+gap+'<span class="btn blue">Підтвердити</span>')}</div>`,desk+'main{padding:14px 28px}body>.row{background:#203c33;color:white}',1,'Insurance claim with payment popover and split IBAN.')
await snap('03-en-radio',1220,700,`${head('Mic','WAVE / Studio 3',chip('ON AIR')+' 18:26:02 '+icon('Headphones'))}
<div style="margin:0 24px">${grid('<div>'+cardBox('Drive time · Live output','<div style="display:flex;align-items:center;height:86px;gap:3px">'+Array.from({length:104},(_,i)=>'<i style="flex:1;height:'+(9+Math.round(62*Math.abs(Math.sin(i*1.79)*Math.cos(i/8))))+'px;background:'+(i<67?'#4adac6':'#63748e')+'"></i>').join('')+'</div>'+R('−02:12'+gap+'00:54'))+cardBox('Phone queue',table(['Line','Caller','Callback','Wait'],[['01',N('Grace Kim'),P('4155550139'),'03:18'],['02',N('Evan Brooks'),P('+1 202 555 0194'),'01:25'],['03',N('Sienna Hall'),P('718 555 0161'),'00:32']]))+'</div>'+
'<div>'+cardBox('Producer chat',badge('Rina Kapoor')+'<p>Can you send the release to<br>'+wrap(E,'press.relations+evening@example.com',16)+'?</p><small>18:21 · Edited</small><hr>'+badge('Toby Marsh','#7a568e')+'<p>Done. Next guest is '+N('Leah Forbes')+'.</p><p>Call '+P('+44 7700 900186')+' after the break.</p>')+cardBox('Encoder',line('Source IP',X('203.0.113.158'))+line('Stream ID',X('4075126038')))+'</div>','1fr 398px')}</div>`,desk+tint,1,'Live radio console, waveform, queue and wrapped chat address.')
await snap('04-uk-courier',430,892,`${status}${top('Рейс 043 · Північ')}
<div style="height:224px;background:repeating-linear-gradient(38deg,#d6e4d7 0 39px,#fff 40px 48px,#e2e8dc 49px 82px);overflow:hidden"><svg width="430" height="225"><path d="M0 180L104 104L170 153L300 53L378 105" fill="none" stroke="#2973da" stroke-width="7"/><circle cx="300" cy="53" r="11" fill="#164991" stroke="white" stroke-width="3"/></svg></div>
<article style="${pop}top:253px;width:100%;height:650px;border-radius:26px">${R('<h2>Зупинка 4 з 11</h2>'+gap+chip('До 16:00'))}${bar(36,'#258c79')}
${X('вул. Ліни Костенко, 27')}<br><small>Під’їзд 2 · Поверх 5</small><hr>
${badge('Назар Литвин','#268b7a')}${R(icon('Phone')+P('+380 00 618 03 57')+gap+icon('MessageCircle'))}
${line('Номер відправлення',X('0061803579'))}
<div style="padding:15px;background:#fff6db;border-radius:12px"><b>Коментар</b><p>Залишити у консьєржа. Якщо немає відповіді, запасний контакт ${N('Ірина Гай')} ${P('+380006754892')}.</p></div>
${R('<span class="btn">Пізніше</span>'+gap+'<span class="btn blue">Вручено</span>')}</article>${home}`,desk+'body{font-size:17px}',1.5,'Courier map with raised stop sheet, dispatch number and second contact.')
const recipients=[['Катерина Чайка','7340652189','k.ch','019237'],['Віктор Лозовий','0872015663','v.loz','019238'],['Дана Кравець','4603918250','d.kr','019239'],['Максим Зубко','9027194508','m.zub','019240'],['Ілля Гуменюк','3057928164','i.hum','019241']]
await snap('05-uk-royalties',1450,746,`${head('Music','Лейбл   /   Звіти   /   Роялті',icon('HelpCircle')+av('ЗР','#9754ac'))}
<div style="margin:14px 26px">${title('Виплати за червень','Експорт XLSX')}${R('Усі релізи ▾   &nbsp;  Валюта UAH ▾'+gap+icon('Filter')+'Фільтри')}
${table(['№','Виконавець','РНОКПП','Договір №','Контакт','IBAN отримувача','Нараховано','Стан'],recipients.map(([n,t,e,k],i)=>[i+1,N(n),T(t),X(t),E(e+'@example.org'),wrap(B,acct(k),20),[3800,1675,2890,5930,7130][i]+',00 ₴',chip('У черзі')]))}
${R('Показано 5 із 37'+gap+icon('ChevronLeft')+'1 &nbsp; 2 &nbsp; 3 &nbsp; … &nbsp; 8'+icon('ChevronRight'))}
${R(icon('Info')+'Сповіщення отримає '+E('finance.label@example.net')+gap+'<b>21 425,00 ₴</b>','background:#efeafc;padding:16px')}</div>`,desk+'body{background:white}body>.row{background:#352653;color:white}td,th{border:1px solid #dedce8;padding:12px 10px}tr:nth-child(3){background:#f4eeff}',1,'Royalties ledger. Five pairs of identical contract and tax digits, wrapped bank accounts and status badges.')
await snap('06-en-dispute',1320,746,grid(nav('Ledgerline',[['Home','Overview'],['Inbox','Disputes',7],['CreditCard','Cards'],['History','Audit log']])+`<main>${title('Chargeback #C-8843','Add evidence')}
${grid('<div>'+cardBox('Transaction details',list([['Merchant','NORTHLINE PRINT'],['Paid by',N('Sofia Bennett')],['Invoice number',X('6011111111111117')],['Amount','£148.20']]))+
cardBox('Refund destination',line('Account owner',N('Gareth Lloyd'))+line('IBAN',B('GB82 WEST 1234 5698 7654 32'))+line('Notify',E('g.lloyd@example.net'))+line('Customer number',X('07911650123')))+'</div>'+
`<div><article>${R(icon("CreditCard")+"Business"+gap+"DISCOVER")}<br><h1>${C(cardNum)}</h1><br>${R(N("SOFIA BENNETT")+gap+"03/31")}</article><br>${cardBox("Case activity",badge("Heather Moss")+"<p>Please confirm the billing contact at "+E("sofia.b@example.com")+".</p><hr>"+R(icon("Phone")+P("+44 7700 900412")+gap+chip("Verified")))}</div>`,'1fr 410px')}</main>`,'204px 1fr'),desk+'article{background:linear-gradient(130deg,#1b1642,#805dcf);border-radius:18px;padding:20px 26px;color:white}article h1{font:26px Consolas}',1,'Dispute desk with gradient card and an invoice sharing its digits.')
const NN=['Леонід Сокіл','Еліна Мельничук','Тимур Романюк']
await snap('07-uk-shifts',1270,700,`${head('Clock','Чергові зміни',icon('Bell')+' 21:40 '+av('ДС'))}
<div style="margin:0 24px">${title('Оперативний журнал','Створити запис')}
${grid(['Північ','Захід','Центр'].map((v,i)=>cardBox(v+' &nbsp; '+chip(['У дорозі','На місці','Резерв'][i]),
badge(NN[i],['#3b8d92','#9b644c','#6653bd'][i])+R(icon('Phone')+P(['+380 00 281 64 09','+380002719462','+380 (00) 590-47-81'][i]))+R(icon('Mail')+E(['ne','west','central'][i]+'.shift@example.net'))+'<hr>'+line('Код бригади',X(['0502816409','0672719462','0955904781'][i])))).join(''),'1fr 1fr 1fr')}
${grid(cardBox('Останні події',list([['21:24','Підтверджено виїзд бригади'],['21:32',X('вул. Богдана Хмельницького, 15')],['21:37','Зв’язок відновлено']]))+cardBox('Передача зміни',badge('Віра Левицька','#347051')+'<p>Звіт надішліть на '+E('reports+night@example.org')+'.</p><p>Після 23:00 чергує '+N('Павло Буряк')+', '+P('+380005160843')+'.</p>'))}</div>`,desk+tint,1,'Night duty board with three simultaneous teams and a handover.')
await snap('08-en-rewards',430,900,`${status}${top('Member benefits')}<main>
<div style="background:linear-gradient(135deg,#302141,#9c4974);color:white;border-radius:17px;padding:22px"><small style="color:white">GOLD &nbsp; / &nbsp; TIER 03</small><h2>${N('Hannah Walsh')}</h2>${R('Member ID'+gap+X('9175550116'))}${bar(72,'#ffae65')}${R('8,630 points'+gap+icon('Star'))}</div>
<br>${cardBox('Saved payment',R(icon('CreditCard')+C('3782 822463 10005'))+R(N('HANNAH WALSH')+gap+'08 / 29'))}
${cardBox('Recovery options',R(icon('Mail')+wrap(E,'h.walsh+membership@example.net',19))+'<hr>'+R(icon('Phone')+P('+1 917 555 0116')))}
${R('Last device'+gap+X('192.0.2.117'))}</main>${home}`,desk+'body{font-size:17px}main{padding:8px 20px}',1.5,'Narrow rewards profile with 15-digit card and wrapped recovery address.')
await snap('09-en-metrics',1230,680,`${head('Activity','Edge fleet / Production',chip('Operational')+icon('RefreshCw')+'Live')}
<div style="margin:0 26px">${title('Network health','Export snapshot')}
${grid(['42 ms','99.98%','18.7 GB'].map((v,i)=>cardBox(['Median latency','Availability','Egress'][i],'<h1>'+v+'</h1><br>'+bar([28,99,58][i],'#26bbaa'))).join(''),'1fr 1fr 1fr')}
${cardBox('Node diagnostics',table(['Cluster','Source address','Packet count','Trace ID','Last sample'],[['West Coast','198.51.100.52','2097152000','4000056655665556','21:15:06'],['Central Park','192.0.2.28','2038049261','378282246310005','21:15:08'],['East Bay','203.0.113.217','4155550122','6011111111111117','21:15:09']].map(r=>r.map(X))))}</div>`,desk+tint,1,'Control. Infrastructure dashboard with place names and card-shaped traces.')
await snap('10-uk-catalogue',1180,676,grid(nav('Книгарня',[['Book','Каталог'],['Box','Склад'],['Truck','Доставка'],['Settings','Параметри']])+`<main>${title('Залишки за філіями','Оновити')}
${R(icon('Search')+'Пошук за артикулом'+gap+'Лише в наявності ▾')}
${grid(['Поділ','Оболонь','Личаків','Сихів'].map((v,i)=>cardBox(v, R(icon('MapPin')+X(['вул. Івана Нечуя-Левицького, 3','вул. Марка Вовчка, 12','вул. Івана Франка, 76','вул. Лесі Українки, 41'][i]))+line('Артикул',X(['0635550182','0445550144','0671235124','0950351780'][i]))+line('Залишок',[62,49,28,71][i]+' прим.')+bar([62,49,28,71][i],'#99673a'))).join(''))}</main>`,'200px 1fr'),desk+'body{background:#f7f3ee}aside{background:#34271e}section{margin:0;padding:17px}',1,'Control. Stock cards with street names and long product codes.')
await browser.close()
writeFileSync(folder+'/targets.json',JSON.stringify(manifest))
let key='# PrivacyBro complex test key\n\nAll examples are synthetic. Do not dial the phone numbers. The data deliberately reuse numeric strings across different roles. Treat all values as fictional. Ignore means the text should stay visible. Each repeated occurrence counts separately. A value that wraps across two lines counts once. Ignore initials in avatar circles, times, IDs and IP addresses. Review both coverage and extra area.\n\n'
for(const {file,description,targets} of manifest){
 key+='## '+file+'\n\n'+description+'\n\n'
 for (const kind of ['name','email','phone','tax','card','iban','ignore']){
   const values=targets.filter(t=>t.kind===kind).map(t=>t.value)
   if(values.length)key+='- **'+kind+' ('+values.length+')** '+values.map(v=>'\x60'+v+'\x60').join(', ')+'\n'
 }
 key+='\n'
}
key+='The companion targets.json records browser text rectangles as [left, top, right, bottom] in PNG pixels. They describe text layout, not exact ink boundaries.\n'
writeFileSync(folder+'/ANSWER-KEY.md',key)

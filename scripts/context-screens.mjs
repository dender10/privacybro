// Local, reproducible OCR input fixtures. No account, live page or screenshot data.
import {chromium} from 'playwright-core'
import {createRequire} from 'node:module'
import {mkdirSync,writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const icons=createRequire(import.meta.url)('lucide')
const folder='PrivacyBro-Context'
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
const bank=ua('3000040000000000000006129').match(/.{1,4}/g)
const rail=(a)=>'<aside style="background:#172538;color:#e1e7ef;width:194px;padding:24px 12px">'+a.map(([i,t],j)=>row(icon(i)+t,'padding:14px;border-radius:5px;'+(j===1?'background:#375176':''))).join('')+'</aside>'
await snap('01-en-rental',1220,761,`
${head('Bike','Wheelhouse','<small>Portland &nbsp; / &nbsp; Riverfront</small>'+icon('Bell')+av('WH','#31594c',32))}
<div style="display:flex;height:700px">${rail([['Gauge','Dashboard'],['KeyRound','Rentals'],['Users','Members'],['Wrench','Workshop'],['Settings','Settings']])}
<main style="padding:28px;flex:1">${row('<h1>Rental agreement #4821</h1>'+chip('Checked out')+gap+'<span class="btn">'+icon('Printer')+'Print</span>')}
<div style="display:grid;grid-template-columns:1.32fr 1fr;gap:23px;margin-top:24px">
<section><h2>Rider details</h2>${wide('Full name',N('Paige Hollis'))}${wide('Phone',P(id))}${wide('Email',E('p.hollis+trips@example.net'))}<hr><b>Emergency contact</b>${wide('Name',N('Devon Park'))}${wide('Mobile',P('(503) 555-0168'))}</section>
<section><h2>Booking</h2>${wide('Order ID',X(id))}${wide('Pickup','Sat 10 Apr · 09:15')}${wide('Due back','Sun 11 Apr · 17:00')}<hr>${wide('Deposit','$120.00')}${wide('Balance due','$48.00')}</section></div>
<section style="margin-top:23px">${row(icon('Bike',38)+'<div><b>Gravel 4 · size M</b><br><small>Fleet #B-882 &nbsp; · &nbsp; Helmet, lock & repair kit</small></div>'+gap+chip('In use')+'<span class="btn blue">Return bike</span>')}</section>
</main></div>`,`main{background:#eff3f4}section{${pane};border:1px solid #dce3e7}section h2{margin-bottom:10px}`,1,'Wide English label pairs. The phone and order ID share their digits.')
await snap('02-uk-creator',1090,735,`
<div style="background:#412850;color:white">${head('Brush','Майстерня','Мій кабінет &emsp;'+icon('CircleHelp')+av('ПС','#a76e8d',34))}</div>
<main><small>Партнери &nbsp; / &nbsp; Нова угода &nbsp; / &nbsp; Дані виконавця</small>
<h1 style="margin:16px 0 22px">Оформлення договору</h1>
${row('<b>1 &nbsp; Особисті дані</b>'+gap+'2 &nbsp; Умови співпраці'+gap+'3 &nbsp; Підпис','border-bottom:3px solid #ad77d0;color:#78439a;padding:8px 0 14px')}
<div class="form">${field('ПІБ',N('Роксолана Марківна Стець'))}${field('ІПН',T(uid))}${field('Телефон',P('+380 (00) 672-84-19'))}${field('Електронна пошта',E('r.stets@example.org'))}${field('Номер замовлення',X(uid))}${field('Тип договору','Авторський &emsp; ▾')}</div>
<div style="padding:18px;background:#f9f6fc;border-radius:7px">${row(icon('Info')+'Звірте дані з документами перед підписанням.')}</div>
${row('Зберегти чернетку'+gap+'<span class="btn" style="background:#663680;color:white">Продовжити →</span>','margin-top:22px')}</main>`,`body{background:#f4f2f6}main{width:898px;margin:22px auto;background:white;padding:28px 40px;border-radius:12px}.form{display:grid;grid-template-columns:1fr 1fr;gap:20px 38px;padding:24px 0}`,1,'Ukrainian form with headings above the fields. Same tax ID and order number.')
await snap('03-en-payout',408,814,`
${status}${top('Payout method')}
<div class="pass"><small>BUSINESS DEBIT</small>${row(icon('CreditCard',34)+gap+icon('Wifi',23),'margin:25px 0 18px')}
<div style="font:22px Consolas">${C(card)}</div><div style="margin-top:18px">${N('ELIAS TURNER')}</div></div>
<main><h2>Account owner</h2>${wide('Full name',N('Elias Turner'))}${wide('Tax ID',T(id))}${wide('Email',E('eli.t@example.org'))}<hr>
<b>Last refund</b>${wide('Tracking number',X(card))}${wide('Refund amount','$72.50')}</main>
<center class="btn">Update details</center>${home}`,`body{background:#111826;color:white;padding:0 12px}.pass{background:#244d71;margin:0 8px;padding:21px;border-radius:21px}small{color:#d7edfd;letter-spacing:2px}main{padding:23px 10px 12px}hr{border-color:#374453}.btn{width:100%;background:#abebdc;color:#12302c}`,2,'Dark wallet. Same digits as a phone elsewhere now denote a tax ID. Card also appears as tracking number.')
await snap('04-uk-pickup',420,806,`
${status}${top('Самовивіз')}
<main><div style="background:#fff1b5;padding:20px;border-radius:12px"><small>Номер замовлення</small><h1>${X('8036057129')}</h1>
<div style="margin:14px 0 6px;height:46px;background:repeating-linear-gradient(90deg,#15191c 0 2px,transparent 2px 5px,#15191c 5px 6px,transparent 6px 8px,#15191c 8px 12px,transparent 12px 17px)"></div>Покажіть штрихкод на касі</div>
<h2>Пункт видачі</h2>Львів, вул. ${X('Івана Франка')}, 42<br><small>Щодня з 10:00 до 20:00</small>
<h2>Одержувач</h2>
${row(av('ІФ','#bf6138')+'<div>'+N('Іван Франко')+'<br>Телефон: '+P(uid)+'</div>'+gap+icon('Phone'))}
<hr>Контактна особа: ${N('Марта Біла')}<br>Телефон: ${P('+380 00 725 81 96')}<br>Пошта: ${E('m.bila@example.net')}
<div class="btn" style="background:#171a1b;color:white;width:100%;margin-top:26px">Змінити одержувача</div></main>${home}`,`main{margin:0 20px;font-size:16px;line-height:1.6}h2{margin:21px 0 6px}`,1,'Pickup pass. A street named after a person should remain visible. The recipient phone repeats a tax number from another layout.')
await snap('05-mixed-accreditation',1380,762,`
<div style="background:#152441;color:white">${head('Ticket','North Pier / Accreditation','<span>Gate 03 &nbsp; • &nbsp; Online</span>'+icon('Wifi'))}</div>
<main class="pad">${row('<h1>Guest list &nbsp; / &nbsp; Реєстрація</h1>'+gap+'<span class="btn">'+icon('Search')+'Search guests</span><span class="btn blue">+ Add guest</span>','margin:12px 0 25px')}
<table><thead><tr>${['Pass','Name','Email','Phone','Order ID','Status'].map(t=>'<th>'+t+'</th>').join('')}</tr></thead><tbody>
${[['Kit Donovan','kd','+1 602 555 0114'],['Антоніна Лісова','a.lisova','+380006321274'],['Jules Hartley','jules.h','+1 (415) 555-0136'],['Любомир Яценко','lyubomyr','+380 00 257 32 98'],['Maya Chen','mchen','(212) 555-0185'],['Христина Сокіл','kh.sokil','+380 (00) 284-39-72'],['Reese Bennett','r.bennett','+1 412 555 0129']].map(([n,m,p],i)=>'<tr><td>G-'+(113+i)+'</td><td>'+N(n)+'</td><td>'+E(m+'@example.'+(i%2?'org':'net'))+'</td><td>'+P(p)+'</td><td>'+X(String(7029430810+i))+'</td><td>'+chip(i%3?'Checked in':'Waiting')+'</td></tr>').join('')}</tbody></table>
${row('1 – 7 of 7'+gap+icon('ChevronLeft')+'1'+icon('ChevronRight'),'padding:20px;color:#64758a')}</main>`,`body{background:#f4f6fa}table{border-collapse:collapse;background:white;width:100%;text-align:left}th,td{border:1px solid #dce3ea;padding:17px 18px}th{background:#e8eef5;font-weight:600}`,1,'Bilingual event check-in grid with seven unambiguous order IDs as negatives.')
await snap('06-uk-grant',1056,755,`
${head('Files','Заявка на фінансування','<span class="muted">Збережено о 17:04</span>'+icon('Share2')+icon('Ellipsis'))}
<div style="display:flex"><main><small>КУЛЬТУРНА ПРОГРАМА &nbsp; / &nbsp; 2027</small><h1>Реставрація афіш</h1>
<h3>1. Відомості про заявника</h3>Координаторка: ${N('Дарина Юріївна Верес')}<br>ІПН ФОП Верес: ${T('8036057129')}<br>Контакти: ${E('veres.art@example.net')} · ${P('+380 00 158 41 73')}
<h3>2. Банківські реквізити</h3>
IBAN: <span style="font-family:Consolas">${B(bank.slice(0,5).join(' ')+'<br>'+bank.slice(5).join(' '))}</span>
<h3>3. Погодження</h3>Фінансовий директор: ${N('Ростислав Тимчук')}<br>Підпис &nbsp; _____________________</main>
<aside><b>Коментарі &nbsp; 1</b><section>${row(av('РТ','#8c6131',32)+N('Ростислав Тимчук'))}<p style="margin:15px 0">Надішліть кошторис на<br>${E('r.tymchuk@fund-<br>office.example.org')}</p><small>Сьогодні, 16:52</small></section><div class="btn">Відповісти…</div></aside></div>`,`body{background:#e8ecf2}body>.row{background:white}main{width:682px;margin:24px;background:white;padding:44px 48px;font:18px/1.62 Georgia;height:680px}h3{margin:22px 0 7px;font-size:19px}h1{margin:14px 0}aside{padding:32px 18px;flex:1}section{${pane};margin:19px 0}`,1,'Grant draft with margin comment. IBAN and email each wrap. Proprietor reference is a single surname, outside full-name scoring.')
await snap('07-en-travel',1210,705,`
<div style="height:73px;background:#124838;color:white;padding:21px 30px">${row(icon('TrainFront',28)+'<h2>Greenline</h2>'+gap+'My trips &emsp; Help &emsp;'+av('NV','#568a76',32))}</div>
<main><small>BOOKINGS &nbsp; / &nbsp; TRIP H7QW8</small><h1 style="margin:10px 0 22px">Saturday, 22 May</h1>
<section style="display:flex;background:white;border-radius:14px;overflow:hidden"><article style="padding:32px;flex:1;border-right:2px dashed #d7dbd2">
${row('<div><h1>Boston</h1>08:10</div><div style="border-top:2px solid #c2cdbc;flex:1"></div>'+icon('TrainFront')+'<div style="border-top:2px solid #c2cdbc;flex:1"></div><div><h1>New Haven</h1>10:42</div>')}
<hr>${wide('Passenger',N('Nora Villanueva'))}${wide('Ticket number',X('4556063221967802'))}${wide('Coach / Seat','04 / 16A')}${wide('Fare','Flexible · $85.00')}</article>
<aside><small>BOARDING PASS</small><div class="code">${Array.from({length:625},(_,i)=>'<i style="background:'+((Math.sin(i*53)*100%2)>0?'#13261c':'white')+'"></i>').join('')}</div><b>H7QW8</b></aside></section>
<div style="display:flex;gap:55px;padding:26px 6px">
<div><small>BOOKING CONTACT</small><h2>${N('Ari Mendoza')}</h2></div><div>${E('ari.mendoza+rail@example.com')}<br>${P('+1 (617) 555-0141')}</div>
<div><small>PAYMENT CARD</small><br>${C('4000 0000 0000 0002')}</div></div></main>`,`body{background:#f0f3eb}main{width:924px;margin:34px auto}.code{display:grid;grid-template-columns:repeat(25,6px);margin:22px auto;width:150px}.code i{height:6px}aside{text-align:center;padding:58px}`,1,'Ticket stub with a 16-digit ticket identifier and separate card.')
await snap('08-mixed-reconciliation',1150,730,`
<div style="background:#212738;color:#f8fafc">${head('PanelsTopLeft','Ledger / Виплати','<span>April 2027</span>'+icon('ChevronDown')+icon('Settings'))}</div>
<div style="display:flex;height:666px">
<aside style="width:338px;padding:24px;background:#292f41;color:white"><h2>Вхідні платежі</h2>
${['Studio West','Фонд «Зміна»','Atlas Books','Майстерня № 4','River Lane'].map((v,i)=>'<div style="margin-top:15px;padding:15px;border-radius:8px;background:'+(i===1?'#4a5271':'#32394d')+'">'+row('<b>'+v+'</b>'+gap+'€'+[420,970,315,140,715][i])+'<small style="color:#becae2">SEPA · 0'+(i+1)+' Apr</small></div>').join('')}</aside>
<main style="padding:32px;flex:1">${row('<h1>€970.00</h1>'+chip('Booked')+gap+icon('Download')+icon('Ellipsis'))}
<hr><h2>Beneficiary</h2>${wide('Full name',N('Цвітанна Книш'))}${wide('IBAN',B(ua('0000000000000000000605172')))}${wide('РНОКПП',T('0023187056'))}
<hr><h2>Sender details</h2>${wide('Name',N('Cameron Pike'))}${wide('IBAN',B('GB13 TEST 0000 0000 0000 50'))}${wide('Email',E('c.pike@example.com'))}
<hr>${wide('Номер замовлення',X('0023187056'))}</main></div>`,`main>.row{font-size:16px}h2{font-size:18px}`,1,'Split-view accounting tool. Two national IBAN formats and a repeated number with different roles.')
await snap('09-en-control',1070,640,`
<div style="background:#20242f">${head('Box','Workshop / Batch history',icon('RotateCw')+'Auto-refresh off')}</div>
<main style="padding:28px 38px"><small>PRODUCTION &nbsp; / &nbsp; PRINT QUEUE</small>${row('<h1>Completed orders</h1>'+gap+'<span class="btn">Past 30 days ▾</span>','margin:12px 0 23px')}
<div style="background:#202632;padding:18px 24px;border-radius:8px">
${[['Order ID',card],['Tracking number',id],['Invoice number','4012888888881881'],['IP address','203.0.113.125'],['Default gateway','192.0.2.201'],['Last sync','2027-05-21 10:25:48']].map(([l,v])=>wide(l,X(v))).join('')}</div>
<p style="margin:22px 0;color:#9da9ba">No pending jobs. Files are removed after 30 days.</p></main>`,`body{background:#141822;color:#e7efff}small{color:#a7b5c9}main [data-kind]{font:16px Consolas}main>div>div.row{padding:17px 0!important;border-bottom:1px solid #383e4d}`,1,'Negative control. No targets. Includes card-shaped identifiers, phone-shaped tracking and network data.')
await snap('10-uk-control',450,831,`
${status}${top('Історія замовлення')}
<main style="padding:0 19px"><section>${chip('Доставлено')}<h1 style="margin:12px 0">Папір для друку</h1>${wide('Номер замовлення',X(uid))}${wide('Номер накладної',X('4141414141414141'))}${wide('Дата',X('09.04.2027'))}</section>
<section><h2>Маршрут доставки</h2>
${[['Склад','вул. Лесі Українки, 12'],['Пункт видачі','вул. Івана Франка, 36']].map(([l,v])=>row(icon('MapPin')+'<div><small>'+l+'</small><br>'+X(v)+'</div>','margin-top:19px')).join('')}</section>
<section>${wide('Код замовлення',X('8036057129'))}${wide('Вартість','540,00 ₴')}</section>
<center class="btn" style="width:100%;background:#1664cf;color:white">Повторити замовлення</center></main>${home}`,`body{background:#eef2fa;font-size:16px}section{${pane};margin-bottom:15px}`,1,'Negative control. No intended targets. Street text and order IDs must stay visible under current policy.')
await browser.close()
writeFileSync(folder+'/targets.json',JSON.stringify(manifest))
let key='# PrivacyBro context test key\n\nAll examples are synthetic. Do not dial the phone numbers. The data deliberately reuse numeric strings across different roles. Treat all values as fictional. Ignore means the text should stay visible. Each repeated occurrence counts separately. A value that wraps across two lines counts once. Ignore initials in avatar circles, times, IDs and IP addresses. Review both coverage and extra area.\n\n'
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

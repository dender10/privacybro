// Local, reproducible OCR input fixtures. No account, live page or screenshot data.
import {chromium} from 'playwright-core'
import {createRequire} from 'node:module'
import {mkdirSync,writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const icons=createRequire(import.meta.url)('lucide')
const folder='PrivacyBro-Holdout'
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
const people=[
 ['Sienna Brooks','s.brooks@example.org','+1 (206) 555-0108'],
 ['Malik Foster','malik.foster@example.net','+1 415 555 0173'],
 ['Bethany O’Reilly','bethany+studio@example.com','(312) 555-0121'],
 ['Назар Гончар','n.honchar@example.org','+380 (00) 481-20-73'],
 ['Зоряна Левицька','z.levytska@example.net','+380006823401'],
 ['Євгенія Дячук','yevheniia@example.com','+380 00 584 19 62']]
const [a,b,c,d,e,f]=people
await snap('01-en-calendar',1190,722,`
${row(icon('CalendarDays',26)+'<h2>Tempo</h2><div class="btn">Today</div>'+icon('ChevronLeft')+icon('ChevronRight')+'<h2>March 2027</h2>'+gap+icon('Search')+'<div class="btn">Week ▾</div>'+av('SB'),'height:74px;padding:0 25px;border-bottom:1px solid #e4e4ed')}
<div class="week">${['','MON  8','TUE  9','WED  10','THU  11','FRI  12'].map(t=>'<strong>'+t+'</strong>').join('')}
${Array.from({length:42},(_,i)=>'<div>'+(i%6?'':(9+i/6)+':00')+'</div>').join('')}</div>
${['Studio setup','Design review','Research sync','Office hours','Print proofs'].map((x,i)=>'<div class="event" style="left:'+ [89,310,89,532,310][i]+'px;top:'+ [145,226,391,552,470][i]+'px;background:'+['#fbeacc','#d2e2ff','#d9f5ed','#fce3e8','#ebe2ff'][i]+'"><b>'+x+'</b><br>'+['09:00','10:00','12:00','14:00','13:00'][i]+'</div>').join('')}
<section>${row(icon('Pencil')+gap+icon('Trash2')+icon('X'))}<h1 style="margin-top:18px">Design review</h1>Tuesday, 9 March · 10:00 – 11:00<hr>
${row(icon('Video')+'<b>Studio room 3</b>'+gap+'<div class="btn blue">Join</div>')}<p style="margin:20px 0">Call the producer on ${P(a[2])} if the room is locked.</p><strong>3 guests</strong>
${[a,b,c].map((p,i)=>row(av(['SB','MF','BO'][i],['#7362ae','#456b70','#b37654'][i])+'<div>'+N(p[0])+'<br><small>'+E(p[1])+'</small></div>'+gap+icon('Check'),'padding-top:15px')).join('')}</section>`,
`.week{display:grid;grid-template-columns:80px repeat(5,1fr);color:#60667c;text-align:center}.week>*{height:81px;border:1px solid #edf0f7;padding:9px}.week strong{height:62px;padding:20px}.event{position:absolute;padding:10px;width:195px;height:72px;border-radius:7px;color:#344268}section{position:absolute;left:505px;top:111px;width:456px;background:white;box-shadow:0 8px 35px #28385838;border:1px solid #e2e5eb;border-radius:15px;padding:24px}`,1,'Calendar popover with an inline phone and three guests.')
await snap('02-uk-transfer',415,850,`
${status}${top('Деталі переказу')}
<center style="padding:5px 0 25px">${icon('CircleCheck',46)}<h1 style="font-size:37px">2 450,00 ₴</h1>Виконано · 14 березня, 18:42</center>
<main style="${pane};color:#182f32"><small>Отримувач</small><h2>${N('Гринь Артем Романович')}</h2>
<hr><small>IBAN отримувача</small><p style="font:15px Consolas;margin:5px 0">${B('UA62 0000 0000 0000 0000 0000 0000 1')}</p><hr>
<small>З картки</small><p style="font:19px Consolas;margin-top:7px">${C('5555 5555 5555 4444')}</p>
${line('Відправник',N(e[0]))}${line('Телефон',P(e[2]))}${line('Комісія','0,00 ₴')}</main>
${row(icon('Download')+'Завантажити квитанцію','justify-content:center;margin-top:23px;padding:16px;border-radius:14px;background:#c9ffe0;color:#114d40;font-weight:600')}
<center style="margin:20px">Код операції · 830142</center>${home}`,`body{background:#104b43;color:white;padding:0 15px}`,2,'Ukrainian mobile transfer with fictional IBAN and test card.')
await snap('03-mixed-dispatch',1280,725,`
${row(icon('Truck',26)+'<h2>Dockline</h2> &nbsp; / &nbsp; Operations &nbsp; / &nbsp; Kyiv'+gap+icon('Bell')+av('OP','#526677',34),'padding:15px 25px;background:#19283c;color:white')}
<main style="padding:28px">${row('<h1>Зміна 2 · Dispatch board</h1>'+gap+'<div class="btn">14 Mar 2027 ▾</div><div class="btn blue">+ New job</div>')}
<div style="display:flex;gap:22px;margin-top:28px">${['Очікують','In transit','Доставлено'].map((col,i)=>'<article style="flex:1">'+row('<b>'+col+' &nbsp; 2</b>'+gap+icon('Ellipsis'))+[people[i],people[i+3]].map((p,j)=>'<section>'+row('<small>DL-'+(1702+i*12+j)+'</small>'+gap+chip(['Pickup','On route','Signed'][i]))+'<h2 style="margin:12px 0">'+['Print shop','Market hall','South terminal','Майстерня','Склад № 5','Бібліотека'][i+j*3]+'</h2>'+[N(p[0]),E(p[1]),P(p[2])].map((t,k)=>row(icon(['User','Mail','Phone'][k],15)+t,'margin:7px 0')).join('')+'</section>').join('')+'</article>').join('')}</div></main>`,`body{background:#edf1f6}section{${pane};box-shadow:0 2px 4px #10243916;margin:16px 0;font-size:14px}`,1,'Two languages on a six-job dispatch board.')
await snap('04-uk-mobile-directory',390,815,`
${status}${top('Чергові на вихідних')}
${row(icon('Search')+'Пошук у списку','margin:0 16px 14px;background:#303239;padding:10px;border-radius:12px;color:#c2c5ce')}
${[d,e,f,['Ярослав Мазур','ya.mazur@example.net','+380 (00) 735-46-92'],['Лілія Рудик','l.rudyk@example.com','+380009610283']].map((p,i)=>row(av(['НГ','ЗЛ','ЄД','ЯМ','ЛР'][i],['#6570be','#ab525c','#46897f','#a05d86','#4566a8'][i],46)+'<div><b>'+N(p[0])+'</b><br><small>'+E(p[1])+'<br>'+P(p[2])+'</small></div>'+gap+icon('Phone',21),'height:106px;border-bottom:1px solid #333741;padding:10px 21px')).join('')}
${row(icon('Users')+'Команда'+gap+icon('Clock')+'Зміни'+gap+icon('Settings'),'padding:22px;background:#242831')}${home}`,`body{background:#191b21;color:#f4f6fa;font-size:17px}small{color:#b6bed0;font-size:14px}`,1,'Dark directory at low mobile resolution.')
await snap('05-en-checkout',1120,708,`
${row(icon('ShoppingBag',25)+'<b style="font: bold 24px Georgia">Field & Form</b>'+gap+icon('LockKeyhole',15)+'Secure checkout','padding:22px 70px;border-bottom:1px solid #dfdcd4')}
<div style="display:grid;grid-template-columns:57% 43%;height:640px"><main style="padding:32px 70px"><small>Cart &nbsp; / &nbsp; Shipping &nbsp; / &nbsp; Payment</small>
<h1>Payment details</h1>
${[['Name on card',N('Ruth MacLeod')],['Card number',C('4111 1111 1111 1111')],['Receipt email',E('ruth.macleod+orders@example.org')],['Mobile number',P('+1 718 555 0165')]].map(([l,v])=>'<small>'+l+'</small><div class="field">'+v+'</div>').join('')}
<div class="btn" style="width:100%;background:#245243;color:white;padding:15px">Pay $86.00</div></main>
<aside style="background:#f6f4ee;padding:38px"><h1>Order summary</h1>
${['Canvas tote','Stoneware cup'].map((l,i)=>row('<div style="background:'+(i?'#d6dfd6':'#e9dac6')+';padding:19px;border-radius:11px">'+icon(i?'Coffee':'ShoppingBag',34)+'</div><div>'+l+'<br><small>Qty 1</small></div>'+gap+(i?'$29.00':'$49.00'),'margin:19px 0')).join('')}<hr>
${line('Subtotal','$78.00')}${line('Shipping','$8.00')}<hr>${line('Total','<h2>$86.00</h2>')}</aside></div>`,`h1{font:30px Georgia;margin:20px 0}.field{padding:11px 14px;border:1px solid #c8cec9;border-radius:6px;margin:5px 0 16px;font-size:17px}`,1,'Checkout fields including a plus-addressed email.')
await snap('06-uk-invoice',1000,880,`
${row(icon('Menu')+'рахунок_073.pdf'+gap+'1 / 1 &emsp; − &nbsp; 100% &nbsp; +'+gap+icon('Printer')+icon('Download'),'padding:18px 25px;background:#303239;color:white')}
<main>${row('<b style="font-size:24px;color:#634f8c">ПАПІР</b>'+gap+'<small>від 12.03.2027</small>')}<h1 style="margin:28px 0">Рахунок на оплату № 073</h1>
<p>Постачальник: ФОП ${N('Савчук Мирослава Ігорівна')}<br>IBAN: ${B('UA620000000000000000000000001')}<br>Контакти: ${P('+380 00 732 15 64')} · ${E('myra.savchuk@example.org')}</p>
<hr>Замовник: ${N('Остап Черненко')}<br>Електронна пошта: ${E('ostap.work@example.net')}
<div style="margin-top:28px;background:#ebe7f2;padding:9px">${row('<b>Опис послуг</b>'+gap+'Кількість &emsp; Сума, грн')}</div>
${line('Друк каталогу','60 &emsp;&emsp; 3 600,00')}${line('Палітурка','60 &emsp;&emsp; 1 200,00')}<hr>
<p style="text-align:right;font-size:18px"><b>До сплати &emsp; 4 800,00 грн</b></p>
<p style="margin-top:34px">Виписала: ${N('Мирослава Савчук')}</p></main>`,`body{background:#52545a;line-height:1.75}main{background:white;margin:22px auto;padding:48px 60px;width:740px;height:820px;font-family:Arial}`,1,'PDF reader with a compact IBAN and surname first.')
await snap('07-mixed-live',1170,692,`
${row(icon('Radio',22)+'<b>Room 04</b> &nbsp; / &nbsp; Product workshop'+gap+'● &nbsp; 28:14 &emsp;'+icon('ShieldCheck'),'padding:17px 24px;background:#23262e')}
<div style="display:flex;height:635px"><main style="flex:1;padding:24px"><div style="display:grid;grid-template-columns:1fr 1fr;gap:14px">
${['Nico Jensen','Леся Панасюк','Daphne Wright','Матвій Бойчук'].map((v,i)=>'<div class="tile">'+av(['NJ','ЛП','DW','МБ'][i],['#8059b7','#4b7e99','#bd683e','#248073'][i],84)+'<footer>'+icon('MicOff',14)+N(v)+'</footer></div>').join('')}</div>
${row(['Mic','VideoOff','MonitorUp','Hand','PhoneOff'].map(t=>'<span style="background:'+(t==='PhoneOff'?'#c83b4a':'#343644')+';padding:14px 21px;border-radius:24px">'+icon(t)+'</span>').join(''),'justify-content:center;margin-top:25px')}</main>
<aside><h2>Meeting chat</h2>
${[['Daphne Wright','Can you send the deck to<br>'+E('daphne.wright@design-<br>team.example.org')+'?'],['Леся Панасюк','Так, і додайте мій номер:<br>'+P('+380 (00) 293-35-07')],['Nico Jensen','Text '+P('(617) 555-0196')+' or<br>'+E('nico.j@example.net')+'.'],['Матвій Бойчук','Моя пошта для доступу:<br>'+E('matvii.b@research-<br>lab.example.com')]].map(([n,t],i)=>'<p><b>'+N(n)+'</b> &nbsp; <small>15:2'+i+'</small><br>'+t+'</p>').join('')}
<div class="btn" style="margin-top:22px;color:#9fa6bc;width:100%;border-color:#555b67">Message everyone ${gap}${icon('Send')}</div></aside></div>`,`body{background:#14151a;color:#f7f8ff}.tile{height:244px;background:#2d303c;display:grid;place-items:center;border-radius:15px;position:relative}.tile:first-child{outline:2px solid #62cfa0}footer{position:absolute;bottom:13px;left:12px;padding:5px 10px;background:#18191f;border-radius:6px;font-size:13px}footer svg{margin-right:7px}aside{background:#222531;width:310px;padding:22px;font-size:14px;line-height:1.55}p{margin-top:24px}small{color:#acb1c4}[data-kind=email]{color:#87c9ff}`,1,'Video meeting, repeated names and two wrapped emails.')
await snap('08-control-storage',1090,645,`
${row(icon('HardDrive')+'<h2>Storage</h2>'+gap+icon('Search')+icon('Settings'),'padding:20px 30px;background:#fff;border-bottom:1px solid #ddd')}
<div style="display:flex"><aside style="width:225px;background:white;padding:20px;height:600px">${items([['Database','Overview'],['Folder','Shared folders'],['Wifi','Network'],['Clock','Backups'],['Archive','Archive']])}</aside>
<main style="padding:32px;flex:1"><h1>Network storage</h1><div style="${pane};margin:22px 0">
${row('<h2>Local disk</h2>'+gap+chip('Healthy'))}<div style="height:12px;background:#eef1fa;border-radius:8px;margin:17px 0"><div style="height:100%;width:67%;background:#4373d9;border-radius:8px"></div></div>670 GB used &nbsp; · &nbsp; 330 GB available</div>
<div style="${pane}">${[['IP address','192.0.2.155'],['Default gateway','198.51.100.254'],['Last backup','12.03.2027 18:47'],['Order ID','4738291038459102'],['Стан системи','Усі служби працюють'],['Версія','4.12.27']].map(([l,r])=>line(l,r)).join('')}</div></main></div>`,`body{background:#f1f4f9}`,1,'No sensitive targets. Includes IPs, a date and a 16-digit order ID.')
await browser.close()
writeFileSync(folder+'/targets.json',JSON.stringify(manifest))
let key='# PrivacyBro screenshot test key\n\nAll examples are synthetic. Do not dial the phone numbers. The Ukrainian-style numbers intentionally use 00 as the operator code. Each repeated occurrence counts separately. A value that wraps across two lines counts once. Ignore initials in avatar circles, times, IDs and IP addresses. Review both coverage and extra area.\n\n'
for(const {file,description,targets} of manifest){
 key+='## '+file+'\n\n'+description+'\n\n'
 for (const kind of ['name','email','phone','card','iban']){
   const values=targets.filter(t=>t.kind===kind).map(t=>t.value)
   key+='- **'+kind+' ('+values.length+')** '+values.map(v=>'\x60'+v+'\x60').join(', ')+'\n'
 }
 key+='\n'
}
key+='The companion targets.json records browser text rectangles as [left, top, right, bottom] in PNG pixels. They describe text layout, not exact ink boundaries.\n'
writeFileSync(folder+'/ANSWER-KEY.md',key)

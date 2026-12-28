// P030 reuses the rendering helpers and reference pixel method from scripts/complex.mjs.
// Local, reproducible OCR input fixtures. No account, live page or screenshot data.
import {chromium} from 'playwright-core'
import {createRequire} from 'node:module'
import {mkdirSync,writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const icons=createRequire(import.meta.url)('lucide')
const identitySuite=process.argv.includes('--identity')
const finale=process.argv.includes('--finale')
const stress=finale || process.argv.includes('--stress')
const folder=finale?'PrivacyBro-Finale':stress?'PrivacyBro-Stress':identitySuite?'PrivacyBro-Identity':'PrivacyBro-Challenge'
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
 if(stress){
   await page.addStyleTag({content:'aside{min-height:0}body{height:auto;overflow:visible}'})
   const size=await page.evaluate(()=>[document.body.scrollWidth,document.body.scrollHeight])
   assert(size[0]<=w,id+' horizontal overflow')
   h=size[1]
   await page.setViewportSize({width:w,height:h})
 }
 const targets=await page.evaluate(()=>[...document.querySelectorAll('[data-kind]')].map(e=>{
   const boxes=[...e.getClientRects()].filter(b=>b.width>0&&b.height>0).map(b=>[b.left,b.top,b.right,b.bottom].map(x=>Math.round(x*devicePixelRatio)))
   return {kind:e.dataset.kind,role:e.dataset.role || (e.dataset.kind==='ignore'?'control':'original'),value:e.textContent,boxes}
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
// P030. Each variant has an independent reference region.
const mark=(kind,role)=>text=>'<span data-kind="'+kind+'" data-role="'+role+'">'+text+'</span>'
const de=mark('email','damaged'),dp=mark('phone','damaged'),dn=mark('name','damaged')
const se=mark('email','similar'),sp=mark('phone','similar'),sn=mark('name','similar')
const faint=(kind,text)=>'<span style="display:inline-block;filter:blur(.55px);font-size:13px;opacity:.75">'+mark(kind,'soft')(text)+'</span>'
const css=desk+'body{background:#eef2f6;font-size:17px}main{padding:24px 32px}section{margin:0 0 18px}h1{margin-bottom:20px}hr{margin:14px 0}small{font-size:14px} td{vertical-align:top} .row{min-width:0}'
const page=(id,w,h,html,style,desc)=>snap(id,w,h,html,css+style,1,desc)
const label=(s)=>'<small>'+s+'</small>'
const header=(s,t)=>head('Layers',s,chip(t))
const box=cardBox
const panel=s=>'<main>'+s+'</main>'
if (stress) {
  const {render}=await import(finale?'./finale.mjs':'./stress.mjs')
  await render({page,mark,acct,icon,gap,row,table,bar,chip})
} else if (identitySuite) {
  const passport=mark('passport','original'), documentId=mark('identity','original')
  const titles=['Visitor pass','Відрядження','Grant request','Страхування','Refund details','Реєстрація','Payroll','Переказ','Travel desk','Облік пристроїв']
  for (const [i,title] of titles.entries()) {
    const uk=i%2===1, dark=i%3===1
    const serial='07653'+(4812+i)
    const tax='3957120'+(631+i)
    const pass=['EX','КМ','PX','АТ','FA','МН','TT','ВА','FR'][i]+(i%3===1?' ':'')+(501281+i)
    const iban=ua('000000001427395518'+(3145270+i))
    const grouped=iban.match(/.{1,4}/g).join(' ')
    const account=i===4 ? 'DE89 0000 0000 0000 0000 00' : i===6 ? iban : i===7 ? grouped.slice(0,19)+'<br>'+grouped.slice(20) : grouped
    const records=[
      [uk?'Паспорт':'Passport',passport(pass)],
      [uk?'ID-картка':'ID card',documentId(i===5 ? serial.match(/.../g).join(' ') : serial)],
      [uk?'РНОКПП':'Tax ID',T(tax)],
      ['IBAN',B(account)],
    ]
    const controls=[[uk?'Номер замовлення':'Order ID',X(tax)],[uk?'Код пристрою':'Device ID',X(serial)]]
    if(i===9) records.splice(0,4,['Order ID',X('4155550192')],['Device ID',X('123456789')],['Номер замовлення',X('0675550119')],['Код пристрою',X('380675550119')])
    const form=rows=>rows.map(([k,v])=>'<div class="entry"><span class="caption">'+k+'</span><div>'+v+'</div></div>').join('')
    const stacked=i===2||i===6, mobile=i===3||i===8
    const sheet=mobile||stacked?form(records)+form(controls):
      grid(box(uk?'Відомості':'Details',form(records.slice(0,3)))+box(uk?'Операція':'Transaction',form(controls)), '1fr 1fr')+box(uk?'Реквізити':'Settlement',form(records.slice(3)))
    const style='body>.row{background:'+['#2a527b','#3e4273','#16695d'][i%3]+';color:white}body{font-size:'+(i===6?15:18)+'px}.entry{display:flex;align-items:center;gap:22px;padding:15px 0;border-bottom:1px solid #92a3b84a}.caption{opacity:.8;font-size:.9em;min-width:145px}.entry:last-child{border:none}'+
      (stacked?'main{display:grid;grid-template-columns:1fr 1fr;gap:20px}.entry{background:white;padding:20px;border-radius:10px;display:block}.caption{display:block;margin-bottom:12px}':'')+
      (mobile?'main{padding:15px 24px}.entry{display:block;padding:16px 0}.caption{display:block;margin-bottom:6px}':'')+
      (dark?tint+'main>.entry{background:#202b3c;padding-left:18px}':'')
    await page(String(i+1).padStart(2,'0')+'-identity',mobile?508:1100,mobile?727:stacked?532:526,
      header(title,uk?'Review':'Перевірка')+panel(sheet),style,
      i===9?'Control only. All six operational IDs should remain visible.':'Synthetic identifiers with matching order and device numbers. '+(i===7?'Two-line IBAN.':i===6?'Compact IBAN.':'Grouped IBAN.'))
  }
} else {
const bubble=(s,mine=false)=>'<div style="padding:14px 18px;border-radius:18px;width:fit-content;margin:14px '+(mine?'0 14px auto;background:#2151c5;color:white':'auto 14px 0;background:white')+'">'+s+'</div>'
await page('01-interpreters',1080,578,header('Relay   /   Синхронний переклад','Live')+
panel(grid(box('Stage A · invite',badge('Nina Brooks')+list([['Email',E('nina.b@example.org')],['Mobile',P('+1 202 555 0126')],['Session ID',X('2025550126')]])+'<hr>'+label('Backup interpreter')+R(sn('Nina Brooke'))+se('nina.d@example.org'))+
box('Коментарі',bubble('Перевір запис у списку')+bubble(de('nina.b@exampleorg')+'<br>'+dp('202 55X 0126'),true)+bubble('Підпис: '+dn('nina broks'))+line('Room code',X('2025550128'))))),
'header{background:white}body>.row{background:#1a2c49;color:white}','An interpreter, a distinct backup and three corrupted copies in chat.')

await page('02-cycling',492,895,status+panel(top('Велопрокат')+box('Trip #617',line('Bike ID',X('0675550123'))+line('Lock code',X('0675550124'))+bar(68,'#39b87b')+label('68% battery   ·   Поділ'))+
box('Контакт',badge('Ірина Соколенко','#bf5a3f')+P('+380 67 555 01 23')+'<br>'+E('ira.ride@example.net')+'<hr>'+label('Imported from notes')+R(dp('0675550X23'))+de('ira.rideexample.net'))+
box('Emergency contact',R(sn('Ірина Соколова'))+sp('+380 67 555 01 24')))+home,
'body{background:#152922;color:white}main{padding:8px 20px}section{background:#233e35;border:none}small,.muted{color:#b6d7c7}hr{border-color:#47695c}','Dark mobile view with local and international forms and matching lock IDs.')

await page('03-workshop',1300,548,header('Maker Lab    /    Реєстрація','4 places confirmed')+panel(box('Saturday   ·   Лазерне різання',table(['Учасник','Email','Телефон','Badge ID'],[
[N('Марко Левченко'),E('m.lev@example.org'),P('202-555-0132'),X('2025550132')],
[sn('Марко Левчук'),se('m.lev2@example.org'),sp('202-555-0133'),X('2025550133')],
[N('Holly Finch'),E('h.finch@example.net'),P('+1 415 555 0165'),X('4155550165')],
[sn('Molly Finch'),se('m.finch@example.net'),sp('+1 415 555 0166'),X('4155550166')]]))+
box('Unverified import',R(dn('holly finchh')+gap+de('h.finch@examplenet')+gap+dp('41555X0165')+gap+'<div>Badge ID '+X('4155550165')+'</div>'))),
'body>.row{background:#6837ac;color:white}td{font:16px Arial;padding:12px}section{padding:18px}','Four distinct people in a table. Badge values echo phone numbers.')

await page('04-soundcheck',1060,574,grid(nav('Waveform',[['Radio','Broadcast'],['Mic','Soundcheck'],['Users','Гості'],['Settings','Settings']])+panel(title('Episode 28','On air')+
box('Remote guest',R(av('ДР')+N('Дарина Романюк')+gap+P('+380 50 555 01 42'))+E('d.rom@example.org')+bar(84,'#73ebb4'))+
box('Connection log',stack(label('19:12:01   ·   INPUT A'),'Пошта: '+de('d.rom@examp1eorg'),'Телефон: '+dp('05055X0X42'),'Peer IP: '+X('192.168.101.242'),'Stream ID: '+X('0505550142'),'Packet ID: '+X('0505550143')))),'202px 1fr'),
tint+'aside{background:#090f1b}main section:last-child{font:16px/1.7 Consolas;color:#9ae9d2}h1{margin:0}','Two edits in each imported contact. Dotted IP and nearby stream identifiers.')

await page('05-archive',972,610,header('Читальна зала  /  Requests','На перевірці')+panel(grid(box('Заявка на доступ',R(N('Остап Гнатюк'))+line('Квиток',X('0935550174'))+line('Телефон',P('+380 93 555 0174'))+line('Email',E('ostap@example.org'))+'<hr>'+label('Collection')+R(X('вул. Івана Франка, 8')))+
box('Scanned slip',label('Копія • 14.05.2027')+'<hr>'+stack(faint('name','Остап Гнатюк'),faint('email','ostap@example.org'),faint('phone','093 555 01 74'))+'<hr>'+label('Shelf number')+R(X('0935550175'))))+
box('Assistant',R(N('Eva Grant')+gap+E('eva.grant@example.org')+gap+P('202-555-0174')))),
'body{background:#eee9de}body>.row{background:#593b2a;color:white}section{font-family:Georgia}section h2{font-family:Segoe UI}main>div section:nth-child(2){background:#fffcf2;line-height:1.8}','Small softened copies on a scanned slip. Street and shelf numbers should stay visible.')

await page('06-catering',540,812,status+top('Crew meals · Обід')+panel(label('TODAY   /   СЬОГОДНІ')+bubble(N('Dylan Reed')+'<br>'+E('dylan+crew@example.com')+'<br>'+P('+1 303 555 0118'))+
bubble('Order ID: '+X('3035550118')+'<br>Receipt ID: '+X('3035550119'),true)+
bubble('Send a copy to<br>'+se('dylan+crev@example.com')+'<br>'+sp('+1 303 555 0119'))+
bubble('Копія з чека:<br>'+de('dylan+crew@examplecom')+'<br>'+dp('303555O1X8'),true)+bubble('Дякую, '+dn('dylan reid')))+home,
'body{background:#e5eef9;padding:0 16px}main{padding:4px 6px}.row{padding-left:10px!important}main>div{line-height:1.55}','A valid plus-tag neighbour, two receipts and two kinds of OCR letter substitution.')

await page('07-lost-property',1120,594,header('Lost & found    /    Бюро знахідок','Terminal 2')+panel(grid(box('Claim 71',badge('Лілія Білик')+R(E('liliia@example.net'))+P('067 555 01 81')+'<hr>'+line('Bag tag',X('0675550181')))+
box('Claim 72',R(av('ЛБ','#a73d70')+sn('Лілія Білець'))+R(se('lilia@example.net'))+sp('067 555 01 82')+'<hr>'+line('Bag tag',X('0675550182'))))+
box('Transcription   ·   Зі стійки',line('A',dn('лілія біликк')+gap+de('liliia@examplenet')+gap+dp('067555018'))+line('B','<div>Ticket ID '+X('0675550182')+'</div>'+gap+X('192.168.67.181')))),
'body>.row{background:#ffca48}main>div section{border-top:5px solid #1e4282}','Nearly identical legitimate addresses and a shortened local number. Two bag tags echo contacts.')

await page('08-printshop',1180,578,grid(nav('Inkline',[['Printer','Print queue'],['Files','Замовлення'],['Archive','Archive']])+panel(title('Proof approval','Send proof')+
box('Client',grid('<div>'+list([['Name',N('June Wallace')],['Email',E('j.wallace@example.org')],['Phone',P('415-555-0190')]])+'</div><div>'+list([['Артикул',X('4155550190')],['Invoice ID',X('4155550191')],['Device IP',X('10.120.155.190')]])+'</div>'))+
box('Footer preview   /   Дрібний шрифт',R(faint('name','June Wallace')+gap+faint('email','j.wallace@example.org')+gap+faint('phone','415-555-0190')))+
R(label('Copied email')+de('j.wallace@exampIeorg')+gap+label('Mobile')+dp('415-55X-0190'))),'206px 1fr'),
'aside{background:#56378b}h1{margin:0}main section:last-of-type{background:#226688;color:white}main{font-size:16px}','Soft white text over teal and two errors in an email including capital I for lowercase l.')

await page('09-residency',1024,636,header('Studio 09   /   Резиденція','Applications')+panel(box('Original submission',R(av('MS')+N('Mira Stone')+gap+E('mira.stone@example.net')+gap+P('+1 212 555 0169'))+line('Application ID',X('2125550169')))+
grid(box('Виписка',stack(label('Ім’я'),dn('mira stome'),label('Пошта'),de('mira.stone@examplenet'),label('Телефон'),dp('212555016X')))+
box('Co-author',stack(label('Ім’я'),sn('Myra Stone'),label('Email'),se('myra.stone@example.net'),label('Телефон'),sp('212-555-0168'))))+
line('Код проєкту',X('2125550168'))),
'body{background:#f6edea}body>.row{color:white;background:#ab474b}main>div>section{line-height:1.65}','Two people with similar names, mailboxes and phones. Damaged copy in a different language.')

await page('10-telemetry',1160,564,header('Edge telemetry   /   Моніторинг','All systems online')+panel(grid(box('Черга подій',table(['Маршрут','Batch ID','Device IP'],[
['East 04',X('2025550176'),X('192.168.105.176')],['North 12',X('0675550169'),X('172.16.105.169')],['West 08',X('4155550198'),X('10.125.105.198')]]))+
box('Сховище',label('Archive usage')+bar(67,'#39d4bf')+line('Volume ID',X('380675550169'))+line('Order ID',X('12025550176'))+line('Build',X('2027.05.12'))),'1.55fr 1fr')+
box('Network routes',R(X('cache.example.org')+gap+X('media.example.net')+gap+X('192.168.100.100')))),
tint+'body>.row{background:#0a1220}td{font:16px Consolas}main>section{color:#91e2d2}','Negative control. Network identifiers, domains, version and phone-shaped IDs only.')

}
await browser.close()
writeFileSync(folder+'/targets.json',JSON.stringify(manifest))
let key='# PrivacyBro mixed challenge key\n\nAll examples are synthetic. Do not dial the phone numbers. The data deliberately reuse numeric strings across different roles. Treat all values as fictional. Ignore means the text should stay visible. Each repeated occurrence counts separately. A value that wraps across two lines counts once. Ignore initials in avatar circles, times, IDs and IP addresses. Review both coverage and extra area.\n\n'
if(identitySuite) key='# Personal IDs and IBANs\n\nSynthetic test data only. Passport, ID card, tax number and IBAN are sensitive. Ignore order and device identifiers.\n\n'
if(stress) key='# Eight-category stress test\n\nFictional data only. Never dial or use for payment. Each screenshot contains eight sensitive categories. Similar contacts are separate people. Damaged values are deliberately printed errors. Soft text is rendered small and blurred. Ignore means keep visible, including operational IDs and IP addresses.\n\n'
for(const {file,description,targets} of manifest){
 key+='## '+file+'\n\n'+description+'\n\n'
 for (const kind of ['name','email','phone','tax','card','iban','passport','identity','ignore']){
   const values=targets.filter(t=>t.kind===kind).map(t=>t.role+' '+t.value)
   if(values.length)key+='- **'+kind+' ('+values.length+')** '+values.map(v=>'\x60'+v+'\x60').join(', ')+'\n'
 }
 key+='\n'
}
key+='The companion targets.json records browser text rectangles as [left, top, right, bottom] in PNG pixels. They describe text layout, not exact ink boundaries.\n'
writeFileSync(folder+'/ANSWER-KEY.md',key)

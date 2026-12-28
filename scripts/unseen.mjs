// Local, reproducible OCR input fixtures. No account, live page or screenshot data.
import {chromium} from 'playwright-core'
import {createRequire} from 'node:module'
import {mkdirSync,writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const icons=createRequire(import.meta.url)('lucide')
const folder='PrivacyBro-Unseen'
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
await snap('01-en-vet',1140,640,`
${head('PawPrint','Fernhill Veterinary',icon('Search')+'Find a patient &nbsp; &nbsp; '+av('FH'))}
<main>${row('<h1>Appointments</h1>'+gap+icon('ChevronLeft')+'Thu, 8 July'+icon('ChevronRight')+'<span class="btn blue">+ Book visit</span>')}
<br>${grid(cardBox('Morning clinic',['Milo · Vaccination','Pepper · Dental review','Nori · Follow-up','Finn · Annual exam','Basil · Microchip'].map((v,i)=>row('0'+(8+Math.floor(i/3))+':'+['00','20','40'][i%3]+' &nbsp; '+v,'margin:8px 0;padding:16px;border-left:4px solid teal;background:'+(i===1?'#bbede5':'#f4f7f8'))).join(''))+
cardBox('Pepper &nbsp; / &nbsp; Domestic shorthair',chip('Checked in')+'<hr>'+grid(field('Owner',N('Jasmine Holt'))+field('Mobile',P('+1 415 555 0136'))+field('Email',E('j.holt+vet@example.org'))+field('Patient ID',X('4155550136')))+'<hr><b>Reception notes</b><p>For pickup call '+N('Elliot Frost')+' at '+P('(628) 555-0174')+'.</p>'),'370px 1fr')}</main>`,shell+'body>.row{background:#114a49;color:white}',1,'Patient calendar with identical digits for an ID and a mobile.')
await snap('02-uk-theatre',408,808,`${status}${top('Мої квитки')}<main><section>
<small>КАМЕРНА СЦЕНА &nbsp; / &nbsp; 14 ЛИПНЯ</small><h1>Після дощу</h1><p>П’ятниця · 19:00</p><hr>
${row('Партер'+gap+'Ряд 6'+gap+'Місце 12')}<hr>
<small>Власник квитка</small><h2>${N('Ярина Гончар')}</h2>
${P('+380 00 672 48 15')}<br>${E('yaryna.h@example.net')}<hr>
<div style="height:64px;background:repeating-linear-gradient(90deg,#222 0 2px,white 2px 5px,#222 5px 9px,white 9px 11px,#222 11px 12px,white 12px 17px)"></div><center>${X('6724815093')}</center></section>
<br>${row(icon('MapPin')+X('вул. Панаса Мирного, 8'))}<br><center class="btn">Передати квиток</center></main>${home}`,'body{background:linear-gradient(#442243,#180d28);color:white;font-size:17px}main{padding:12px 24px}section{background:#fff6e5;color:#2a1839;border-radius:18px;padding:26px}h1{font:36px Georgia;margin:15px 0}hr{border-top:2px dashed #ddcfc1}.btn{width:100%}',1.5,'Mobile theatre pass with barcode and venue address.')
const roster=[
['Fernanda Ruiz','f.ruiz','2125550103','1039846712'],
['Neil O’Shea','neil.oshea','6465550184','2947715890'],
['Bethany Ng','bethany.ng','7185550129','6012000053'],
['Darius Wells','dwells','9175550195','9175550195'],
['Joanna Reed','jo.reed','3475550182','5276104891']]
await snap('03-en-crew',1180,570,`${head('Clapperboard','TAKE 7 &nbsp; / &nbsp; Unit B',icon('Bell')+av('UT','#b56831'))}
<main>${row('<h1>Sunday call sheet</h1>'+gap+icon('Printer')+'Print &nbsp; <span class="btn">Share</span>')}
<p>Dock 14 &nbsp; · &nbsp; Sunrise 05:47 &nbsp; · &nbsp; First shot 07:30</p>
<table><tr>${['Call','Department','Crew member','Badge number','Mobile','Email address'].map(v=>'<th>'+v+'</th>').join('')}</tr>
${roster.map(([n,e,p,x],i)=>'<tr>'+['06:'+['00','10','20','30','45'][i],['Rigging','Hair','Lighting','Art','Sound'][i],N(n),X(x),P(p),E(e+'@example.com')].map(v=>'<td>'+v+'</td>').join('')+'</tr>').join('')}</table></main>`,'body{background:#161a21;color:#eee}body>.row,th{background:#272e39}main{padding:26px 36px}table{width:100%;border-collapse:collapse;margin-top:28px;text-align:left}td,th{padding:18px 12px;border-bottom:1px solid #363e49}th,p{color:#abb8cb}td:first-child{color:#fbd687}',1,'Dark roster with phone-shaped badge numbers.')
await snap('04-uk-payroll',1090,680,`${head('Landmark','Каса / Відомості',chip('Чернетка')+icon('Settings'))}
<main>${row('<h1>Гонорари перекладачів</h1>'+gap+'<span class="btn blue">Підписати</span>')}<br>
${[['Аліна Вернигора','7334219081','8201'],['Орест Дячук','0217896534','8202'],['Злата Ярош','3957408126','8203']].map(([n,t,k],i)=>'<section>'+row(av(n[0],'#8060b3')+'<div>Отримувач<h2>'+N(n)+'</h2></div>'+gap+'<h2>'+[4800,7200,3800][i]+',00 ₴</h2>')+grid('<div>РНОКПП<br>'+T(t)+'</div><div>IBAN<br>'+wrap(B,ua(k),16)+'</div><div>Номер договору<br>'+X(t)+'</div>','1fr 1fr 1fr')+'</section>').join('')}</main>`,shell+'section{margin-bottom:10px;padding:12px 24px}section h2{margin:0}section>.row{margin-bottom:8px}body>.row{background:#e5def9}[data-kind]{font-weight:600}',1,'Stacked payouts with wrapped IBANs and identical tax and contract numbers.')
await snap('05-en-wallet',412,790,`${status}${top('Virtual card')}<main><article>${row(icon('Orbit',30)+'Orbit'+gap+'DEBIT')}<br><br><h2>${C('5555 5555 5555 4444')}</h2><br>${row(N('PHOEBE HART')+gap+'11/30')}</article>
<br>${row(icon('Copy')+'Copy number'+gap+icon('Snowflake')+'Freeze')}<hr>
<h2>Connected account</h2>${wide('IBAN',B('DE89 3704 0044 0532 0130 00'))}${wide('Alerts',E('phart@example.com'))}<hr>
<h2>Last payment</h2>${wide('Stationery','− €37.50')}${wide('Receipt ID',X('5555555555554444'))}</main>${home}`,'body{background:#101828;color:#fafafa}main{padding:18px 22px}article{background:linear-gradient(125deg,#b8f6df,#5dc4ed);color:#092331;padding:24px;border-radius:21px}article h2{font:23px Consolas}hr{opacity:.2;margin:26px 0}',1.5,'Virtual card and a receipt with matching digits.')
await snap('06-uk-library',1020,610,`${head('BookOpen','Читальня',icon('Search')+'Пошук у каталозі'+gap+icon('Menu'))}
<main>${grid('<div>'+items([['Book','Мої книги','3'],['History','Історія'],['Star','Обране'],['User','Мій профіль'],['Settings','Налаштування']],3)+'</div>', '1fr').replace('display:grid','display:block').replace('display:block','float:left;width:225px')}
<article><small>Мій профіль / Контактні дані</small><h1>${N('Журавель Соломія Романівна')}</h1>
${line('Читацький квиток',X('0957178064'))}${line('Телефон',P('095 717 80 64'))}${line('Електронна адреса',E('sol.zhuravel@example.org'))}
<hr><h2>Пункт повернення</h2>${line('Філія № 4',X('вул. Григорія Сковороди, 19'))}
${line('Відповідальна особа',N('Людмила Зінчук'))}<br><span class="btn">Редагувати профіль</span></article></main>`,shell+'article{background:#fffef8;margin-left:255px;padding:30px}h1{font:30px Georgia;margin:18px 0}body>.row{background:#514136;color:white}',1,'Reader profile and named street.')
await snap('07-en-handover',850,566,`${head('Radio','Night shift',chip('Live')+icon('Ellipsis'))}
<main><small>INCIDENT 218 &nbsp; / &nbsp; 22:06 UTC</small><h1>Failover complete</h1><br>
${row(av('MO')+'<strong>'+N('Malik Owens')+'</strong> · 22:09')}
<p>Reconnected to ${X('198.51.100.47')} at ${X('2027-06-03 22:08:12')}. Alerts are green.</p>
<p>Please send the signed checklist to ${wrap(E,'field.ops+overnight@example.org',20)} and call ${N('Nadia Sato')} on ${P('+44 7700 900327')}.</p>
<pre>run_id=${X('7700900327')}    retries=2    status=OK</pre>
<hr>${row(icon('Paperclip')+'Add a reply…'+gap+icon('Send'))}</main>`,'body{background:#20212b;color:#ebeef6;font-size:18px}body>.row,pre{background:#14151e}main{padding:28px 42px}p,pre{margin:18px 0}small{color:#acaacc}pre{padding:15px}[data-kind=email]{color:#88d2ff}',1,'Incident handover with a broken email and IP address.')
await snap('08-uk-invoice',980,682,`${head('FileText','Рахунок_липень.pdf',icon('Minus')+'100 %'+icon('Plus')+icon('Download'))}
<main><h1>Рахунок № 307</h1><p>від 2 липня 2027 року</p><hr>
${grid('<div>Виконавець<br><b>ФОП '+N('Гнатюк Емілія Олегівна')+'</b><br>ІПН '+T('3075246190')+'</div><div>Замовник<br><b>ТОВ «Скляний дім»</b><br>Контакт '+N('Вадим Рябко')+'</div>')}
<hr>${line('Ілюстрації до каталогу','8 400,00 грн')}${line('До сплати','8 400,00 грн')}<hr>
<p>IBAN &nbsp; ${B(ua('8050137').match(/.{1,4}/g).join(' '))}</p>
<p>Картка &nbsp; ${C('4000 0566 5566 5556')}</p><hr>
${row(E('studio.h@example.net')+gap+P('+380 (00) 572-69-12'))}</main>`,'body{background:#56595e;font:18px/1.55 Georgia}body>.row{background:#313337;color:white;font:15px Segoe UI}main{margin:16px auto;background:white;width:780px;padding:34px 48px;box-shadow:0 4px 16px #222}',1,'PDF viewer with serif type and grouped banking fields.')
await snap('09-en-stock',940,478,`${head('Package','Inventory  /  Cycle count',icon('RefreshCw')+'Updated just now')}<main>${grid([['Warehouse','North Point'],['Product name','Rose Gold'],['Serial number','378282246310005'],['Batch code','6505550161'],['Order number','4111111111111111'],['Scanner IP','192.0.2.114']].map(([l,v])=>cardBox(l,X(v))).join(''),'1fr 1fr 1fr')}<br>${row(chip('Verified')+'No discrepancies'+gap+'<span class="btn blue">Finish count</span>')}</main>`,shell+'section{font:21px Consolas}h2{font:15px Segoe UI;color:#566674}body>.row{background:#203454;color:white}',1,'Inventory control with product and place names.')
await snap('10-uk-tram',390,724,`${status}${top('Маршрут № 7')}<main><h1>Трамвай до центру</h1><br>${['Площа Ринок','вул. Івана Мазепи','вул. Олени Теліги','вул. Максима Рильського','Центральний вокзал'].map((v,i)=>row(icon('CircleDot')+X(v)+gap+'12:'+(13+i*4),'padding:18px 0;border-bottom:1px solid #d5d9d3')).join('')}<br>${line('Код маршруту',X('0672198054'))}${line('Термінал',X('10.120.35.229'))}<br><center class="btn">Зберегти маршрут</center></main>${home}`,'body{background:#f4f7ee;font-size:16px}main{padding:20px}svg{color:#306745}.btn{background:#255938;color:white;width:100%}',1.5,'Transit control with streets named after people.')
await browser.close()
writeFileSync(folder+'/targets.json',JSON.stringify(manifest))
let key='# PrivacyBro unseen test key\n\nAll examples are synthetic. Do not dial the phone numbers. The data deliberately reuse numeric strings across different roles. Treat all values as fictional. Ignore means the text should stay visible. Each repeated occurrence counts separately. A value that wraps across two lines counts once. Ignore initials in avatar circles, times, IDs and IP addresses. Review both coverage and extra area.\n\n'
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

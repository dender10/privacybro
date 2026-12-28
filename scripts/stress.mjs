// P033. Reuse the Edge pixel-key renderer, with new layouts and fictional records.
export async function render({page,mark,acct,icon,gap,row,table,bar,chip}) {
const people=[
 ['Rhea Calder','rhea.calder','Flight crew • Добові','itinerary','#164e67'],
 ['Зоряна Климчук','z.klim','Документи • Claims','claims','#623a81'],
 ['Theo Armitage','t.armitage','Fellowships • Гранти','fellows','#13624f'],
 ['Леся Горова','lesia.h','Підписання • Contract','signature','#794637'],
 ['Elliot Byrne','el.byrne','Acquisitions • Музей','museum','#253773'],
 ['Тимур Левицький','tym.lew','Мережа • Field audit','console','#256867'],
 ['Cleo Hargrove','c.hargrove','Supplier review • Кошторис','vendor','#893a63'],
 ['Ярина Савчук','ya.sav','Розрахунок • Tour','tour','#465446'],
 ['Emil Navarro','e.navarro','Embassy • Реєстр','embassy','#453c96'],
 ['Надія Верес','nadia.v','Верифікація • Portal','portal','#155470']
]
const kinds=['name','email','phone','passport','identity','tax','card','iban']
const english=['Full name','Email','Mobile','Passport No.','ID card','Tax ID','Card number','IBAN']
const ukrainian=['ПІБ','Електронна пошта','Телефон','Паспорт','ID-картка','РНОКПП','Номер картки','IBAN']
const join=(...s)=>s.join('')
const box=(title,s)=>'<section><h3>'+title+'</h3>'+s+'</section>'
const flex=(s,cols='1fr 1fr')=>'<div class="grid" style="grid-template-columns:'+cols+'">'+s+'</div>'
const muted=s=>'<div class="hint">'+s+'</div>'
const X=mark('ignore','control')
const aside=(title,s)=>'<aside><h3>'+title+'</h3>'+s+'</aside>'
for (const [i,[name,local,title,slug,color]] of people.entries()) {
 const uk=i%2===1
 const labels=uk?ukrainian:english
 const digits='20255501'+(30+i), ua='06755501'+(50+i)
 const phone=uk?'+380 67 555 01 '+(50+i):'+1 (202) 555-01'+(30+i)
 const tax='8214900'+(135+i), id='04067'+(1420+i)
 const bank=acct('0000000348157296'+(187654320+i))
 const pan=['4111 1111 1111 1111','5555 5555 5555 4444','3782 822463 10005','6011 1111 1111 1117','4242 4242 4242 4242'][i%5]
 const pass=['FP','МС','BB','НА','KT','ЕС','KM','ВО','XE','КС'][i]+(uk?' ':'')+(870215+i)
 const email=local+'+desk@example.org'
 const vals=[name,email,phone,pass,id,tax,pan,bank]
 if(i===2||i===8) vals[7]=bank.replaceAll(' ','')
 if(i===4||i===9) vals[6]=pan.replaceAll(' ','')
 if(i===3||i===7) vals[4]=id.match(/.../g).join(' ')
 const val=(n,role='original',text=vals[n])=>mark(kinds[n],role)(text)
 const hidden=(n,s)=>val(n,'damaged',s)
 const soft=n=>'<span class="soft">'+val(n,'soft')+'</span>'
 const wrap=(n,k)=>val(n,'original',vals[n].slice(0,k)+'<br>'+vals[n].slice(k))
 const datum=(l,s)=>'<div class="datum"><span class="caption">'+l+'</span><div>'+s+'</div></div>'
 const fields=(...nums)=>nums.map(n=>datum(labels[n],val(n))).join('')
 const line=(l,v)=>row('<span class="caption">'+l+'</span>'+gap+v,'padding:10px 0')
 const controls=()=>line('Device ID',X(id))+line('Номер замовлення',X(tax))+line('Session ID',X(uk?ua:digits))
 const misc=()=>line('Gateway',X('192.168.24.'+(110+i)))+line('Order ID',X(pan.replaceAll(' ','')))
 const contact=()=>fields(0,1,2)
 const docs=()=>fields(3,4,5)
 const funding=()=>fields(6,7)
 const damaged=()=>hidden(1,local+'+desk@exampleorg')+'<br>'+hidden(2,(uk?ua:digits).slice(0,5)+'X'+(uk?ua:digits).slice(6))
 const near=()=>val(1,'similar',local+'+dusk@example.org')+'<br>'+val(2,'similar',phone.slice(0,-1)+((i+1)%10))
 const top=row(icon('Layers',22)+'<strong>'+title+'</strong>'+gap+'<span>12 Jun 2027</span>'+icon('Search')+icon('Bell')+icon('Menu'),'height:62px;background:'+color+';color:white;padding:0 25px')
 const css='body{--ink:'+color+';background:#edf0f4;font-size:16px}main{padding:22px 26px}.grid{display:grid;gap:16px;align-items:start}section{border-radius:12px;padding:19px 22px;margin:0 0 15px}h3{font-size:18px;margin-bottom:14px}aside{background:var(--ink);color:white;padding:22px;border-radius:10px}.datum{margin:9px 0 14px}.caption,.hint{font-size:.87em;opacity:.79}.hint{margin:12px 0}.datum>div{font-weight:500;margin-top:3px}.soft{display:inline-block;font-size:13px;filter:blur(.58px);opacity:.75}.row{gap:10px}table{table-layout:fixed}th,td{padding:10px 7px}strong{font-size:19px}hr{margin:14px 0}'
 async function shot(w,h,body,style,desc){
  await page(String(i+1).padStart(2,'0')+'-'+slug,w,h,top+'<main>'+body+'</main>',css+style,desc)
 }
 switch(i) {
 case 0:
  await shot(1370,641,flex(
   box('Crew member',contact()+line('Boarding ID',X(digits)))+box('Travel documents',docs())+
   '<div>'+aside('Expense wallet',fields(6)+datum('IBAN',wrap(7,19)))+box('Synced from manifest',damaged()+controls())+'</div>',
   '1fr 1fr 1.1fr')+box('Shared with • Резерв',row(near()+gap+soft(0)+gap+X('ops.example.org'))),
   'aside{margin-bottom:14px}main>section{margin-top:0}','Three columns, two-line IBAN, typo copies and a similar mailbox.')
  break
 case 1:
  await shot(535,1040,box('Вкладення • 03',contact())+aside('Зі скану',damaged())+box('Документи',docs())+box('Payout',fields(6)+datum('IBAN',wrap(7,20)))+controls(),
   'body{background:#151125;color:#faf7ff}section{background:#272238;border-color:#44395d;margin:12px 0}main{padding:6px 20px}.datum{margin:5px 0}aside{line-height:1.65}main>.row{padding:6px 4px!important}',
   'Dark phone claim with a scanned message, Cyrillic document series and a wrapped payout.')
  break
 case 2:
  await shot(1480,626,box('Spring 2027   /   Затверджено',table(['Fellow','Email','Mobile','Tax ID','Order ID'],[
   [val(0),val(1),val(2),val(5),X(tax)],
   [val(0,'similar','Thea Armitage'),val(1,'similar','t.armitage+day@example.org'),val(2,'similar','202-555-0139'),val(5,'similar','8214900138'),X('8214900138')]]))+
   flex(box('Identity check',fields(3,4))+box('Bank transfer',funding())+box('Копія з PDF',soft(1)+'<br>'+soft(2)+'<hr>'+hidden(0,'theo armitag')),'1fr 1.3fr 1fr')+
   row(chip('Approved')+gap+'Batch ID '+X(digits)+gap+'Device ID '+X(id)),
   'table{font-size:14px}td,th{border:1px solid #ccd6d2;padding:15px}th{background:#d8f0e5}main>.row{padding:12px}',
   'Similar adjacent rows share digits with controls. Small print, compact IBAN and a short name variant.')
  break
 case 3:
  await shot(1120,775,flex('<article>'+muted('ДОДАТОК 4   /   Договір про послуги')+'<h1>Реквізити сторін</h1><hr>'+fields(0,3,4,5)+funding()+muted('Номер договору '+X(tax))+'</article>'+
   '<div>'+box('Delivery',fields(1,2)+line('Device ID',X(id)))+aside('Виправлення',damaged())+box('Alternate address',near()+misc())+'</div>','1.4fr 1fr'),
   'article{padding:20px 38px;background:#fffdf6;box-shadow:0 6px 18px #3c261a16;font:18px Georgia;line-height:1.5}article .datum{border-bottom:1px dotted #cbbeb2}aside{margin-bottom:16px;line-height:1.8}body{background:#e7e1de}',
   'Serif contract next to an unrelated correction panel, grouped identity number and a card-like order.')
  break
 case 4:
  await shot(1280,695,flex('<div>'+box('Loan record  /  Видача',line('Name',val(0))+line('Email',val(1))+line('Mobile',val(2))+line('Passport',val(3))+line('ID card',val(4))+line('Tax number',val(5)))+
   aside('Escrow',line('IBAN',val(7))+line('Card',val(6)))+'</div>'+
   '<div>'+box('Catalogue',controls()+misc())+box('OCR attachment',soft(0)+'<br>'+soft(1)+'<br>'+soft(2)+'<hr>'+damaged())+'</div>','1.35fr 1fr'),
   '.row{gap:14px}.datum{margin-bottom:8px}body{background:#e4e8ef}main .row{border-bottom:1px solid #aaa4}section:last-child{line-height:1.65}',
   'Right-aligned museum record, small OCR copies and matching numeric identifiers.')
  break
 case 5:
  await shot(1260,672,box('~/audit   ·   Вхідні дані',[
    ['ПІБ',val(0),'Session ID',X(ua)],['Паспорт',val(3),'Device ID',X(id)],['ID-картка',val(4),'Gateway',X('172.16.106.205')],
    ['ІПН',val(5),'Order ID',X(tax)],['Телефон',val(2),'Код маршруту',X('0675550156')],['Email',val(1),'Trace ID',X(digits)]]
    .map(([k,v,l,c])=>flex(line(k,v)+line(l,c),'1.2fr 1fr')).join(''))+
    flex(aside('Payment response',funding())+box('Збережена копія',damaged()+'<br>'+hidden(0,'тимур левицкий'))),
    'body{font:16px/1.45 Consolas;background:#0d1820;color:#bceedc}section{background:#142530;border-color:#325059}h3{color:#f2fbfc}section>.grid{gap:80px;border-bottom:1px solid #263f46}.caption{color:#90b6cc}aside{padding:14px 22px}',
    'Dark terminal with opposing numeric roles, IP address and a missing soft sign.')
  break
 case 6:
  await shot(1390,620,flex(box('Vendor details',contact()+controls())+box('Review queue',docs()+line('Receipt ID',X(tax))+line('Device ID',X(id)))+aside('Card on file',fields(6)+datum('IBAN',wrap(7,15))+muted('Secondary contact')+near()),'1fr 1fr 1fr')+
    box('Previous note',row(hidden(0,'cleo hargroove')+gap+damaged()+gap+soft(7))),
   'main>.grid{gap:12px}main>.grid section,main aside{min-height:365px}aside{line-height:1.65}main>section{border-left:6px solid #893a63}',
    'Dense procurement cards, a broken account line and a blurred repeat of the entire IBAN.')
  break
 case 7:
  await shot(680,984,aside('Гонорар • UA',line('ПІБ',val(0))+line('IBAN',val(7)))+
    box('Crew',fields(1,2)+line('Паспорт',val(3))+line('ID-картка',val(4))+line('РНОКПП',val(5))+line('Номер картки',val(6)))+
    flex(box('Imported',damaged()+'<br>'+hidden(0,'ярина савчюk'))+box('Дублер',near()))+box('Ідентифікатори',controls()),
    'body{background:#f2ede0}aside{margin-bottom:16px}main>section .row{border-bottom:1px dashed #bbb}main>.grid{font-size:15px;line-height:1.8}main>.grid section{padding:16px}',
    'Narrow touring invoice, mixed-script name damage and similar valid contact.')
  break
 case 8:
  await shot(1380,660,box('Appointment queue',table(['Applicant','Passport','ID card','Tax ID','Device ID','Order ID'],[
   [val(0),val(3),val(4),val(5),X(id),X(tax)],
   [val(0,'similar','Emilia Navarro'),val(3,'similar','XE870299'),val(4,'similar','040671429'),val(5,'similar','8214900144'),X('040671429'),X('8214900144')]]))+
    flex(box('Повідомлення',fields(1,2)+damaged())+box('Disbursement',funding()+line('Gateway',X('192.168.101.174')))+aside('Копія',soft(3)+'<hr>'+soft(5)+'<hr>'+soft(6)),'1fr 1.15fr .8fr'),
    'td,th{border:1px solid #a8acbe;padding:15px 9px}th{background:#e6e8fe}table{font-size:15px}main>.grid{margin-top:24px}',
    'Two applicants share a surname. The grid includes competing numeric columns and softened unlabelled repeats.')
  break
 case 9:
  await shot(1290,748,flex('<div>'+aside('Applicant',fields(0,1,2))+box('Копія з листа',damaged()+'<hr>'+soft(0))+'</div>'+
   '<div>'+box('Перевірка особи',docs())+box('Audit trail',controls())+'</div>'+
   '<div>'+box('Виплата',fields(6)+datum('IBAN',wrap(7,20)))+box('Backup',near()+misc())+'</div>','1fr 1fr 1.1fr')+
   row(chip('Pending')+gap+'Tax ID '+soft(5)+gap+'Passport '+soft(3)+gap+'ID card '+soft(4)),
   'body{background:#111b2a;color:#fff}section{background:#223045;border-color:#3d5166}aside{margin-bottom:14px}main>.row{padding:18px;background:#123e54}.caption{color:#c6deea}main{line-height:1.55}',
   'Dark three-pane portal, compressed card, damaged contacts and tiny document repeats.')
  break
 }
}
}

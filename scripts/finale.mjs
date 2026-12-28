// P035. Fabricated records, mixed languages and imperfect copies.
export async function render({page,mark,acct,icon,gap,row,table,chip}) {
 const cases=[
 ['radio','Mira Bellamy','m.bellamy','Dispatch • Ефір','Radio',1160,'#115153','Audio waveform, transcription, time codes and production sidebar.'],
 ['receipt','Ростислав Денисюк','r.denys','Каса • Refund','Receipt',460,'#4c4033','Thermal receipt on mobile, speckled paper, split IBAN and tiny reprint.'],
 ['merge','Nolan Whitby','n.whitby','Resolve changes • Злиття','GitMerge',1210,'#4546a3','Side-by-side record diff with similar contacts and moved fields.'],
 ['yard','Софія Руденко','s.ruden','Ворота • Cargo','Truck',1260,'#935019','Gate pass, striped barcodes, document stubs and close vehicle numbers.'],
 ['proof','Iris Corbett','iris.c','Proof 07 • Коректура','BookOpen',1080,'#822451','Serif letter, annotation rail and superscript references.'],
 ['vault','Данило Ткачук','d.tkach','Сховище • Inspector','Terminal',1140,'#176453','Dark nested event tree and JSON punctuation with mixed-script keys.'],
 ['shift','Ronan Pike','r.pike','Call sheet • Зміни','Calendar',1270,'#205791','Overlapping schedule times, adjacent day columns and narrow payout drawer.'],
 ['reel','Марія Зеленко','m.zel','Монтаж • Captions','Film',1140,'#773785','Video subtitles, dark timeline, compact metadata and translucent text.'],
 ['fax','Simone Adler','s.adler','Inbound • Факс','Printer',936,'#354654','Skewed monochrome fax with scan lines, split labels and carbon copy.'],
 ['steps','Орест Дорош','o.dor','Заява • History','History',540,'#136759','Mobile event trail, folded account, quoted notification and tiny repeats.']
 ]
 const kind=['name','email','phone','passport','identity','tax','card','iban']
 const en=['Full name','Email','Phone','Passport','ID card','Tax ID','Card number','IBAN']
 const ua=['ПІБ','Пошта','Телефон','Паспорт','ID-картка','РНОКПП','Номер картки','IBAN']
 const grid=(cols,...parts)=>'<div class="grid" style="grid-template-columns:'+cols+'">'+parts.map(x=>'<div>'+x+'</div>').join('')+'</div>'
 const block=(title,html,cls='')=>'<article class="'+cls+'"><h3>'+title+'</h3>'+html+'</article>'
 const sub=s=>'<div class="sub">'+s+'</div>'
 const serial='<div class="barcode"></div>'
 const waves=Array.from({length:126},(_,j)=>'<i style="height:'+Math.round(10+55*Math.abs(Math.sin(j*.37)*Math.cos(j*.117)))+'px"></i>').join('')
 const waveform='<div class="waves">'+waves+'</div>'
 const X=mark('ignore','control')
 for(const [i,[slug,name,user,title,symbol,w,color,desc]] of cases.entries()){
  const uk=i%2, labels=uk?ua:en
  const tax='30960107'+(20+i),id='0018572'+(60+i)
  const num=(uk?'05055501':'41555501')+(60+i)
  const phone=uk?'+380 (50) 555-01-'+(60+i):'+1 415 555 01'+(60+i)
  const email=user+'+ops@example.net'
  const pass=['JL','МТ','ZR','СТ','PL','ЕК','VX','ВМ','TN','АА'][i]+(uk?' ':'')+(308210+i)
  const card=['4000 0566 5566 5556','5555 5555 5555 4444','3782 822463 10005','6011 1111 1111 1117','4242 4242 4242 4242'][i%5]
  const bank=acct('0000000971346280'+(603185170+i))
  const data=[name,email,phone,pass,id,tax,card,bank]
  if([0,4,7].includes(i))data[4]=id.match(/.../g).join(' ')
  if([2,5,8].includes(i))data[7]=bank.replaceAll(' ','')
  if([3,5,9].includes(i))data[6]=card.replaceAll(' ','')
  const v=(n,s=data[n],role='original')=>mark(kind[n],role)(s)
  const wrap=(n,k)=>v(n,data[n].slice(0,k)+'<br>'+data[n].slice(k))
  const soft=n=>'<span class="soft">'+v(n,data[n],'soft')+'</span>'
  const sm=n=>v(n,n===1?email.replace('+ops','+opt'):phone.slice(0,-1)+(i+3)%10,'similar')
  const err=n=>v(n,n===1?email.replace(i%3===0?'example':'ops',i%3===0?'exampIe':'0ps'):
     n===2?num.replace('01','O1'):name.replace(/[аеоіaeoi]/i,c=>({'а':'a','е':'e','о':'o','і':'i',a:'а',e:'е',o:'о',i:'і'})[c.toLowerCase()]||'І'),'damaged')
  const pair=(k,x)=>'<div class="pair"><label>'+k+'</label><div>'+x+'</div></div>'
  const f=(...ns)=>ns.map(n=>pair(labels[n],v(n))).join('')
  const stack=(...ns)=>ns.map(n=>sub(labels[n])+v(n)).join('')
  const log=(tag,x)=>'<p><b>'+tag+'</b>　'+x+'</p>'
  const controls=()=>pair('Device ID',X(id))+pair('Order ID',X(tax))+pair('Gateway',X('10.42.109.'+(120+i)))
  const copies=()=>err(1)+'<br>'+err(2)
  const rail=(t,x)=>block(t,x,'rail')
  let html='',style=''
  switch(i){
   case 0:
    html=grid('1.55fr 1fr','<div>'+block('Studio B　 /　 Live transcript',waveform+sub('00:00　　　　　00:15　　　　　00:30　　　　　00:45')+
      log('00:06','Guest　'+v(0))+log('00:13','Send to '+v(1))+log('00:19','Call back　'+v(2))+
      log('00:26','Підтвердження　'+err(1))+log('00:38',err(0)+'　/　'+err(2)), 'dark')+
      block('Витрати',f(6,7)+pair('Track ID',X(num)))+'</div>',
      rail('Release form',f(3,4,5)+'<hr>'+controls()+sub('Monitor return')+soft(1)+'<br>'+soft(2)))
    style='.dark p{border-bottom:1px solid #395459;padding:8px 0}.dark b{color:#62d7be}'
    break
   case 1:
    html=block('ПОВЕРНЕННЯ　 № 081',sub('Термінал 06　 •　 17.04.2027')+serial+pair('Чек №',X(num))+
      f(0,3,4,5)+'<hr>'+stack(1,2)+'<hr>'+f(6)+pair('IBAN',wrap(7,19))+'<hr>'+controls()+sub('ДРУГИЙ ПРИМІРНИК')+soft(3)+'<br>'+copies()+'<br>'+soft(6))
    style='body{background:#cac6bc;font:16px/1.45 Consolas}article{background:repeating-linear-gradient(#fffdf5 0 3px,#f9f6ed 3px 4px);box-shadow:0 6px 16px #51463328;filter:blur(.26px)}hr{border-top:2px dashed #a59f91}h3,.sub{text-align:center}'
    break
   case 2:
    html=grid('1fr 1fr',block('−　Imported　 /　 v.12',f(0,1,2,3)+pair('Session ID',X(num))+pair('Device ID',X(id)),'old'),
      block('+　Підтверджено　 /　 v.13',pair('Пошта',sm(1))+pair('Телефон',sm(2))+f(4,5)+pair('Order ID',X(tax))+pair('Receipt ID',X(card.replaceAll(' ',''))),'new'))+
      block('Settlement　 →　 Apply both',table(['Card number','IBAN','Резервна копія'],[[v(6),v(7),copies()]]))+
      row(icon('Clock')+'Previous import　'+soft(0)+gap+soft(4)+gap+chip('2 conflicts'))
    style='.old{background:#fff1f1}.new{background:#ebfff4}.pair{border-bottom:1px solid #26367722;padding:10px 0}td{font:15px Consolas}'
    break
   case 3:
    html=grid('1fr 1.2fr .9fr',block('07　 /　 ДОПУСК',serial+stack(0,3,4,5)+sub('Номер перепустки')+X(id),'ticket'),
      block('Dock C　 /　 Водій',stack(1,2)+sub('Черговий')+sm(1)+'<br>'+sm(2)+'<hr>'+pair('Truck ID',X(num))+pair('Order ID',X(tax)),'ticket'),
      block('STUB　 3 / 3',serial+sub('З архіву')+copies()+'<br>'+soft(0)+'<hr>'+soft(3)+'<br>'+soft(4),'ticket'))+
      block('Розрахунок',grid('1fr 1.6fr 1fr',stack(6),stack(7),sub('Device ID')+X(id)),'dark')
    style='.ticket{border:2px dashed #b8a785;background:#fff9e7}body{background:#e6dfcd}h3{letter-spacing:2px}'
    break
   case 4:
    html=grid('1.9fr 1fr',block('Schedule B　 /　 Розділ 4',sub('Contributor agreement　•　Page 3 of 5')+
      '<p>I, '+v(0)+', authorise payment for the proofs.</p><p>Passport '+v(3)+'　 ·　 ID card '+v(4)+'</p><p>Tax ID '+v(5)+'<sup> 1</sup></p><p>Send a copy to '+v(1)+'<br>or call '+v(2)+'.</p><hr>'+
      pair('Card number',v(6))+pair('IBAN',v(7))+'<hr>'+soft(0)+'　 /　 '+soft(2),'paper'),
      '<div>'+rail('¹　Редактор',err(0)+'<br>'+copies())+block('Cross references',controls()+pair('Page ID',X(num)))+rail('Alternate',sm(1)+'<br>'+sm(2))+'</div>')
    style='.paper{font:19px/1.76 Georgia;padding:38px}.paper p{margin:18px 0}.paper h3{font-size:25px}.rail{background:#fff3bb}'
    break
   case 5:{
    const tree=(title,keys)=>'<b>⌄ '+title+'　{</b>'+keys.map(([k,x])=>'<p>　 “'+k+'” : <em>“'+x+'”</em>,</p>').join('')+'}'
    html=grid('1.38fr 1fr',block('event.log　 /　 27',tree('profile',labels.slice(0,6).map((k,j)=>[k,v(j)]))+'<hr>'+tree('payment',[['card_number',v(6)],['iban',v(7)]]),'dark'),
     block('▾　context',tree('source',[['Device ID',X(id)],['Order ID',X(tax)],['IPv4',X('172.18.100.125')],['Trace ID',X(num)]])+'<hr>'+tree('cache',[['name',err(0)],['email',err(1)],['tel',err(2)]])+sub('stdout')+soft(1)+'<br>'+soft(5),'dark'))
    style='body{background:#111921;font:16px/1.35 Consolas}.dark{color:#9ac6ee}.dark em{color:#9deac4;font-style:normal}.dark b{color:#ffcc88}'
    break}
   case 6:{
    const event=(t,x)=>'<div class="event">'+sub(t)+x+'</div>'
    html=grid('60px 1fr 1fr 1fr 1.24fr','<div class="hours">08:00<br>09:00<br>10:00<br>11:00<br>12:00<br>13:00</div>',
      '<div><b>MON　 12</b>'+event('08:30 · Ward A',v(0)+'<br>'+v(2))+event('11:00 · Handoff',wrap(1,12))+'</div>',
      '<div><b>ВТ　 13</b>'+event('09:00 · Підміна',sm(1)+'<br>'+sm(2))+event('10:45 · З архіву',copies()+'<br>'+soft(0))+'</div>',
      '<div><b>WED　 14</b>'+event('08:00 · Equipment',sub('Device ID')+X(id)+sub('Order ID')+X(tax))+event('12:15 · Pager ID',X(num))+'</div>',
      block('Payroll　 /　 Зміна',stack(3,4,5,6)+sub('IBAN')+wrap(7,19)+'<hr>'+soft(2)))
    style='main{background:repeating-linear-gradient(#f8fafc 0 79px,#dfe6ee 79px 80px)}.hours{line-height:80px;color:#606b74}.event{margin:31px 0;padding:12px;border-left:4px solid #207fa2;background:#d7effc;font-size:14px;min-height:126px}.event+.event{margin-top:64px;background:#ede7ff;border-color:#9962e1}article{box-shadow:0 4px 20px #1626451f}'
    break}
   case 7:
    html=grid('1.65fr 1fr','<div><div class="frame">'+sub('CAM 03　 ●　 00:04:17')+'<div class="caption">'+v(0)+'　 |　 '+v(2)+'<br>'+v(1)+'</div></div>'+
      block('A1　 /　 Audio',waveform+sub('00:04:18　 →　 00:04:22')+err(0)+'　 '+err(1)+'　 '+err(2),'dark')+'</div>',
      block('Інспектор',f(3,4,5,6)+stack(7)+'<hr>'+controls()+sub('Підпис')+soft(0)+'<br>'+soft(1),'dark'))
    style='body{background:#14141e}.frame{padding:16px;background:linear-gradient(144deg,#473574,#b97c93 49%,#554f90 50%,#173b5a);color:white;height:300px}.caption{margin:136px auto 0;text-align:center;width:84%;background:#10101bb8;padding:12px;font-size:19px}.dark{background:#292737}'
    break
   case 8:
    html=block('REMITTANCE　 /　 ПЕРЕКАЗ',row('FAX　 002 / 002'+gap+'18 APR　 08:35')+'<hr>'+grid('1fr 1fr',stack(0,1,2),stack(3,4,5))+'<hr>'+
      pair('Card number',v(6))+pair('IBAN',v(7))+'<hr>'+grid('1fr 1fr',controls(),sub('CARBON　 /　 Копія')+copies()+'<br>'+soft(3)+'<br>'+soft(5))+serial,'fax')
    style='body{font:17px/1.5 "Courier New";background:#bfc5cb}.fax{transform:rotate(-1.15deg);margin:20px;background:repeating-linear-gradient(#fff 0 3px,#ececec 3px 4px);filter:blur(.32px);padding:30px}.fax label{font-weight:bold}'
    break
   case 9:
    html=rail('08:41　 •　 Авторизація',f(0,1,2))+rail('08:48　 •　 Перевірка',f(3,4,5)+sub('Попередня версія')+err(0)+'　 '+soft(3))+
     rail('09:07　 •　 Refund',f(6)+pair('IBAN',wrap(7,14)))+
     rail('09:19　 •　 Push preview',copies()+'<br>'+soft(1)+'<br>'+soft(2))+
     rail('09:21　 •　 Diagnostics',controls()+pair('Notification ID',X(num)))
    style='main{margin-left:22px;border-left:2px solid #6e9a88}article{position:relative}article:before{content:"";position:absolute;left:-33px;background:#208460;width:13px;height:13px;border-radius:50%}.rail{background:#fff;border-left:0}body{font-size:15px}'
  }
  const top=row(icon(symbol,22)+'<strong>'+title+'</strong>'+gap+icon('Search')+icon('Ellipsis'),'background:'+color+';color:white;padding:17px 22px')
  const css='body{font-size:16px;--accent:'+color+'}main{padding:22px 24px}.grid{display:grid;gap:16px;align-items:start}article{background:white;padding:22px;margin-bottom:16px;border-radius:6px}h3{font-size:18px;margin-bottom:16px}.sub,label{font-size:.85em;opacity:.78}.sub{margin:13px 0 4px}.pair{display:flex;justify-content:space-between;gap:12px;margin:13px 0}.rail{border-left:4px solid var(--accent);background:#f9fbff}.dark{background:#172b34;color:#ecf5fa}.dark b{color:#88dcc9}.barcode{height:44px;margin:18px 0;background:repeating-linear-gradient(90deg,#222 0 2px,transparent 2px 5px,#222 5px 6px,transparent 6px 9px,#222 9px 14px,transparent 14px 16px)}.soft{display:inline-block;font-size:12px;opacity:.74;filter:blur(.64px)}.waves{height:76px;display:flex;align-items:center;gap:2px}.waves i{flex:1;background:#66d0c1}strong{font-size:19px}'
  await page(String(i+1).padStart(2,'0')+'-'+slug,w,740,top+'<main>'+html+'</main>',css+style,desc)
 }
}

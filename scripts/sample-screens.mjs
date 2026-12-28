// Local, reproducible OCR input fixtures. No account, live page or screenshot data.
import {chromium} from 'playwright-core'
import {createRequire} from 'node:module'
import {mkdirSync,writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const icons=createRequire(import.meta.url)('lucide')
const folder='PrivacyBro-Samples'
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
 manifest.push({file,width:w*scale,height:h*scale,description,targets})
 console.log(file,targets.length)
 await page.close()
}

await snap('01-english-mail',1240,812,`
${row(icon('Mail',27)+'<h2>Postbox</h2><div class="row" style="margin-left:90px;background:white;color:#697889;border-radius:9px;width:550px;padding:11px 16px">'+icon('Search')+'Search mail'+gap+icon('SlidersHorizontal')+'</div>'+gap+icon('CircleHelp',21)+icon('Settings',21)+av('ME','#995731',34),'background:#f0f5fc;height:72px;padding:0 25px;gap:19px;color:#244577')}
<div style="display:flex;height:740px">
<aside style="background:#f0f5fc;width:222px;padding:15px 14px">
<div class="btn blue" style="padding:14px 24px;margin:0 0 24px 7px">${icon('Pencil')} New message</div>
${items([['Inbox','Inbox',12],['Star','Starred'],['Clock','Snoozed'],['Send','Sent'],['File','Drafts',3],['Archive','Archive'],['Trash2','Trash']])}
<hr>${row('<b>Labels</b>'+gap+icon('Plus'),'margin:0 15px 15px')}
${[['#e8a345','Field trips'],['#04a38f','Volunteers'],['#8758ca','Finance']].map(([c,v])=>row('<span style="color:'+c+'">'+icon('Tag',16)+'</span>'+v,'padding:10px 15px')).join('')}
</aside>
<main style="flex:1">
${row(['ArrowLeft','Archive','Trash2','Mail','Clock','Ellipsis'].map(a=>icon(a,19)).join('')+gap+'<small>4 of 128</small>'+icon('ChevronLeft')+icon('ChevronRight'),'padding:17px 30px;gap:24px;border-bottom:1px solid #e0e4ea')}
<div style="padding:30px 38px">
${row('<h1>Saturday workshop — final headcount</h1><span class="badge" style="color:#52627b;background:#edf1f6">Inbox</span>'+gap+icon('Printer')+icon('ExternalLink'))}
<div style="height:29px"></div>
${row(av('MB','#267b70',48)+'<div><b style="font-size:17px">'+N('Maya Bennett')+'</b> &nbsp;<span class="muted">&lt;'+E('maya.bennett@example.org')+'&gt;</span><br><small>to me, workshop team ⌄</small></div>'+gap+'<small>Fri, 12 Jun, 4:26 PM</small>'+icon('Star')+icon('Reply')+icon('EllipsisVertical'))}
<div style="margin:20px 0 0 62px;font:17px/1.58 Arial">
<p>Hi everyone,</p><p>We’re up to 24 students for tomorrow. The side door opens at 8:30 am.<br>If you arrive early, please wait by the café across the street.</p>
<p>${N('Ethan Brooks')} is bringing the spare laptops. Reach him at <span class="link">${P('+1 (415) 555-0136')}</span><br>or send a note to <span class="link">${E('ethan.brooks@example.net')}</span> if you need an adapter.</p>
<p>Please send any last-minute changes to <span class="link">${E('maya.bennett@example.org')}</span>.</p>
<p>Thanks,<br><b>${N('Maya Bennett')}</b><br>Workshop coordinator &nbsp;·&nbsp; <span class="link">${P('202-555-0118')}</span></p>
${row('<div class="btn">'+icon('Reply')+' Reply</div><div class="btn">'+icon('ReplyAll')+' Reply all</div><div class="btn">'+icon('Forward')+' Forward</div>','margin-top:28px;font:15px Segoe UI')}
</div></div></main></div>`,'.link{color:#145cc1;text-decoration:underline}p{margin-bottom:17px}',1,'English email thread with a repeated name and email.')

function bubble(text,time,mine=false){
 return '<div class="bubble '+(mine?'mine':'')+'">'+text+'<small>'+time+(mine?' ✓✓':'')+'</small></div>'
}
await snap('02-ukrainian-chat',430,880,`
<div style="background:#fff">${status}
${row(icon('ChevronLeft',26)+av('ІМ','#9865bf',42)+'<div><b>'+N('Ірина Мельник')+'</b><br><small style="color:#2777c1">у мережі</small></div>'+gap+icon('Phone',21)+icon('EllipsisVertical',21),'padding:6px 16px 12px;gap:12px;color:#233850')}</div>
<div style="padding:15px 13px;font:17px/1.33 Arial">
<div style="background:#617d80a6;margin:0 auto 17px;color:white;width:max-content;padding:5px 13px;border-radius:20px;font:13px Segoe UI">Сьогодні</div>
${bubble('Привіт! Зустрічаємось біля входу до бібліотеки об одинадцятій?','09:22')}
${bubble('Так, усе за планом. Хто відповідатиме за реєстрацію?','09:24',true)}
${bubble('На вході буде '+N('Назар Кравчук')+'.<br>Ось його номер:<br><a>'+P('+380 (00) 234-56-78')+'</a>','09:26')}
${bubble('А куди надіслати список учасників?','09:29',true)}
${bubble('Надішли мені на пошту:<br><a>'+E('iryna.melnyk@example.org')+'</a><br>Я роздрукую два примірники.','09:32')}
${bubble('Домовились. Дякую!','09:34',true)}
${bubble('Якщо затримаєшся, подзвони:<br><a>'+P('000 321 45 67')+'</a>','09:38')}
</div>
<footer>${row(icon('Plus',25)+'<div class="row" style="border-radius:24px;flex:1;padding:10px 14px;background:white;border:1px solid #dde4e6;color:#86939e">Повідомлення'+gap+icon('Smile',20)+'</div>'+icon('Camera',23)+icon('Mic',23),'padding:10px 15px;color:#53647b')}${home}</footer>`,
`body{background:radial-gradient(#74a4ad38 1px,transparent 1.5px) 0 0/19px 19px,linear-gradient(140deg,#d4e9dc,#bbd6e6)}
.bubble{width:fit-content;max-width:87%;padding:10px 13px 7px;background:white;border-radius:16px 16px 16px 4px;margin-bottom:11px;box-shadow:0 1px 2px #10242720}
.mine{background:#e2ffc9;margin-left:auto;border-radius:16px 16px 4px 16px}
.bubble small{display:block;text-align:right;font-size:12px;color:#78909a;margin-top:4px}.mine small{color:#458646}a{color:#116ba5}footer{position:absolute;bottom:0;width:100%;background:#f5f8fa;height:88px}`,2,'Ukrainian phone conversation with a contact header and mobile numbers.')
const people=[
 ['Harper Reed','harper.reed@example.com','+1 312 555 0105','Design','Confirmed'],
 ['Юлія Савчук','yuliia.savchuk@example.org','+380 00 246 80 12','Logistics','Invited'],
 ['Liam O’Connor','liam.oconnor@example.net','(617) 555-0184','Press','Confirmed'],
 ['Богдан Романюк','b.romaniuk@example.com','000-765-43-21','Design','Waitlist'],
 ['Emma Clarke','e.clarke@example.org','+1 (202) 555-0177','Logistics','Confirmed'],
 ['Мар’яна Бойчук','mariana.b@example.net','+380 (00) 567-12-34','Press','Invited'],
 ['Noah Ellis','noah.ellis@example.org','415.555.0162','Photo','Confirmed'],
 ['Данило Черненко','d.chernenko@example.com','+380002837465','Photo','Confirmed'],
 ['Ava Patel','a.patel@example.net','+1-212-555-0196','Design','Waitlist'],
 ['Софія Левченко','sofiia.l@example.org','000 432 10 98','Logistics','Invited'],
 ['Miles Turner','miles.turner@example.net','202 555 0111','Press','Confirmed'],
 ['Олег Іваненко','oleh.ivanenko@example.com','+380 00 418 62 79','Photo','Confirmed']
]
await snap('03-bilingual-roster',1360,846,`
<div style="background:#f7faf8;padding:13px 21px 0">
${row('<div style="background:#16855a;border-radius:6px;padding:9px;color:white">'+icon('Sheet',24)+'</div><div><h2>Volunteer roster · Spring forum</h2><div class="row" style="gap:20px;margin-top:4px;font-size:14px">File <span>Edit</span> View <span>Insert</span> Format <span>Data</span> Tools <span>Help</span></div></div>'+icon('Star')+icon('CloudCheck')+gap+icon('History',22)+icon('MessageSquare',22)+'<span class="btn" style="background:#d5ebff;border:0;border-radius:24px">'+icon('Lock',16)+'Share</span>'+av('RS','#7766b5',36),'gap:19px')}
${row(['Undo2','Redo2','Printer','PaintRoller'].map(x=>icon(x,16)).join('')+' &nbsp; 100% '+icon('ChevronDown',15)+' │ &nbsp; $ &nbsp; % &nbsp; 123 &nbsp; │ &nbsp; Arial &nbsp; '+icon('ChevronDown',15)+' &nbsp; − &nbsp; <span style="background:white;border:1px solid #bccac8;padding:2px 10px">11</span> + &nbsp; │ '+['Bold','Italic','Underline','PaintBucket','Grid2X2','AlignLeft','Link','Filter'].map(x=>icon(x,17)).join(''),'padding:10px 17px;background:#e9f0ed;border-radius:12px;margin:13px -7px 6px;gap:18px;font-size:13px')}
${row('D5 '+icon('ChevronDown',14)+' &nbsp; │ &nbsp; <i>ƒx</i> &nbsp; Design','height:34px;font-size:14px')}
</div>
<table><colgroup>${[52,260,344,261,211,232].map(n=>'<col width="'+n+'">').join('')}</colgroup>
<tr>${['','A','B','C','D','E'].map(x=>'<th>'+x+'</th>').join('')}</tr>
<tr><th>1</th>${['Full name','Email','Phone','Team','Status'].map(x=>'<td style="font-weight:bold;background:#d8ebdf">'+x+'</td>').join('')}</tr>
${people.map(([n,e,p,t,s],i)=>'<tr><th>'+(i+2)+'</th><td>'+N(n)+'</td><td style="color:#1556ac;text-decoration:underline">'+E(e)+'</td><td>'+P(p)+'</td><td '+(i===3?'style="outline:2px solid #258b60;outline-offset:-2px"':'')+'>'+t+'</td><td><span class="badge '+s+'">'+s+'</span></td></tr>').join('')}
</table>
${row(icon('Plus')+icon('Menu')+'<div style="background:#d9eee4;padding:14px 24px;color:#17684b;font-weight:600">Volunteers &nbsp; ▾</div>Transport &nbsp; ▾ &nbsp;&nbsp; Venues &nbsp; ▾'+gap+'<small>Count: 12</small>','position:absolute;bottom:0;left:0;right:0;padding:0 26px;border-top:1px solid #c7d3d1;gap:23px;background:#f7faf8')}`,
`table{border-collapse:collapse;width:100%;table-layout:fixed;font:16px Arial}th,td{border:1px solid #bdc9c7;height:45px;padding:0 13px}th{font:14px Arial;background:#f4f7f6;color:#455958}tr:first-child th{height:30px}tr:nth-child(even){background:#fafcfb}.Invited{background:#e2eafe;color:#3157ba}.Waitlist{background:#fff1cf;color:#98570e}`,1,'Twelve records in a mixed-language spreadsheet. Includes apostrophes and different phone formats.')

function msg(initial,color,sender,time,content,reaction=''){
 return row(av(initial,color,39)+'<div style="flex:1"><strong style="font-size:16px;color:#fafbff">'+N(sender)+'</strong> &nbsp;<small>'+time+'</small><div style="margin-top:4px">'+content+'</div>'+ (reaction?'<div class="react">'+reaction+'</div>':'')+'</div>','align-items:flex-start;margin:21px 0')
}
await snap('04-dark-team-chat',1230,810,`
${row(icon('PanelsTopLeft')+gap+icon('ArrowLeft')+icon('ArrowRight')+'<div class="row" style="width:520px;border-radius:7px;background:#393d4d;font-size:14px;padding:5px 12px">'+icon('Search',15)+'Search workspace</div>'+gap+icon('CircleHelp'),'padding:10px 19px;background:#191a23;height:49px;border-bottom:1px solid #373745')}
<div style="display:flex;height:761px">
<aside style="width:254px;background:#222431;border-right:1px solid #3c3e48;padding:15px">
${row('<h2 style="color:#fff">Fieldwork</h2>'+icon('ChevronDown',16)+gap+icon('SquarePen'),'padding:0 6px 19px')}
${items([['Inbox','Activity',4],['MessageCircle','Messages'],['Bookmark','Saved']],-1)}
<div class="label">CHANNELS</div>
${items([['Hash','general'],['Hash','product'],['Hash','event-ops'],['Hash','design'],['Lock','budget'],['Plus','Add channel']],2)}
<div class="label">TOOLS</div>
${items([['Calendar','Calendar'],['Files','Files'],['ListTodo','Tasks']],-1)}
</aside>
<main style="flex:1">
${row(icon('Hash',21)+'<h2>event-ops</h2>'+icon('Star',17)+gap+icon('Users')+' 18 &nbsp; '+icon('Headphones')+icon('Ellipsis'),'height:60px;border-bottom:1px solid #393b46;padding:0 25px;color:white')}
<section style="padding:0 29px">
${row('<hr>Today, 14 May<hr>','font-size:13px;color:#b3bac6;margin-top:6px')}
${msg('МК','#975d7b','Марко Коваль','10:04','Колеги, хто сьогодні зустрічає групу на вокзалі? Автобус приїде о 12:40.')}
${msg('EK','#347974','Erin Keller','10:08','I’ve got the west entrance. Text me at <a>'+P('+1 (646) 555-0128')+'</a> when you arrive.<br>The revised schedule is in your inbox.','✓ &nbsp; 3')}
${msg('ДШ','#6353a1','Діана Шевчук','10:12','Я буду біля східного входу. Мій номер <a>'+P('+380 00 902 17 64')+'</a>.<br>Скиньте список на <a>'+E('diana.shevchuk@example.net')+'</a>, будь ласка.')}
${msg('FO','#aa643c','Finn Owens','10:18','Just sent it to <a>'+E('diana.shevchuk@example.net')+'</a>. Can you confirm the attachment opens?')}
${msg('ДШ','#6353a1','Діана Шевчук','10:19','Так, усе відкривається. Дякую!','♡ &nbsp; 2')}
</section>
<div style="margin:29px 27px 0;border:1px solid #555969;border-radius:10px;padding:12px 16px;color:#9ca2b5">
${row(icon('Bold',16)+icon('Italic',16)+icon('Link',16)+icon('List',16)+icon('Code',16))}
<div style="padding:12px 0 18px">Message #event-ops</div>
${row(icon('Plus')+icon('Smile')+icon('AtSign')+icon('Paperclip')+gap+icon('Send'))}</div></main></div>`,
`body{background:#191b22;color:#e1e4eb;font-size:16px}small{color:#9da4b4;font-size:12px}.label{font-size:11px;letter-spacing:1px;margin:27px 14px 10px;color:#a9b0bf;font-weight:600}aside .row[style*="538afa"]{background:#4d438b!important;color:white!important}a{color:#75caff}.react{display:inline-block;background:#293451;color:#a7c8ff;padding:3px 10px;border-radius:20px;margin-top:8px;border:1px solid #495f90;font-size:13px}hr{flex:1;border-color:#393b46}`,1,'Dark desktop chat. One name and one address appear twice.')
await snap('05-ukrainian-contact',414,848,`
${status}
${row(icon('ChevronLeft',23)+'Контакти'+gap+'Змінити','margin:10px 19px;color:#1468d5;font-size:17px;gap:2px')}
<center style="padding-top:15px">${av('ЯГ','#697dac',94)}
<h1 style="font-size:29px;margin:12px 0 6px">${N('Ярослава Гриценко')}</h1>
<div class="muted">Координаторка проєкту</div></center>
${row([['MessageCircle','написати'],['Phone','дзвінок'],['Video','відео'],['Mail','пошта']].map(([a,b])=>'<div class="action">'+icon(a,22)+'<br>'+b+'</div>').join(''),'margin:21px 15px;gap:8px')}
<section>
<div>мобільний<a>${P('+380 00 314 59 26')}</a></div>
<div>робочий<a>${P('000 801 23 45')}</a></div>
</section>
<section><div>електронна пошта<a>${E('y.hrytsenko@example.org')}</a></div></section>
<section><div>нотатки<p style="font-size:16px;margin-top:6px">Після 18:00 пишіть у месенджер.<br>З питань оренди — ${N('Павло Литвин')}.</p></div></section>
<section><div style="color:#136bd8;font-size:17px">Поділитися контактом</div></section>
${home}`,`body{background:#f1f2f7;font-family:Arial}.action{text-align:center;flex:1;padding:10px 0 7px;background:white;border-radius:12px;font-size:12px;color:#1468d5}section{margin:16px 15px 0;border-radius:14px;background:white;padding:0 16px}section>div{padding:12px 0;font-size:14px}section>div+div{border-top:1px solid #dfe1e5}a{display:block;color:#136bd8;font-size:18px;margin-top:3px}`,2,'Ukrainian mobile contact, two phone fields and a name in the notes.')

await snap('06-support-ticket',1280,800,`
${row(icon('PanelsTopLeft',21)+'<b>Deskline</b> &nbsp; / &nbsp; Support &nbsp; / &nbsp; #4821'+gap+icon('Search')+icon('Bell')+av('KT','#8056c9',33),'padding:0 24px;background:#243c55;color:white;height:57px')}
<div style="display:flex;height:743px">
<aside style="width:216px;background:#f5f7f9;padding:20px 12px;border-right:1px solid #dfe4e9">
${items([['Inbox','My inbox',8],['Users','Team',23],['Clock','Waiting',4],['CheckCheck','Resolved'],['Archive','Archive']])}
<hr><div class="muted" style="padding:5px 13px;font-size:12px;letter-spacing:1px">VIEWS</div>
${items([['Star','Priority'],['Tag','Access'],['Tag','Billing']],-1)}
</aside>
<main style="width:742px;padding:25px 29px">
${row('<span class="badge">Open</span> <small>#4821 &nbsp; · &nbsp; Account access</small>'+gap+icon('Link')+icon('Ellipsis'))}
<h1 style="margin-top:15px">Can’t sign in from the new office</h1><hr>
${row(av('JM','#427783')+'<div><b>'+N('Jordan Mills')+'</b><br><small>'+E('j.mills@example.com')+'</small></div>'+gap+'<small>Today, 09:18</small>'+icon('Reply'))}
<div style="margin:24px 0;font-size:16px;line-height:1.55">Hi there,<br><br>My access stopped working when we moved offices. The reset link goes to my old inbox. Can you switch it to <a>${E('jordan.mills@example.org')}</a>?<br><br>Call me on <a>${P('+1 303 555 0169')}</a> if you need to confirm the change.</div>
<div style="background:#fff9e5;padding:15px 18px;border:1px solid #eddfad;border-radius:8px">
${row(icon('Lock',15)+'<b>Internal note</b>'+gap+'<small>09:32</small>')}
<p style="margin-top:8px">Last successful session from 198.51.100.203 at 08:55. The account owner is ${N('Катерина Соколенко')}. Check the callback list before resetting access.</p></div>
<div style="margin-top:24px;padding:14px 18px;border:1px solid #cfd6de;border-radius:8px">
${row(icon('Reply')+'<b>Reply</b>'+icon('ChevronDown',14))}
<div class="muted" style="height:75px;padding-top:14px">Type your reply…</div>
${row(icon('Paperclip')+icon('Smile')+gap+'<span class="btn blue">Send reply</span>')}</div></main>
<section style="flex:1;border-left:1px solid #e0e3e9;background:#fbfcfe;padding:24px">
${row('<b>Customer details</b>'+gap+icon('Pencil',16))}<hr>
<small>Full name</small><br>${N('Jordan Mills')}<br><br>
<small>Customer ID</small><br>CT-4817<br><br>
<small>Last IP address</small><br>198.51.100.203
<hr>
<div style="background:#fff0a9;box-shadow:0 3px 8px #3923001c;padding:18px 16px 25px;border-radius:3px;font:16px/1.24 Arial">
${row('<b>Черговий інженер</b>'+gap+icon('Pin',15))}<br>
${N('Артем Лисенко')}<br>
${E('artem.lysenko@<br>example.net')}<br><br>
Мобільний<br>${P('+380 00 456<br>78-90')}<br><br>
Передзвонити до 15:30.</div>
</section></div>`, 'a{color:#116bbc}',1,'Hard case. The yellow note contains one wrapped email and one wrapped phone. Ignore the IP addresses.')

const logs=[
 ['14:05:12','GET','/assets/main.css','192.0.2.145','200','16 ms'],
 ['14:05:18','POST','/api/session','198.51.100.203','401','54 ms'],
 ['14:06:03','GET','/health','203.0.113.208','200','7 ms'],
 ['14:06:39','GET','/api/reports','192.0.2.197','304','28 ms'],
 ['14:07:05','POST','/api/refresh','198.51.100.124','200','91 ms'],
 ['14:07:31','GET','/robots.txt','203.0.113.117','404','11 ms'],
 ['14:08:12','GET','/health','192.0.2.105','200','5 ms'],
 ['14:08:17','GET','/api/status','198.51.100.142','200','23 ms'],
 ['14:08:55','GET','/assets/logo.svg','203.0.113.210','304','12 ms']]
await snap('07-control-no-contacts',1152,692,`
${row(icon('Activity',22)+'<b>relay</b> &nbsp; / &nbsp; staging &nbsp; / &nbsp; gateway'+gap+icon('CircleCheck',18)+'All systems operational','background:#181e28;padding:0 28px;height:56px;color:#cee1e7;border-bottom:1px solid #303641')}
<main style="padding:26px 32px">
${row('<h1>HTTP requests</h1>'+gap+'<div class="btn">'+icon('Calendar',16)+'2026-12-18</div><div class="btn">'+icon('Clock',16)+'Last 15 minutes</div>'+icon('RefreshCw'))}
${row(icon('Search')+'<span style="color:#bbc6d7">env:staging &nbsp; service:gateway</span>'+gap+icon('SlidersHorizontal'),'margin:24px 0 18px;border:1px solid #364252;background:#161e29;padding:12px 16px;border-radius:7px;font:15px Consolas')}
<table><tr>${['Time','Method','Path','IP address','Status','Duration'].map(t=>'<th>'+t+'</th>').join('')}</tr>
${logs.map(l=>'<tr>'+l.map((x,i)=>'<td style="color:'+(i===4?(x[0]==='4'?'#fdaf81':'#64e2af'):i===1?'#8ab8ff':'#d3dcea')+'">'+x+'</td>').join('')+'</tr>').join('')}</table>
${row('9 results'+gap+'UTC &nbsp; · &nbsp; auto-refresh off','color:#93a4b9;margin-top:14px;font-size:13px')}</main>`,
`body{background:#10151d;color:#e4eafa}.btn{font-size:13px;border-color:#384457}table{border-collapse:collapse;width:100%;text-align:left;font:15px Consolas}td,th{padding:11px 15px;border-bottom:1px solid #293341}th{background:#1e2937;font:600 14px Segoe UI;color:#aab8cb}`,1,'Negative control. No people, email addresses or phone numbers. Any suggested contact mask is a false alert.')

await browser.close()
writeFileSync(folder+'/targets.json',JSON.stringify(manifest,null,2))
let key='# PrivacyBro screenshot test key\n\nAll examples are synthetic. Do not dial the phone numbers. The Ukrainian-style numbers intentionally use 00 as the operator code. Each repeated occurrence counts separately. A value that wraps across two lines counts once. Ignore initials in avatar circles, times, IDs and IP addresses. Review both coverage and extra area.\n\n'
for(const {file,description,targets} of manifest){
 key+='## '+file+'\n\n'+description+'\n\n'
 for (const kind of ['name','email','phone']){
   const values=targets.filter(t=>t.kind===kind).map(t=>t.value)
   key+='- **'+kind+' ('+values.length+')** '+values.map(v=>'\x60'+v+'\x60').join(', ')+'\n'
 }
 key+='\n'
}
key+='The companion targets.json records browser text rectangles as [left, top, right, bottom] in PNG pixels. They describe text layout, not exact ink boundaries.\n'
writeFileSync(folder+'/ANSWER-KEY.md',key)

import fs from 'node:fs'
import {chromium} from 'playwright-core'
import {createHash} from 'node:crypto'
import assert from 'node:assert/strict'

const cases=`Night ferry|Boarding pass|Pier 6 → Shelter Island|Passenger|nRóisín Ní Bhraonáin|Passport|pKT761302|Cabin key|k4155550122|Deck B • bring this pass to the ramp
Теплиця|Обмін змінами|Північний корпус|Завтра мене замінить|nЗлата Книш-Романюк|Ось її номер|t067 555 81 09|А це пломба на воротах|k067 555 81 90|Поверніть ключ до 18:30
FrameLab|Batch inspection|Negative scans / roll 18|Operator|nJ. W. de Vries|Callback|t020 7946 0675|Frame sequence|k020 7946 0657|Dust removal pending
Мандрівник|Заява на візу|Етап 3 з 5 • перевірка|Прізвище та ім’я|nСАЇДОВА, Ельміра|№ паспорта|pFR 470923|Номер анкети|kFR470932|Перевірте латинське написання
Wave Desk|Release agreement|Document 4 • signed yesterday|Recorded by|nKauã Gonçalves da Luz|Return signed copy|esound.take@example.net|Archive reel|k2027.03.14.11|One voice track and two ambient takes
Оплата|Часткове повернення|Студія кераміки • 480 грн|Картка покупця|c4111 1111 1111 1111|Код термінала|k4242 4242 4242 4242|Власниця|nНіла Шульц|Очікуємо відповіді банку
Atlas Rescue|Responder on duty|West ridge • route 14|Crew lead|nSølje Håkonsdatter|Radio serial|k312-555-0176|Emergency phone|t312-555-0167|Trail closed above marker 12
Реєстратор|Оновлення профілю|Медична картка • архів|Пацієнт|nСеверин Лук’янець|ID-картка|i006 402 781|Номер направлення|k006 402 718|Дублікат запису знайдено
Cutroom|Subtitle delivery|Episode 03 • alternate audio|Translated by|nLê Minh Khôi|Send master to|epost+uk@example.org|Timecode in|k01:22:08:15|Stereo mix • captions aligned
Відрядження|Новий аванс|Виїзд у четвер • 2 ночі|Отримувач|nАліна фон Берг|РНОКПП|x3028165479|Номер кошторису|k3028165497|Погоджено керівником відділу
Лекторій|Електронний квиток|Балкон • ряд 11 • місце 8|Учасниця|nЄвгенія Задорожна|Зв’язок|t+380 93 555 61 32|Штрихкод|k380935556123|Покажіть квиток на вході
Bindery|Order support|Thread 82 • seen at 09:12|The bookplate should read|nMaría del Mar Solís|Send proof here|eproof.8@example.com|Use this print job|k2125550139|Please leave the accents in
Митний огляд|Реєстр перепусток|Вантажний сектор • ворота 3|Водій|nАсан Бекір-оглу|Паспорт|pНК 706391|Пломба|kНК 706319|Огляд завершено о 04:15
Tenancy|Proof of identity|Renewal / supporting documents|Legal name|nAoife O’Riada|National ID|i039-845-216|Unit reference|k039-845-261|Both sides of the document required
Видавництво|Авторська угода|Розділ 5 • реквізити|Авторка|nІя Багряна-Світлична|ІПН|x2918645037|Накладна|k2918645073|Підписано електронним підписом
Ride credit|Disputed charge|Shuttle 7 • duplicate fare|Original card|c5555 5555 5555 4444|Merchant|k4000 0000 0000 0002|Receipt email|erider+fare@example.org|Settlement expected Friday
Пошук|Координатор сектору|Заплава • південний берег|Черговий|nОлесь Підгірний|Телефон|t050-555-12-89|Код ділянки|k050-555-12-98|Збір групи біля мосту
Guild|New member approval|Stage technicians • local 5|Applicant|nAsha bint Idris Al-Nouri|Taxpayer ID|x6412059873|Registration key|k6412059837|Awaiting second reviewer
Радіоефір|Запис інтерв’ю|Канал 2 • ранковий випуск|Гостя|nЛяйля Джемілєва|Мобільний|t+380 50 555 42 15|Мітка часу|k1767234500|Перевірити дозвіл на повтор
Scholarships|Bank verification|Maintenance award / spring|Account holder|nT. E. van den Brink|IBAN|bGB82 WEST 1234 5698 7654 32|Grant reference|k07700 900 513|Funds reserved for tuition
Gate 12|Посадковий талон|Kyiv → Kraków • coach 3|Passenger|nŞirin Özdemir|Паспорт|pEX710495|Bag number|kEX710459|Місце біля вікна
Volunteer Hub|Потрібна заміна|Tomorrow • food bank|На зміні буде|nДіана Коцюбинська|Text her at|t202-555-0151|Номер зміни|k202-555-0151|Bring the cold boxes please
Exhibit A|Повернення експоната|Loan desk • crate 4|Custodian|nChinaza Nwosu|Email|ecurator.4@example.org|Номер ящика|k380675551377|Зняти пломбу при свідках
City Hall|Заява на дозвіл|Перевірка • step 2|Applicant|nMárton Székely|ID-картка|i025831604|Permit ID|k025831640|Фото отримано
Stage notes|Акт виконаних робіт|Sound design • mix 9|Виконавець|nЯків де Ліс|Tax number|x3079824156|Номер акта|k3079824165|Ready for signature
Till audit|End of day|No card transactions|Register seal|k4111 1111 1111 1111|Terminal serial|k3125550168|Stock batch|k0935551602|Drawer balance confirmed
Моніторинг|Стан обладнання|Парк після зливи|Дільниця|kСрібна Долина|Лічильник|k067 555 11 72|Заводський номер|kКМ 713680|Живлення відновлено
Deployment|Перевірка версії|Build pipeline • staging|Build version|k2026.12.28.06|Розмір у байтах|k4294967296|Queue key|k415-555-0166|No user records imported
Кіноархів|Каталог стрічок|Restoration • reel 6|Film title|kAmber Vale|Мітка часу|k1767438200|Tape index|k020 7946 0745|Пошкоджено перший кадр
Склад|Звірка залишків|Сухий док • секція 5|Штрихкод|k4820019288016|Номер партії|k050 555 28 31|Пломба|kТА 037841|Розбіжностей немає`.split('\n')
const dir='PrivacyBro-Scenes/'
const types={k:'ignore',n:'name',p:'passport',i:'identity',x:'tax',c:'card',b:'iban',t:'phone',e:'email'}
const layouts=[
 'main{width:520px;border-radius:22px}header{background:var(--ink)}footer{border-top:2px dashed #999}aside{height:48px;background:repeating-linear-gradient(90deg,#182731 0 2px,white 2px 5px,#182731 5px 9px,white 9px 11px);margin:22px 55px}',
 'article{background:#e3eee9}section{background:white;margin:15px;border-radius:0 18px 18px 18px;width:83%}section:nth-child(2){margin-left:auto;background:#dcf6c6;border-radius:18px 0 18px 18px}footer:after{content:"    ✓✓"}',
 'main{width:950px}article{display:flex;gap:2px;background:#dde2eb}section{flex:1;background:white;padding:26px 14px}span{font-size:18px}aside{height:96px;background:repeating-linear-gradient(120deg,#444b57 0 70px,#313843 70px 131px);border:14px dashed #202431}',
 'main{padding-left:185px;background:linear-gradient(90deg,var(--ink) 185px,white 185px)}nav{display:block}section{display:flex;justify-content:space-between}section:nth-child(2){background:#f2f5fc}',
 'main{background:#fffaf0;padding:32px;font-family:Georgia}header{background:none;color:var(--ink);border-bottom:4px double}section{border:none}footer{font-style:italic;border-top:1px solid}h1{text-align:center}',
 'main{width:470px;border-top:8px solid var(--ink);font-family:Consolas}section{padding:15px 22px;text-align:center;border-bottom:1px dashed #888}header{text-align:center;background:white;color:#222}h1{font-size:23px}span{font-size:20px}',
 'body{background:repeating-linear-gradient(42deg,#c1dccd 0 51px,#f8fbec 51px 60px,#d7e6de 60px 98px)}main{margin-left:185px;width:485px;border-radius:16px}header{background:#1f3942}footer{background:#e4f5ea}',
 'main{width:800px}section{display:grid;grid-template-columns:40% 60%;align-items:center;margin:10px;border:1px solid #ced6df;border-radius:10px}span{font-size:20px}header{background:#333c61}',
 'main{background:#242938;color:#f4f4f7;width:820px}article{border-left:4px solid #fc9553;margin:20px}section{display:flex;gap:26px;border-color:#45485a}b{width:215px}aside{height:55px;margin:20px;background:repeating-linear-gradient(90deg,#63cfba 0 3px,transparent 3px 7px);clip-path:polygon(0 45%,15% 0,30% 40%,65% 10%,80% 30%,100% 20%,100% 65%,70% 90%,50% 60%,20% 100%,0 65%)}',
 'main{display:grid;grid-template-columns:290px 490px;width:780px}header{grid-row:span 2;padding-top:56px}article{padding:18px}section{background:#f0f6fa;margin-bottom:10px}span{font-size:19px}'
]
const write=(f,x)=>fs.writeFileSync(dir+f,JSON.stringify(x,null,2)+'\n',{flag:'wx'})
assert.equal(cases.length,30)
fs.mkdirSync(dir,{recursive:true})
const audit=process.argv.includes('--value-ink')
assert(audit===fs.existsSync(dir+'Frozen.json'))
const browser=await chromium.launch({channel:'msedge'})
const pages=[]
try{
 const page=await browser.newPage({viewport:{width:1120,height:940}})
 for(const [i,row] of cases.entries()){
  const [brand,title,sub,...fields]=row.split('|')
  const note=fields.pop()
  const file=String(i+1).padStart(2,'0')+'.png'
  const ink=['#225977','#85434a','#236858','#513990','#8a5219','#324349','#29657a'][i%7]

  const blocks=[0,2,4].map(j=>'<section><b>'+fields[j]+'</b><span>'+fields[j+1].slice(1)+'</span></section>').join('')
  await page.setContent(`<meta charset=utf-8><style>
  *{box-sizing:border-box}body{--ink:${ink};margin:0;color:#192735;background:#e4e9f0;font:17px Arial;padding:34px;display:grid;place-items:center}
  main{width:650px;background:white;box-shadow:0 7px 24px #15203427;overflow:hidden;position:relative}
  header,footer,section{padding:19px 30px}header{background:var(--ink);color:white}
  h1{font-size:28px;margin:26px 0 8px}footer{font-size:16px;opacity:.89}
  section{border-bottom:1px solid #d7dde5}b{display:block;font-size:15px;opacity:.78}
  span{font-size:22px;display:inline-block;white-space:nowrap;padding:5px 2px}
  nav{display:none;position:absolute;left:20px;top:170px;color:white;line-height:3}
  ${layouts[i%10]}
  ${i>=10&&i<20?'main{border-radius:15px}article{padding-block:10px}b{font-weight:400}span{font-weight:600}':''}
  ${i>=20?'header{border-top:7px solid #d89742}span{font-size:18px}':''}
  </style><main><nav>01　Overview<br>02　Details<br>03　Review</nav>
  <header>${brand}　 ·　 ${9+i%10}:24<h1>${title}</h1>${sub}</header>
  <article>${blocks}</article><footer>${note}</footer><aside></aside></main>`)
  const boxes=await page.locator('span').evaluateAll(nodes=>nodes.map(n=>{
   const r=n.getBoundingClientRect(),s=n.parentElement.getBoundingClientRect()
   if(r.right>s.right+1||r.bottom>innerHeight||r.right>innerWidth)throw Error('overflow '+r.right+' / '+s.right)
   return [Math.floor(r.x),Math.floor(r.y),Math.ceil(r.right),Math.ceil(r.bottom)]
  }))
  const clip=await page.evaluate(()=>({x:0,y:0,width:innerWidth,height:document.body.offsetHeight}))
  const original=await page.screenshot({clip})
  const targets=boxes.map((box,j)=>({kind:types[fields[2*j+1][0]],boxes:[box]}))
  if(audit){
   assert(original.equals(fs.readFileSync(dir+file)),file+' changed')
   // Preserve the layout and all labels, hiding just the value layer.
   await page.addStyleTag({content:'span{visibility:hidden}'})
   const blank=await page.screenshot({clip})
   const runs=await page.evaluate(async ([images,boxes])=>{
    const [a,b]=await Promise.all(images.map(async png=>{
     const im=new Image()
     im.src='data:image/png;base64,'+png
     await im.decode()
     const c=document.createElement('canvas')
     c.width=im.width;c.height=im.height
     const ctx=c.getContext('2d')
     ctx.drawImage(im,0,0)
     return ctx.getImageData(0,0,c.width,c.height)
    }))
    // Check the whole canvas too. A bounding box must not exclude any
    // value pixels when a slanted glyph overhangs its CSS line box.
    for(let y=0;y<a.height;y++)for(let x=0;x<a.width;x++){
     const i=4*(y*a.width+x)
     if(Math.abs(a.data[i]-b.data[i])<=45&&Math.abs(a.data[i+1]-b.data[i+1])<=45&&Math.abs(a.data[i+2]-b.data[i+2])<=45)continue
     if(!boxes.some(([l,t,r,d])=>x>=l&&x<r&&y>=t&&y<d))throw Error('Ink outside value boxes')
    }
    return boxes.map(([l,t,r,d])=>{
     const ink=[]
     for(let y=t;y<d;y++){
      let start=null
      for(let x=l;x<=r;x++){
       const i=4*(y*a.width+x)
       const changed=x<r&&[0,1,2].some(k=>Math.abs(a.data[i+k]-b.data[i+k])>45)
       if(changed&&start===null)start=x
       if(!changed&&start!==null){ink.push([y,start,x]);start=null}
      }
     }
     return ink
    })
   },[[original,blank].map(buf=>buf.toString('base64')),boxes])
   targets.forEach((t,j)=>{assert(runs[j].length);t.ink=runs[j]})
  }else fs.writeFileSync(dir+file,original,{flag:'wx'})
  pages.push({file,title,targets})
 }
} finally {await browser.close()}
if(audit){
 const path=dir+'value-ink.json'
 if(fs.existsSync(path)){
  assert.deepEqual(JSON.parse(fs.readFileSync(path,'utf8')),pages)
  console.log('Verified all 30 original screenshots and all value pixels')
 }else fs.writeFileSync(path,JSON.stringify(pages)+'\n',{flag:'wx'})
}else{
 write('targets.json',pages)
write('Frozen.json',Object.fromEntries([...pages.map(p=>p.file),'targets.json'].map(f=>[f,createHash('sha256').update(fs.readFileSync(dir+f)).digest('hex')])))
}

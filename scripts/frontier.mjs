import fs from 'node:fs'
import {chromium} from 'playwright-core'
import {createHash} from 'node:crypto'
import assert from 'node:assert/strict'
const cases=`Dispatch|Harbour tow|On call|nSaoirse Ní Bhraonáin|Call back|t+1 415 555 0128|Tow sequence|k4155550129
Виїзди|Ремонт мережі|Майстриня|nЗоряна Ґнатюк|Мобільний|t+380 67 555 42 81|Лічильник|k0675554280
Transit|Shuttle queue|Vehicle serial|k2025550198|Trip key|k07911 123456|Odometer in metres|k3125550178
Patchbay|Voice overdub|Talent|nM. Ł. Żółkiewski|Send takes to|emz+mix@example.org|Samples recorded|k4800000000
Waveform|Live commentary|Guest|nD’Arcy O’Shea|Dial in|t020 7946 0831|Channel token|k02079460832
Монтаж|Дубляж|Перекладачка|nІя Квітка-Лісова|ІПН|x3182409756|Код запису|k3182409757
Shiftbook|Night roster|Relief|nNGUYỄN, Thảo Vy|Emergency phone|t312-555-0148|Clock event|k1735689600
Черги|Неділя|На заміні|nЕмір Алі огли|ID-картка|i031582947|Табель зміни|k031582946
Ward rota|Cover requests|Coordinator|nNkosazana Dlamini-Zuma|Reply to|ecover.dz@example.net|Shift pattern|k202 555 0191
Observatory|Telemetry|UTC seconds|k1767225600|Packet volume|k4294967295|Probe serial|k5555 5555 5555 4444
Deep sky|Remote session|Principal observer|nJoão da Silva Neto|Phone|t+44 7700 900 314|Exposure in ns|k07700900315
Орбіта|Сеанс зв’язку|Оператор|nЛевко фон Берг|Паспорт|pКМ 638291|Код антени|kКМ 638292
Atlas|Survey pin|Surveyor|nAïssatou Diop|Field mobile|t+1 (646) 555-0115|Parcel key|k6465550116
Стежки|Пункт збору|Провідниця|nЛук’яна де Коста|Телефон|t050 555 36 82|Код локації|k0505553683
Mooring|Berth reservation|Skipper|nİpek Çalışkan|Passport|pFT627419|Mooring tag|kFT627418
Ledger|Royalty approval|Payee|nMaría del Mar Ruiz|Card number|c4242 4242 4242 4242|Clearing trace|k4242424242424243
Виплати|Гонорар|Одержувач|nЯн Марек Новак|РНОКПП|x2648103957|Номер акта|k2648103958
Escrow|Milestones|Contract amount in cents|k1000000000|Settlement batch|k4012 8888 8888 1881|Receipt hash|k2125550161
Dev desk|Webhook retry|contact.full_name|nYūko Itō|reply_to|ey.ito+qa@example.org|build_epoch|k1743465600
Queue lab|Import preview|display_name|nRūta Žukauskaitė|mobile_e164|t+12025550174|job_cursor|k2025550175
Потік|Звіт імпорту|ПІБ|nСофія Лі Чен|ID-картка|i072184936|Ключ рядка|k072184935
Sprint|Photo finish|Runner|nSílvia dos Santos|SMS results|t+1 617 555 0135|Chip serial|k6175550136
Веслування|Фінал B|Тренер|nОрест Джеджула|Пошта|eo.coach@example.com|Час у мкс|k1023456789
Cycle loop|Timing check|Lap counter|k020 7946 0312|Transponder|k5105 1051 0510 5100|Sensor uptime|k1660000123
Library|Rare book loan|Reader|nBjörk Jónsdóttir|Passport no.|pER462839|Accession|kER462838
Архів|Доступ до фонду|Дослідниця|nАнна-Марія О’Ніл|Контактний номер|t093-555-42-16|Інвентарний номер|k0935554217
Collections|Artist release|Signed by|nAbdul Rahman bin Yusuf|Contact|ear.yusuf@example.net|Plate number|k0123456789
Clinic flow|Admission|Patient|nChloë van den Broek|National ID|i063849125|Visit code|k063849126
Черга|Реєстрація|Пацієнт|nІлля Лук’яненко|Телефон|t+380 63 555 81 47|Квитанція|k0635558148
Intake|Printer diagnostics|Page counter|k14155550131|Spool bytes|k3221225472|Printer serial|k4000 0566 5566 5556`.split('\n')
const dir='PrivacyBro-Frontier/'
const types={k:'ignore',n:'name',p:'passport',i:'identity',x:'tax',c:'card',t:'phone',e:'email'}
const skins=[
['Queue    /    Active jobs    /    Assigned','article{display:flex;gap:14px}section{flex:1;border-top:6px solid teal;background:white;height:250px}section:nth-child(2){margin-top:66px}'],
['◀     ▮▮     ▶       02:41.07      /      MIX  1','main{background:#212336;color:white}article{display:grid;grid-template-columns:1fr 1fr}section{background:#323750;margin:5px}section:first-child{grid-column:1/3;border-bottom:60px dashed #61bbb0}'],
['08:00        10:00        12:00        14:00        16:00','article{background:repeating-linear-gradient(90deg,#fff 0 129px,#ddd 129px 130px)}section{width:420px;background:#f7dfec;border-left:5px solid purple;margin:8px}section:nth-child(2){margin-left:210px}section:last-child{margin-left:420px}'],
['●   CONNECTED       ▏       Last 60 s       ▏       UTC','main{background:#031e2a;color:#bffbec;font-family:Consolas}article{display:grid;grid-template-columns:1fr 1fr}section{border:1px solid #417180}section:last-child{grid-column:1/3;text-align:center;background:repeating-linear-gradient(60deg,#133942 0 34px,#225361 34px 35px)}'],
['Layers     +    −          ◉  GPS active','article{background:repeating-linear-gradient(32deg,#cde0bc 0 47px,white 48px 55px,#c7dae0 56px 102px);padding:32px}section{background:white;width:410px;margin-left:auto}section:first-child{margin:0 0 -76px;border-radius:20px}'],
['1   Request       ━━━      2   Review       ━━━      3   Release','article{display:flex;align-items:center}section{background:white;border-radius:50%;width:33%;height:260px;text-align:center;padding:88px 4px;border:3px solid #d6d7ee}section:nth-child(2){border-color:#6952ba}'],
['>_    preview.json     ×       │      UTF-8','main{background:#202336;color:#ffcb83;font-family:Consolas}section{display:flex;border-bottom:1px solid #444}b{width:320px;color:#78dcef}b:before{content:counter(line) "    ›    ";white-space:pre}article{counter-reset:line 32}section{counter-increment:line}'],
['LIVE      •      Lane 04             + 0.031 s','main{background:#143269;color:white}section{display:flex;flex-direction:row-reverse;justify-content:space-between;border-left:24px solid orange;margin:9px;background:#244982}section:first-child{background:#ffe35f;color:#172643}'],
['Shelf  04     /     Box  17      /      Record  8','main{font-family:Georgia;background:#eee1c8}article{columns:2;column-rule:1px solid brown}section{break-inside:avoid;background:#fff9e9;border-bottom:2px dotted sienna}section:first-child{height:220px;padding-top:80px}'],
['◉   Station 3           Next ticket      B-018','article{display:grid;grid-template-columns:40% 60%;background:white}section:first-child{grid-row:span 2;background:#167268;color:white;padding-top:96px}section{border:2px solid #efefef;display:flex;flex-direction:column-reverse}']
]
assert(!fs.existsSync(dir+"Frozen.json"))
fs.mkdirSync(dir,{recursive:true})
const browser=await chromium.launch({channel:'msedge'})
const pages=[]
try{
const page=await browser.newPage({viewport:{width:1100,height:760}})
for(const [i,row] of cases.entries()){
 const [brand,title,...fields]=row.split('|')
 const file=String(i+1).padStart(2,'0')+'.png'
 const [nav,css]=skins[Math.floor(i/3)]
 const blocks=[0,2,4].map(j=>'<section><b>'+fields[j]+'</b><span>'+fields[j+1].slice(1)+'</span></section>')
 blocks.push(...blocks.splice(0,i%3))
 await page.setContent(`<!doctype html><meta charset=utf-8><style>*{box-sizing:border-box}body{margin:0;background:#dfe6ee;font:17px Segoe UI;color:#1c3144;padding:42px}main{background:#f3f6fa;box-shadow:0 15px 35px #22334430}header{background:${['#183659','#4d3566','#246057'][i%3]};color:white;padding:15px 24px}aside{float:right}h1,article,footer{margin:0;padding:23px 32px}nav{white-space:pre;padding:16px 34px;border-block:1px solid #8885}section{padding:24px}b{display:block;font-size:16px;opacity:.84;padding:5px}span{display:inline-block;white-space:nowrap;padding:6px;font-size:${[20,18,21][i%3]}px}footer{text-align:right;font-size:15px}${css}</style><main><header><aside>—　　 □　　 ×</aside>◈　${brand}</header><h1>${title}</h1><nav>${nav}</nav><article>${blocks.join('')}</article><footer>↻　${['Updated just now','Saved locally','Синхронізовано'][i%3]}　　 •　　 ${10+i%9}:42</footer></main>`)
 const boxes=await page.locator('span').evaluateAll(nodes=>nodes.map(n=>{
 const r=n.getBoundingClientRect()
 if(r.right>n.parentElement.getBoundingClientRect().right+1)throw Error('overflow')
 return [Math.floor(r.x),Math.floor(r.y),Math.ceil(r.right),Math.ceil(r.bottom)]
 }))
 const clip=await page.evaluate(()=>({x:0,y:0,width:innerWidth,height:document.body.offsetHeight}))
 const original=await page.screenshot({clip})
 const targets=boxes.map((box,j)=>({kind:types[fields[2*((j+i)%3)+1][0]],boxes:[box]}))
 fs.writeFileSync(dir+file,original)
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

 pages.push({file,title,targets})
}
}finally{await browser.close()}
fs.writeFileSync(dir+'targets.json',JSON.stringify(pages))
fs.writeFileSync(dir+'Frozen.json',JSON.stringify(Object.fromEntries([...pages.map(p=>p.file),'targets.json'].map(f=>[f,createHash('sha256').update(fs.readFileSync(dir+f)).digest('hex')])),null,2),{flag:'wx'})


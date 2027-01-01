import {icons} from 'lucide'
const icon = (key,size=19) => `<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">${icons[key].map(([tag,attrs])=>`<${tag} ${Object.entries(attrs).map(([k,v])=>k+'="'+v+'"').join(' ')}/>`).join('')}</svg>`
const css = `
*{box-sizing:border-box}
body{margin:0;color:var(--ink);background:var(--bg);font:var(--size)/1.45 'Segoe UI',sans-serif;--bg:#f5f6f9;--ink:#202633;--card:#fff;--line:#dbe0e8;--dim:#5b6476;--accent:#2257bc;--soft:#e0ebff}
.dark{--bg:#16181d;--ink:#f3f4fa;--card:#22252c;--line:#373c45;--dim:#aeb5c4;--accent:#98baff;--soft:#253758;color-scheme:dark}
svg{vertical-align:middle;flex:none}
header,nav,footer,.row,.bar{display:flex;align-items:center;gap:16px}
header,nav,footer{background:var(--card);padding:12px 20px;border-bottom:1px solid var(--line)}
header{height:52px;font-size:15px}
header>svg:first-child,a,.accent{color:var(--accent)}
nav{color:var(--dim);font-size:.92em;gap:24px;padding:13px 25px}
footer{position:absolute;bottom:0;left:0;right:0;border-top:1px solid var(--line);font-size:.9em}
main{margin:0 auto;padding:22px 30px 26px;max-width:1200px}
h1,h2,h3,p{margin:0 0 14px}
h1{font-size:1.75em;letter-spacing:-.5px}
h2{font-weight:600;font-size:1.25em}
h3{font-size:1.03em}
b,strong{font-weight:600}
small,.dim{color:var(--dim);font-size:.86em}
.right{margin-left:auto}
.grid{display:grid;grid-template-columns:repeat(var(--n,3),minmax(0,1fr));gap:16px}
article,.card{padding:18px;border:1px solid var(--line);border-radius:12px;background:var(--card)}
article{margin-bottom:12px}
button,.chip{display:inline-block;font:inherit;padding:6px 14px;border:0;border-radius:7px;background:var(--soft);color:var(--accent)}
button{background:#2257bc;color:white}
.chip{font-size:.88em}
.row{padding:12px 4px;border-bottom:1px solid var(--line)}
table{width:100%;text-align:left;border-collapse:collapse;font-variant-numeric:tabular-nums}
th,td{border-bottom:1px solid var(--line);padding:11px 13px;white-space:nowrap}
th{color:var(--dim);font-weight:500;font-size:.94em}
td svg{margin-right:9px;color:var(--accent)}
.side{display:grid;grid-template-columns:23% 1fr;gap:28px}
aside{padding-right:20px;border-right:1px solid var(--line)}
aside div{padding:12px 9px;border-radius:6px}
aside div:first-child{background:var(--soft)}
.hero{background:linear-gradient(120deg,#164877,#456cc2 55%,#7397df);padding:32px;border-radius:15px;color:white}
.track{height:6px;border-radius:4px;background:var(--line);overflow:hidden;width:180px}
.track div{height:100%;background:var(--accent)}
`
const grid = (items,n=3)=>`<div class="grid" style="--n:${n}">${items.join('')}</div>`
const table=(headers,rows,cl='')=>`<table class="${cl}"><thead><tr>${headers.map(x=>`<th>${x}</th>`).join('')}</tr></thead><tbody>${rows.map(r=>`<tr>${r.map(x=>`<td>${x}</td>`).join('')}</tr>`).join('')}</tbody></table>`
const side=(menu,html)=>`<div class="side"><aside>${menu.map(x=>`<div>${x}</div>`).join('')}</aside><section>${html}</section></div>`
const track=x=>`<div class="track"><div style="width:${x}%"></div></div>`
const chip=x=>`<span class="chip">${x}</span>`
const right=x=>`<span class="right">${x}</span>`
export {icon,css,grid,table,side,track,chip,right}

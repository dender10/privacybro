"""P047 frozen screenshot baseline. Run after benchmark_frontier.ps1."""
import json, hashlib, subprocess, zipfile
from pathlib import Path
from collections import Counter
from score_p046 import measure, value_pixels, Image, validate
from compare_p046 import HTML

root=Path('PrivacyBro-Frontier')
for file,digest in json.loads((root/'Frozen.json').read_text()).items():
    assert hashlib.sha256((root/file).read_bytes()).hexdigest()==digest
pages=json.loads((root/'targets.json').read_text(encoding='utf8'))
p=root/'predictions.json'
if not p.exists() or '--verify' in __import__('sys').argv:
    raw=subprocess.check_output(['.checks/p047/scan.exe'])
    current=dict(zip([s['file'] for s in pages],map(json.loads,raw.splitlines()),strict=True))
    validate(pages,current)
    if p.exists():
        assert current==json.loads(p.read_text())
    else:
        p.write_text(json.dumps(current))
scans=json.loads(p.read_text())
validate(pages,scans)
out=['# P047 · Unseen screenshots','', '[Open the interactive review](REVIEW.html)','',
     'P046 scanner with local OCR and person model. These 30 fabricated screens use ten new layouts. Five are negative controls. Every field is scored against its own rendered lettering at a 45-level contrast threshold. A full match requires the correct category and every measured pixel. An extra is a mask touching no target of its type. A pass also requires every control clear and zero extras. No independent human review.','']
rows=[]
for all_on in (False,True):
    totals=Counter()
    details=[]
    for page in pages:
        file=page['file']
        with Image.open(root/file) as img:
            fields=[(t['kind'],*value_pixels(page,t,*img.size)) for t in page['targets']]
        masks=scans[file]
        score,bits=measure(fields,[m for m in masks if all_on or m['tier']!='low'])
        totals.update(score)
        notes=[]
        for j,((kind,x,y),(hit,any_hit)) in enumerate(zip(fields,bits),1):
            if kind=='ignore':
                if any_hit.any(): notes.append(f'#{j} control masked')
            elif not hit.all():
                issue='partial' if hit.any() else 'miss'
                notes.append(f'#{j} {kind} {issue} ({(~any_hit).sum()} visible pixels)')
        details.append(f"| [{file}]({file}) {page['title']} | {score['full']}/{score['targets']} | {score['clear']}/{score['controls']} | {score['extra']} | {', '.join(notes) or '—'} |")
        if not all_on:
            rows.append(dict(file=file,title=page['title'],targets=[dict(kind=t['kind'],boxes=t['boxes']) for t in page['targets']],sides=[dict(masks=[],scores=[]),dict(masks=masks,scores=[])]))
        rows[int(file[:2])-1]['sides'][1]['scores'].append(dict(score,**{k:score[k] for k in ('targets','full','clear','controls','extra','visible_ink')}))
    c=totals
    summary=f"{c['full']}/{c['targets']} full, {c['partial']} partial, {c['miss']} missed. {c['hidden']} hidden by any type. {c['exposed']} images exposed. {c['clear']}/{c['controls']} controls clear. {c['extra']} extras. {c['pass']}/30 passed. {c['clean']}/5 clean negatives."
    kinds=sorted({t['kind'] for page in pages for t in page['targets']} - {'ignore'})
    counts=[f"| {k} | {c['full_'+k]}/{c[k]} | {c['extra_'+k]} |" for k in kinds]
    print(summary,*counts,sep='\n')
    out+=['## '+('All suggestions' if all_on else 'Default masks'),'',summary,'','| Type | Full | Extra |','|---|---:|---:|',*counts,'','| Screen | Full | Clear | Extra | Issues |','|---|---:|---:|---:|---|',*details,'']
(root/'RESULTS.md').write_text('\n'.join(out),encoding='utf8')
html=HTML.replace('Before · P045','Original').replace('After · P046','P046 scanner').replace('P046　/','P047　/').replace('P046 screenshot comparison','P047 review').replace('What changed in screenshot detection?', 'P047 · Unseen screenshots').replace('AFTER.md','RESULTS.md').replace('const score=scores[mode]', 'const score=scores[mode]').replace("panel.querySelector('p').textContent=mode===2","panel.querySelector('p').textContent=i===0||mode===2")
(root/'REVIEW.html').write_text(html.replace('__SCENES__',json.dumps(rows)),encoding='utf8')
with zipfile.ZipFile(str(root)+'-P047.zip','w',zipfile.ZIP_DEFLATED) as z:
    for name in [s['file'] for s in pages]+['Frozen.json','targets.json','predictions.json','RESULTS.md','REVIEW.html']:
        z.write(root/name)


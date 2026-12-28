"""Offline P042 benchmark. Only frozen fictional fixtures, no app changes."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
from time import perf_counter
import json
import re
import sys

import numpy as np
import onnxruntime
import tokenizers

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'worker'))
from people import People, MODEL  # same loader, tokenizer, weights and CPU settings as OCR

OUT = ROOT / 'PrivacyBro-Text-P042'
FROZEN_RULES = OUT / "rules-before.json"
SUITES = [('P039', 30), ('P040', 30), ('P041', 120)]
# Preserve apostrophes, hyphens and combining marks inside words.
WORD = re.compile(r"[^\W_][\w\u0300-\u036f]*(?:['’ʼ-][^\W_][\w\u0300-\u036f]*)*|[^\s]", re.UNICODE)
GAP = re.compile(r"[ \u00a0\u2009\u202f]+")
MODES = ['Rules', 'AI', 'Hybrid', 'Agreement', 'Rules with suggestions', 'Worker scores',
         'Confirm only', 'Worker hybrid']


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def read(path):
    return json.loads(path.read_bytes())


def fixtures():
    # Replay the original experiment after the app's rules have changed.
    # The production comparison in check_p042.mjs runs the current scanner.
    assert digest(FROZEN_RULES) == "62283a22de86e38cb495d4eeb019a546d00c335ea24c9762f8973ebdcb6d6608"
    baseline = read(FROZEN_RULES)
    assert len(baseline) == 180
    offset = 0
    for suite, count in SUITES:
        folder = ROOT / ('PrivacyBro-Text-' + suite)
        manifest = read(folder / 'Frozen.json')
        assert 'targets.json' in manifest
        for filename, fingerprint in manifest.items():
            assert digest(folder / filename) == fingerprint, (suite, filename)
        key = read(folder / 'targets.json')
        scans = baseline[offset:offset+count]
        offset += count
        assert len(key) == count == len(scans)
        for num, (doc, scan) in enumerate(zip(key, scans, strict=True), 1):
            file = doc['file']
            assert file in manifest and int(file[:-4]) == num
            text = (folder / file).read_bytes().decode('utf8')
            yield suite, doc, text, scan


def as_utf16(text):
    indices = [0]
    for char in text:
        indices.append(indices[-1] + 1 + (ord(char) > 65535))
    return indices


def infer(model, text):
    # Plain text has no OCR boxes. Supply punctuation-separated tokens with
    # original offsets. Keep the first-subtoken convention from People.score.
    tokens = list(WORD.finditer(text))
    enc = model.tokenizer.encode([t.group() for t in tokens], is_pretokenized=True)
    assert not enc.overflowing and len(enc.ids) <= 512
    inputs = {name: np.array([values], dtype=np.int64) for name, values in
              [('input_ids', enc.ids), ('attention_mask', enc.attention_mask)]}
    logits = model.session.run(None, inputs)[0][0]
    exp = np.exp(logits - logits.max(axis=1, keepdims=True))
    probs = exp[:, model.person] / exp.sum(axis=1, keepdims=True)
    scores = {}
    for i, j in enumerate(enc.word_ids):
        if j is not None and j not in scores:
            begin, inside = probs[i]
            scores[j] = (float(begin + inside), bool(begin > inside))
    assert len(scores) == len(tokens)
    return spans(text, tokens, scores), len(enc.ids)


def worker_scores(model, text):
    # Diagnostic using the unmodified image worker on text tokens instead of
    # OCR words. Its uppercase gate may skip rows, and it uses short chunks.
    tokens = list(WORD.finditer(text))
    rows = [[]]
    prev = 0
    for j, m in enumerate(tokens):
        if re.search(r'[\n\r\u2028\u2029]', text[prev:m.start()]):
            rows.append([])
        rows[-1].append(dict(index=j, text=m.group()))
        prev = m.end()
    status, _, _ = model.score(rows)
    if status not in ('model', 'idle'):
        raise RuntimeError('Unexpected worker fallback')
    scores = {w['index']: (w.get('person', 0), False) for row in rows for w in row}
    return spans(text, tokens, scores), status


def spans(text, tokens, scores):
    # Decode person probabilities without using dictionaries or answer labels.
    u = as_utf16(text)
    result = []
    end = None
    for i, token in enumerate(tokens):
        confidence, begins = scores[i]
        if confidence < 0.50 or not any(c.isalnum() for c in token.group()):
            continue
        if end is not None and not begins and GAP.fullmatch(text[end:token.start()]):
            h = result[-1]
            h['end'] = u[token.end()]
            h['confidence'] = min(h['confidence'], confidence)
        else:
            result.append(dict(kind='name', start=u[token.start()], end=u[token.end()],
                               confidence=confidence))
        end = token.end()
    return result


def key(h):
    return h['start'], h['end'], h['kind']


def overlap(a, b):
    return a['start'] < b['end'] and b['start'] < a['end']


def combine(rules, ai, worker):
    default = [h for h in rules if h['tier'] != 'low']
    optional = {key(h) for h in rules if h['tier'] == 'low' and h['kind'] == 'name'}
    confirmed = {key(h) for h in ai}
    # No default is removed or shortened. Only add new spans when every
    # contributing token passed 0.90 or an optional rule agrees exactly.
    extra = [a for a in ai if (key(a) in optional or a['confidence'] >= .90)
             and not any(overlap(a, h) for h in default)]
    hybrid = sorted(default + extra, key=key)
    # A stricter comparison: require agreement on name boundaries.
    agreement = [h for h in rules if
                 (h['kind'] != 'name' and h['tier'] != 'low') or key(h) in confirmed]
    # Exploratory variants after the first comparison. Keep the default
    # selection intact when promoting only exact rule + AI agreement.
    promote = [h for h in rules if h['tier'] != 'low' or key(h) in confirmed]
    worker_extra = [a for a in worker if (key(a) in optional or a['confidence'] >= .90)
                    and not any(overlap(a, h) for h in default)]
    return dict(zip(MODES, [default, ai, hybrid, agreement, rules, worker,
                            promote, sorted(default + worker_extra, key=key)], strict=True))


def run():
    data = list(fixtures())
    assert len(data) == 180
    config = read(MODEL / 'config.json')
    model = People()
    start = perf_counter()
    model.load()
    load_seconds = perf_counter() - start
    assert model.session.get_providers() == ['CPUExecutionProvider']
    # Same model, no 96-token truncation for full-text inference.
    model.tokenizer.no_truncation()
    documents = []
    lengths = []
    start = perf_counter()
    for suite, doc, text, rules in data:
        ai, count = infer(model, text)
        lengths.append(count)
        documents.append(dict(suite=suite, file=doc['file'], lang=doc['lang'],
                              units=as_utf16(text)[-1], labels=doc['labels'], ai=ai, rules=rules))
    seconds = perf_counter() - start
    model.tokenizer.enable_truncation(max_length=96)
    statuses = Counter()
    for item, (_, _, text, _) in zip(documents, data, strict=True):
        worker, status = worker_scores(model, text)
        statuses[status] += 1
        item['outputs'] = combine(item.pop('rules'), item.pop('ai'), worker)
        valid = set(as_utf16(text))
        for hits in [item['labels'], *item['outputs'].values()]:
            end = 0
            for h in sorted(hits, key=key):
                assert h['start'] in valid and h['end'] in valid
                assert end <= h['start'] < h['end']
                end = h['end']
    print('Model', config['_name_or_path'], 'CPU, ONNX', onnxruntime.__version__,
          'tokenizers', tokenizers.__version__, 'max tokens', max(lengths), 'documents', len(data))
    print('Load seconds %.3f, full text %.3fs, worker status' % (load_seconds, seconds), dict(statuses))
    return documents, max(lengths), statuses

def measure(data, mode, names=False):
    s = Counter()
    for d in data:
        targets = [h for h in d['labels'] if h['kind'] != 'keep' and (not names or h['kind'] == 'name')]
        controls = [h for h in d['labels'] if h['kind'] == 'keep']
        hits = [h for h in d['outputs'][mode] if not names or h['kind'] == 'name']
        exact = len(set(map(key, targets)) & set(map(key, hits)))
        bad = False
        for t in targets:
            covered = sum(max(0, min(h['end'], t['end']) - max(h['start'], t['start'])) for h in hits)
            full = covered == t['end'] - t['start']
            bad |= not full
            s['hidden' if full else 'partial' if covered else 'visible'] += 1
        s.update(documents=1, targets=len(targets), predictions=len(hits), exact=exact,
                 extra=sum(not any(overlap(t, h) for t in targets) for h in hits),
                 controls=len(controls), touched=sum(any(overlap(c, h) for h in hits) for c in controls),
                 unsafe=int(bad), perfect=int(exact == len(hits) == len(targets)),
                 clean=int(not targets and not hits), negatives=int(not targets))
    assert s['hidden'] + s['partial'] + s['visible'] == s['targets']
    return s


def group(data, suite):
    return [d for d in data if suite == 'All' or d['suite'] == suite]


def summary(data):
    for names in (False, True):
        for suite in ['All', 'P041']:
            print(suite, 'names' if names else 'all categories',
                  'exact targets predictions extra hidden partial visible unsafe touched perfect')
            for mode in MODES:
                s = measure(group(data, suite), mode, names)
                print(mode, *[s[k] for k in 'exact targets predictions extra hidden partial visible unsafe touched perfect'.split()])

def pct(a, b):
    return f'{100*a/b:.1f}%' if b else '—'


def table(headers, body):
    return '\n'.join('| ' + ' | '.join(map(str, row)) + ' |'
                     for row in [headers, ['---'] * len(headers), *body])


def results(data, names=False):
    def metric_row(mode):
        s = measure(data, mode, names)
        n, y, h = s['targets'], s['exact'], s['predictions']
        return [mode, f'{y}/{n}', pct(y, h), pct(y, n), pct(2*y, n+h),
                s['extra'], s['hidden'], s['partial'], s['visible'], s['unsafe'],
                s['touched'], s['perfect']]
    return table(['Method', 'Exact', 'Precision', 'Recall', 'F1', 'Extra', 'Hidden',
                  'Partial', 'Visible', 'Docs exposed', 'Controls hit', 'Perfect docs'],
                 [metric_row(m) for m in MODES])


def by_language(data):
    rows = []
    for lang in ['EN', 'UK', 'MIX']:
        docs = [d for d in data if d['lang'] == lang]
        for method in MODES[:4]:
            s = measure(docs, method, True)
            rows.append([lang, len(docs), method, s['targets'], s['exact'],
                         pct(s['exact'], s['predictions']), pct(s['exact'], s['targets']),
                         s['extra'], s['partial'] + s['visible']])
    return table(['Language', 'Docs', 'Method', 'Names', 'Exact', 'Precision', 'Recall',
                  'Extra', 'Exposed names'], rows)


def per_file(data):
    rows = []
    for d in data:
        link = f"[{d['suite']}/{d['file']}](../PrivacyBro-Text-{d['suite']}/{d['file']})"
        row = [link, d['lang']]
        for m in MODES[:4]:
            s = measure([d], m, True)
            row.append(f"{s['exact']}/{s['targets']} +{s['extra']}")
        rows.append(row)
    return table(['Document', 'Language', *MODES[:4]], rows)


def changes(data):
    added = Counter()
    for d in data:
        outputs = d['outputs']
        rules = set(map(key, outputs['Rules']))
        hybrid = set(map(key, outputs['Hybrid']))
        assert rules <= hybrid
        targets = [t for t in d['labels'] if t['kind'] != 'keep']
        for h in outputs['Hybrid']:
            if key(h) in rules:
                continue
            result = 'exact' if key(h) in set(map(key, targets)) else (
                'overlap' if any(overlap(t, h) for t in targets) else 'extra')
            added[result] += 1
    return added

def reports(data, longest, statuses):
    assert len(data) == statuses['model'] == 180
    for suite, expected in [('P039', 90), ('P040', 82), ('P041', 212)]:
        assert measure(group(data, suite), 'Rules')['exact'] == expected
    assert measure(data, 'Rules')['targets'] == 485
    assert measure(data, 'Rules', True)['targets'] == 190
    added = changes(data)
    report = ['# P042 · Offline comparison on 180 frozen documents',
        'The eight-category test has 485 target occurrences, including 190 names. The rules are the current P040 desktop text detector. The AI uses the local screenshot person model directly on text. No OCR was needed.',
        '## All eight categories', results(data),
        '## Names only', results(data, True),
        'Only name predictions count in this table. For example a name guessed inside an email counts as an extra name here, and as a boundary or category error in the all-category table.',
        '## How to read the scores',
        'Exact matches require both original UTF-16 boundaries and the correct category. Precision is exact matches divided by predictions. Recall is exact matches divided by targets. F1 is their harmonic mean. Extra means no overlap with a target. Hidden includes full coverage under an incorrect category or wider span. Partial leaves some characters visible. Visible means no coverage. Docs exposed counts documents with any partial or visible target. Controls hit counts annotated items that should stay visible. Perfect docs require exact agreement, including negatives.',
        '## Methods fixed before the first comparison',
        '- **Rules** uses the high and medium tiers selected by the app. **Rules with suggestions** also selects every low-tier guess.',
        '- **AI** runs the local person recognizer on the complete document with the same CPU loader and first-subtoken scoring as the screenshot worker. Only people map to a supported PrivacyBro category. The model has no email, phone, card, IBAN, passport, identity or tax labels. The other model classes remain unused.',
        '- **Hybrid** preserves every default result. It adds an AI name if its boundaries agree exactly with a low-tier rule name or every word has person score at least 0.90. Additions may not overlap a default. This produced '+str(added['exact'])+' exact additions, '+str(added['overlap'])+' other overlaps and '+str(added['extra'])+' unrelated additions.',
        '- **Agreement** keeps default non-name results and requires exact agreement between AI and any rule tier for every name. This can remove correct defaults.',
        '- **Worker scores** calls the existing People.score on each document with plain-text tokens standing in for OCR words. The worker limits chunks to 20 words, applies its capitalization gate and can truncate at 96 subtokens. It returned model status on all 180 documents. The worker returns combined person confidence, so this variant merges adjacent positive words without begin tags.',
        '## Exploratory follow-ups after seeing the first results',
        '- **Confirm only** retains the defaults and promotes only low-tier names that AI matches exactly. **Worker hybrid** repeats the additive hybrid using the short-context worker scores. Neither was evaluated on a new holdout.',
        '## Reproducibility',
        'The model is '+read(MODEL / 'config.json')['_name_or_path']+' in worker/ner/model_quantized.onnx. SHA-256 is '+digest(MODEL/'model_quantized.onnx')+'. ONNX Runtime '+onnxruntime.__version__+' on CPU, tokenizers '+tokenizers.__version__+'. The text adapter retains internal hyphens and apostrophes, splits punctuation, and never joins words across a line break. The first subtoken must score at least 0.50 for B-PER plus I-PER. In the full-document variant a stronger begin tag starts a new name. The longest document encoded to '+str(longest)+' tokens, below the 512 limit. No full document was truncated.',
        'Run .venv/Scripts/python.exe -B scripts/benchmark_p042.py --verify to replay the original AI comparison against rules-before.json, the frozen output captured before implementation. For the current scanner, see [implemented results](AFTER.md). The audit file contains only categories and offsets for the fictional documents.',
        'P039 and P040 were used for previous tuning. P041 was unseen at its first rules run and informed this experiment. All labels are synthetic, with no independent human scoring. These results describe this corpus only.']
    for suite in ['P041', 'P039', 'P040']:
        docs = group(data, suite)
        report += ['## '+suite+' · all categories', results(docs),
                   '### '+suite+' · names only', results(docs, True)]
    report += ['## Name scores by document language',
               'UK denotes Ukrainian, EN English and MIX mixed-language documents. These groups use the document language, not the spelling of individual names.',
               by_language(data), '[Per-document comparisons](DOCUMENTS.md)']
    details = ['# P042 · Names by document',
               'Each cell shows exact names / expected names, followed by the number of extra name predictions. Partial matches reduce the exact count. Open any numbered link to review the original fabricated document.',
               per_file(data)]
    audit = [dict(suite=d['suite'], file=d['file'],
                  outputs={m: [key(h) for h in hits] for m, hits in d['outputs'].items()})
             for d in data]
    return {'RESULTS.md': '\n\n'.join(report)+'\n', 'DOCUMENTS.md': '\n\n'.join(details)+'\n',
            'predictions.json': json.dumps(audit, separators=(',', ':'))+'\n'}


if __name__ == '__main__':
    data, longest, statuses = run()
    summary(data)
    outputs = reports(data, longest, statuses)
    if '--record' in sys.argv:
        OUT.mkdir(exist_ok=True)
        for file, content in outputs.items():
            with (OUT / file).open('x', encoding='utf8', newline='\n') as stream:
                stream.write(content)
    elif '--verify' in sys.argv:
        for file, content in outputs.items():
            assert (OUT / file).read_text(encoding='utf8') == content, file
        print('All predictions and tables reproduced.')


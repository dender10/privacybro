# P062 · Three-model screenshot filter

**Keep the filter offline.** It removed 37.5% of default false alarms without losing any protected pixels on this batch. But 47 screens still had false alerts, and an extra Python process is expensive for a tray utility.

| 100 screenshots | Current | Combined |
|---|---:|---:|
| Default false alarms | 96 | 60 |
| Default false alarms on 50 guest screens | 77 | 50 |
| False alarms including optional suggestions | 100 | 64 |
| Screens with a default false alarm | 51 | 47 |
| Fully covered names | 47/50 | 47/50 |
| Fully covered emails | 48/50 | 48/50 |
| Estimated warm median | 1267.3 ms | 1277.3 ms |
| Estimated warm P95 | 2560.3 ms | 2571.0 ms |
| Estimated median working set | 276.7 MiB | 391.4 MiB |

All false alarms were name masks. Neither setup produced partial coverage or recovered the five missed fields through optional suggestions. Both missed names in [016](016.png), [032](032.png) and [073](073.png), and emails in [017](017.png) and [036](036.png). All 100 image pairs retained identical target ink counts at both tiers.

On Windows 10 with an Intel Core i5-8250U, 147 existing proposals on 90 screens were scored. The median paired extra cost was 9.44 ms including extraction (P95 18.90 ms). The difference between separately calculated medians is 9.92 ms. Loading all three models including library imports took 6.32 s once in the test process, excluding interpreter and NumPy startup. The scorer used 114.7 MiB. A lighter implementation needs its own benchmark.

## Where the change came from

| App type, ten renders each | Default false alarms | After |
|---|---:|---:|
| Reading | 7 | 5 |
| Photography | 12 | 11 |
| Release planning | 6 | 5 |
| Trails | 8 | 6 |
| Courses | 6 | 5 |
| Music | 6 | 6 |
| Recipes | 15 | 3 |
| File sharing | 20 | 5 |
| Shopping | 7 | 7 |
| Calendar | 9 | 7 |

Recipes and file sharing account for 27 of 36 removals. These are also the only Ukrainian templates. Language and layout effects cannot be separated. The remaining eight app types improved from 61 to 52. There were 28 distinct name combinations across the 50 profiles. Broader testing is needed before suppressing real alerts.

## What was tested

[100 fabricated screenshots](manifest.json) cover reading, photography, release planning, trails, courses, music, recipes, file sharing, shopping and calendars. Each app has five layouts with a guest and a signed-in variant. There are 80 English and 20 Ukrainian screens, including dark and light themes. Each signed-in variant contains one invented name and one reserved-domain email address. Example screens include [the reading list](001.png), [the preset library](012.png) and [file sharing](018.png).

All 100 PNG hashes are distinct. None matched the previous 260 clean screenshots. They share rendering helpers with older suites. Reused layouts and repeated names limit independence. These are synthetic browser renders, not real customer data.

### Frozen decision rule

The offline scanner uses the same rules and OCR as the current application. P060 numeric features are extracted after final masks. For each existing name mask with matching features, keep the mask if **any** of the three P061 screenshot models reaches its original validation cutoff. Leave every other category and unmatched mask alone. No retraining or threshold changes. The scoring script verifies local P061 artifact hashes. Only use trusted local artifacts and a trusted P061 report.

### How to read the measurements

* **Default** includes high and medium tiers. **All** includes optional suggestions. A false alarm is a mask that covers no target ink. A partial match is counted separately. Full field coverage requires every changed pixel of that field to be covered by the union of the masks. An overly broad mask touching a target can escape the false alarm count.
* A second render with the two fields hidden provides the reference ink. A four-pixel margin around each DOM text rectangle captures overhanging glyphs. The evaluator verifies that all differing pixels are assigned. No recognized text is saved.
* One cold scan is excluded. Each image uses one shared warm scanner measurement. Subtract the timed feature pass for the current estimate. Add the median of five warm Python scoring calls to the instrumented scan for the combined estimate. Calls include assembling model inputs and skip inference when there is no eligible name. No additional OCR pass, desktop UI, process communication or startup is included.
* RAM is the sum of Windows working sets of the Rust benchmark and its Python worker sampled after each scan. The combined estimate adds the separately measured working set of the full Python scorer after replay, including dependencies and numeric test data. This can double-count shared pages. These are component estimates, not simultaneous app measurements or peak usage.

### Reproduce locally

Use the existing Windows development environment, Edge, offline Rust toolchain, OCR assets and the trusted P061 environment and model files. Run sequentially from the project root. The benchmark reuses the temporary P052 build folder.

```powershell
node scripts/p062.mjs
.venv/Scripts/python.exe -B scripts/build_p062.py
.venv/Scripts/python.exe -B scripts/scan_p062.py
.checks/p061-venv/Scripts/python.exe -B scripts/score_p062.py
.venv/Scripts/python.exe -B scripts/evaluate_p062.py
```

[Per-screen results](results.json) · [Lucide license](Lucide-LICENSE.txt)

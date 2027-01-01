# P059 · Fresh interface benchmark

[Switch between the two scans](index.html)

The 100 synthetic screens contain no private data. Eighty were available for development. Four different layouts with five cases each were held out. All 100 PNGs are identical across runs. Each false positive is one proposed mask, regardless of how many lines it spans.

| Group | Screens | All flags | Screens flagged | Quick Review flags | Quick Review screens flagged |
|---|---:|---:|---:|---:|---:|
| All | 100 | 63 → 8 | 32 → 6 | 61 → 6 | 30 → 4 |
| dev | 80 | 53 → 0 | 26 → 0 | 53 → 0 | 26 → 0 |
| holdout | 20 | 10 → 8 | 6 → 6 | 8 → 6 | 4 → 4 |
| en | 50 | 12 → 2 | 7 → 2 | 10 → 0 | 5 → 0 |
| uk | 50 | 51 → 6 | 25 → 4 | 51 → 6 | 25 → 4 |
| app | 50 | 19 → 1 | 11 → 1 | 19 → 1 | 11 → 1 |
| web | 50 | 44 → 7 | 21 → 5 | 42 → 5 | 19 → 3 |

## Where the errors remain

The development set went from 53 false positives to zero. On the held-out layouts, ten flags fell to eight. The same six screens still triggered a flag. Seven remaining flags were on the basket pages and one was in a converter window. All were classified as names. The layouts share some controls, so these 20 samples are a limited check of generalization.

## Precision, recall and F1

The screenshot scores combine 153 labeled screenshots, 160 previous clean screens and 100 new ones. An empty test set of private fields alone cannot measure recall. Each field counts once when the correct type covers all its measured pixels, even when it needs multiple boxes. An unmatched mask counts as a false positive. Text hits require matching offsets and category. Quick Review includes high and medium confidence. All includes optional suggestions. Precision = TP / (TP + FP), recall = TP / (TP + FN), F1 = 2 × TP / (2 × TP + FP + FN). Each repeated text prediction counts independently. Both runs kept the same labeled field coverage.

| Input | Version | Mode | TP | FP | FN | Precision | Recall | F1 |
|---|---|---|---:|---:|---:|---:|---:|---:|
| 413 screens | P058 | Quick Review | 784 | 61 | 45 | 92.78% | 94.57% | 93.67% |
| 413 screens | P059 | Quick Review | 784 | 6 | 45 | 99.24% | 94.57% | 96.85% |
| 540 texts | Both | Quick Review | 1039 | 2 | 41 | 99.81% | 96.20% | 97.97% |
| 413 screens | P058 | All | 829 | 90 | 0 | 90.21% | 100.00% | 94.85% |
| 413 screens | P059 | All | 829 | 35 | 0 | 95.95% | 100.00% | 97.93% |
| 540 texts | Both | All | 1064 | 66 | 16 | 94.16% | 98.52% | 96.29% |

## Scanner performance

Windows 10, Intel(R) Core(TM) i5-8250U CPU @ 1.60GHz

Each run starts a release scanner, warms it once and scans the same 100 PNGs in order. Times include recognition and rules, excluding file reads and the desktop UI. Memory is the sum of the scanner and worker working sets sampled after each request. Shared pages may be counted twice. The maximum is a sample, not a continuous peak. Single runs are sensitive to background activity.

| Version | Cold scan | Median | P95 | Median Rust rules | Median memory | Max sampled memory |
|---|---:|---:|---:|---:|---:|---:|
| P058 | 12170 ms | 717 ms | 1344 ms | 1.63 ms | 272.4 MiB | 281.4 MiB |
| P059 | 3645 ms | 675 ms | 1313 ms | 1.65 ms | 271.8 MiB | 281.3 MiB |

## Reproduction

From the project root on Windows, use the existing project dependencies. The initial run used `scripts/p059.py before` with the frozen P058 scanner. Use the following commands for the new version.

```powershell
.venv/Scripts/python.exe -B scripts/p059.py after
.venv/Scripts/python.exe -B scripts/verify_p059.py
.venv/Scripts/python.exe -B scripts/p059_report.py
node scripts/p058-report.mjs --p059
```

Reruns validate masks and preserve the original timing samples. The scenes use fictional examples, local HTML and Lucide icons. The generator is `node scripts/p059.mjs --generate`. Browser and font changes can affect rendering. These results cannot predict the error rate on live apps.

The holdout remains a record of the first comparison. After inspecting its errors, treat it as a regression set for future work and choose new layouts for an independent evaluation.

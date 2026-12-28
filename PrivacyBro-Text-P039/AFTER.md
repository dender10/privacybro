# P039 · Plain text regression

Thirty fictional documents, labelled before the first run. See the [original baseline](RESULTS.md) for the comparison. Open a numbered link below to copy a document. Each repeated occurrence counts separately.

| Selection | Exact | Recall | Precision | Fully covered | Extra | Controls clear | Perfect documents | Clean negatives |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Default | 90/90 | 100.0% | 100.0% | 90 | 0 | 36/36 | 30/30 | 5/5 |
| All suggestions | 90/90 | 100.0% | 100.0% | 90 | 0 | 36/36 | 30/30 | 5/5 |

Exact requires the correct category and both boundaries. Precision divides exact matches by all predictions. Fully covered counts a target contained in one prediction regardless of category or excess masking. Extra counts predictions with no target overlap. A partial match or wrong category hurts exact precision and recall. A perfect document has exactly the intended predictions. All suggestions includes every low-tier guess, even incorrect ones.

| Category | Targets | Default exact | All exact |
|---|---:|---:|---:|
| name | 35 | 35 | 35 |
| phone | 14 | 14 | 14 |
| email | 21 | 21 | 21 |
| card | 4 | 4 | 4 |
| tax | 5 | 5 | 5 |
| iban | 3 | 3 | 3 |
| passport | 4 | 4 | 4 |
| identity | 4 | 4 | 4 |

| File | Language | Scenario | Targets | Default exact | All exact | Extra default / all |
|---|---|---|---:|---:|---:|---:|
| [01](01.txt) | EN | Venue change | 5 | 5 | 5 | 0 / 0 |
| [02](02.txt) | UK | Library reservation | 3 | 3 | 3 | 0 / 0 |
| [03](03.txt) | EN | Corrected mailing list | 5 | 5 | 5 | 0 / 0 |
| [04](04.txt) | UK | School trip | 4 | 4 | 4 | 0 / 0 |
| [05](05.txt) | EN | Lost property | 3 | 3 | 3 | 0 / 0 |
| [06](06.txt) | EN | Duplicate payment | 3 | 3 | 3 | 0 / 0 |
| [07](07.txt) | UK | Invoice details | 3 | 3 | 3 | 0 / 0 |
| [08](08.txt) | EN | Payroll correction | 3 | 3 | 3 | 0 / 0 |
| [09](09.txt) | UK | Cash machine dispute | 3 | 3 | 3 | 0 / 0 |
| [10](10.txt) | MIX | Reimbursement | 3 | 3 | 3 | 0 / 0 |
| [11](11.txt) | EN | Router replacement | 2 | 2 | 2 | 0 / 0 |
| [12](12.txt) | UK | Parcel locker | 3 | 3 | 3 | 0 / 0 |
| [13](13.txt) | EN | Account recovery | 3 | 3 | 3 | 0 / 0 |
| [14](14.txt) | MIX | Flight ticket | 4 | 4 | 4 | 0 / 0 |
| [15](15.txt) | UK | Repair booking | 3 | 3 | 3 | 0 / 0 |
| [16](16.txt) | EN | Scholarship form | 3 | 3 | 3 | 0 / 0 |
| [17](17.txt) | UK | Dormitory check-in | 4 | 4 | 4 | 0 / 0 |
| [18](18.txt) | EN | Internship referral | 5 | 5 | 5 | 0 / 0 |
| [19](19.txt) | UK | HR onboarding | 4 | 4 | 4 | 0 / 0 |
| [20](20.txt) | MIX | Exchange enrollment | 3 | 3 | 3 | 0 / 0 |
| [21](21.txt) | MIX | Shift swap | 5 | 5 | 5 | 0 / 0 |
| [22](22.txt) | MIX | Delivery notes | 3 | 3 | 3 | 0 / 0 |
| [23](23.txt) | MIX | Support handoff | 4 | 4 | 4 | 0 / 0 |
| [24](24.txt) | MIX | ID verification | 4 | 4 | 4 | 0 / 0 |
| [25](25.txt) | MIX | Trip expenses chat | 5 | 5 | 5 | 0 / 0 |
| [26](26.txt) | EN | Maintenance notice | 0 | 0 | 0 | 0 / 0 |
| [27](27.txt) | UK | Reading room hours | 0 | 0 | 0 | 0 / 0 |
| [28](28.txt) | EN | Inventory export | 0 | 0 | 0 | 0 / 0 |
| [29](29.txt) | UK | Public event | 0 | 0 | 0 | 0 / 0 |
| [30](30.txt) | MIX | Release summary | 0 | 0 | 0 | 0 / 0 |

## Differences from the key

No differences.

## Scope

Files 01–05 cover correspondence, 06–10 finance, 11–15 support, 16–20 applications and employment, 21–25 mixed chat and 26–30 documents without sensitive targets. Addresses are outside the eight categories. File 22 deliberately revisits a previously reported address. Odd files use CRLF, even files LF. Keep controls include dates, amounts, addresses and operational identifiers.

The production TypeScript replacement function matched an independent right-to-left replacement for all 60 outputs. This checks preservation outside predicted ranges, not whether the choices were correct. No clipboard or UI was exercised. These AI-authored cases and labels have no independent human scoring and do not estimate real-world accuracy.

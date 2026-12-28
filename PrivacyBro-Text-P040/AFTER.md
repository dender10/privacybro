# P040 · Plain text regression

Thirty fictional documents, labelled before the first run. See the [original baseline](RESULTS.md) for the comparison. Open a numbered link below to copy a document. Each repeated occurrence counts separately.

| Selection | Exact | Recall | Precision | Fully covered | Extra | Controls clear | Perfect documents | Clean negatives |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Default | 82/82 | 100.0% | 100.0% | 82 | 0 | 52/52 | 30/30 | 6/6 |
| All suggestions | 82/82 | 100.0% | 100.0% | 82 | 0 | 52/52 | 30/30 | 6/6 |

Exact requires the correct category and both boundaries. Precision divides exact matches by all predictions. Fully covered counts a target contained in one prediction regardless of category or excess masking. Extra counts predictions with no target overlap. A partial match or wrong category hurts exact precision and recall. A perfect document has exactly the intended predictions. All suggestions includes every low-tier guess, even incorrect ones.

| Category | Targets | Default exact | All exact |
|---|---:|---:|---:|
| name | 33 | 33 | 33 |
| email | 16 | 16 | 16 |
| passport | 6 | 6 | 6 |
| phone | 11 | 11 | 11 |
| iban | 3 | 3 | 3 |
| card | 3 | 3 | 3 |
| tax | 5 | 5 | 5 |
| identity | 5 | 5 | 5 |

| File | Language | Scenario | Targets | Default exact | All exact | Extra default / all |
|---|---|---|---:|---:|---:|---:|
| [01](01.txt) | EN | Festival programme | 3 | 3 | 3 | 0 / 0 |
| [02](02.txt) | UK | Archive request | 3 | 3 | 3 | 0 / 0 |
| [03](03.txt) | EN | Podcast transcript | 2 | 2 | 2 | 0 / 0 |
| [04](04.txt) | UK | Volunteer rota | 5 | 5 | 5 | 0 / 0 |
| [05](05.txt) | MIX | Museum loan | 4 | 4 | 4 | 0 / 0 |
| [06](06.txt) | EN | Calendar export | 4 | 4 | 4 | 0 / 0 |
| [07](07.txt) | MIX | Help desk JSON | 3 | 3 | 3 | 0 / 0 |
| [08](08.txt) | EN | Voicemail to dispatch | 2 | 2 | 2 | 0 / 0 |
| [09](09.txt) | UK | Forwarded appeal | 4 | 4 | 4 | 0 / 0 |
| [10](10.txt) | EN | Conference badge CSV | 6 | 6 | 6 | 0 / 0 |
| [11](11.txt) | UK | International transfer | 2 | 2 | 2 | 0 / 0 |
| [12](12.txt) | EN | Merchant chargeback | 2 | 2 | 2 | 0 / 0 |
| [13](13.txt) | MIX | Contractor ledger | 4 | 4 | 4 | 0 / 0 |
| [14](14.txt) | UK | Payroll amendment | 3 | 3 | 3 | 0 / 0 |
| [15](15.txt) | EN | Gift reimbursement | 3 | 3 | 3 | 0 / 0 |
| [16](16.txt) | MIX | Lost wallet | 4 | 4 | 4 | 0 / 0 |
| [17](17.txt) | EN | Visa amendment | 3 | 3 | 3 | 0 / 0 |
| [18](18.txt) | UK | Examination register | 3 | 3 | 3 | 0 / 0 |
| [19](19.txt) | MIX | Access audit | 3 | 3 | 3 | 0 / 0 |
| [20](20.txt) | EN | Secure upload checklist | 3 | 3 | 3 | 0 / 0 |
| [21](21.txt) | MIX | Emergency contacts | 5 | 5 | 5 | 0 / 0 |
| [22](22.txt) | EN | Wedding invitation edits | 4 | 4 | 4 | 0 / 0 |
| [23](23.txt) | UK | Courier message | 2 | 2 | 2 | 0 / 0 |
| [24](24.txt) | MIX | Programme subtitles | 5 | 5 | 5 | 0 / 0 |
| [25](25.txt) | EN | Machine telemetry | 0 | 0 | 0 | 0 / 0 |
| [26](26.txt) | UK | Tram timetable | 0 | 0 | 0 | 0 / 0 |
| [27](27.txt) | MIX | Stock export | 0 | 0 | 0 | 0 / 0 |
| [28](28.txt) | EN | Theatre listings | 0 | 0 | 0 | 0 / 0 |
| [29](29.txt) | UK | Public tender | 0 | 0 | 0 | 0 / 0 |
| [30](30.txt) | MIX | Release checklist | 0 | 0 | 0 | 0 / 0 |

## Differences from the key

No differences.

## Scope

Files 01–24 mix transcripts, forms, structured exports, banking, identity and correspondence. Files 25–30 are negative controls. The labels cover names as printed, including initials and particles. Controls include operational IDs, places, headings and amounts. Odd files use CRLF, even files LF.

The production TypeScript replacement function matched an independent right-to-left replacement for all 60 outputs. This checks preservation outside predicted ranges, not whether the choices were correct. No clipboard or UI was exercised. These AI-authored cases and labels have no independent human scoring and do not estimate real-world accuracy.

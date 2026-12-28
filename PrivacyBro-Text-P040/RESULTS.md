# P040 · Unfamiliar plain text baseline

First run of the P039 rules on 30 new fictional documents. Each repeated occurrence counts separately. The numbered links open the original text.

| Selection | Exact | Recall | Precision | Fully covered | Extra | Controls clear | Perfect documents | Clean negatives |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Default | 49/82 | 59.8% | 79.0% | 53 | 9 | 43/52 | 10/30 | 4/6 |
| All suggestions | 69/82 | 84.1% | 71.1% | 74 | 23 | 33/52 | 9/30 | 1/6 |

Exact requires the correct category and both boundaries. Precision divides exact matches by all predictions. Fully covered counts a target contained in one prediction regardless of category or excess masking. Extra counts predictions with no target overlap. A partial match or wrong category hurts exact precision and recall. A perfect document has exactly the intended predictions. All suggestions includes every low-tier guess, even incorrect ones.

| Category | Targets | Default exact | All exact |
|---|---:|---:|---:|
| name | 33 | 9 | 29 |
| email | 16 | 16 | 16 |
| passport | 6 | 3 | 3 |
| phone | 11 | 10 | 10 |
| iban | 3 | 3 | 3 |
| card | 3 | 3 | 3 |
| tax | 5 | 1 | 1 |
| identity | 5 | 4 | 4 |

| File | Language | Scenario | Targets | Default exact | All exact | Extra default / all |
|---|---|---|---:|---:|---:|---:|
| [01](01.txt) | EN | Festival programme | 3 | 1 | 1 | 0 / 0 |
| [02](02.txt) | UK | Archive request | 3 | 2 | 2 | 0 / 0 |
| [03](03.txt) | EN | Podcast transcript | 2 | 0 | 2 | 0 / 1 |
| [04](04.txt) | UK | Volunteer rota | 5 | 2 | 5 | 0 / 0 |
| [05](05.txt) | MIX | Museum loan | 4 | 1 | 4 | 0 / 1 |
| [06](06.txt) | EN | Calendar export | 4 | 2 | 4 | 0 / 1 |
| [07](07.txt) | MIX | Help desk JSON | 3 | 3 | 3 | 1 / 1 |
| [08](08.txt) | EN | Voicemail to dispatch | 2 | 2 | 2 | 0 / 0 |
| [09](09.txt) | UK | Forwarded appeal | 4 | 4 | 4 | 1 / 1 |
| [10](10.txt) | EN | Conference badge CSV | 6 | 4 | 4 | 2 / 2 |
| [11](11.txt) | UK | International transfer | 2 | 2 | 2 | 0 / 0 |
| [12](12.txt) | EN | Merchant chargeback | 2 | 2 | 2 | 0 / 0 |
| [13](13.txt) | MIX | Contractor ledger | 4 | 0 | 2 | 0 / 0 |
| [14](14.txt) | UK | Payroll amendment | 3 | 1 | 2 | 0 / 0 |
| [15](15.txt) | EN | Gift reimbursement | 3 | 3 | 3 | 1 / 1 |
| [16](16.txt) | MIX | Lost wallet | 4 | 2 | 4 | 0 / 1 |
| [17](17.txt) | EN | Visa amendment | 3 | 3 | 3 | 0 / 0 |
| [18](18.txt) | UK | Examination register | 3 | 2 | 2 | 0 / 1 |
| [19](19.txt) | MIX | Access audit | 3 | 2 | 3 | 0 / 0 |
| [20](20.txt) | EN | Secure upload checklist | 3 | 0 | 0 | 1 / 1 |
| [21](21.txt) | MIX | Emergency contacts | 5 | 3 | 4 | 0 / 0 |
| [22](22.txt) | EN | Wedding invitation edits | 4 | 4 | 4 | 0 / 1 |
| [23](23.txt) | UK | Courier message | 2 | 2 | 2 | 0 / 0 |
| [24](24.txt) | MIX | Programme subtitles | 5 | 2 | 5 | 0 / 0 |
| [25](25.txt) | EN | Machine telemetry | 0 | 0 | 0 | 1 / 2 |
| [26](26.txt) | UK | Tram timetable | 0 | 0 | 0 | 0 / 2 |
| [27](27.txt) | MIX | Stock export | 0 | 0 | 0 | 2 / 3 |
| [28](28.txt) | EN | Theatre listings | 0 | 0 | 0 | 0 / 3 |
| [29](29.txt) | UK | Public tender | 0 | 0 | 0 | 0 / 0 |
| [30](30.txt) | MIX | Release checklist | 0 | 0 | 0 | 0 / 1 |

## Differences from the key

Offsets count UTF-16 units from zero, excluding the end. Unchecked means the correct match was available as a suggestion.

- 01 · name 65–81 → missed · name 118–129 → missed
- 02 · passport 132–141 → missed
- 03 · name 53–68 → unchecked · name 78–93 → unchecked · extra name 161–171 (low)
- 04 · name 33–42 → unchecked · name 69–80 → unchecked · name 126–135 → unchecked
- 05 · name 57–69 → unchecked · name 101–113 → unchecked · name 125–131 → unchecked · extra name 0–10 (low)
- 06 · name 57–67 → unchecked · name 110–116 → unchecked · extra name 21–34 (low)
- 07 · extra phone 148–158 (high)
- 09 · extra phone 185–195 (medium)
- 10 · name 46–57 → missed · name 102–108 → missed · extra phone 34–44 (medium) · extra phone 90–100 (medium)
- 13 · name 20–28 → unchecked · tax 29–39 → phone 29–39 (medium) · name 50–63 → unchecked · tax 64–74 → phone 64–74 (medium)
- 14 · name 38–52 → unchecked · tax 58–68 → phone 58–68 (medium)
- 15 · extra phone 171–181 (medium)
- 16 · name 75–87 → unchecked · name 115–128 → unchecked · extra phone 154–163 (low)
- 18 · passport 85–94 → missed · extra phone 106–115 (low)
- 19 · name 110–121 → unchecked
- 20 · passport 76–84 → missed · identity 97–106 → phone 97–106 (low) · tax 114–124 → phone 114–124 (high) · extra phone 136–146 (high)
- 21 · name 20–31 → unchecked · phone 33–50 → missed
- 22 · extra name 192–204 (low)
- 24 · name 22–34 → unchecked · name 70–82 → unchecked · name 121–133 → unchecked
- 25 · extra name 0–12 (low) · extra phone 33–43 (medium)
- 26 · extra name 31–43 (low) · extra name 88–104 (low)
- 27 · extra card 29–45 (high) · extra phone 56–66 (high) · extra name 86–101 (low)
- 28 · extra name 0–13 (low) · extra name 30–41 (low) · extra name 57–73 (low)
- 30 · extra name 2–17 (low)

## Scope

Files 01–24 mix transcripts, forms, structured exports, banking, identity and correspondence. Files 25–30 are negative controls. The labels cover names as printed, including initials and particles. Controls include operational IDs, places, headings and amounts. Odd files use CRLF, even files LF.

The production TypeScript replacement function matched an independent right-to-left replacement for all 60 outputs. This checks preservation outside predicted ranges, not whether the choices were correct. No clipboard or UI was exercised. These AI-authored cases and labels have no independent human scoring and do not estimate real-world accuracy.

# P042 · Implemented AI confirmation and numerical context scoring

The default now uses local number context and exact model confirmation of optional names. Scoring only simulates model failure. All includes unchecked suggestions. The before columns use the [frozen comparison](RESULTS.md).

## All 180 documents

| Mode | Exact | Precision | Recall | Hidden | Partial | Visible | Extra | Controls clear | Docs exposed | Perfect | Clean negatives |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Before | 384/485 | 91.9% | 79.2% | 388 | 3 | 94 | 27 | 250/275 | 65 | 97/180 | 22/31 |
| Scoring only | 396/485 | 98.3% | 81.6% | 396 | 3 | 86 | 4 | 274/275 | 61 | 117/180 | 31/31 |
| After | 436/485 | 98.4% | 89.9% | 436 | 3 | 46 | 4 | 274/275 | 35 | 143/180 | 31/31 |
| All before | 443/485 | 81.7% | 91.3% | 452 | 11 | 22 | 79 | 202/275 | 25 | 106/180 | 14/31 |
| All after | 455/485 | 88.5% | 93.8% | 455 | 11 | 19 | 48 | 234/275 | 23 | 128/180 | 18/31 |

| Category | Targets | Before exact | After exact | Before extra | After extra |
| --- | --- | --- | --- | --- | --- |
| name | 190 | 105 | 145 | 4 | 4 |
| email | 96 | 95 | 95 | 0 | 0 |
| phone | 64 | 64 | 64 | 22 | 0 |
| tax | 32 | 28 | 32 | 0 | 0 |
| identity | 23 | 18 | 23 | 0 | 0 |
| passport | 27 | 21 | 24 | 0 | 0 |
| iban | 29 | 29 | 29 | 0 | 0 |
| card | 24 | 24 | 24 | 1 | 0 |

## P041 challenge set

| Mode | Exact | Precision | Recall | Hidden | Partial | Visible | Extra | Controls clear | Docs exposed | Perfect | Clean negatives |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Before | 212/313 | 86.2% | 67.7% | 216 | 3 | 94 | 27 | 162/187 | 65 | 37/120 | 11/20 |
| Scoring only | 224/313 | 97.0% | 71.6% | 224 | 3 | 86 | 4 | 186/187 | 61 | 57/120 | 20/20 |
| After | 264/313 | 97.4% | 84.3% | 264 | 3 | 46 | 4 | 186/187 | 35 | 83/120 | 20/20 |
| All before | 271/313 | 73.2% | 86.6% | 280 | 11 | 22 | 79 | 114/187 | 25 | 46/120 | 3/20 |
| All after | 283/313 | 82.7% | 90.4% | 283 | 11 | 19 | 48 | 146/187 | 23 | 68/120 | 7/20 |

| Category | Targets | Before exact | After exact | Before extra | After extra |
| --- | --- | --- | --- | --- | --- |
| name | 122 | 37 | 77 | 4 | 4 |
| email | 59 | 58 | 58 | 0 | 0 |
| phone | 39 | 39 | 39 | 22 | 0 |
| tax | 22 | 18 | 22 | 0 | 0 |
| identity | 14 | 9 | 14 | 0 | 0 |
| passport | 17 | 11 | 14 | 0 | 0 |
| iban | 23 | 23 | 23 | 0 | 0 |
| card | 17 | 17 | 17 | 1 | 0 |

## P039 and P040 regression sets

| Mode | Exact | Precision | Recall | Hidden | Partial | Visible | Extra | Controls clear | Docs exposed | Perfect | Clean negatives |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Before | 172/172 | 100.0% | 100.0% | 172 | 0 | 0 | 0 | 88/88 | 0 | 60/60 | 11/11 |
| Scoring only | 172/172 | 100.0% | 100.0% | 172 | 0 | 0 | 0 | 88/88 | 0 | 60/60 | 11/11 |
| After | 172/172 | 100.0% | 100.0% | 172 | 0 | 0 | 0 | 88/88 | 0 | 60/60 | 11/11 |
| All before | 172/172 | 100.0% | 100.0% | 172 | 0 | 0 | 0 | 88/88 | 0 | 60/60 | 11/11 |
| All after | 172/172 | 100.0% | 100.0% | 172 | 0 | 0 | 0 | 88/88 | 0 | 60/60 | 11/11 |

## Verification

Checked original hashes and every labelled occurrence in both modes. No previously exact target was lost and no previously covered part of a target was exposed. The only AI changes were 40 optional names promoted to medium. Checked all 360 TypeScript replacements. Predictions contain offsets, kinds and tiers only.

Precision divides correct boundaries and categories by predictions. Recall divides the same count by targets. Extra counts predictions outside every sensitive span. Hidden includes complete coverage regardless of category. Exposed documents have at least one visible or partially visible target. Perfect documents have exactly the labelled predictions.

These are known synthetic examples used during development. New data and independent human review are still needed.

## Default selection by document

| File | Scenario | Targets | Exact before / after | Extra before / after | AI confirmations |
| --- | --- | --- | --- | --- | --- |
| [P039/01.txt](../PrivacyBro-Text-P039/01.txt) | Venue change | 5 | 5 / 5 | 0 / 0 | 0 |
| [P039/02.txt](../PrivacyBro-Text-P039/02.txt) | Library reservation | 3 | 3 / 3 | 0 / 0 | 0 |
| [P039/03.txt](../PrivacyBro-Text-P039/03.txt) | Corrected mailing list | 5 | 5 / 5 | 0 / 0 | 0 |
| [P039/04.txt](../PrivacyBro-Text-P039/04.txt) | School trip | 4 | 4 / 4 | 0 / 0 | 0 |
| [P039/05.txt](../PrivacyBro-Text-P039/05.txt) | Lost property | 3 | 3 / 3 | 0 / 0 | 0 |
| [P039/06.txt](../PrivacyBro-Text-P039/06.txt) | Duplicate payment | 3 | 3 / 3 | 0 / 0 | 0 |
| [P039/07.txt](../PrivacyBro-Text-P039/07.txt) | Invoice details | 3 | 3 / 3 | 0 / 0 | 0 |
| [P039/08.txt](../PrivacyBro-Text-P039/08.txt) | Payroll correction | 3 | 3 / 3 | 0 / 0 | 0 |
| [P039/09.txt](../PrivacyBro-Text-P039/09.txt) | Cash machine dispute | 3 | 3 / 3 | 0 / 0 | 0 |
| [P039/10.txt](../PrivacyBro-Text-P039/10.txt) | Reimbursement | 3 | 3 / 3 | 0 / 0 | 0 |
| [P039/11.txt](../PrivacyBro-Text-P039/11.txt) | Router replacement | 2 | 2 / 2 | 0 / 0 | 0 |
| [P039/12.txt](../PrivacyBro-Text-P039/12.txt) | Parcel locker | 3 | 3 / 3 | 0 / 0 | 0 |
| [P039/13.txt](../PrivacyBro-Text-P039/13.txt) | Account recovery | 3 | 3 / 3 | 0 / 0 | 0 |
| [P039/14.txt](../PrivacyBro-Text-P039/14.txt) | Flight ticket | 4 | 4 / 4 | 0 / 0 | 0 |
| [P039/15.txt](../PrivacyBro-Text-P039/15.txt) | Repair booking | 3 | 3 / 3 | 0 / 0 | 0 |
| [P039/16.txt](../PrivacyBro-Text-P039/16.txt) | Scholarship form | 3 | 3 / 3 | 0 / 0 | 0 |
| [P039/17.txt](../PrivacyBro-Text-P039/17.txt) | Dormitory check-in | 4 | 4 / 4 | 0 / 0 | 0 |
| [P039/18.txt](../PrivacyBro-Text-P039/18.txt) | Internship referral | 5 | 5 / 5 | 0 / 0 | 0 |
| [P039/19.txt](../PrivacyBro-Text-P039/19.txt) | HR onboarding | 4 | 4 / 4 | 0 / 0 | 0 |
| [P039/20.txt](../PrivacyBro-Text-P039/20.txt) | Exchange enrollment | 3 | 3 / 3 | 0 / 0 | 0 |
| [P039/21.txt](../PrivacyBro-Text-P039/21.txt) | Shift swap | 5 | 5 / 5 | 0 / 0 | 0 |
| [P039/22.txt](../PrivacyBro-Text-P039/22.txt) | Delivery notes | 3 | 3 / 3 | 0 / 0 | 0 |
| [P039/23.txt](../PrivacyBro-Text-P039/23.txt) | Support handoff | 4 | 4 / 4 | 0 / 0 | 0 |
| [P039/24.txt](../PrivacyBro-Text-P039/24.txt) | ID verification | 4 | 4 / 4 | 0 / 0 | 0 |
| [P039/25.txt](../PrivacyBro-Text-P039/25.txt) | Trip expenses chat | 5 | 5 / 5 | 0 / 0 | 0 |
| [P039/26.txt](../PrivacyBro-Text-P039/26.txt) | Maintenance notice | 0 | 0 / 0 | 0 / 0 | 0 |
| [P039/27.txt](../PrivacyBro-Text-P039/27.txt) | Reading room hours | 0 | 0 / 0 | 0 / 0 | 0 |
| [P039/28.txt](../PrivacyBro-Text-P039/28.txt) | Inventory export | 0 | 0 / 0 | 0 / 0 | 0 |
| [P039/29.txt](../PrivacyBro-Text-P039/29.txt) | Public event | 0 | 0 / 0 | 0 / 0 | 0 |
| [P039/30.txt](../PrivacyBro-Text-P039/30.txt) | Release summary | 0 | 0 / 0 | 0 / 0 | 0 |
| [P040/01.txt](../PrivacyBro-Text-P040/01.txt) | Festival programme | 3 | 3 / 3 | 0 / 0 | 0 |
| [P040/02.txt](../PrivacyBro-Text-P040/02.txt) | Archive request | 3 | 3 / 3 | 0 / 0 | 0 |
| [P040/03.txt](../PrivacyBro-Text-P040/03.txt) | Podcast transcript | 2 | 2 / 2 | 0 / 0 | 0 |
| [P040/04.txt](../PrivacyBro-Text-P040/04.txt) | Volunteer rota | 5 | 5 / 5 | 0 / 0 | 0 |
| [P040/05.txt](../PrivacyBro-Text-P040/05.txt) | Museum loan | 4 | 4 / 4 | 0 / 0 | 0 |
| [P040/06.txt](../PrivacyBro-Text-P040/06.txt) | Calendar export | 4 | 4 / 4 | 0 / 0 | 0 |
| [P040/07.txt](../PrivacyBro-Text-P040/07.txt) | Help desk JSON | 3 | 3 / 3 | 0 / 0 | 0 |
| [P040/08.txt](../PrivacyBro-Text-P040/08.txt) | Voicemail to dispatch | 2 | 2 / 2 | 0 / 0 | 0 |
| [P040/09.txt](../PrivacyBro-Text-P040/09.txt) | Forwarded appeal | 4 | 4 / 4 | 0 / 0 | 0 |
| [P040/10.txt](../PrivacyBro-Text-P040/10.txt) | Conference badge CSV | 6 | 6 / 6 | 0 / 0 | 0 |
| [P040/11.txt](../PrivacyBro-Text-P040/11.txt) | International transfer | 2 | 2 / 2 | 0 / 0 | 0 |
| [P040/12.txt](../PrivacyBro-Text-P040/12.txt) | Merchant chargeback | 2 | 2 / 2 | 0 / 0 | 0 |
| [P040/13.txt](../PrivacyBro-Text-P040/13.txt) | Contractor ledger | 4 | 4 / 4 | 0 / 0 | 0 |
| [P040/14.txt](../PrivacyBro-Text-P040/14.txt) | Payroll amendment | 3 | 3 / 3 | 0 / 0 | 0 |
| [P040/15.txt](../PrivacyBro-Text-P040/15.txt) | Gift reimbursement | 3 | 3 / 3 | 0 / 0 | 0 |
| [P040/16.txt](../PrivacyBro-Text-P040/16.txt) | Lost wallet | 4 | 4 / 4 | 0 / 0 | 0 |
| [P040/17.txt](../PrivacyBro-Text-P040/17.txt) | Visa amendment | 3 | 3 / 3 | 0 / 0 | 0 |
| [P040/18.txt](../PrivacyBro-Text-P040/18.txt) | Examination register | 3 | 3 / 3 | 0 / 0 | 0 |
| [P040/19.txt](../PrivacyBro-Text-P040/19.txt) | Access audit | 3 | 3 / 3 | 0 / 0 | 0 |
| [P040/20.txt](../PrivacyBro-Text-P040/20.txt) | Secure upload checklist | 3 | 3 / 3 | 0 / 0 | 0 |
| [P040/21.txt](../PrivacyBro-Text-P040/21.txt) | Emergency contacts | 5 | 5 / 5 | 0 / 0 | 0 |
| [P040/22.txt](../PrivacyBro-Text-P040/22.txt) | Wedding invitation edits | 4 | 4 / 4 | 0 / 0 | 0 |
| [P040/23.txt](../PrivacyBro-Text-P040/23.txt) | Courier message | 2 | 2 / 2 | 0 / 0 | 0 |
| [P040/24.txt](../PrivacyBro-Text-P040/24.txt) | Programme subtitles | 5 | 5 / 5 | 0 / 0 | 0 |
| [P040/25.txt](../PrivacyBro-Text-P040/25.txt) | Machine telemetry | 0 | 0 / 0 | 0 / 0 | 0 |
| [P040/26.txt](../PrivacyBro-Text-P040/26.txt) | Tram timetable | 0 | 0 / 0 | 0 / 0 | 0 |
| [P040/27.txt](../PrivacyBro-Text-P040/27.txt) | Stock export | 0 | 0 / 0 | 0 / 0 | 0 |
| [P040/28.txt](../PrivacyBro-Text-P040/28.txt) | Theatre listings | 0 | 0 / 0 | 0 / 0 | 0 |
| [P040/29.txt](../PrivacyBro-Text-P040/29.txt) | Public tender | 0 | 0 / 0 | 0 / 0 | 0 |
| [P040/30.txt](../PrivacyBro-Text-P040/30.txt) | Release checklist | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/001.txt](../PrivacyBro-Text-P041/001.txt) | Ferry cancellation | 3 | 2 / 3 | 0 / 0 | 1 |
| [P041/002.txt](../PrivacyBro-Text-P041/002.txt) | Повернення підручників | 3 | 2 / 3 | 0 / 0 | 1 |
| [P041/003.txt](../PrivacyBro-Text-P041/003.txt) | Bilingual retake | 2 | 0 / 0 | 0 / 0 | 0 |
| [P041/004.txt](../PrivacyBro-Text-P041/004.txt) | Return call | 2 | 1 / 2 | 0 / 0 | 1 |
| [P041/005.txt](../PrivacyBro-Text-P041/005.txt) | Заміна майстра | 4 | 1 / 2 | 0 / 0 | 1 |
| [P041/006.txt](../PrivacyBro-Text-P041/006.txt) | Coauthor credits | 3 | 0 / 2 | 0 / 0 | 2 |
| [P041/007.txt](../PrivacyBro-Text-P041/007.txt) | Запис до ветеринара | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/008.txt](../PrivacyBro-Text-P041/008.txt) | Out of office | 3 | 2 / 2 | 0 / 0 | 0 |
| [P041/009.txt](../PrivacyBro-Text-P041/009.txt) | Home delivery | 2 | 1 / 1 | 0 / 0 | 0 |
| [P041/010.txt](../PrivacyBro-Text-P041/010.txt) | Редакторська правка | 2 | 1 / 2 | 0 / 0 | 1 |
| [P041/011.txt](../PrivacyBro-Text-P041/011.txt) | Double booking | 4 | 4 / 4 | 0 / 0 | 0 |
| [P041/012.txt](../PrivacyBro-Text-P041/012.txt) | Посилка за дорученням | 2 | 1 / 1 | 0 / 0 | 0 |
| [P041/013.txt](../PrivacyBro-Text-P041/013.txt) | Quiet hours | 3 | 2 / 2 | 0 / 0 | 0 |
| [P041/014.txt](../PrivacyBro-Text-P041/014.txt) | Clinic follow-up | 3 | 3 / 3 | 1 / 0 | 0 |
| [P041/015.txt](../PrivacyBro-Text-P041/015.txt) | Резервний ключ | 3 | 1 / 3 | 0 / 0 | 2 |
| [P041/016.txt](../PrivacyBro-Text-P041/016.txt) | Community garden | 3 | 1 / 2 | 0 / 0 | 1 |
| [P041/017.txt](../PrivacyBro-Text-P041/017.txt) | Друк сертифіката | 2 | 1 / 1 | 0 / 0 | 0 |
| [P041/018.txt](../PrivacyBro-Text-P041/018.txt) | After-hours voicemail | 3 | 2 / 2 | 1 / 0 | 0 |
| [P041/019.txt](../PrivacyBro-Text-P041/019.txt) | Bilingual letter | 3 | 0 / 1 | 0 / 0 | 1 |
| [P041/020.txt](../PrivacyBro-Text-P041/020.txt) | Розсилка хору | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/021.txt](../PrivacyBro-Text-P041/021.txt) | Schengen appointment | 2 | 1 / 2 | 0 / 0 | 0 |
| [P041/022.txt](../PrivacyBro-Text-P041/022.txt) | Довіреність на авто | 3 | 1 / 3 | 0 / 0 | 1 |
| [P041/023.txt](../PrivacyBro-Text-P041/023.txt) | Residency appointment | 2 | 1 / 1 | 0 / 0 | 0 |
| [P041/024.txt](../PrivacyBro-Text-P041/024.txt) | Escrow checklist | 2 | 2 / 2 | 1 / 0 | 0 |
| [P041/025.txt](../PrivacyBro-Text-P041/025.txt) | Заява на гуртожиток | 3 | 1 / 2 | 0 / 0 | 0 |
| [P041/026.txt](../PrivacyBro-Text-P041/026.txt) | Border manifest | 2 | 0 / 0 | 0 / 0 | 0 |
| [P041/027.txt](../PrivacyBro-Text-P041/027.txt) | Звірка архіву | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/028.txt](../PrivacyBro-Text-P041/028.txt) | Internship portal | 4 | 3 / 4 | 0 / 0 | 1 |
| [P041/029.txt](../PrivacyBro-Text-P041/029.txt) | Reissued badge | 2 | 0 / 2 | 0 / 0 | 1 |
| [P041/030.txt](../PrivacyBro-Text-P041/030.txt) | Електронна черга | 2 | 1 / 1 | 0 / 0 | 0 |
| [P041/031.txt](../PrivacyBro-Text-P041/031.txt) | Two directors | 4 | 2 / 4 | 1 / 0 | 2 |
| [P041/032.txt](../PrivacyBro-Text-P041/032.txt) | Заява про зміну прізвища | 3 | 2 / 3 | 0 / 0 | 0 |
| [P041/033.txt](../PrivacyBro-Text-P041/033.txt) | Translator query | 2 | 0 / 0 | 0 / 0 | 0 |
| [P041/034.txt](../PrivacyBro-Text-P041/034.txt) | Student onboarding | 2 | 1 / 1 | 1 / 0 | 0 |
| [P041/035.txt](../PrivacyBro-Text-P041/035.txt) | Реєстр учасників | 6 | 4 / 5 | 0 / 0 | 1 |
| [P041/036.txt](../PrivacyBro-Text-P041/036.txt) | Proof of age | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/037.txt](../PrivacyBro-Text-P041/037.txt) | Кадрова анкета | 4 | 2 / 3 | 0 / 0 | 0 |
| [P041/038.txt](../PrivacyBro-Text-P041/038.txt) | Insurance transcription | 4 | 4 / 4 | 0 / 0 | 0 |
| [P041/039.txt](../PrivacyBro-Text-P041/039.txt) | Passport amendment | 4 | 2 / 3 | 0 / 0 | 1 |
| [P041/040.txt](../PrivacyBro-Text-P041/040.txt) | Приватний кабінет | 2 | 1 / 2 | 0 / 0 | 0 |
| [P041/041.txt](../PrivacyBro-Text-P041/041.txt) | Former contractor | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/042.txt](../PrivacyBro-Text-P041/042.txt) | Повернення авансу | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/043.txt](../PrivacyBro-Text-P041/043.txt) | Refund split | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/044.txt](../PrivacyBro-Text-P041/044.txt) | Foreign transfer | 2 | 1 / 2 | 0 / 0 | 1 |
| [P041/045.txt](../PrivacyBro-Text-P041/045.txt) | Дубль оплати | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/046.txt](../PrivacyBro-Text-P041/046.txt) | Standing order | 2 | 2 / 2 | 1 / 0 | 0 |
| [P041/047.txt](../PrivacyBro-Text-P041/047.txt) | Благодійний ярмарок | 2 | 1 / 2 | 0 / 0 | 1 |
| [P041/048.txt](../PrivacyBro-Text-P041/048.txt) | Card replacement | 3 | 3 / 3 | 2 / 2 | 0 |
| [P041/049.txt](../PrivacyBro-Text-P041/049.txt) | Studio payroll | 6 | 6 / 6 | 0 / 0 | 0 |
| [P041/050.txt](../PrivacyBro-Text-P041/050.txt) | Wrong payment link | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/051.txt](../PrivacyBro-Text-P041/051.txt) | Лист казначею | 3 | 2 / 3 | 0 / 0 | 1 |
| [P041/052.txt](../PrivacyBro-Text-P041/052.txt) | Invoice footer | 3 | 2 / 2 | 0 / 0 | 0 |
| [P041/053.txt](../PrivacyBro-Text-P041/053.txt) | Скасування підписки | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/054.txt](../PrivacyBro-Text-P041/054.txt) | Agency remittance | 3 | 2 / 2 | 0 / 0 | 0 |
| [P041/055.txt](../PrivacyBro-Text-P041/055.txt) | Museum loan fee | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/056.txt](../PrivacyBro-Text-P041/056.txt) | Відрядження | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/057.txt](../PrivacyBro-Text-P041/057.txt) | Dispute attachment | 2 | 2 / 2 | 1 / 0 | 0 |
| [P041/058.txt](../PrivacyBro-Text-P041/058.txt) | Old and new details | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/059.txt](../PrivacyBro-Text-P041/059.txt) | Перевірка клієнта | 3 | 2 / 3 | 0 / 0 | 1 |
| [P041/060.txt](../PrivacyBro-Text-P041/060.txt) | Grant payment | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/061.txt](../PrivacyBro-Text-P041/061.txt) | Переклад договору | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/062.txt](../PrivacyBro-Text-P041/062.txt) | Import failure | 3 | 1 / 3 | 1 / 0 | 1 |
| [P041/063.txt](../PrivacyBro-Text-P041/063.txt) | Список чергувань | 4 | 2 / 2 | 0 / 0 | 0 |
| [P041/064.txt](../PrivacyBro-Text-P041/064.txt) | Contact card | 5 | 3 / 4 | 0 / 0 | 1 |
| [P041/065.txt](../PrivacyBro-Text-P041/065.txt) | Online fundraiser | 3 | 2 / 2 | 0 / 0 | 0 |
| [P041/066.txt](../PrivacyBro-Text-P041/066.txt) | Зіставлення контактів | 6 | 4 / 4 | 0 / 0 | 0 |
| [P041/067.txt](../PrivacyBro-Text-P041/067.txt) | Markdown roster | 4 | 2 / 4 | 0 / 0 | 2 |
| [P041/068.txt](../PrivacyBro-Text-P041/068.txt) | Calendar exception | 3 | 3 / 3 | 1 / 0 | 0 |
| [P041/069.txt](../PrivacyBro-Text-P041/069.txt) | Форма з месенджера | 3 | 2 / 3 | 0 / 0 | 0 |
| [P041/070.txt](../PrivacyBro-Text-P041/070.txt) | Courier integration | 2 | 1 / 2 | 1 / 0 | 1 |
| [P041/071.txt](../PrivacyBro-Text-P041/071.txt) | Вставка з таблиці | 6 | 2 / 2 | 0 / 0 | 0 |
| [P041/072.txt](../PrivacyBro-Text-P041/072.txt) | Bank API receipt | 3 | 2 / 3 | 1 / 0 | 1 |
| [P041/073.txt](../PrivacyBro-Text-P041/073.txt) | Customer record | 3 | 1 / 1 | 1 / 0 | 0 |
| [P041/074.txt](../PrivacyBro-Text-P041/074.txt) | Лист після збою | 3 | 2 / 2 | 0 / 0 | 0 |
| [P041/075.txt](../PrivacyBro-Text-P041/075.txt) | Pasted business card | 3 | 2 / 3 | 0 / 0 | 1 |
| [P041/076.txt](../PrivacyBro-Text-P041/076.txt) | Contact deduplication | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/077.txt](../PrivacyBro-Text-P041/077.txt) | Банківська виписка | 2 | 1 / 2 | 0 / 0 | 0 |
| [P041/078.txt](../PrivacyBro-Text-P041/078.txt) | Signed minutes | 3 | 1 / 2 | 0 / 0 | 1 |
| [P041/079.txt](../PrivacyBro-Text-P041/079.txt) | Розпізнаний бланк | 3 | 3 / 3 | 1 / 1 | 0 |
| [P041/080.txt](../PrivacyBro-Text-P041/080.txt) | Emergency access | 3 | 2 / 2 | 0 / 0 | 0 |
| [P041/081.txt](../PrivacyBro-Text-P041/081.txt) | Last-minute substitution | 3 | 2 / 3 | 0 / 0 | 1 |
| [P041/082.txt](../PrivacyBro-Text-P041/082.txt) | Ланцюжок погоджень | 4 | 4 / 4 | 0 / 0 | 0 |
| [P041/083.txt](../PrivacyBro-Text-P041/083.txt) | Accessibility request | 4 | 2 / 2 | 1 / 1 | 0 |
| [P041/084.txt](../PrivacyBro-Text-P041/084.txt) | Baggage tracing | 4 | 2 / 4 | 0 / 0 | 2 |
| [P041/085.txt](../PrivacyBro-Text-P041/085.txt) | Гарантійна заміна | 4 | 4 / 4 | 1 / 0 | 0 |
| [P041/086.txt](../PrivacyBro-Text-P041/086.txt) | Shared inbox | 5 | 5 / 5 | 0 / 0 | 0 |
| [P041/087.txt](../PrivacyBro-Text-P041/087.txt) | Копія заяви з телефону | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/088.txt](../PrivacyBro-Text-P041/088.txt) | Research consent | 4 | 4 / 4 | 0 / 0 | 0 |
| [P041/089.txt](../PrivacyBro-Text-P041/089.txt) | Duplicate vendor | 6 | 4 / 6 | 0 / 0 | 2 |
| [P041/090.txt](../PrivacyBro-Text-P041/090.txt) | Повернення документів | 4 | 3 / 4 | 0 / 0 | 1 |
| [P041/091.txt](../PrivacyBro-Text-P041/091.txt) | Catering deposit | 4 | 3 / 3 | 0 / 0 | 0 |
| [P041/092.txt](../PrivacyBro-Text-P041/092.txt) | Координація зміни | 4 | 1 / 1 | 0 / 0 | 0 |
| [P041/093.txt](../PrivacyBro-Text-P041/093.txt) | Invoice investigation | 4 | 3 / 4 | 0 / 0 | 1 |
| [P041/094.txt](../PrivacyBro-Text-P041/094.txt) | Permit escalation | 4 | 1 / 3 | 0 / 0 | 0 |
| [P041/095.txt](../PrivacyBro-Text-P041/095.txt) | Загублений квиток | 4 | 3 / 4 | 0 / 0 | 1 |
| [P041/096.txt](../PrivacyBro-Text-P041/096.txt) | Multiline signature | 3 | 2 / 3 | 0 / 0 | 1 |
| [P041/097.txt](../PrivacyBro-Text-P041/097.txt) | Unicode copy from PDF | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/098.txt](../PrivacyBro-Text-P041/098.txt) | Рекомендаційний лист | 4 | 4 / 4 | 0 / 0 | 0 |
| [P041/099.txt](../PrivacyBro-Text-P041/099.txt) | Closing an account | 5 | 5 / 5 | 0 / 0 | 0 |
| [P041/100.txt](../PrivacyBro-Text-P041/100.txt) | Radio dispatch transcript | 4 | 3 / 4 | 1 / 0 | 1 |
| [P041/101.txt](../PrivacyBro-Text-P041/101.txt) | Conservation notice | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/102.txt](../PrivacyBro-Text-P041/102.txt) | Залізничне оголошення | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/103.txt](../PrivacyBro-Text-P041/103.txt) | Board game rules | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/104.txt](../PrivacyBro-Text-P041/104.txt) | Printer diagnostics | 0 | 0 / 0 | 1 / 0 | 0 |
| [P041/105.txt](../PrivacyBro-Text-P041/105.txt) | Опис квартири | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/106.txt](../PrivacyBro-Text-P041/106.txt) | Cargo label | 0 | 0 / 0 | 1 / 0 | 0 |
| [P041/107.txt](../PrivacyBro-Text-P041/107.txt) | Планетарій | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/108.txt](../PrivacyBro-Text-P041/108.txt) | Book catalogue | 0 | 0 / 0 | 1 / 0 | 0 |
| [P041/109.txt](../PrivacyBro-Text-P041/109.txt) | Warehouse scan | 0 | 0 / 0 | 1 / 0 | 0 |
| [P041/110.txt](../PrivacyBro-Text-P041/110.txt) | Електролічильник | 0 | 0 / 0 | 1 / 0 | 0 |
| [P041/111.txt](../PrivacyBro-Text-P041/111.txt) | Tour schedule | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/112.txt](../PrivacyBro-Text-P041/112.txt) | Рецепт | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/113.txt](../PrivacyBro-Text-P041/113.txt) | Sample build report | 0 | 0 / 0 | 1 / 0 | 0 |
| [P041/114.txt](../PrivacyBro-Text-P041/114.txt) | Price comparison | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/115.txt](../PrivacyBro-Text-P041/115.txt) | Публічна закупівля | 0 | 0 / 0 | 1 / 0 | 0 |
| [P041/116.txt](../PrivacyBro-Text-P041/116.txt) | Logistics addresses | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/117.txt](../PrivacyBro-Text-P041/117.txt) | Лабораторний журнал | 0 | 0 / 0 | 1 / 0 | 0 |
| [P041/118.txt](../PrivacyBro-Text-P041/118.txt) | Scoreboard | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/119.txt](../PrivacyBro-Text-P041/119.txt) | Orientation handout | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/120.txt](../PrivacyBro-Text-P041/120.txt) | Art gallery caption | 0 | 0 / 0 | 1 / 0 | 0 |


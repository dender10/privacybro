# P044 · Name detection and numerical context

Before combines the P043 production results with the [original P044 baseline](RESULTS.md). Scoring only disables optional AI confirmation. All includes unchecked suggestions.

## All 420 documents

| Mode | Exact | Precision | Recall | Hidden | Partial | Visible | Extra | Controls clear | Docs exposed | Perfect | Clean negatives |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Before | 814/919 | 90.6% | 88.6% | 819 | 10 | 90 | 69 | 548/613 | 79 | 293/420 | 61/71 |
| Scoring only | 779/919 | 99.7% | 84.8% | 780 | 1 | 138 | 0 | 613/613 | 105 | 314/420 | 71/71 |
| After | 878/919 | 99.8% | 95.5% | 879 | 1 | 39 | 0 | 613/613 | 28 | 391/420 | 71/71 |
| All before | 856/919 | 78.4% | 93.1% | 865 | 31 | 23 | 196 | 425/613 | 46 | 244/420 | 25/71 |
| All after | 903/919 | 82.7% | 98.3% | 904 | 2 | 13 | 186 | 431/613 | 9 | 270/420 | 26/71 |

| Category | Targets | Before exact | After exact | Before extra | After extra |
| --- | --- | --- | --- | --- | --- |
| name | 377 | 283 | 339 | 7 | 0 |
| email | 140 | 139 | 139 | 0 | 0 |
| phone | 123 | 123 | 123 | 51 | 0 |
| tax | 62 | 59 | 62 | 0 | 0 |
| identity | 46 | 42 | 46 | 0 | 0 |
| passport | 61 | 58 | 59 | 0 | 0 |
| iban | 58 | 58 | 58 | 0 | 0 |
| card | 52 | 52 | 52 | 11 | 0 |

## P044 challenge set

| Mode | Exact | Precision | Recall | Hidden | Partial | Visible | Extra | Controls clear | Docs exposed | Perfect | Clean negatives |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Before | 134/172 | 64.1% | 77.9% | 138 | 6 | 28 | 65 | 108/172 | 31 | 44/120 | 10/20 |
| Scoring only | 133/172 | 100.0% | 77.3% | 133 | 0 | 39 | 0 | 172/172 | 33 | 87/120 | 20/20 |
| After | 166/172 | 100.0% | 96.5% | 166 | 0 | 6 | 0 | 172/172 | 5 | 115/120 | 20/20 |
| All before | 144/172 | 52.6% | 83.7% | 152 | 15 | 5 | 107 | 66/172 | 19 | 34/120 | 0/20 |
| All after | 172/172 | 63.0% | 100.0% | 172 | 0 | 0 | 101 | 71/172 | 0 | 46/120 | 1/20 |

| Category | Targets | Before exact | After exact | Before extra | After extra |
| --- | --- | --- | --- | --- | --- |
| name | 83 | 53 | 77 | 3 | 0 |
| email | 12 | 12 | 12 | 0 | 0 |
| phone | 23 | 23 | 23 | 51 | 0 |
| tax | 12 | 9 | 12 | 0 | 0 |
| identity | 10 | 6 | 10 | 0 | 0 |
| passport | 11 | 10 | 11 | 0 | 0 |
| iban | 10 | 10 | 10 | 0 | 0 |
| card | 11 | 11 | 11 | 11 | 0 |

## Earlier 300 documents

| Mode | Exact | Precision | Recall | Hidden | Partial | Visible | Extra | Controls clear | Docs exposed | Perfect | Clean negatives |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Before | 680/747 | 98.7% | 91.0% | 681 | 4 | 62 | 4 | 440/441 | 48 | 249/300 | 51/51 |
| Scoring only | 646/747 | 99.7% | 86.5% | 647 | 1 | 99 | 0 | 441/441 | 72 | 227/300 | 51/51 |
| After | 712/747 | 99.7% | 95.3% | 713 | 1 | 33 | 0 | 441/441 | 23 | 276/300 | 51/51 |
| All before | 712/747 | 87.0% | 95.3% | 713 | 16 | 18 | 89 | 359/441 | 27 | 210/300 | 25/51 |
| All after | 731/747 | 89.3% | 97.9% | 732 | 2 | 13 | 85 | 360/441 | 9 | 224/300 | 25/51 |

| Category | Targets | Before exact | After exact | Before extra | After extra |
| --- | --- | --- | --- | --- | --- |
| name | 294 | 230 | 262 | 4 | 0 |
| email | 128 | 127 | 127 | 0 | 0 |
| phone | 100 | 100 | 100 | 0 | 0 |
| tax | 50 | 50 | 50 | 0 | 0 |
| identity | 36 | 36 | 36 | 0 | 0 |
| passport | 50 | 48 | 48 | 0 | 0 |
| iban | 48 | 48 | 48 | 0 | 0 |
| card | 41 | 41 | 41 | 0 | 0 |

## Changes to default and unchecked selections

| Set | Exact change | Hidden change | Extra change | Unchecked extras before | Unchecked extras after | Moved to unchecked |
| --- | --- | --- | --- | --- | --- | --- |
| All | 64 | 60 | -69 | 127 | 186 | 60 |
| P044 | 32 | 28 | -65 | 42 | 101 | 60 |
| Earlier | 32 | 32 | -4 | 85 | 85 | 0 |

Changes are after minus before for default selections. Unchecked extras cover only non-sensitive text. Moved to unchecked counts previously selected extras that remain as suggestions with identical boundaries and category.

## Verification

Checked original hashes and every labelled occurrence in both modes. No previously exact target was lost and no previously covered part of a target was exposed. The only AI changes were 99 optional names promoted to medium. Checked all 840 TypeScript replacements. Predictions contain offsets, kinds and tiers only.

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
| [P041/001.txt](../PrivacyBro-Text-P041/001.txt) | Ferry cancellation | 3 | 3 / 3 | 0 / 0 | 1 |
| [P041/002.txt](../PrivacyBro-Text-P041/002.txt) | Повернення підручників | 3 | 3 / 3 | 0 / 0 | 1 |
| [P041/003.txt](../PrivacyBro-Text-P041/003.txt) | Bilingual retake | 2 | 0 / 0 | 0 / 0 | 0 |
| [P041/004.txt](../PrivacyBro-Text-P041/004.txt) | Return call | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/005.txt](../PrivacyBro-Text-P041/005.txt) | Заміна майстра | 4 | 2 / 4 | 0 / 0 | 0 |
| [P041/006.txt](../PrivacyBro-Text-P041/006.txt) | Coauthor credits | 3 | 2 / 2 | 0 / 0 | 1 |
| [P041/007.txt](../PrivacyBro-Text-P041/007.txt) | Запис до ветеринара | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/008.txt](../PrivacyBro-Text-P041/008.txt) | Out of office | 3 | 2 / 3 | 0 / 0 | 0 |
| [P041/009.txt](../PrivacyBro-Text-P041/009.txt) | Home delivery | 2 | 1 / 2 | 0 / 0 | 0 |
| [P041/010.txt](../PrivacyBro-Text-P041/010.txt) | Редакторська правка | 2 | 2 / 2 | 0 / 0 | 1 |
| [P041/011.txt](../PrivacyBro-Text-P041/011.txt) | Double booking | 4 | 4 / 4 | 0 / 0 | 0 |
| [P041/012.txt](../PrivacyBro-Text-P041/012.txt) | Посилка за дорученням | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/013.txt](../PrivacyBro-Text-P041/013.txt) | Quiet hours | 3 | 2 / 3 | 0 / 0 | 0 |
| [P041/014.txt](../PrivacyBro-Text-P041/014.txt) | Clinic follow-up | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/015.txt](../PrivacyBro-Text-P041/015.txt) | Резервний ключ | 3 | 3 / 3 | 0 / 0 | 2 |
| [P041/016.txt](../PrivacyBro-Text-P041/016.txt) | Community garden | 3 | 2 / 2 | 0 / 0 | 1 |
| [P041/017.txt](../PrivacyBro-Text-P041/017.txt) | Друк сертифіката | 2 | 1 / 1 | 0 / 0 | 0 |
| [P041/018.txt](../PrivacyBro-Text-P041/018.txt) | After-hours voicemail | 3 | 2 / 3 | 0 / 0 | 0 |
| [P041/019.txt](../PrivacyBro-Text-P041/019.txt) | Bilingual letter | 3 | 1 / 1 | 0 / 0 | 1 |
| [P041/020.txt](../PrivacyBro-Text-P041/020.txt) | Розсилка хору | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/021.txt](../PrivacyBro-Text-P041/021.txt) | Schengen appointment | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/022.txt](../PrivacyBro-Text-P041/022.txt) | Довіреність на авто | 3 | 3 / 3 | 0 / 0 | 1 |
| [P041/023.txt](../PrivacyBro-Text-P041/023.txt) | Residency appointment | 2 | 1 / 2 | 0 / 0 | 0 |
| [P041/024.txt](../PrivacyBro-Text-P041/024.txt) | Escrow checklist | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/025.txt](../PrivacyBro-Text-P041/025.txt) | Заява на гуртожиток | 3 | 2 / 3 | 0 / 0 | 0 |
| [P041/026.txt](../PrivacyBro-Text-P041/026.txt) | Border manifest | 2 | 0 / 1 | 0 / 0 | 0 |
| [P041/027.txt](../PrivacyBro-Text-P041/027.txt) | Звірка архіву | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/028.txt](../PrivacyBro-Text-P041/028.txt) | Internship portal | 4 | 4 / 4 | 0 / 0 | 1 |
| [P041/029.txt](../PrivacyBro-Text-P041/029.txt) | Reissued badge | 2 | 2 / 2 | 0 / 0 | 1 |
| [P041/030.txt](../PrivacyBro-Text-P041/030.txt) | Електронна черга | 2 | 1 / 2 | 0 / 0 | 0 |
| [P041/031.txt](../PrivacyBro-Text-P041/031.txt) | Two directors | 4 | 4 / 4 | 0 / 0 | 2 |
| [P041/032.txt](../PrivacyBro-Text-P041/032.txt) | Заява про зміну прізвища | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/033.txt](../PrivacyBro-Text-P041/033.txt) | Translator query | 2 | 1 / 1 | 0 / 0 | 0 |
| [P041/034.txt](../PrivacyBro-Text-P041/034.txt) | Student onboarding | 2 | 1 / 2 | 0 / 0 | 0 |
| [P041/035.txt](../PrivacyBro-Text-P041/035.txt) | Реєстр учасників | 6 | 5 / 5 | 0 / 0 | 1 |
| [P041/036.txt](../PrivacyBro-Text-P041/036.txt) | Proof of age | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/037.txt](../PrivacyBro-Text-P041/037.txt) | Кадрова анкета | 4 | 3 / 4 | 0 / 0 | 0 |
| [P041/038.txt](../PrivacyBro-Text-P041/038.txt) | Insurance transcription | 4 | 4 / 4 | 0 / 0 | 0 |
| [P041/039.txt](../PrivacyBro-Text-P041/039.txt) | Passport amendment | 4 | 3 / 4 | 0 / 0 | 1 |
| [P041/040.txt](../PrivacyBro-Text-P041/040.txt) | Приватний кабінет | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/041.txt](../PrivacyBro-Text-P041/041.txt) | Former contractor | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/042.txt](../PrivacyBro-Text-P041/042.txt) | Повернення авансу | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/043.txt](../PrivacyBro-Text-P041/043.txt) | Refund split | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/044.txt](../PrivacyBro-Text-P041/044.txt) | Foreign transfer | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/045.txt](../PrivacyBro-Text-P041/045.txt) | Дубль оплати | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/046.txt](../PrivacyBro-Text-P041/046.txt) | Standing order | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/047.txt](../PrivacyBro-Text-P041/047.txt) | Благодійний ярмарок | 2 | 2 / 2 | 0 / 0 | 1 |
| [P041/048.txt](../PrivacyBro-Text-P041/048.txt) | Card replacement | 3 | 3 / 3 | 2 / 0 | 0 |
| [P041/049.txt](../PrivacyBro-Text-P041/049.txt) | Studio payroll | 6 | 6 / 6 | 0 / 0 | 0 |
| [P041/050.txt](../PrivacyBro-Text-P041/050.txt) | Wrong payment link | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/051.txt](../PrivacyBro-Text-P041/051.txt) | Лист казначею | 3 | 3 / 3 | 0 / 0 | 1 |
| [P041/052.txt](../PrivacyBro-Text-P041/052.txt) | Invoice footer | 3 | 2 / 3 | 0 / 0 | 0 |
| [P041/053.txt](../PrivacyBro-Text-P041/053.txt) | Скасування підписки | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/054.txt](../PrivacyBro-Text-P041/054.txt) | Agency remittance | 3 | 2 / 3 | 0 / 0 | 0 |
| [P041/055.txt](../PrivacyBro-Text-P041/055.txt) | Museum loan fee | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/056.txt](../PrivacyBro-Text-P041/056.txt) | Відрядження | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/057.txt](../PrivacyBro-Text-P041/057.txt) | Dispute attachment | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/058.txt](../PrivacyBro-Text-P041/058.txt) | Old and new details | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/059.txt](../PrivacyBro-Text-P041/059.txt) | Перевірка клієнта | 3 | 3 / 3 | 0 / 0 | 1 |
| [P041/060.txt](../PrivacyBro-Text-P041/060.txt) | Grant payment | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/061.txt](../PrivacyBro-Text-P041/061.txt) | Переклад договору | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/062.txt](../PrivacyBro-Text-P041/062.txt) | Import failure | 3 | 3 / 3 | 0 / 0 | 1 |
| [P041/063.txt](../PrivacyBro-Text-P041/063.txt) | Список чергувань | 4 | 2 / 4 | 0 / 0 | 0 |
| [P041/064.txt](../PrivacyBro-Text-P041/064.txt) | Contact card | 5 | 4 / 4 | 0 / 0 | 1 |
| [P041/065.txt](../PrivacyBro-Text-P041/065.txt) | Online fundraiser | 3 | 2 / 3 | 0 / 0 | 0 |
| [P041/066.txt](../PrivacyBro-Text-P041/066.txt) | Зіставлення контактів | 6 | 4 / 6 | 0 / 0 | 0 |
| [P041/067.txt](../PrivacyBro-Text-P041/067.txt) | Markdown roster | 4 | 4 / 4 | 0 / 0 | 0 |
| [P041/068.txt](../PrivacyBro-Text-P041/068.txt) | Calendar exception | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/069.txt](../PrivacyBro-Text-P041/069.txt) | Форма з месенджера | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/070.txt](../PrivacyBro-Text-P041/070.txt) | Courier integration | 2 | 2 / 2 | 0 / 0 | 1 |
| [P041/071.txt](../PrivacyBro-Text-P041/071.txt) | Вставка з таблиці | 6 | 2 / 2 | 0 / 0 | 0 |
| [P041/072.txt](../PrivacyBro-Text-P041/072.txt) | Bank API receipt | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/073.txt](../PrivacyBro-Text-P041/073.txt) | Customer record | 3 | 1 / 3 | 0 / 0 | 0 |
| [P041/074.txt](../PrivacyBro-Text-P041/074.txt) | Лист після збою | 3 | 2 / 3 | 0 / 0 | 0 |
| [P041/075.txt](../PrivacyBro-Text-P041/075.txt) | Pasted business card | 3 | 3 / 3 | 0 / 0 | 1 |
| [P041/076.txt](../PrivacyBro-Text-P041/076.txt) | Contact deduplication | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/077.txt](../PrivacyBro-Text-P041/077.txt) | Банківська виписка | 2 | 2 / 2 | 0 / 0 | 0 |
| [P041/078.txt](../PrivacyBro-Text-P041/078.txt) | Signed minutes | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/079.txt](../PrivacyBro-Text-P041/079.txt) | Розпізнаний бланк | 3 | 3 / 3 | 1 / 0 | 0 |
| [P041/080.txt](../PrivacyBro-Text-P041/080.txt) | Emergency access | 3 | 2 / 3 | 0 / 0 | 0 |
| [P041/081.txt](../PrivacyBro-Text-P041/081.txt) | Last-minute substitution | 3 | 3 / 3 | 0 / 0 | 1 |
| [P041/082.txt](../PrivacyBro-Text-P041/082.txt) | Ланцюжок погоджень | 4 | 4 / 4 | 0 / 0 | 0 |
| [P041/083.txt](../PrivacyBro-Text-P041/083.txt) | Accessibility request | 4 | 2 / 3 | 1 / 0 | 0 |
| [P041/084.txt](../PrivacyBro-Text-P041/084.txt) | Baggage tracing | 4 | 4 / 4 | 0 / 0 | 2 |
| [P041/085.txt](../PrivacyBro-Text-P041/085.txt) | Гарантійна заміна | 4 | 4 / 4 | 0 / 0 | 0 |
| [P041/086.txt](../PrivacyBro-Text-P041/086.txt) | Shared inbox | 5 | 5 / 5 | 0 / 0 | 0 |
| [P041/087.txt](../PrivacyBro-Text-P041/087.txt) | Копія заяви з телефону | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/088.txt](../PrivacyBro-Text-P041/088.txt) | Research consent | 4 | 4 / 4 | 0 / 0 | 0 |
| [P041/089.txt](../PrivacyBro-Text-P041/089.txt) | Duplicate vendor | 6 | 6 / 6 | 0 / 0 | 2 |
| [P041/090.txt](../PrivacyBro-Text-P041/090.txt) | Повернення документів | 4 | 4 / 4 | 0 / 0 | 1 |
| [P041/091.txt](../PrivacyBro-Text-P041/091.txt) | Catering deposit | 4 | 3 / 3 | 0 / 0 | 0 |
| [P041/092.txt](../PrivacyBro-Text-P041/092.txt) | Координація зміни | 4 | 1 / 1 | 0 / 0 | 0 |
| [P041/093.txt](../PrivacyBro-Text-P041/093.txt) | Invoice investigation | 4 | 4 / 4 | 0 / 0 | 1 |
| [P041/094.txt](../PrivacyBro-Text-P041/094.txt) | Permit escalation | 4 | 3 / 4 | 0 / 0 | 0 |
| [P041/095.txt](../PrivacyBro-Text-P041/095.txt) | Загублений квиток | 4 | 4 / 4 | 0 / 0 | 1 |
| [P041/096.txt](../PrivacyBro-Text-P041/096.txt) | Multiline signature | 3 | 3 / 3 | 0 / 0 | 1 |
| [P041/097.txt](../PrivacyBro-Text-P041/097.txt) | Unicode copy from PDF | 3 | 3 / 3 | 0 / 0 | 0 |
| [P041/098.txt](../PrivacyBro-Text-P041/098.txt) | Рекомендаційний лист | 4 | 4 / 4 | 0 / 0 | 0 |
| [P041/099.txt](../PrivacyBro-Text-P041/099.txt) | Closing an account | 5 | 5 / 5 | 0 / 0 | 0 |
| [P041/100.txt](../PrivacyBro-Text-P041/100.txt) | Radio dispatch transcript | 4 | 4 / 4 | 0 / 0 | 1 |
| [P041/101.txt](../PrivacyBro-Text-P041/101.txt) | Conservation notice | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/102.txt](../PrivacyBro-Text-P041/102.txt) | Залізничне оголошення | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/103.txt](../PrivacyBro-Text-P041/103.txt) | Board game rules | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/104.txt](../PrivacyBro-Text-P041/104.txt) | Printer diagnostics | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/105.txt](../PrivacyBro-Text-P041/105.txt) | Опис квартири | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/106.txt](../PrivacyBro-Text-P041/106.txt) | Cargo label | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/107.txt](../PrivacyBro-Text-P041/107.txt) | Планетарій | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/108.txt](../PrivacyBro-Text-P041/108.txt) | Book catalogue | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/109.txt](../PrivacyBro-Text-P041/109.txt) | Warehouse scan | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/110.txt](../PrivacyBro-Text-P041/110.txt) | Електролічильник | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/111.txt](../PrivacyBro-Text-P041/111.txt) | Tour schedule | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/112.txt](../PrivacyBro-Text-P041/112.txt) | Рецепт | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/113.txt](../PrivacyBro-Text-P041/113.txt) | Sample build report | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/114.txt](../PrivacyBro-Text-P041/114.txt) | Price comparison | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/115.txt](../PrivacyBro-Text-P041/115.txt) | Публічна закупівля | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/116.txt](../PrivacyBro-Text-P041/116.txt) | Logistics addresses | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/117.txt](../PrivacyBro-Text-P041/117.txt) | Лабораторний журнал | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/118.txt](../PrivacyBro-Text-P041/118.txt) | Scoreboard | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/119.txt](../PrivacyBro-Text-P041/119.txt) | Orientation handout | 0 | 0 / 0 | 0 / 0 | 0 |
| [P041/120.txt](../PrivacyBro-Text-P041/120.txt) | Art gallery caption | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/001.txt](../PrivacyBro-Text-P043/001.txt) | Kayak rental | 2 | 2 / 2 | 0 / 0 | 1 |
| [P043/002.txt](../PrivacyBro-Text-P043/002.txt) | Нічна евакуація | 2 | 1 / 1 | 0 / 0 | 0 |
| [P043/003.txt](../PrivacyBro-Text-P043/003.txt) | Sound check | 3 | 1 / 1 | 0 / 0 | 0 |
| [P043/004.txt](../PrivacyBro-Text-P043/004.txt) | Donor wall | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/005.txt](../PrivacyBro-Text-P043/005.txt) | Знайдений телефон | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/006.txt](../PrivacyBro-Text-P043/006.txt) | Community orchestra | 2 | 2 / 2 | 0 / 0 | 1 |
| [P043/007.txt](../PrivacyBro-Text-P043/007.txt) | Кастинг | 2 | 2 / 2 | 0 / 0 | 2 |
| [P043/008.txt](../PrivacyBro-Text-P043/008.txt) | Kitchen rota | 3 | 2 / 3 | 0 / 0 | 0 |
| [P043/009.txt](../PrivacyBro-Text-P043/009.txt) | Namesake confusion | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/010.txt](../PrivacyBro-Text-P043/010.txt) | Лікарняна черга | 2 | 2 / 2 | 0 / 0 | 1 |
| [P043/011.txt](../PrivacyBro-Text-P043/011.txt) | Dial-in minutes | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/012.txt](../PrivacyBro-Text-P043/012.txt) | Підпис фотографа | 2 | 0 / 0 | 0 / 0 | 0 |
| [P043/013.txt](../PrivacyBro-Text-P043/013.txt) | Screen reader feedback | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/014.txt](../PrivacyBro-Text-P043/014.txt) | Snow delay | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/015.txt](../PrivacyBro-Text-P043/015.txt) | Майстерня | 2 | 2 / 2 | 0 / 0 | 2 |
| [P043/016.txt](../PrivacyBro-Text-P043/016.txt) | Emergency voicemail | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/017.txt](../PrivacyBro-Text-P043/017.txt) | Книжковий обмін | 3 | 2 / 2 | 0 / 0 | 1 |
| [P043/018.txt](../PrivacyBro-Text-P043/018.txt) | Stage manager | 2 | 1 / 2 | 0 / 0 | 0 |
| [P043/019.txt](../PrivacyBro-Text-P043/019.txt) | Portrait caption | 2 | 1 / 1 | 0 / 0 | 0 |
| [P043/020.txt](../PrivacyBro-Text-P043/020.txt) | Суботник | 2 | 2 / 2 | 0 / 0 | 1 |
| [P043/021.txt](../PrivacyBro-Text-P043/021.txt) | Study group | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/022.txt](../PrivacyBro-Text-P043/022.txt) | Відеодзвінок | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/023.txt](../PrivacyBro-Text-P043/023.txt) | School pickup | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/024.txt](../PrivacyBro-Text-P043/024.txt) | Spelling request | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/025.txt](../PrivacyBro-Text-P043/025.txt) | Підміна екскурсовода | 3 | 3 / 3 | 0 / 0 | 1 |
| [P043/026.txt](../PrivacyBro-Text-P043/026.txt) | Research visa | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/027.txt](../PrivacyBro-Text-P043/027.txt) | Копія витягу | 2 | 2 / 2 | 0 / 0 | 1 |
| [P043/028.txt](../PrivacyBro-Text-P043/028.txt) | Temporary access | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/029.txt](../PrivacyBro-Text-P043/029.txt) | Registry correction | 1 | 1 / 1 | 0 / 0 | 0 |
| [P043/030.txt](../PrivacyBro-Text-P043/030.txt) | Нотаріальний запит | 3 | 3 / 3 | 0 / 0 | 1 |
| [P043/031.txt](../PrivacyBro-Text-P043/031.txt) | Benefits claim | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/032.txt](../PrivacyBro-Text-P043/032.txt) | Контракт моряка | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/033.txt](../PrivacyBro-Text-P043/033.txt) | Document handover | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/034.txt](../PrivacyBro-Text-P043/034.txt) | Lease verification | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/035.txt](../PrivacyBro-Text-P043/035.txt) | Сімейний архів | 2 | 1 / 1 | 0 / 0 | 0 |
| [P043/036.txt](../PrivacyBro-Text-P043/036.txt) | Consular receipt | 4 | 2 / 2 | 0 / 0 | 0 |
| [P043/037.txt](../PrivacyBro-Text-P043/037.txt) | Перевірка платника | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/038.txt](../PrivacyBro-Text-P043/038.txt) | Passport queue | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/039.txt](../PrivacyBro-Text-P043/039.txt) | Payroll migration | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/040.txt](../PrivacyBro-Text-P043/040.txt) | Вступна кампанія | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/041.txt](../PrivacyBro-Text-P043/041.txt) | Surname update | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/042.txt](../PrivacyBro-Text-P043/042.txt) | Обмін посвідчення | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/043.txt](../PrivacyBro-Text-P043/043.txt) | Embassy callback | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/044.txt](../PrivacyBro-Text-P043/044.txt) | Archive index | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/045.txt](../PrivacyBro-Text-P043/045.txt) | Страхування багажу | 2 | 2 / 2 | 0 / 0 | 1 |
| [P043/046.txt](../PrivacyBro-Text-P043/046.txt) | Quarterly filing | 1 | 1 / 1 | 0 / 0 | 0 |
| [P043/047.txt](../PrivacyBro-Text-P043/047.txt) | Повторний вхід | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/048.txt](../PrivacyBro-Text-P043/048.txt) | Split ownership | 4 | 4 / 4 | 0 / 0 | 2 |
| [P043/049.txt](../PrivacyBro-Text-P043/049.txt) | Wrong identity column | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/050.txt](../PrivacyBro-Text-P043/050.txt) | Черга на кордоні | 4 | 4 / 4 | 0 / 0 | 0 |
| [P043/051.txt](../PrivacyBro-Text-P043/051.txt) | Damaged goods | 1 | 1 / 1 | 0 / 0 | 0 |
| [P043/052.txt](../PrivacyBro-Text-P043/052.txt) | Премія перекладачу | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/053.txt](../PrivacyBro-Text-P043/053.txt) | Currency correction | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/054.txt](../PrivacyBro-Text-P043/054.txt) | Gym freeze | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/055.txt](../PrivacyBro-Text-P043/055.txt) | Застава за інструмент | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/056.txt](../PrivacyBro-Text-P043/056.txt) | Promotion reversal | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/057.txt](../PrivacyBro-Text-P043/057.txt) | Виплата стипендії | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/058.txt](../PrivacyBro-Text-P043/058.txt) | Audit trail | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/059.txt](../PrivacyBro-Text-P043/059.txt) | Shared studio | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/060.txt](../PrivacyBro-Text-P043/060.txt) | Помилковий переказ | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/061.txt](../PrivacyBro-Text-P043/061.txt) | Wedding vendor | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/062.txt](../PrivacyBro-Text-P043/062.txt) | Розрахунок за пальне | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/063.txt](../PrivacyBro-Text-P043/063.txt) | Currency exchange | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/064.txt](../PrivacyBro-Text-P043/064.txt) | Terminal swap | 1 | 1 / 1 | 0 / 0 | 0 |
| [P043/065.txt](../PrivacyBro-Text-P043/065.txt) | Оплата гуртка | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/066.txt](../PrivacyBro-Text-P043/066.txt) | Charity raffle | 2 | 2 / 2 | 0 / 0 | 1 |
| [P043/067.txt](../PrivacyBro-Text-P043/067.txt) | Гонорар авторці | 3 | 3 / 3 | 0 / 0 | 1 |
| [P043/068.txt](../PrivacyBro-Text-P043/068.txt) | Account switch | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/069.txt](../PrivacyBro-Text-P043/069.txt) | Lost wallet alert | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/070.txt](../PrivacyBro-Text-P043/070.txt) | Повернення коштів за зал | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/071.txt](../PrivacyBro-Text-P043/071.txt) | Data mapping | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/072.txt](../PrivacyBro-Text-P043/072.txt) | Електронний пропуск | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/073.txt](../PrivacyBro-Text-P043/073.txt) | Chat export | 3 | 3 / 3 | 0 / 0 | 1 |
| [P043/074.txt](../PrivacyBro-Text-P043/074.txt) | Nested contact | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/075.txt](../PrivacyBro-Text-P043/075.txt) | Список рейсу | 4 | 4 / 4 | 0 / 0 | 0 |
| [P043/076.txt](../PrivacyBro-Text-P043/076.txt) | Ticket comment | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/077.txt](../PrivacyBro-Text-P043/077.txt) | QR payload | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/078.txt](../PrivacyBro-Text-P043/078.txt) | Оновлення бази | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/079.txt](../PrivacyBro-Text-P043/079.txt) | CSV punctuation | 2 | 2 / 2 | 0 / 0 | 0 |
| [P043/080.txt](../PrivacyBro-Text-P043/080.txt) | Зворотний порядок | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/081.txt](../PrivacyBro-Text-P043/081.txt) | Cancelled repair | 3 | 3 / 3 | 0 / 0 | 1 |
| [P043/082.txt](../PrivacyBro-Text-P043/082.txt) | Оренда костюмів | 4 | 2 / 3 | 0 / 0 | 0 |
| [P043/083.txt](../PrivacyBro-Text-P043/083.txt) | Ticket reassignment | 4 | 4 / 4 | 0 / 0 | 2 |
| [P043/084.txt](../PrivacyBro-Text-P043/084.txt) | Accommodation search | 3 | 3 / 3 | 0 / 0 | 0 |
| [P043/085.txt](../PrivacyBro-Text-P043/085.txt) | Три покоління | 4 | 4 / 4 | 0 / 0 | 1 |
| [P043/086.txt](../PrivacyBro-Text-P043/086.txt) | Account recovery | 3 | 3 / 3 | 0 / 0 | 1 |
| [P043/087.txt](../PrivacyBro-Text-P043/087.txt) | Довідка з банку | 4 | 4 / 4 | 0 / 0 | 1 |
| [P043/088.txt](../PrivacyBro-Text-P043/088.txt) | Lost in translation | 3 | 2 / 2 | 0 / 0 | 1 |
| [P043/089.txt](../PrivacyBro-Text-P043/089.txt) | Volunteer reimbursement | 4 | 3 / 4 | 0 / 0 | 0 |
| [P043/090.txt](../PrivacyBro-Text-P043/090.txt) | Пошта зі смартфона | 4 | 4 / 4 | 0 / 0 | 1 |
| [P043/091.txt](../PrivacyBro-Text-P043/091.txt) | Number collision | 2 | 2 / 2 | 0 / 0 | 1 |
| [P043/092.txt](../PrivacyBro-Text-P043/092.txt) | Прізвище з апострофом | 4 | 3 / 3 | 0 / 0 | 0 |
| [P043/093.txt](../PrivacyBro-Text-P043/093.txt) | Tour passes | 4 | 3 / 4 | 0 / 0 | 0 |
| [P043/094.txt](../PrivacyBro-Text-P043/094.txt) | Booking under alias | 4 | 4 / 4 | 0 / 0 | 2 |
| [P043/095.txt](../PrivacyBro-Text-P043/095.txt) | Імпорт з паперу | 3 | 3 / 3 | 0 / 0 | 1 |
| [P043/096.txt](../PrivacyBro-Text-P043/096.txt) | Duplicate beneficiaries | 5 | 5 / 5 | 0 / 0 | 2 |
| [P043/097.txt](../PrivacyBro-Text-P043/097.txt) | Розклад на табло | 4 | 2 / 2 | 0 / 0 | 0 |
| [P043/098.txt](../PrivacyBro-Text-P043/098.txt) | Remote onboarding | 4 | 3 / 4 | 0 / 0 | 0 |
| [P043/099.txt](../PrivacyBro-Text-P043/099.txt) | Missing emergency contact | 3 | 3 / 3 | 0 / 0 | 1 |
| [P043/100.txt](../PrivacyBro-Text-P043/100.txt) | Зміна договору | 5 | 5 / 5 | 0 / 0 | 1 |
| [P043/101.txt](../PrivacyBro-Text-P043/101.txt) | Train menu | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/102.txt](../PrivacyBro-Text-P043/102.txt) | Квитанція термінала | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/103.txt](../PrivacyBro-Text-P043/103.txt) | Camera diagnostics | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/104.txt](../PrivacyBro-Text-P043/104.txt) | Factory markings | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/105.txt](../PrivacyBro-Text-P043/105.txt) | Прогноз | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/106.txt](../PrivacyBro-Text-P043/106.txt) | Sports commentary | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/107.txt](../PrivacyBro-Text-P043/107.txt) | Накладна на тканину | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/108.txt](../PrivacyBro-Text-P043/108.txt) | Software tutorial | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/109.txt](../PrivacyBro-Text-P043/109.txt) | Music school rooms | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/110.txt](../PrivacyBro-Text-P043/110.txt) | Замовлення книжок | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/111.txt](../PrivacyBro-Text-P043/111.txt) | Parts database | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/112.txt](../PrivacyBro-Text-P043/112.txt) | Технічна перерва | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/113.txt](../PrivacyBro-Text-P043/113.txt) | Printer calibration | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/114.txt](../PrivacyBro-Text-P043/114.txt) | Bus route | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/115.txt](../PrivacyBro-Text-P043/115.txt) | Шаховий турнір | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/116.txt](../PrivacyBro-Text-P043/116.txt) | Parcel kiosk | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/117.txt](../PrivacyBro-Text-P043/117.txt) | Навчальний стенд | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/118.txt](../PrivacyBro-Text-P043/118.txt) | Retail signage | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/119.txt](../PrivacyBro-Text-P043/119.txt) | Conference Wi-Fi | 0 | 0 / 0 | 0 / 0 | 0 |
| [P043/120.txt](../PrivacyBro-Text-P043/120.txt) | Виставка | 0 | 0 / 0 | 0 / 0 | 0 |
| [P044/001.txt](../PrivacyBro-Text-P044/001.txt) | Wrong sleeve | 1 | 0 / 1 | 1 / 0 | 0 |
| [P044/002.txt](../PrivacyBro-Text-P044/002.txt) | Shortlisted translation | 3 | 1 / 3 | 2 / 0 | 0 |
| [P044/003.txt](../PrivacyBro-Text-P044/003.txt) | Reserves at weigh-in | 2 | 1 / 2 | 0 / 0 | 0 |
| [P044/004.txt](../PrivacyBro-Text-P044/004.txt) | Evening lockup | 2 | 2 / 2 | 1 / 0 | 0 |
| [P044/005.txt](../PrivacyBro-Text-P044/005.txt) | Braille labels | 1 | 1 / 1 | 0 / 0 | 1 |
| [P044/006.txt](../PrivacyBro-Text-P044/006.txt) | Backstage pass reprint | 2 | 1 / 2 | 1 / 0 | 0 |
| [P044/007.txt](../PrivacyBro-Text-P044/007.txt) | Dog walking rota | 1 | 0 / 0 | 0 / 0 | 0 |
| [P044/008.txt](../PrivacyBro-Text-P044/008.txt) | Return label | 2 | 2 / 2 | 0 / 0 | 0 |
| [P044/009.txt](../PrivacyBro-Text-P044/009.txt) | Donor wall spacing | 1 | 0 / 1 | 0 / 0 | 0 |
| [P044/010.txt](../PrivacyBro-Text-P044/010.txt) | Caption track | 2 | 2 / 2 | 0 / 0 | 0 |
| [P044/011.txt](../PrivacyBro-Text-P044/011.txt) | Shared practice log | 1 | 1 / 1 | 0 / 0 | 0 |
| [P044/012.txt](../PrivacyBro-Text-P044/012.txt) | Oral history consent | 2 | 2 / 2 | 1 / 0 | 1 |
| [P044/013.txt](../PrivacyBro-Text-P044/013.txt) | Two similar surnames | 2 | 2 / 2 | 0 / 0 | 2 |
| [P044/014.txt](../PrivacyBro-Text-P044/014.txt) | Duplicate kiln booking | 2 | 1 / 2 | 1 / 0 | 0 |
| [P044/015.txt](../PrivacyBro-Text-P044/015.txt) | Ferry manifest amendment | 2 | 1 / 2 | 0 / 0 | 0 |
| [P044/016.txt](../PrivacyBro-Text-P044/016.txt) | Press accreditation | 2 | 2 / 2 | 1 / 0 | 1 |
| [P044/017.txt](../PrivacyBro-Text-P044/017.txt) | Інвентаризація майстерні | 1 | 1 / 1 | 1 / 0 | 0 |
| [P044/018.txt](../PrivacyBro-Text-P044/018.txt) | Підпис до фото | 2 | 1 / 2 | 0 / 0 | 0 |
| [P044/019.txt](../PrivacyBro-Text-P044/019.txt) | Передача чергування | 2 | 2 / 2 | 0 / 0 | 2 |
| [P044/020.txt](../PrivacyBro-Text-P044/020.txt) | Замовлення саджанців | 3 | 3 / 3 | 1 / 0 | 1 |
| [P044/021.txt](../PrivacyBro-Text-P044/021.txt) | Список до друку | 2 | 2 / 2 | 0 / 0 | 1 |
| [P044/022.txt](../PrivacyBro-Text-P044/022.txt) | Повторне пломбування | 2 | 2 / 2 | 1 / 0 | 1 |
| [P044/023.txt](../PrivacyBro-Text-P044/023.txt) | Ноти для хору | 1 | 1 / 1 | 0 / 0 | 1 |
| [P044/024.txt](../PrivacyBro-Text-P044/024.txt) | Виправлення афіші | 2 | 2 / 2 | 0 / 0 | 0 |
| [P044/025.txt](../PrivacyBro-Text-P044/025.txt) | Чат веломайстерні | 1 | 0 / 0 | 0 / 0 | 0 |
| [P044/026.txt](../PrivacyBro-Text-P044/026.txt) | Номер на глиняній формі | 2 | 1 / 2 | 1 / 0 | 0 |
| [P044/027.txt](../PrivacyBro-Text-P044/027.txt) | Витяг із протоколу | 1 | 1 / 1 | 0 / 0 | 1 |
| [P044/028.txt](../PrivacyBro-Text-P044/028.txt) | Пробний примірник | 3 | 2 / 2 | 0 / 0 | 1 |
| [P044/029.txt](../PrivacyBro-Text-P044/029.txt) | Вкладка в архіві | 1 | 0 / 0 | 0 / 0 | 0 |
| [P044/030.txt](../PrivacyBro-Text-P044/030.txt) | Вечірній виїзд | 2 | 1 / 2 | 0 / 0 | 0 |
| [P044/031.txt](../PrivacyBro-Text-P044/031.txt) | Заявка на перепустки | 2 | 2 / 2 | 1 / 0 | 2 |
| [P044/032.txt](../PrivacyBro-Text-P044/032.txt) | Зміна адреси для листів | 2 | 2 / 2 | 0 / 0 | 0 |
| [P044/033.txt](../PrivacyBro-Text-P044/033.txt) | Two sides of a badge | 3 | 1 / 1 | 1 / 0 | 1 |
| [P044/034.txt](../PrivacyBro-Text-P044/034.txt) | Guest lecture audio | 2 | 2 / 2 | 0 / 0 | 1 |
| [P044/035.txt](../PrivacyBro-Text-P044/035.txt) | Seat change | 1 | 1 / 1 | 0 / 0 | 1 |
| [P044/036.txt](../PrivacyBro-Text-P044/036.txt) | Rain delay | 2 | 2 / 2 | 1 / 0 | 0 |
| [P044/037.txt](../PrivacyBro-Text-P044/037.txt) | Volunteer subtitle credits | 2 | 1 / 2 | 1 / 0 | 1 |
| [P044/038.txt](../PrivacyBro-Text-P044/038.txt) | Wrong pigeonhole | 2 | 2 / 2 | 1 / 0 | 1 |
| [P044/039.txt](../PrivacyBro-Text-P044/039.txt) | Reserve skater | 1 | 0 / 1 | 0 / 0 | 0 |
| [P044/040.txt](../PrivacyBro-Text-P044/040.txt) | Hand delivery | 2 | 2 / 2 | 0 / 0 | 1 |
| [P044/041.txt](../PrivacyBro-Text-P044/041.txt) | Overnight print run | 2 | 2 / 2 | 1 / 0 | 0 |
| [P044/042.txt](../PrivacyBro-Text-P044/042.txt) | Rush travel manifest | 2 | 2 / 2 | 0 / 0 | 0 |
| [P044/043.txt](../PrivacyBro-Text-P044/043.txt) | Duplicate visitor account | 1 | 0 / 1 | 0 / 0 | 0 |
| [P044/044.txt](../PrivacyBro-Text-P044/044.txt) | Freelancer intake | 1 | 1 / 1 | 0 / 0 | 0 |
| [P044/045.txt](../PrivacyBro-Text-P044/045.txt) | Show relay | 2 | 1 / 2 | 0 / 0 | 0 |
| [P044/046.txt](../PrivacyBro-Text-P044/046.txt) | Arrival form correction | 2 | 1 / 2 | 0 / 0 | 0 |
| [P044/047.txt](../PrivacyBro-Text-P044/047.txt) | Badge desk transcription | 1 | 1 / 1 | 0 / 0 | 0 |
| [P044/048.txt](../PrivacyBro-Text-P044/048.txt) | Rail delay claim | 1 | 1 / 1 | 1 / 0 | 0 |
| [P044/049.txt](../PrivacyBro-Text-P044/049.txt) | Attachment audit | 2 | 0 / 2 | 1 / 0 | 0 |
| [P044/050.txt](../PrivacyBro-Text-P044/050.txt) | Diving permit renewal | 1 | 1 / 1 | 0 / 0 | 0 |
| [P044/051.txt](../PrivacyBro-Text-P044/051.txt) | Workshop issue tracker | 2 | 2 / 2 | 1 / 0 | 1 |
| [P044/052.txt](../PrivacyBro-Text-P044/052.txt) | Rental deposit check | 1 | 0 / 1 | 0 / 0 | 0 |
| [P044/053.txt](../PrivacyBro-Text-P044/053.txt) | Tax appeal voicemail | 2 | 1 / 2 | 1 / 0 | 0 |
| [P044/054.txt](../PrivacyBro-Text-P044/054.txt) | Festival accreditation | 2 | 1 / 2 | 0 / 0 | 0 |
| [P044/055.txt](../PrivacyBro-Text-P044/055.txt) | Payroll conversion note | 1 | 1 / 1 | 1 / 0 | 0 |
| [P044/056.txt](../PrivacyBro-Text-P044/056.txt) | Witness register | 2 | 1 / 2 | 0 / 0 | 0 |
| [P044/057.txt](../PrivacyBro-Text-P044/057.txt) | Підміна кур’єра | 2 | 2 / 2 | 1 / 0 | 1 |
| [P044/058.txt](../PrivacyBro-Text-P044/058.txt) | Заява на гуртожиток | 1 | 1 / 1 | 0 / 0 | 0 |
| [P044/059.txt](../PrivacyBro-Text-P044/059.txt) | Опис вкладення | 2 | 2 / 2 | 0 / 0 | 0 |
| [P044/060.txt](../PrivacyBro-Text-P044/060.txt) | Повернення переплати | 2 | 2 / 2 | 1 / 0 | 0 |
| [P044/061.txt](../PrivacyBro-Text-P044/061.txt) | Чат із майстернею | 1 | 1 / 1 | 1 / 0 | 0 |
| [P044/062.txt](../PrivacyBro-Text-P044/062.txt) | Перепустка в читальню | 2 | 1 / 2 | 0 / 0 | 1 |
| [P044/063.txt](../PrivacyBro-Text-P044/063.txt) | Переоформлення путівки | 1 | 1 / 1 | 0 / 0 | 0 |
| [P044/064.txt](../PrivacyBro-Text-P044/064.txt) | Оплата за переклад | 2 | 2 / 2 | 0 / 0 | 1 |
| [P044/065.txt](../PrivacyBro-Text-P044/065.txt) | Журнал чергування | 1 | 1 / 1 | 1 / 0 | 0 |
| [P044/066.txt](../PrivacyBro-Text-P044/066.txt) | Копія протоколу | 2 | 2 / 2 | 0 / 0 | 1 |
| [P044/067.txt](../PrivacyBro-Text-P044/067.txt) | Уточнення до доручення | 1 | 1 / 1 | 0 / 0 | 0 |
| [P044/068.txt](../PrivacyBro-Text-P044/068.txt) | Два стовпці звіту | 1 | 0 / 1 | 1 / 0 | 0 |
| [P044/069.txt](../PrivacyBro-Text-P044/069.txt) | Запис на примірку | 2 | 1 / 2 | 1 / 0 | 0 |
| [P044/070.txt](../PrivacyBro-Text-P044/070.txt) | Оновлення страхового поліса | 1 | 1 / 1 | 0 / 0 | 0 |
| [P044/071.txt](../PrivacyBro-Text-P044/071.txt) | Список на пором | 2 | 2 / 2 | 0 / 0 | 1 |
| [P044/072.txt](../PrivacyBro-Text-P044/072.txt) | Розбіжність у виписці | 2 | 2 / 2 | 1 / 0 | 1 |
| [P044/073.txt](../PrivacyBro-Text-P044/073.txt) | Пересадка в аеропорту | 1 | 1 / 1 | 1 / 0 | 0 |
| [P044/074.txt](../PrivacyBro-Text-P044/074.txt) | Residency appointment | 2 | 0 / 2 | 0 / 0 | 0 |
| [P044/075.txt](../PrivacyBro-Text-P044/075.txt) | Cross-border invoice | 1 | 1 / 1 | 1 / 0 | 0 |
| [P044/076.txt](../PrivacyBro-Text-P044/076.txt) | Ключ до студії | 2 | 2 / 2 | 0 / 0 | 1 |
| [P044/077.txt](../PrivacyBro-Text-P044/077.txt) | Dispatch ticket | 1 | 1 / 1 | 0 / 0 | 0 |
| [P044/078.txt](../PrivacyBro-Text-P044/078.txt) | Workshop visa letter | 2 | 2 / 2 | 0 / 0 | 0 |
| [P044/079.txt](../PrivacyBro-Text-P044/079.txt) | Bursary correction | 1 | 1 / 1 | 1 / 0 | 0 |
| [P044/080.txt](../PrivacyBro-Text-P044/080.txt) | Amended registration | 2 | 2 / 2 | 0 / 0 | 0 |
| [P044/081.txt](../PrivacyBro-Text-P044/081.txt) | Damaged clay order | 2 | 2 / 2 | 1 / 0 | 0 |
| [P044/082.txt](../PrivacyBro-Text-P044/082.txt) | Invoice export | 2 | 2 / 2 | 1 / 0 | 1 |
| [P044/083.txt](../PrivacyBro-Text-P044/083.txt) | Double tap | 1 | 1 / 1 | 1 / 0 | 0 |
| [P044/084.txt](../PrivacyBro-Text-P044/084.txt) | Community choir | 2 | 1 / 2 | 1 / 0 | 0 |
| [P044/085.txt](../PrivacyBro-Text-P044/085.txt) | Duplicate terminal slip | 1 | 1 / 1 | 1 / 0 | 0 |
| [P044/086.txt](../PrivacyBro-Text-P044/086.txt) | Rejected reimbursement | 3 | 2 / 3 | 1 / 0 | 0 |
| [P044/087.txt](../PrivacyBro-Text-P044/087.txt) | Membership renewal | 2 | 2 / 2 | 0 / 0 | 0 |
| [P044/088.txt](../PrivacyBro-Text-P044/088.txt) | Refund call log | 2 | 2 / 2 | 0 / 0 | 0 |
| [P044/089.txt](../PrivacyBro-Text-P044/089.txt) | Повернення за квиток | 2 | 2 / 2 | 1 / 0 | 1 |
| [P044/090.txt](../PrivacyBro-Text-P044/090.txt) | Гонорар за переклад | 2 | 2 / 2 | 1 / 0 | 0 |
| [P044/091.txt](../PrivacyBro-Text-P044/091.txt) | Сторно на касі | 2 | 1 / 2 | 1 / 0 | 0 |
| [P044/092.txt](../PrivacyBro-Text-P044/092.txt) | Оплата гуртожитку | 3 | 3 / 3 | 0 / 0 | 1 |
| [P044/093.txt](../PrivacyBro-Text-P044/093.txt) | Переказ на пошті | 1 | 1 / 1 | 1 / 0 | 0 |
| [P044/094.txt](../PrivacyBro-Text-P044/094.txt) | Бухгалтерія майстерні | 2 | 2 / 2 | 1 / 0 | 0 |
| [P044/095.txt](../PrivacyBro-Text-P044/095.txt) | Звірка терміналів | 1 | 1 / 1 | 1 / 0 | 0 |
| [P044/096.txt](../PrivacyBro-Text-P044/096.txt) | Редакційні виплати | 2 | 2 / 2 | 0 / 0 | 1 |
| [P044/097.txt](../PrivacyBro-Text-P044/097.txt) | Currency conversion | 2 | 2 / 2 | 1 / 0 | 0 |
| [P044/098.txt](../PrivacyBro-Text-P044/098.txt) | Travel grant | 2 | 1 / 2 | 0 / 0 | 0 |
| [P044/099.txt](../PrivacyBro-Text-P044/099.txt) | Lost wallet | 1 | 1 / 1 | 1 / 0 | 0 |
| [P044/100.txt](../PrivacyBro-Text-P044/100.txt) | Signed amendment | 3 | 2 / 3 | 0 / 0 | 0 |
| [P044/101.txt](../PrivacyBro-Text-P044/101.txt) | Cross-dock correction | 0 | 0 / 0 | 2 / 0 | 0 |
| [P044/102.txt](../PrivacyBro-Text-P044/102.txt) | Weather buoy download | 0 | 0 / 0 | 3 / 0 | 0 |
| [P044/103.txt](../PrivacyBro-Text-P044/103.txt) | Badge printer calibration | 0 | 0 / 0 | 0 / 0 | 0 |
| [P044/104.txt](../PrivacyBro-Text-P044/104.txt) | Bookshop returns | 0 | 0 / 0 | 0 / 0 | 0 |
| [P044/105.txt](../PrivacyBro-Text-P044/105.txt) | Workshop booking page | 0 | 0 / 0 | 0 / 0 | 0 |
| [P044/106.txt](../PrivacyBro-Text-P044/106.txt) | Restore staging build | 0 | 0 / 0 | 3 / 0 | 0 |
| [P044/107.txt](../PrivacyBro-Text-P044/107.txt) | Aquarium gift shop | 0 | 0 / 0 | 2 / 0 | 0 |
| [P044/108.txt](../PrivacyBro-Text-P044/108.txt) | Stage lighting inventory | 0 | 0 / 0 | 1 / 0 | 0 |
| [P044/109.txt](../PrivacyBro-Text-P044/109.txt) | Партія насіння | 0 | 0 / 0 | 2 / 0 | 0 |
| [P044/110.txt](../PrivacyBro-Text-P044/110.txt) | Контроль друкарського макета | 0 | 0 / 0 | 0 / 0 | 0 |
| [P044/111.txt](../PrivacyBro-Text-P044/111.txt) | Лічильник у насосній | 0 | 0 / 0 | 0 / 0 | 0 |
| [P044/112.txt](../PrivacyBro-Text-P044/112.txt) | Етикетки для гербарію | 0 | 0 / 0 | 1 / 0 | 0 |
| [P044/113.txt](../PrivacyBro-Text-P044/113.txt) | Звірка вагонів | 0 | 0 / 0 | 0 / 0 | 0 |
| [P044/114.txt](../PrivacyBro-Text-P044/114.txt) | Відновлення відео | 0 | 0 / 0 | 0 / 0 | 0 |
| [P044/115.txt](../PrivacyBro-Text-P044/115.txt) | Квитанція з поштомата | 0 | 0 / 0 | 2 / 0 | 0 |
| [P044/116.txt](../PrivacyBro-Text-P044/116.txt) | Світлова інсталяція | 0 | 0 / 0 | 1 / 0 | 0 |
| [P044/117.txt](../PrivacyBro-Text-P044/117.txt) | Self-service terminal | 0 | 0 / 0 | 0 / 0 | 0 |
| [P044/118.txt](../PrivacyBro-Text-P044/118.txt) | Підписи на карті | 0 | 0 / 0 | 0 / 0 | 0 |
| [P044/119.txt](../PrivacyBro-Text-P044/119.txt) | Label import | 0 | 0 / 0 | 0 / 0 | 0 |
| [P044/120.txt](../PrivacyBro-Text-P044/120.txt) | Перевірка автовідповідача | 0 | 0 / 0 | 1 / 0 | 0 |


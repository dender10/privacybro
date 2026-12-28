# P041 · Unseen text benchmark

120 fictional documents scored with frozen UTF-16 labels. Each occurrence counts separately. Default uses high and medium confidence. All adds the unchecked low-confidence suggestions.

| Selection | Exact | Recall | Precision | Fully hidden | Wrong kind only | Partial | Visible | Documents with exposure | Extra | Controls clear | Perfect | Clean negatives |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| default | 212/313 | 67.7% | 86.2% | 216 | 4 | 3 | 94 | 65 | 27 | 162/187 | 37/120 | 11/20 |
| all | 271/313 | 86.6% | 73.2% | 280 | 9 | 11 | 22 | 25 | 79 | 114/187 | 46/120 | 3/20 |

Exact requires the correct category and both boundaries. Precision divides exact matches by predictions. Fully hidden includes complete coverage with a different category or different boundaries. Partial and visible distinguish some exposure from full exposure. Extra predictions do not overlap any sensitive target. Controls clear counts labelled items untouched by any selected prediction. Perfect means every prediction matches the answer key exactly.

## By category

| Type | Targets | Default exact | All exact | Default fully hidden | Default partial | Default visible | All partial | All visible | Extra default / all |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| name | 122 | 37 | 96 | 37 | 2 | 83 | 10 | 16 | 4 / 44 |
| email | 59 | 58 | 58 | 58 | 1 | 0 | 1 | 0 | 0 / 0 |
| phone | 39 | 39 | 39 | 39 | 0 | 0 | 0 | 0 | 22 / 32 |
| passport | 17 | 11 | 11 | 11 | 0 | 6 | 0 | 6 | 0 / 0 |
| tax | 22 | 18 | 18 | 22 | 0 | 0 | 0 | 0 | 0 / 0 |
| identity | 14 | 9 | 9 | 9 | 0 | 5 | 0 | 0 | 0 / 0 |
| iban | 23 | 23 | 23 | 23 | 0 | 0 | 0 | 0 | 0 / 0 |
| card | 17 | 17 | 17 | 17 | 0 | 0 | 0 | 0 | 1 / 3 |

## By scenario and language

| Set | Documents | Targets | Default exact | All exact | Default exposures | Extra default / all |
| --- | --- | --- | --- | --- | --- | --- |
| Correspondence | 20 | 55 | 30 | 49 | 25 | 2 / 9 |
| Identity and tax | 21 | 60 | 35 | 44 | 23 | 3 / 12 |
| Payments | 20 | 53 | 47 | 52 | 6 | 4 / 7 |
| Structured records | 19 | 65 | 39 | 53 | 24 | 6 / 8 |
| Longer threads | 20 | 80 | 61 | 73 | 19 | 3 / 7 |
| Negative controls | 20 | 0 | 0 | 0 | 0 | 9 / 36 |
| EN | 49 | 118 | 80 | 103 | 37 | 16 / 46 |
| UK | 45 | 120 | 81 | 101 | 36 | 5 / 17 |
| MIX | 26 | 75 | 51 | 67 | 24 | 6 / 16 |

The last three rows regroup the same documents by language. UK denotes Ukrainian.

## Per document

| File | Scenario | Language | Targets | Exact default / all | Visible default / all | Partial default / all | Extra default / all |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [001](001.txt) | Ferry cancellation | EN | 3 | 2 / 3 | 1 / 0 | 0 / 0 | 0 / 0 |
| [002](002.txt) | Повернення підручників | UK | 3 | 2 / 3 | 1 / 0 | 0 / 0 | 0 / 0 |
| [003](003.txt) | Bilingual retake | MIX | 2 | 0 / 2 | 2 / 0 | 0 / 0 | 0 / 1 |
| [004](004.txt) | Return call | EN | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 0 |
| [005](005.txt) | Заміна майстра | UK | 4 | 1 / 4 | 3 / 0 | 0 / 0 | 0 / 0 |
| [006](006.txt) | Coauthor credits | EN | 3 | 0 / 2 | 3 / 1 | 0 / 0 | 0 / 0 |
| [007](007.txt) | Запис до ветеринара | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [008](008.txt) | Out of office | MIX | 3 | 2 / 3 | 1 / 0 | 0 / 0 | 0 / 0 |
| [009](009.txt) | Home delivery | EN | 2 | 1 / 1 | 1 / 1 | 0 / 0 | 0 / 1 |
| [010](010.txt) | Редакторська правка | UK | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 1 |
| [011](011.txt) | Double booking | EN | 4 | 4 / 4 | 0 / 0 | 0 / 0 | 0 / 1 |
| [012](012.txt) | Посилка за дорученням | UK | 2 | 1 / 1 | 1 / 1 | 0 / 0 | 0 / 1 |
| [013](013.txt) | Quiet hours | EN | 3 | 2 / 2 | 1 / 0 | 0 / 1 | 0 / 1 |
| [014](014.txt) | Clinic follow-up | MIX | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 1 / 1 |
| [015](015.txt) | Резервний ключ | UK | 3 | 1 / 3 | 2 / 0 | 0 / 0 | 0 / 0 |
| [016](016.txt) | Community garden | EN | 3 | 1 / 2 | 1 / 0 | 1 / 1 | 0 / 0 |
| [017](017.txt) | Друк сертифіката | UK | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 0 |
| [018](018.txt) | After-hours voicemail | EN | 3 | 2 / 2 | 1 / 0 | 0 / 1 | 1 / 1 |
| [019](019.txt) | Bilingual letter | MIX | 3 | 0 / 3 | 3 / 0 | 0 / 0 | 0 / 0 |
| [020](020.txt) | Розсилка хору | UK | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 1 |
| [021](021.txt) | Schengen appointment | EN | 2 | 1 / 1 | 1 / 1 | 0 / 0 | 0 / 1 |
| [022](022.txt) | Довіреність на авто | UK | 3 | 1 / 2 | 2 / 1 | 0 / 0 | 0 / 0 |
| [023](023.txt) | Residency appointment | MIX | 2 | 1 / 1 | 1 / 0 | 0 / 1 | 0 / 1 |
| [024](024.txt) | Escrow checklist | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [025](025.txt) | Заява на гуртожиток | UK | 3 | 1 / 1 | 1 / 0 | 0 / 1 | 0 / 0 |
| [026](026.txt) | Border manifest | EN | 2 | 0 / 1 | 2 / 1 | 0 / 0 | 0 / 1 |
| [027](027.txt) | Звірка архіву | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [028](028.txt) | Internship portal | MIX | 4 | 3 / 4 | 1 / 0 | 0 / 0 | 0 / 0 |
| [029](029.txt) | Reissued badge | EN | 2 | 0 / 1 | 2 / 0 | 0 / 0 | 0 / 1 |
| [030](030.txt) | Електронна черга | UK | 2 | 1 / 1 | 0 / 0 | 1 / 1 | 0 / 1 |
| [031](031.txt) | Two directors | EN | 4 | 2 / 4 | 2 / 0 | 0 / 0 | 1 / 1 |
| [032](032.txt) | Заява про зміну прізвища | UK | 3 | 2 / 2 | 1 / 0 | 0 / 0 | 0 / 0 |
| [033](033.txt) | Translator query | MIX | 2 | 0 / 0 | 2 / 2 | 0 / 0 | 0 / 0 |
| [034](034.txt) | Student onboarding | EN | 2 | 1 / 1 | 1 / 0 | 0 / 1 | 1 / 1 |
| [035](035.txt) | Реєстр учасників | UK | 6 | 4 / 6 | 2 / 0 | 0 / 0 | 0 / 0 |
| [036](036.txt) | Proof of age | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [037](037.txt) | Кадрова анкета | UK | 4 | 2 / 2 | 1 / 1 | 0 / 0 | 0 / 0 |
| [038](038.txt) | Insurance transcription | MIX | 4 | 4 / 4 | 0 / 0 | 0 / 0 | 0 / 1 |
| [039](039.txt) | Passport amendment | EN | 4 | 2 / 3 | 2 / 0 | 0 / 1 | 0 / 0 |
| [040](040.txt) | Приватний кабінет | UK | 2 | 1 / 1 | 1 / 0 | 0 / 0 | 0 / 1 |
| [041](041.txt) | Former contractor | EN | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [042](042.txt) | Повернення авансу | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [043](043.txt) | Refund split | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [044](044.txt) | Foreign transfer | MIX | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 1 |
| [045](045.txt) | Дубль оплати | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [046](046.txt) | Standing order | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [047](047.txt) | Благодійний ярмарок | UK | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 0 |
| [048](048.txt) | Card replacement | EN | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 2 / 3 |
| [049](049.txt) | Studio payroll | MIX | 6 | 6 / 6 | 0 / 0 | 0 / 0 | 0 / 0 |
| [050](050.txt) | Wrong payment link | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [051](051.txt) | Лист казначею | UK | 3 | 2 / 3 | 1 / 0 | 0 / 0 | 0 / 0 |
| [052](052.txt) | Invoice footer | EN | 3 | 2 / 3 | 1 / 0 | 0 / 0 | 0 / 0 |
| [053](053.txt) | Скасування підписки | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [054](054.txt) | Agency remittance | MIX | 3 | 2 / 2 | 1 / 0 | 0 / 1 | 0 / 1 |
| [055](055.txt) | Museum loan fee | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [056](056.txt) | Відрядження | UK | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [057](057.txt) | Dispute attachment | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [058](058.txt) | Old and new details | MIX | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [059](059.txt) | Перевірка клієнта | UK | 3 | 2 / 3 | 1 / 0 | 0 / 0 | 0 / 0 |
| [060](060.txt) | Grant payment | EN | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [061](061.txt) | Переклад договору | UK | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [062](062.txt) | Import failure | EN | 3 | 1 / 2 | 1 / 0 | 0 / 0 | 1 / 1 |
| [063](063.txt) | Список чергувань | UK | 4 | 2 / 4 | 2 / 0 | 0 / 0 | 0 / 0 |
| [064](064.txt) | Contact card | MIX | 5 | 3 / 4 | 2 / 1 | 0 / 0 | 0 / 0 |
| [065](065.txt) | Online fundraiser | EN | 3 | 2 / 3 | 1 / 0 | 0 / 0 | 0 / 0 |
| [066](066.txt) | Зіставлення контактів | UK | 6 | 4 / 6 | 2 / 0 | 0 / 0 | 0 / 0 |
| [067](067.txt) | Markdown roster | EN | 4 | 2 / 4 | 2 / 0 | 0 / 0 | 0 / 1 |
| [068](068.txt) | Calendar exception | MIX | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 1 / 1 |
| [069](069.txt) | Форма з месенджера | UK | 3 | 2 / 2 | 1 / 0 | 0 / 0 | 0 / 0 |
| [070](070.txt) | Courier integration | EN | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 1 / 1 |
| [071](071.txt) | Вставка з таблиці | UK | 6 | 2 / 2 | 4 / 4 | 0 / 0 | 0 / 0 |
| [072](072.txt) | Bank API receipt | MIX | 3 | 2 / 3 | 1 / 0 | 0 / 0 | 1 / 1 |
| [073](073.txt) | Customer record | EN | 3 | 1 / 1 | 2 / 2 | 0 / 0 | 1 / 1 |
| [074](074.txt) | Лист після збою | UK | 3 | 2 / 2 | 0 / 0 | 1 / 1 | 0 / 0 |
| [075](075.txt) | Pasted business card | EN | 3 | 2 / 3 | 1 / 0 | 0 / 0 | 0 / 1 |
| [076](076.txt) | Contact deduplication | MIX | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [077](077.txt) | Банківська виписка | UK | 2 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [078](078.txt) | Signed minutes | EN | 3 | 1 / 2 | 2 / 1 | 0 / 0 | 0 / 0 |
| [079](079.txt) | Розпізнаний бланк | UK | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 1 / 1 |
| [080](080.txt) | Emergency access | MIX | 3 | 2 / 3 | 1 / 0 | 0 / 0 | 0 / 0 |
| [081](081.txt) | Last-minute substitution | EN | 3 | 2 / 3 | 1 / 0 | 0 / 0 | 0 / 0 |
| [082](082.txt) | Ланцюжок погоджень | UK | 4 | 4 / 4 | 0 / 0 | 0 / 0 | 0 / 0 |
| [083](083.txt) | Accessibility request | EN | 4 | 2 / 3 | 2 / 1 | 0 / 0 | 1 / 1 |
| [084](084.txt) | Baggage tracing | MIX | 4 | 2 / 4 | 2 / 0 | 0 / 0 | 0 / 0 |
| [085](085.txt) | Гарантійна заміна | UK | 4 | 4 / 4 | 0 / 0 | 0 / 0 | 1 / 1 |
| [086](086.txt) | Shared inbox | EN | 5 | 5 / 5 | 0 / 0 | 0 / 0 | 0 / 0 |
| [087](087.txt) | Копія заяви з телефону | UK | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [088](088.txt) | Research consent | EN | 4 | 4 / 4 | 0 / 0 | 0 / 0 | 0 / 0 |
| [089](089.txt) | Duplicate vendor | MIX | 6 | 4 / 6 | 2 / 0 | 0 / 0 | 0 / 0 |
| [090](090.txt) | Повернення документів | UK | 4 | 3 / 4 | 1 / 0 | 0 / 0 | 0 / 1 |
| [091](091.txt) | Catering deposit | EN | 4 | 3 / 4 | 1 / 0 | 0 / 0 | 0 / 1 |
| [092](092.txt) | Координація зміни | UK | 4 | 1 / 1 | 3 / 3 | 0 / 0 | 0 / 0 |
| [093](093.txt) | Invoice investigation | EN | 4 | 3 / 4 | 1 / 0 | 0 / 0 | 0 / 1 |
| [094](094.txt) | Permit escalation | MIX | 4 | 1 / 1 | 3 / 1 | 0 / 1 | 0 / 0 |
| [095](095.txt) | Загублений квиток | UK | 4 | 3 / 4 | 1 / 0 | 0 / 0 | 0 / 0 |
| [096](096.txt) | Multiline signature | EN | 3 | 2 / 3 | 1 / 0 | 0 / 0 | 0 / 1 |
| [097](097.txt) | Unicode copy from PDF | MIX | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [098](098.txt) | Рекомендаційний лист | UK | 4 | 4 / 4 | 0 / 0 | 0 / 0 | 0 / 0 |
| [099](099.txt) | Closing an account | EN | 5 | 5 / 5 | 0 / 0 | 0 / 0 | 0 / 0 |
| [100](100.txt) | Radio dispatch transcript | MIX | 4 | 3 / 4 | 1 / 0 | 0 / 0 | 1 / 1 |
| [101](101.txt) | Conservation notice | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 4 |
| [102](102.txt) | Залізничне оголошення | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 2 |
| [103](103.txt) | Board game rules | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [104](104.txt) | Printer diagnostics | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 2 |
| [105](105.txt) | Опис квартири | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| [106](106.txt) | Cargo label | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 3 |
| [107](107.txt) | Планетарій | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [108](108.txt) | Book catalogue | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 3 |
| [109](109.txt) | Warehouse scan | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 3 |
| [110](110.txt) | Електролічильник | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 1 |
| [111](111.txt) | Tour schedule | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| [112](112.txt) | Рецепт | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [113](113.txt) | Sample build report | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 1 |
| [114](114.txt) | Price comparison | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 2 |
| [115](115.txt) | Публічна закупівля | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 2 |
| [116](116.txt) | Logistics addresses | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 2 |
| [117](117.txt) | Лабораторний журнал | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 1 |
| [118](118.txt) | Scoreboard | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 4 |
| [119](119.txt) | Orientation handout | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| [120](120.txt) | Art gallery caption | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 3 |

## Differences from the key

Each target shows default / all. Positions start at zero and exclude the end. A low-tier extra is unchecked by default.

- [001.txt](001.txt) · name 102–113 → visible / exact via name 102–113 (low)
- [002.txt](002.txt) · name 42–54 → visible / exact via name 42–54 (low)
- [003.txt](003.txt) · name 39–54 → visible / exact via name 39–54 (low) · name 61–76 → visible / exact via name 61–76 (low) · extra name 126–135 (low)
- [004.txt](004.txt) · name 9–18 → visible / exact via name 9–18 (low)
- [005.txt](005.txt) · name 19–29 → visible / exact via name 19–29 (low) · name 59–73 → visible / exact via name 59–73 (low) · name 141–151 → visible / exact via name 141–151 (low)
- [006.txt](006.txt) · name 16–25 → visible / visible · name 30–41 → visible / exact via name 30–41 (low) · name 93–106 → visible / exact via name 93–106 (low)
- [008.txt](008.txt) · name 58–70 → visible / exact via name 58–70 (low)
- [009.txt](009.txt) · name 18–33 → visible / visible · extra name 62–78 (low)
- [010.txt](010.txt) · name 40–53 → visible / exact via name 40–53 (low) · extra name 126–140 (low)
- [011.txt](011.txt) · extra name 84–94 (low)
- [012.txt](012.txt) · name 38–52 → visible / visible · extra phone 92–106 (low)
- [013.txt](013.txt) · name 56–71 → visible / partial via name 56–65 (low) · extra name 117–122 (low)
- [014.txt](014.txt) · extra phone 130–140 (medium)
- [015.txt](015.txt) · name 48–56 → visible / exact via name 48–56 (low) · name 74–83 → visible / exact via name 74–83 (low)
- [016.txt](016.txt) · name 44–55 → visible / exact via name 44–55 (low) · email 74–97 → partial / partial via email 80–97 (high)
- [017.txt](017.txt) · name 99–112 → visible / exact via name 99–112 (low)
- [018.txt](018.txt) · name 5–15 → visible / partial via name 0–9 (low) · extra phone 118–128 (medium)
- [019.txt](019.txt) · name 53–58 → visible / exact via name 53–58 (low) · name 103–108 → visible / exact via name 103–108 (low) · name 153–163 → visible / exact via name 153–163 (low)
- [020.txt](020.txt) · extra name 99–115 (low)
- [021.txt](021.txt) · passport 71–79 → visible / visible · extra phone 165–174 (low)
- [022.txt](022.txt) · name 12–25 → visible / exact via name 12–25 (low) · passport 55–64 → visible / visible
- [023.txt](023.txt) · name 56–73 → visible / partial via name 62–73 (low) · extra phone 115–124 (low)
- [024.txt](024.txt) · extra phone 138–148 (medium)
- [025.txt](025.txt) · name 9–21 → visible / partial via name 0–13 (low) · tax 95–105 → wrong kind / wrong kind via phone 95–105 (medium)
- [026.txt](026.txt) · passport 59–68 → visible / visible · name 77–88 → visible / exact via name 77–88 (low) · extra phone 100–109 (low)
- [027.txt](027.txt) · extra name 92–101 (low)
- [028.txt](028.txt) · name 33–43 → visible / exact via name 33–43 (low)
- [029.txt](029.txt) · identity 63–72 → visible / wrong kind via phone 63–72 (low) · name 122–132 → visible / exact via name 122–132 (low) · extra phone 26–35 (low)
- [030.txt](030.txt) · name 54–76 → partial / partial via name 54–70 (medium) · extra name 112–120 (low)
- [031.txt](031.txt) · name 39–51 → visible / exact via name 39–51 (low) · name 76–86 → visible / exact via name 76–86 (low) · extra phone 136–146 (medium)
- [032.txt](032.txt) · identity 112–121 → visible / wrong kind via phone 112–121 (low)
- [033.txt](033.txt) · passport 46–55 → visible / visible · passport 102–110 → visible / visible
- [034.txt](034.txt) · name 65–84 → visible / partial via name 65–76 (low) · extra phone 118–128 (medium)
- [035.txt](035.txt) · name 40–50 → visible / exact via name 40–50 (low) · name 76–86 → visible / exact via name 76–86 (low)
- [036.txt](036.txt) · extra phone 163–172 (low)
- [037.txt](037.txt) · name 84–92 → visible / visible · tax 110–120 → wrong kind / wrong kind via phone 110–120 (medium)
- [038.txt](038.txt) · extra name 0–9 (low)
- [039.txt](039.txt) · name 64–78 → visible / partial via name 64–74 (low) · name 120–127 → visible / exact via name 120–127 (low)
- [040.txt](040.txt) · identity 49–58 → visible / wrong kind via phone 49–58 (low) · extra phone 88–97 (low)
- [044.txt](044.txt) · name 62–72 → visible / exact via name 62–72 (low) · extra name 106–121 (low)
- [046.txt](046.txt) · extra phone 167–177 (medium)
- [047.txt](047.txt) · name 58–69 → visible / exact via name 58–69 (low)
- [048.txt](048.txt) · extra name 34–41 (medium) · extra name 63–78 (medium) · extra card 117–133 (low)
- [051.txt](051.txt) · name 144–157 → visible / exact via name 144–157 (low)
- [052.txt](052.txt) · name 53–65 → visible / exact via name 53–65 (low)
- [054.txt](054.txt) · name 46–59 → visible / partial via name 46–54 (low) · extra name 0–12 (low)
- [057.txt](057.txt) · extra card 98–114 (high)
- [059.txt](059.txt) · name 141–153 → visible / exact via name 141–153 (low)
- [062.txt](062.txt) · name 70–78 → visible / exact via name 70–78 (low) · tax 89–99 → wrong kind / wrong kind via phone 89–99 (medium) · extra phone 35–45 (medium)
- [063.txt](063.txt) · name 64–73 → visible / exact via name 64–73 (low) · name 99–112 → visible / exact via name 99–112 (low)
- [064.txt](064.txt) · name 26–31 → visible / visible · name 32–36 → visible / exact via name 32–36 (low)
- [065.txt](065.txt) · name 54–68 → visible / exact via name 54–68 (low)
- [066.txt](066.txt) · name 28–40 → visible / exact via name 28–40 (low) · name 81–92 → visible / exact via name 81–92 (low)
- [067.txt](067.txt) · name 73–84 → visible / exact via name 73–84 (low) · name 119–130 → visible / exact via name 119–130 (low) · extra name 3–15 (low)
- [068.txt](068.txt) · extra phone 21–33 (medium)
- [069.txt](069.txt) · identity 41–50 → visible / wrong kind via phone 41–50 (low)
- [070.txt](070.txt) · name 54–64 → visible / exact via name 54–64 (low) · extra phone 134–144 (medium)
- [071.txt](071.txt) · name 28–32 → visible / visible · name 33–41 → visible / visible · name 68–77 → visible / visible · name 78–81 → visible / visible
- [072.txt](072.txt) · name 69–79 → visible / exact via name 69–79 (low) · extra phone 44–54 (medium)
- [073.txt](073.txt) · name 44–48 → visible / visible · name 65–71 → visible / visible · extra phone 116–128 (medium)
- [074.txt](074.txt) · name 37–50 → partial / partial via name 37–43 (high)
- [075.txt](075.txt) · name 0–18 → visible / exact via name 0–18 (low) · extra name 41–51 (low)
- [077.txt](077.txt) · tax 116–126 → wrong kind / wrong kind via phone 116–126 (medium)
- [078.txt](078.txt) · name 62–78 → visible / visible · name 95–108 → visible / exact via name 95–108 (low)
- [079.txt](079.txt) · extra name 80–82 (high)
- [080.txt](080.txt) · name 27–37 → visible / exact via name 27–37 (low)
- [081.txt](081.txt) · name 34–44 → visible / exact via name 34–44 (low)
- [083.txt](083.txt) · name 138–151 → visible / exact via name 138–151 (low) · name 363–376 → visible / visible · extra name 327–345 (high)
- [084.txt](084.txt) · name 115–130 → visible / exact via name 115–130 (low) · name 133–148 → visible / exact via name 133–148 (low)
- [085.txt](085.txt) · extra phone 97–107 (medium)
- [089.txt](089.txt) · name 86–101 → visible / exact via name 86–101 (low) · name 179–194 → visible / exact via name 179–194 (low)
- [090.txt](090.txt) · name 95–107 → visible / exact via name 95–107 (low) · extra phone 233–247 (low)
- [091.txt](091.txt) · name 82–90 → visible / exact via name 82–90 (low) · extra name 179–192 (low)
- [092.txt](092.txt) · name 8–18 → visible / visible · name 62–78 → visible / visible · name 107–117 → visible / visible
- [093.txt](093.txt) · name 260–269 → visible / exact via name 260–269 (low) · extra phone 37–46 (low)
- [094.txt](094.txt) · passport 72–80 → visible / visible · identity 121–130 → visible / wrong kind via phone 121–130 (low) · name 145–159 → visible / partial via name 132–154 (low)
- [095.txt](095.txt) · name 109–125 → visible / exact via name 109–125 (low)
- [096.txt](096.txt) · name 167–177 → visible / exact via name 167–177 (low) · extra name 199–213 (low)
- [100.txt](100.txt) · name 108–125 → visible / exact via name 108–125 (low) · extra phone 271–281 (high)
- [101.txt](101.txt) · extra name 0–12 (low) · extra name 13–27 (low) · extra name 77–85 (low) · extra name 86–99 (low)
- [102.txt](102.txt) · extra name 43–54 (low) · extra name 83–96 (low)
- [103.txt](103.txt) · extra name 32–43 (low)
- [104.txt](104.txt) · extra name 0–10 (low) · extra phone 32–44 (medium)
- [106.txt](106.txt) · extra name 0–14 (low) · extra phone 36–46 (high) · extra name 85–95 (low)
- [107.txt](107.txt) · extra name 0–11 (low)
- [108.txt](108.txt) · extra name 27–41 (low) · extra phone 49–66 (medium) · extra name 67–81 (low)
- [109.txt](109.txt) · extra phone 32–45 (low) · extra phone 47–57 (high) · extra card 59–75 (low)
- [110.txt](110.txt) · extra phone 70–80 (medium)
- [112.txt](112.txt) · extra name 12–28 (low)
- [113.txt](113.txt) · extra phone 52–62 (medium)
- [114.txt](114.txt) · extra name 0–10 (low) · extra name 31–39 (low)
- [115.txt](115.txt) · extra name 0–6 (low) · extra phone 11–28 (medium)
- [116.txt](116.txt) · extra name 26–37 (low) · extra name 66–76 (low)
- [117.txt](117.txt) · extra phone 21–31 (medium)
- [118.txt](118.txt) · extra name 31–41 (low) · extra name 51–63 (low) · extra name 64–77 (low) · extra name 86–94 (low)
- [120.txt](120.txt) · extra name 0–11 (low) · extra phone 52–62 (medium) · extra name 81–92 (low)

## Limits

All 240 direct replacement comparisons passed against independently applied substitutions. These checks verify the selected ranges. They cannot detect an unlabelled secret. The author of these fictional cases knew the earlier failure modes. The answer key has no independent human review. This is a challenge set, so percentages do not predict typical user outcomes.


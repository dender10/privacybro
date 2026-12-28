# P043 · Unseen text benchmark

120 fictional documents scored with frozen UTF-16 labels. Each occurrence counts separately. Default uses high and medium confidence. All adds the unchecked low-confidence suggestions.

| Selection | Exact | Recall | Precision | Fully hidden | Wrong kind only | Partial | Visible | Documents with exposure | Extra | Controls clear | Perfect | Clean negatives |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| default | 198/262 | 75.6% | 81.8% | 207 | 7 | 3 | 52 | 40 | 32 | 134/166 | 51/120 | 10/20 |
| all | 212/262 | 80.9% | 65.0% | 228 | 14 | 15 | 19 | 28 | 82 | 84/166 | 30/120 | 0/20 |

Exact requires the correct category and both boundaries. Precision divides exact matches by predictions. Fully hidden includes complete coverage with a different category or different boundaries. Partial and visible distinguish some exposure from full exposure. Extra predictions do not overlap any sensitive target. Controls clear counts labelled items untouched by any selected prediction. Perfect means every prediction matches the answer key exactly.

## By category

| Type | Targets | Default exact | All exact | Default fully hidden | Default partial | Default visible | All partial | All visible | Extra default / all |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| name | 104 | 65 | 79 | 67 | 3 | 34 | 14 | 9 | 3 / 37 |
| phone | 36 | 36 | 36 | 36 | 0 | 0 | 0 | 0 | 25 / 41 |
| email | 32 | 32 | 32 | 32 | 0 | 0 | 0 | 0 | 0 / 0 |
| passport | 23 | 12 | 12 | 12 | 0 | 11 | 1 | 10 | 0 / 0 |
| tax | 18 | 10 | 10 | 17 | 0 | 1 | 0 | 0 | 0 / 0 |
| identity | 13 | 7 | 7 | 7 | 0 | 6 | 0 | 0 | 0 / 0 |
| card | 17 | 17 | 17 | 17 | 0 | 0 | 0 | 0 | 4 / 4 |
| iban | 19 | 19 | 19 | 19 | 0 | 0 | 0 | 0 | 0 / 0 |

## By scenario and language

| Set | Documents | Targets | Default exact | All exact | Default exposures | Extra default / all |
| --- | --- | --- | --- | --- | --- | --- |
| Correspondence | 25 | 58 | 42 | 49 | 16 | 2 / 9 |
| Identity and tax | 25 | 58 | 32 | 35 | 21 | 5 / 12 |
| Payments | 20 | 43 | 42 | 42 | 0 | 4 / 11 |
| Structured records | 10 | 29 | 21 | 21 | 7 | 3 / 5 |
| Longer threads | 20 | 74 | 61 | 65 | 11 | 6 / 11 |
| Negative controls | 20 | 0 | 0 | 0 | 0 | 12 / 34 |
| EN | 48 | 95 | 74 | 76 | 20 | 15 / 37 |
| UK | 48 | 112 | 85 | 90 | 19 | 14 / 31 |
| MIX | 24 | 55 | 39 | 46 | 16 | 3 / 14 |

The last three rows regroup the same documents by language. UK denotes Ukrainian.

## Per document

| File | Scenario | Language | Targets | Exact default / all | Visible default / all | Partial default / all | Extra default / all |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [001](001.txt) | Kayak rental | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [002](002.txt) | Нічна евакуація | UK | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 0 |
| [003](003.txt) | Sound check | MIX | 3 | 1 / 3 | 2 / 0 | 0 / 0 | 0 / 1 |
| [004](004.txt) | Donor wall | EN | 2 | 1 / 1 | 0 / 0 | 1 / 1 | 0 / 0 |
| [005](005.txt) | Знайдений телефон | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [006](006.txt) | Community orchestra | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [007](007.txt) | Кастинг | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [008](008.txt) | Kitchen rota | MIX | 3 | 1 / 2 | 2 / 0 | 0 / 1 | 0 / 0 |
| [009](009.txt) | Namesake confusion | EN | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [010](010.txt) | Лікарняна черга | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [011](011.txt) | Dial-in minutes | EN | 3 | 2 / 2 | 1 / 1 | 0 / 0 | 0 / 0 |
| [012](012.txt) | Підпис фотографа | UK | 2 | 0 / 2 | 2 / 0 | 0 / 0 | 0 / 0 |
| [013](013.txt) | Screen reader feedback | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [014](014.txt) | Snow delay | MIX | 2 | 1 / 1 | 1 / 0 | 0 / 1 | 0 / 1 |
| [015](015.txt) | Майстерня | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [016](016.txt) | Emergency voicemail | EN | 2 | 1 / 1 | 1 / 1 | 0 / 0 | 0 / 1 |
| [017](017.txt) | Книжковий обмін | UK | 3 | 2 / 2 | 1 / 0 | 0 / 1 | 0 / 0 |
| [018](018.txt) | Stage manager | EN | 2 | 1 / 1 | 1 / 0 | 0 / 1 | 0 / 0 |
| [019](019.txt) | Portrait caption | MIX | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 0 |
| [020](020.txt) | Суботник | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [021](021.txt) | Study group | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [022](022.txt) | Відеодзвінок | UK | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 1 |
| [023](023.txt) | School pickup | EN | 3 | 2 / 2 | 1 / 0 | 0 / 1 | 0 / 0 |
| [024](024.txt) | Spelling request | MIX | 2 | 1 / 1 | 1 / 1 | 0 / 0 | 0 / 0 |
| [025](025.txt) | Підміна екскурсовода | UK | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 1 / 1 |
| [026](026.txt) | Research visa | EN | 2 | 1 / 1 | 1 / 1 | 0 / 0 | 0 / 0 |
| [027](027.txt) | Копія витягу | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [028](028.txt) | Temporary access | MIX | 3 | 1 / 1 | 2 / 1 | 0 / 0 | 0 / 0 |
| [029](029.txt) | Registry correction | EN | 1 | 0 / 0 | 1 / 0 | 0 / 0 | 0 / 1 |
| [030](030.txt) | Нотаріальний запит | UK | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [031](031.txt) | Benefits claim | EN | 2 | 0 / 0 | 1 / 0 | 0 / 1 | 1 / 1 |
| [032](032.txt) | Контракт моряка | UK | 2 | 1 / 1 | 1 / 1 | 0 / 0 | 0 / 1 |
| [033](033.txt) | Document handover | MIX | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [034](034.txt) | Lease verification | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [035](035.txt) | Сімейний архів | UK | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 0 |
| [036](036.txt) | Consular receipt | EN | 4 | 0 / 2 | 4 / 2 | 0 / 0 | 0 / 0 |
| [037](037.txt) | Перевірка платника | UK | 2 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 1 |
| [038](038.txt) | Passport queue | MIX | 2 | 0 / 0 | 2 / 1 | 0 / 1 | 0 / 0 |
| [039](039.txt) | Payroll migration | EN | 2 | 1 / 1 | 1 / 0 | 0 / 0 | 0 / 1 |
| [040](040.txt) | Вступна кампанія | UK | 3 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [041](041.txt) | Surname update | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [042](042.txt) | Обмін посвідчення | UK | 2 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [043](043.txt) | Embassy callback | MIX | 2 | 1 / 1 | 1 / 1 | 0 / 0 | 0 / 1 |
| [044](044.txt) | Archive index | EN | 2 | 0 / 0 | 2 / 0 | 0 / 0 | 0 / 1 |
| [045](045.txt) | Страхування багажу | UK | 2 | 1 / 1 | 1 / 0 | 0 / 1 | 1 / 1 |
| [046](046.txt) | Quarterly filing | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [047](047.txt) | Повторний вхід | UK | 2 | 1 / 1 | 1 / 1 | 0 / 0 | 0 / 0 |
| [048](048.txt) | Split ownership | MIX | 4 | 4 / 4 | 0 / 0 | 0 / 0 | 0 / 0 |
| [049](049.txt) | Wrong identity column | EN | 2 | 1 / 1 | 1 / 0 | 0 / 0 | 0 / 1 |
| [050](050.txt) | Черга на кордоні | UK | 4 | 3 / 3 | 1 / 0 | 0 / 1 | 0 / 0 |
| [051](051.txt) | Damaged goods | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [052](052.txt) | Премія перекладачу | UK | 3 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [053](053.txt) | Currency correction | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [054](054.txt) | Gym freeze | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [055](055.txt) | Застава за інструмент | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [056](056.txt) | Promotion reversal | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [057](057.txt) | Виплата стипендії | UK | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 1 |
| [058](058.txt) | Audit trail | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [059](059.txt) | Shared studio | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [060](060.txt) | Помилковий переказ | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [061](061.txt) | Wedding vendor | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [062](062.txt) | Розрахунок за пальне | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [063](063.txt) | Currency exchange | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [064](064.txt) | Terminal swap | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [065](065.txt) | Оплата гуртка | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [066](066.txt) | Charity raffle | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [067](067.txt) | Гонорар авторці | UK | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 1 |
| [068](068.txt) | Account switch | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [069](069.txt) | Lost wallet alert | EN | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [070](070.txt) | Повернення коштів за зал | UK | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 1 |
| [071](071.txt) | Data mapping | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [072](072.txt) | Електронний пропуск | UK | 3 | 1 / 1 | 2 / 2 | 0 / 0 | 0 / 1 |
| [073](073.txt) | Chat export | MIX | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [074](074.txt) | Nested contact | EN | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 1 |
| [075](075.txt) | Список рейсу | UK | 4 | 1 / 1 | 2 / 2 | 1 / 1 | 0 / 0 |
| [076](076.txt) | Ticket comment | EN | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 1 / 1 |
| [077](077.txt) | QR payload | MIX | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [078](078.txt) | Оновлення бази | UK | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [079](079.txt) | CSV punctuation | EN | 2 | 1 / 1 | 1 / 1 | 0 / 0 | 1 / 1 |
| [080](080.txt) | Зворотний порядок | UK | 3 | 1 / 1 | 1 / 0 | 0 / 0 | 1 / 1 |
| [081](081.txt) | Cancelled repair | EN | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 1 / 1 |
| [082](082.txt) | Оренда костюмів | UK | 4 | 2 / 3 | 2 / 0 | 0 / 1 | 0 / 0 |
| [083](083.txt) | Ticket reassignment | MIX | 4 | 4 / 4 | 0 / 0 | 0 / 0 | 0 / 1 |
| [084](084.txt) | Accommodation search | EN | 3 | 2 / 2 | 1 / 0 | 0 / 1 | 0 / 0 |
| [085](085.txt) | Три покоління | UK | 4 | 4 / 4 | 0 / 0 | 0 / 0 | 0 / 0 |
| [086](086.txt) | Account recovery | EN | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 1 / 1 |
| [087](087.txt) | Довідка з банку | UK | 4 | 4 / 4 | 0 / 0 | 0 / 0 | 1 / 1 |
| [088](088.txt) | Lost in translation | MIX | 3 | 2 / 3 | 1 / 0 | 0 / 0 | 0 / 0 |
| [089](089.txt) | Volunteer reimbursement | EN | 4 | 3 / 3 | 1 / 0 | 0 / 1 | 1 / 1 |
| [090](090.txt) | Пошта зі смартфона | UK | 4 | 4 / 4 | 0 / 0 | 0 / 0 | 0 / 1 |
| [091](091.txt) | Number collision | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [092](092.txt) | Прізвище з апострофом | UK | 4 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 1 |
| [093](093.txt) | Tour passes | MIX | 4 | 2 / 3 | 2 / 1 | 0 / 0 | 0 / 0 |
| [094](094.txt) | Booking under alias | EN | 4 | 3 / 3 | 0 / 0 | 1 / 1 | 0 / 1 |
| [095](095.txt) | Імпорт з паперу | UK | 3 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [096](096.txt) | Duplicate beneficiaries | EN | 5 | 5 / 5 | 0 / 0 | 0 / 0 | 1 / 1 |
| [097](097.txt) | Розклад на табло | UK | 4 | 2 / 2 | 2 / 2 | 0 / 0 | 0 / 0 |
| [098](098.txt) | Remote onboarding | MIX | 4 | 3 / 4 | 1 / 0 | 0 / 0 | 1 / 1 |
| [099](099.txt) | Missing emergency contact | EN | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [100](100.txt) | Зміна договору | UK | 5 | 5 / 5 | 0 / 0 | 0 / 0 | 0 / 1 |
| [101](101.txt) | Train menu | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [102](102.txt) | Квитанція термінала | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 1 |
| [103](103.txt) | Camera diagnostics | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 2 |
| [104](104.txt) | Factory markings | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 1 |
| [105](105.txt) | Прогноз | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [106](106.txt) | Sports commentary | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 2 |
| [107](107.txt) | Накладна на тканину | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 2 |
| [108](108.txt) | Software tutorial | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [109](109.txt) | Music school rooms | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 4 |
| [110](110.txt) | Замовлення книжок | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [111](111.txt) | Parts database | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 2 / 2 |
| [112](112.txt) | Технічна перерва | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 2 |
| [113](113.txt) | Printer calibration | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [114](114.txt) | Bus route | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 3 |
| [115](115.txt) | Шаховий турнір | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 3 |
| [116](116.txt) | Parcel kiosk | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [117](117.txt) | Навчальний стенд | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 1 |
| [118](118.txt) | Retail signage | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [119](119.txt) | Conference Wi-Fi | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 2 / 2 |
| [120](120.txt) | Виставка | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 2 |

## Differences from the key

Each target shows default / all. Positions start at zero and exclude the end. A low-tier extra is unchecked by default.

- [002.txt](002.txt) · name 20–32 → visible / exact via name 20–32 (low)
- [003.txt](003.txt) · name 31–42 → visible / exact via name 31–42 (low) · name 77–87 → visible / exact via name 77–87 (low) · extra name 3–11 (low)
- [004.txt](004.txt) · name 29–42 → partial / partial via name 32–42 (medium)
- [007.txt](007.txt) · extra name 99–114 (low)
- [008.txt](008.txt) · name 31–39 → visible / exact via name 31–39 (low) · name 42–63 → visible / partial via name 42–55 (low)
- [011.txt](011.txt) · name 15–30 → visible / visible
- [012.txt](012.txt) · name 19–30 → visible / exact via name 19–30 (low) · name 36–47 → visible / exact via name 36–47 (low)
- [013.txt](013.txt) · extra name 51–64 (low)
- [014.txt](014.txt) · name 82–92 → visible / partial via name 68–87 (low) · extra name 22–31 (low)
- [015.txt](015.txt) · extra phone 82–92 (high)
- [016.txt](016.txt) · name 11–21 → visible / visible · extra name 47–57 (low)
- [017.txt](017.txt) · name 8–15 → visible / partial via name 0–11 (low)
- [018.txt](018.txt) · name 4–20 → visible / partial via name 0–10 (low)
- [019.txt](019.txt) · name 23–38 → visible / exact via name 23–38 (low)
- [021.txt](021.txt) · extra name 124–138 (low)
- [022.txt](022.txt) · extra phone 23–34 (low)
- [023.txt](023.txt) · name 7–17 → visible / partial via name 0–12 (low)
- [024.txt](024.txt) · name 67–80 → visible / visible
- [025.txt](025.txt) · extra name 68–81 (medium)
- [026.txt](026.txt) · passport 58–66 → visible / visible
- [027.txt](027.txt) · extra phone 96–106 (medium)
- [028.txt](028.txt) · identity 46–55 → visible / wrong kind via phone 46–55 (low) · passport 86–94 → visible / visible
- [029.txt](029.txt) · identity 60–69 → visible / wrong kind via phone 60–69 (low) · extra phone 96–105 (low)
- [031.txt](031.txt) · name 9–19 → visible / partial via name 0–15 (low) · tax 38–48 → wrong kind / wrong kind via phone 38–48 (medium) · extra phone 71–81 (medium)
- [032.txt](032.txt) · passport 70–78 → visible / visible · extra name 0–10 (low)
- [034.txt](034.txt) · extra phone 45–54 (low)
- [035.txt](035.txt) · name 33–43 → visible / exact via name 33–43 (low)
- [036.txt](036.txt) · name 14–22 → visible / exact via name 14–22 (low) · passport 30–38 → visible / visible · name 53–62 → visible / exact via name 53–62 (low) · passport 70–78 → visible / visible
- [037.txt](037.txt) · tax 53–63 → wrong kind / wrong kind via phone 53–63 (medium) · tax 75–85 → wrong kind / wrong kind via phone 75–85 (medium) · extra phone 119–129 (medium)
- [038.txt](038.txt) · passport 57–66 → visible / visible · name 76–85 → visible / partial via name 67–80 (low)
- [039.txt](039.txt) · tax 100–110 → visible / wrong kind via phone 100–110 (low) · extra phone 16–25 (low)
- [040.txt](040.txt) · name 49–60 → fully masked with different boundaries / fully masked with different boundaries via name 39–60 (medium)
- [042.txt](042.txt) · tax 48–58 → wrong kind / wrong kind via phone 48–58 (medium)
- [043.txt](043.txt) · passport 85–93 → visible / visible · extra phone 10–20 (low)
- [044.txt](044.txt) · identity 66–75 → visible / wrong kind via phone 66–75 (low) · identity 86–95 → visible / wrong kind via phone 86–95 (low) · extra name 0–9 (low)
- [045.txt](045.txt) · passport 66–75 → visible / partial via name 58–68 (low) · extra phone 97–108 (medium)
- [046.txt](046.txt) · extra phone 98–108 (medium)
- [047.txt](047.txt) · passport 44–52 → visible / visible
- [049.txt](049.txt) · identity 61–70 → visible / wrong kind via phone 61–70 (low) · extra phone 14–23 (low)
- [050.txt](050.txt) · name 35–43 → visible / partial via name 29–39 (low)
- [052.txt](052.txt) · tax 124–134 → wrong kind / wrong kind via phone 124–134 (medium)
- [053.txt](053.txt) · extra name 95–113 (low)
- [054.txt](054.txt) · extra phone 7–17 (medium)
- [055.txt](055.txt) · extra phone 94–104 (high)
- [057.txt](057.txt) · extra name 121–133 (low)
- [058.txt](058.txt) · extra card 13–29 (medium)
- [063.txt](063.txt) · extra phone 18–27 (low)
- [064.txt](064.txt) · extra card 7–23 (medium)
- [066.txt](066.txt) · extra phone 108–117 (low)
- [067.txt](067.txt) · extra name 13–22 (low)
- [068.txt](068.txt) · extra phone 129–139 (low)
- [070.txt](070.txt) · extra name 0–13 (low)
- [072.txt](072.txt) · name 39–43 → visible / visible · name 54–59 → visible / visible · extra phone 98–108 (low)
- [074.txt](074.txt) · extra phone 57–69 (low)
- [075.txt](075.txt) · passport 47–55 → visible / visible · name 67–77 → partial / partial via name 71–77 (medium) · passport 78–86 → visible / visible
- [076.txt](076.txt) · extra phone 98–108 (medium)
- [079.txt](079.txt) · name 88–102 → visible / visible · extra phone 76–86 (medium)
- [080.txt](080.txt) · identity 32–41 → visible / wrong kind via phone 32–41 (low) · tax 60–70 → wrong kind / wrong kind via phone 60–70 (medium) · extra phone 88–98 (high)
- [081.txt](081.txt) · extra phone 67–77 (medium)
- [082.txt](082.txt) · name 58–69 → visible / exact via name 58–69 (low) · name 182–193 → visible / partial via name 175–187 (low)
- [083.txt](083.txt) · extra phone 5–15 (low)
- [084.txt](084.txt) · name 24–38 → visible / partial via name 24–31 (low), name 33–38 (low)
- [086.txt](086.txt) · extra phone 205–215 (medium)
- [087.txt](087.txt) · extra phone 245–255 (medium)
- [088.txt](088.txt) · name 47–58 → visible / exact via name 47–58 (low)
- [089.txt](089.txt) · name 188–201 → visible / partial via name 188–196 (low) · extra phone 103–113 (medium)
- [090.txt](090.txt) · extra name 239–253 (low)
- [092.txt](092.txt) · name 53–68 → fully masked with different boundaries / fully masked with different boundaries via name 46–68 (medium) · extra name 135–143 (low)
- [093.txt](093.txt) · name 32–40 → visible / exact via name 32–40 (low) · name 64–78 → visible / visible
- [094.txt](094.txt) · name 46–59 → partial / partial via name 46–50 (high) · extra phone 139–149 (low)
- [095.txt](095.txt) · tax 103–113 → wrong kind / wrong kind via phone 103–113 (medium)
- [096.txt](096.txt) · extra name 39–56 (high)
- [097.txt](097.txt) · name 37–51 → visible / visible · name 73–86 → visible / visible
- [098.txt](098.txt) · name 111–122 → visible / exact via name 111–122 (low) · extra phone 211–221 (high)
- [100.txt](100.txt) · extra phone 101–110 (low)
- [101.txt](101.txt) · extra name 0–15 (low)
- [102.txt](102.txt) · extra phone 9–19 (high)
- [103.txt](103.txt) · extra name 0–12 (low) · extra phone 63–75 (medium)
- [104.txt](104.txt) · extra card 18–34 (medium)
- [105.txt](105.txt) · extra name 12–23 (low)
- [106.txt](106.txt) · extra name 0–11 (low) · extra name 49–60 (low)
- [107.txt](107.txt) · extra phone 26–36 (medium) · extra name 46–60 (low)
- [108.txt](108.txt) · extra name 101–115 (low)
- [109.txt](109.txt) · extra name 22–36 (low) · extra name 39–48 (low) · extra name 50–64 (low) · extra name 67–78 (low)
- [110.txt](110.txt) · extra name 80–97 (low)
- [111.txt](111.txt) · extra phone 22–32 (high) · extra card 43–59 (medium)
- [112.txt](112.txt) · extra name 25–42 (low) · extra phone 74–84 (medium)
- [113.txt](113.txt) · extra phone 51–61 (low)
- [114.txt](114.txt) · extra name 10–25 (low) · extra name 37–48 (low) · extra name 74–82 (low)
- [115.txt](115.txt) · extra name 9–18 (low) · extra name 24–35 (low) · extra phone 62–72 (medium)
- [116.txt](116.txt) · extra phone 24–35 (low)
- [117.txt](117.txt) · extra phone 47–59 (medium)
- [118.txt](118.txt) · extra name 0–12 (low)
- [119.txt](119.txt) · extra name 13–24 (high) · extra phone 72–84 (medium)
- [120.txt](120.txt) · extra name 7–20 (low) · extra phone 62–72 (high)

## Limits

All 240 direct replacement comparisons passed against independently applied substitutions. These checks verify the selected ranges. They cannot detect an unlabelled secret. The author of these fictional cases knew the earlier failure modes. The answer key has no independent human review. This is a challenge set, so percentages do not predict typical user outcomes.


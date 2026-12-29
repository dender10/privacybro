# P050 · Unseen text benchmark

120 fictional documents scored with frozen UTF-16 labels. Each occurrence counts separately. Default uses high and medium confidence. All adds the unchecked low-confidence suggestions.

| Selection | Exact | Recall | Precision | Fully hidden | Wrong kind only | Partial | Visible | Documents with exposure | Extra | Controls clear | Perfect | Clean negatives |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| default | 137/161 | 85.1% | 90.7% | 139 | 0 | 3 | 19 | 20 | 9 | 149/158 | 91/120 | 18/20 |
| all | 146/161 | 90.7% | 67.9% | 149 | 1 | 9 | 3 | 12 | 57 | 101/158 | 63/120 | 9/20 |

Exact requires the correct category and both boundaries. Precision divides exact matches by predictions. Fully hidden includes complete coverage with a different category or different boundaries. Partial and visible distinguish some exposure from full exposure. Extra predictions do not overlap any sensitive target. Controls clear counts labelled items untouched by any selected prediction. Perfect means every prediction matches the answer key exactly.

## By category

| Type | Targets | Default exact | All exact | Default fully hidden | Default partial | Default visible | All partial | All visible | Extra default / all |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| name | 75 | 58 | 62 | 60 | 3 | 12 | 9 | 2 | 5 / 44 |
| phone | 26 | 20 | 25 | 20 | 0 | 6 | 0 | 1 | 3 / 11 |
| email | 12 | 12 | 12 | 12 | 0 | 0 | 0 | 0 | 0 / 0 |
| passport | 10 | 10 | 10 | 10 | 0 | 0 | 0 | 0 | 0 / 0 |
| identity | 6 | 5 | 5 | 5 | 0 | 1 | 0 | 0 | 0 / 0 |
| tax | 9 | 9 | 9 | 9 | 0 | 0 | 0 | 0 | 0 / 0 |
| card | 14 | 14 | 14 | 14 | 0 | 0 | 0 | 0 | 1 / 2 |
| iban | 9 | 9 | 9 | 9 | 0 | 0 | 0 | 0 | 0 / 0 |

## By scenario and language

| Set | Documents | Targets | Default exact | All exact | Default exposures | Extra default / all |
| --- | --- | --- | --- | --- | --- | --- |
| Unfamiliar names | 40 | 64 | 48 | 54 | 14 | 4 / 26 |
| Contact and document numbers | 40 | 67 | 60 | 63 | 7 | 1 / 8 |
| Payments | 20 | 30 | 29 | 29 | 1 | 1 / 4 |
| Negative controls | 20 | 0 | 0 | 0 | 0 | 3 / 19 |
| EN | 48 | 65 | 54 | 59 | 11 | 8 / 26 |
| UK | 48 | 60 | 52 | 53 | 7 | 1 / 14 |
| MIX | 24 | 36 | 31 | 34 | 4 | 0 / 17 |

The last three rows regroup the same documents by language. UK denotes Ukrainian.

## Per document

| File | Scenario | Language | Targets | Exact default / all | Visible default / all | Partial default / all | Extra default / all |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [001](001.txt) | Wind tunnel | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 1 |
| [002](002.txt) | Lift outage | EN | 1 | 0 / 0 | 1 / 0 | 0 / 1 | 0 / 1 |
| [003](003.txt) | Reading list | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [004](004.txt) | Science fair | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [005](005.txt) | Matinee | EN | 1 | 0 / 0 | 1 / 1 | 0 / 0 | 0 / 1 |
| [006](006.txt) | Choir cue | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 1 |
| [007](007.txt) | Repair rota | EN | 4 | 2 / 4 | 2 / 0 | 0 / 0 | 0 / 0 |
| [008](008.txt) | Trail guide | EN | 2 | 0 / 1 | 2 / 0 | 0 / 1 | 0 / 0 |
| [009](009.txt) | Театральна афіша | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [010](010.txt) | Керамічна піч | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [011](011.txt) | Місце зустрічі | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [012](012.txt) | Зміна в бібліотеці | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [013](013.txt) | Виправлення диплома | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [014](014.txt) | Столик у кав’ярні | UK | 1 | 0 / 0 | 0 / 0 | 1 / 1 | 0 / 0 |
| [015](015.txt) | Догляд за рослинами | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [016](016.txt) | Заміна на радіо | UK | 1 | 0 / 0 | 1 / 0 | 0 / 1 | 0 / 0 |
| [017](017.txt) | Two alphabets | MIX | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 1 |
| [018](018.txt) | Festival credit | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [019](019.txt) | Ticket correction | MIX | 2 | 0 / 0 | 1 / 1 | 0 / 0 | 0 / 1 |
| [020](020.txt) | Studio link | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [021](021.txt) | Garden contest | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [022](022.txt) | Accordion class | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 1 |
| [023](023.txt) | Film reel | EN | 2 | 1 / 1 | 0 / 0 | 1 / 1 | 0 / 1 |
| [024](024.txt) | Arrival board | EN | 1 | 0 / 0 | 0 / 0 | 1 / 1 | 0 / 1 |
| [025](025.txt) | Caption file | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [026](026.txt) | Museum donor | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [027](027.txt) | Message forwarding | EN | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 1 |
| [028](028.txt) | Caretaker | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [029](029.txt) | Аудіоопис | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [030](030.txt) | Вітальне слово | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [031](031.txt) | Таблички на дверях | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [032](032.txt) | Книжкова полиця | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [033](033.txt) | Виготовлення печатки | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [034](034.txt) | Вокальна студія | UK | 1 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| [035](035.txt) | Семінар | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [036](036.txt) | Оголошення у вагоні | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [037](037.txt) | Dress fitting | MIX | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 1 |
| [038](038.txt) | Language exchange | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [039](039.txt) | Roster import | MIX | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 2 |
| [040](040.txt) | Silent auction | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [041](041.txt) | Package mix-up | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [042](042.txt) | Support handoff | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [043](043.txt) | Number port | EN | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 0 |
| [044](044.txt) | Track inspection | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 1 |
| [045](045.txt) | Exhibit guide | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [046](046.txt) | Embedded contact | EN | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 0 |
| [047](047.txt) | Delivery exception | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [048](048.txt) | Time capsule | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [049](049.txt) | Контроль якості | UK | 1 | 0 / 0 | 1 / 1 | 0 / 0 | 0 / 0 |
| [050](050.txt) | Банківський дзвінок | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [051](051.txt) | Квиток на лекцію | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [052](052.txt) | Черговий зв’язок | UK | 2 | 1 / 1 | 1 / 0 | 0 / 1 | 0 / 0 |
| [053](053.txt) | Облік замовлень | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [054](054.txt) | Уточнення складу | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 1 |
| [055](055.txt) | Підпис до фото | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [056](056.txt) | Перенесення сеансу | UK | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 1 |
| [057](057.txt) | Cable return | MIX | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 1 |
| [058](058.txt) | Dual inbox | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [059](059.txt) | Time zone | MIX | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 1 |
| [060](060.txt) | Workshop QR | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [061](061.txt) | Visa envelope | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [062](062.txt) | Civil record | EN | 1 | 0 / 0 | 1 / 0 | 0 / 0 | 0 / 0 |
| [063](063.txt) | Scholarship tax | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [064](064.txt) | Scanned amendment | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [065](065.txt) | Permit desk | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [066](066.txt) | Unpacked fields | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [067](067.txt) | Payroll record | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [068](068.txt) | Two applicants | EN | 4 | 4 / 4 | 0 / 0 | 0 / 0 | 0 / 0 |
| [069](069.txt) | Копія документа | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [070](070.txt) | Податкова довідка | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [071](071.txt) | Відновлення картки | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [072](072.txt) | Архів заяв | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [073](073.txt) | Заповнення анкети | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [074](074.txt) | Пільговий проїзд | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [075](075.txt) | Роздруківка | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [076](076.txt) | Заява на гурток | UK | 2 | 1 / 1 | 1 / 0 | 0 / 1 | 0 / 0 |
| [077](077.txt) | Mixed clipboard | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [078](078.txt) | Resident import | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [079](079.txt) | Two systems | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [080](080.txt) | Audit appendix | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [081](081.txt) | Hotel refund | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [082](082.txt) | Standing order | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [083](083.txt) | Payment dispute | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [084](084.txt) | Factory allowance | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 1 |
| [085](085.txt) | Deposit split | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [086](086.txt) | Payment link | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [087](087.txt) | Archive transfer | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [088](088.txt) | Terminal logs | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [089](089.txt) | Повернення авансу | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [090](090.txt) | Переказ родині | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [091](091.txt) | Зміна реквізитів | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [092](092.txt) | Виписка за травень | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [093](093.txt) | Оплата майстерні | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [094](094.txt) | Помилка в рахунку | UK | 2 | 1 / 1 | 1 / 0 | 0 / 1 | 0 / 0 |
| [095](095.txt) | Два примірники | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [096](096.txt) | Подвійне списання | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [097](097.txt) | Expense export | MIX | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [098](098.txt) | Bank address | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [099](099.txt) | Rent reminder | MIX | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [100](100.txt) | Trouble ticket | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [101](101.txt) | Astronomy timetable | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 2 |
| [102](102.txt) | Bulk telemetry | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| [103](103.txt) | Menu board | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 2 |
| [104](104.txt) | Freight manifest | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 2 / 2 |
| [105](105.txt) | Racing results | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [106](106.txt) | Navigation log | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [107](107.txt) | Stage props | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 1 |
| [108](108.txt) | Printer calibration | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 2 |
| [109](109.txt) | Музична добірка | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [110](110.txt) | Вимірювання напруги | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| [111](111.txt) | Сорт насіння | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| [112](112.txt) | Музейна навігація | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 3 |
| [113](113.txt) | Касовий журнал | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| [114](114.txt) | Відправлення посилки | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| [115](115.txt) | Нічний маршрут | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 2 |
| [116](116.txt) | Пакетна обробка | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| [117](117.txt) | Map legend | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 2 |
| [118](118.txt) | Parcel scanner | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| [119](119.txt) | Theme settings | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| [120](120.txt) | Sound archive | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |

## Differences from the key

Each target shows default / all. Positions start at zero and exclude the end. A low-tier extra is unchecked by default.

- [001.txt](001.txt) · extra name 47–61 (low)
- [002.txt](002.txt) · name 41–50 → visible / partial via name 37–45 (low) · extra name 12–21 (low)
- [005.txt](005.txt) · name 3–19 → visible / visible · extra name 62–72 (low)
- [006.txt](006.txt) · extra name 55–67 (low)
- [007.txt](007.txt) · phone 30–42 → visible / exact via phone 30–42 (low) · phone 56–68 → visible / exact via phone 56–68 (low)
- [008.txt](008.txt) · name 53–61 → visible / exact via name 53–61 (low) · name 68–76 → visible / partial via name 63–71 (low)
- [012.txt](012.txt) · extra name 0–13 (low)
- [014.txt](014.txt) · name 19–34 → partial / partial via name 19–24 (high)
- [015.txt](015.txt) · extra name 36–50 (low)
- [016.txt](016.txt) · name 44–57 → visible / partial via name 44–53 (low)
- [017.txt](017.txt) · name 35–47 → visible / exact via name 35–47 (low) · extra name 56–66 (low)
- [018.txt](018.txt) · extra name 39–48 (low)
- [019.txt](019.txt) · name 8–20 → fully masked with different boundaries / fully masked with different boundaries via name 0–20 (medium) · name 26–38 → visible / visible · extra name 65–76 (low)
- [020.txt](020.txt) · extra name 69–82 (low)
- [022.txt](022.txt) · extra name 9–21 (low)
- [023.txt](023.txt) · name 15–31 → partial / partial via name 22–31 (medium) · extra name 72–83 (low)
- [024.txt](024.txt) · name 53–65 → partial / partial via name 53–61 (medium) · extra name 67–84 (low)
- [025.txt](025.txt) · extra name 58–68 (high)
- [026.txt](026.txt) · extra name 0–11 (medium)
- [027.txt](027.txt) · extra name 59–73 (low)
- [028.txt](028.txt) · extra name 36–46 (medium)
- [031.txt](031.txt) · extra name 9–22 (medium)
- [032.txt](032.txt) · extra name 16–30 (low)
- [034.txt](034.txt) · name 11–25 → fully masked with different boundaries / fully masked with different boundaries via name 0–25 (medium)
- [035.txt](035.txt) · extra name 57–68 (low)
- [036.txt](036.txt) · extra name 69–80 (low)
- [037.txt](037.txt) · name 17–30 → visible / exact via name 17–30 (low) · extra name 65–76 (low)
- [038.txt](038.txt) · extra name 48–62 (low)
- [039.txt](039.txt) · name 48–60 → visible / exact via name 48–60 (low) · extra name 35–46 (low) · extra name 61–72 (low)
- [040.txt](040.txt) · extra name 8–18 (low)
- [043.txt](043.txt) · phone 37–49 → visible / exact via phone 37–49 (low)
- [044.txt](044.txt) · extra phone 9–19 (low)
- [046.txt](046.txt) · phone 45–55 → visible / exact via phone 45–55 (low)
- [049.txt](049.txt) · phone 52–65 → visible / visible
- [052.txt](052.txt) · name 12–24 → visible / partial via name 0–16 (low)
- [054.txt](054.txt) · extra phone 12–24 (low)
- [056.txt](056.txt) · phone 44–57 → visible / exact via phone 44–57 (low) · extra phone 75–85 (low)
- [057.txt](057.txt) · extra phone 12–24 (low)
- [059.txt](059.txt) · extra phone 10–20 (low)
- [060.txt](060.txt) · extra phone 12–22 (low)
- [062.txt](062.txt) · identity 26–35 → visible / wrong kind via phone 26–35 (low)
- [067.txt](067.txt) · extra phone 61–71 (medium)
- [076.txt](076.txt) · name 9–21 → visible / partial via name 0–14 (low)
- [080.txt](080.txt) · extra phone 10–20 (low)
- [084.txt](084.txt) · extra phone 59–69 (low)
- [088.txt](088.txt) · extra phone 32–42 (medium)
- [094.txt](094.txt) · name 12–21 → visible / partial via name 0–16 (low)
- [098.txt](098.txt) · extra name 6–21 (low)
- [100.txt](100.txt) · extra card 15–31 (low)
- [101.txt](101.txt) · extra name 0–11 (low) · extra name 35–46 (low)
- [103.txt](103.txt) · extra name 18–29 (low) · extra name 43–53 (low)
- [104.txt](104.txt) · extra phone 26–36 (medium) · extra card 37–53 (high)
- [105.txt](105.txt) · extra name 34–45 (low)
- [106.txt](106.txt) · extra name 63–79 (low)
- [107.txt](107.txt) · extra name 15–28 (medium)
- [108.txt](108.txt) · extra name 14–25 (low) · extra name 30–41 (low)
- [109.txt](109.txt) · extra name 66–77 (low)
- [112.txt](112.txt) · extra name 10–21 (low) · extra name 47–59 (low) · extra name 74–88 (low)
- [115.txt](115.txt) · extra name 32–45 (low) · extra name 62–74 (low)
- [117.txt](117.txt) · extra name 11–22 (low) · extra name 33–41 (low)

## Limits

All 240 direct replacement comparisons passed against independently applied substitutions. These checks verify the selected ranges. They cannot detect an unlabelled secret. The author of these fictional cases knew the earlier failure modes. The answer key has no independent human review. This is a challenge set, so percentages do not predict typical user outcomes.


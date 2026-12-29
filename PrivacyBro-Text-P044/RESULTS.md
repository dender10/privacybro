# P044 · Unseen text benchmark

120 fictional documents scored with frozen UTF-16 labels. Each occurrence counts separately. Default uses high and medium confidence. All adds the unchecked low-confidence suggestions.

| Selection | Exact | Recall | Precision | Fully hidden | Wrong kind only | Partial | Visible | Documents with exposure | Extra | Controls clear | Perfect | Clean negatives |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| default | 134/172 | 77.9% | 64.1% | 138 | 3 | 6 | 28 | 31 | 65 | 108/172 | 44/120 | 10/20 |
| all | 144/172 | 83.7% | 52.6% | 152 | 7 | 15 | 5 | 19 | 107 | 66/172 | 34/120 | 0/20 |

Exact requires the correct category and both boundaries. Precision divides exact matches by predictions. Fully hidden includes complete coverage with a different category or different boundaries. Partial and visible distinguish some exposure from full exposure. Extra predictions do not overlap any sensitive target. Controls clear counts labelled items untouched by any selected prediction. Perfect means every prediction matches the answer key exactly.

## By category

| Type | Targets | Default exact | All exact | Default fully hidden | Default partial | Default visible | All partial | All visible | Extra default / all |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| name | 83 | 53 | 63 | 54 | 6 | 23 | 15 | 4 | 3 / 23 |
| email | 12 | 12 | 12 | 12 | 0 | 0 | 0 | 0 | 0 / 0 |
| phone | 23 | 23 | 23 | 23 | 0 | 0 | 0 | 0 | 51 / 72 |
| passport | 11 | 10 | 10 | 10 | 0 | 1 | 0 | 1 | 0 / 0 |
| identity | 10 | 6 | 6 | 6 | 0 | 4 | 0 | 0 | 0 / 0 |
| tax | 12 | 9 | 9 | 12 | 0 | 0 | 0 | 0 | 0 / 0 |
| card | 11 | 11 | 11 | 11 | 0 | 0 | 0 | 0 | 11 / 12 |
| iban | 10 | 10 | 10 | 10 | 0 | 0 | 0 | 0 | 0 / 0 |

## By scenario and language

| Set | Documents | Targets | Default exact | All exact | Default exposures | Extra default / all |
| --- | --- | --- | --- | --- | --- | --- |
| Unfamiliar names | 40 | 72 | 53 | 59 | 19 | 17 / 19 |
| Contact and document numbers | 40 | 62 | 48 | 51 | 10 | 16 / 25 |
| Payments | 20 | 38 | 33 | 34 | 5 | 14 / 17 |
| Negative controls | 20 | 0 | 0 | 0 | 0 | 18 / 46 |
| EN | 48 | 68 | 48 | 51 | 18 | 31 / 44 |
| UK | 48 | 69 | 59 | 61 | 8 | 24 / 40 |
| MIX | 24 | 35 | 27 | 32 | 8 | 10 / 23 |

The last three rows regroup the same documents by language. UK denotes Ukrainian.

## Per document

| File | Scenario | Language | Targets | Exact default / all | Visible default / all | Partial default / all | Extra default / all |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [001](001.txt) | Wrong sleeve | EN | 1 | 0 / 0 | 1 / 0 | 0 / 1 | 1 / 1 |
| [002](002.txt) | Shortlisted translation | EN | 3 | 1 / 1 | 0 / 0 | 2 / 2 | 2 / 2 |
| [003](003.txt) | Reserves at weigh-in | EN | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 0 |
| [004](004.txt) | Evening lockup | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [005](005.txt) | Braille labels | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [006](006.txt) | Backstage pass reprint | EN | 2 | 1 / 1 | 1 / 0 | 0 / 1 | 1 / 1 |
| [007](007.txt) | Dog walking rota | EN | 1 | 0 / 0 | 1 / 1 | 0 / 0 | 0 / 0 |
| [008](008.txt) | Return label | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [009](009.txt) | Donor wall spacing | EN | 1 | 0 / 0 | 0 / 0 | 1 / 1 | 0 / 0 |
| [010](010.txt) | Caption track | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [011](011.txt) | Shared practice log | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [012](012.txt) | Oral history consent | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [013](013.txt) | Two similar surnames | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [014](014.txt) | Duplicate kiln booking | EN | 2 | 1 / 1 | 1 / 1 | 0 / 0 | 1 / 1 |
| [015](015.txt) | Ferry manifest amendment | EN | 2 | 1 / 1 | 1 / 1 | 0 / 0 | 0 / 0 |
| [016](016.txt) | Press accreditation | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [017](017.txt) | Інвентаризація майстерні | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [018](018.txt) | Підпис до фото | UK | 2 | 1 / 1 | 1 / 0 | 0 / 1 | 0 / 0 |
| [019](019.txt) | Передача чергування | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [020](020.txt) | Замовлення саджанців | UK | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 1 / 1 |
| [021](021.txt) | Список до друку | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [022](022.txt) | Повторне пломбування | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [023](023.txt) | Ноти для хору | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [024](024.txt) | Виправлення афіші | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [025](025.txt) | Чат веломайстерні | UK | 1 | 0 / 0 | 1 / 1 | 0 / 0 | 0 / 0 |
| [026](026.txt) | Номер на глиняній формі | UK | 2 | 1 / 1 | 1 / 0 | 0 / 1 | 1 / 1 |
| [027](027.txt) | Витяг із протоколу | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [028](028.txt) | Пробний примірник | UK | 3 | 2 / 3 | 1 / 0 | 0 / 0 | 0 / 0 |
| [029](029.txt) | Вкладка в архіві | UK | 1 | 0 / 1 | 1 / 0 | 0 / 0 | 0 / 0 |
| [030](030.txt) | Вечірній виїзд | UK | 2 | 1 / 1 | 1 / 0 | 0 / 1 | 0 / 1 |
| [031](031.txt) | Заявка на перепустки | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [032](032.txt) | Зміна адреси для листів | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [033](033.txt) | Two sides of a badge | MIX | 3 | 1 / 3 | 2 / 0 | 0 / 0 | 1 / 1 |
| [034](034.txt) | Guest lecture audio | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [035](035.txt) | Seat change | MIX | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [036](036.txt) | Rain delay | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [037](037.txt) | Volunteer subtitle credits | MIX | 2 | 1 / 1 | 0 / 0 | 1 / 1 | 1 / 1 |
| [038](038.txt) | Wrong pigeonhole | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [039](039.txt) | Reserve skater | MIX | 1 | 0 / 1 | 1 / 0 | 0 / 0 | 0 / 0 |
| [040](040.txt) | Hand delivery | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [041](041.txt) | Overnight print run | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [042](042.txt) | Rush travel manifest | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [043](043.txt) | Duplicate visitor account | EN | 1 | 0 / 0 | 1 / 0 | 0 / 0 | 0 / 1 |
| [044](044.txt) | Freelancer intake | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [045](045.txt) | Show relay | EN | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 0 |
| [046](046.txt) | Arrival form correction | EN | 2 | 1 / 1 | 1 / 0 | 0 / 1 | 0 / 0 |
| [047](047.txt) | Badge desk transcription | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 1 |
| [048](048.txt) | Rail delay claim | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [049](049.txt) | Attachment audit | EN | 2 | 0 / 0 | 1 / 0 | 0 / 1 | 1 / 1 |
| [050](050.txt) | Diving permit renewal | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [051](051.txt) | Workshop issue tracker | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 2 |
| [052](052.txt) | Rental deposit check | EN | 1 | 0 / 0 | 1 / 0 | 0 / 0 | 0 / 0 |
| [053](053.txt) | Tax appeal voicemail | EN | 2 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [054](054.txt) | Festival accreditation | EN | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 0 |
| [055](055.txt) | Payroll conversion note | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [056](056.txt) | Witness register | EN | 2 | 1 / 1 | 1 / 0 | 0 / 0 | 0 / 1 |
| [057](057.txt) | Підміна кур’єра | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [058](058.txt) | Заява на гуртожиток | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 1 |
| [059](059.txt) | Опис вкладення | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [060](060.txt) | Повернення переплати | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [061](061.txt) | Чат із майстернею | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [062](062.txt) | Перепустка в читальню | UK | 2 | 1 / 1 | 1 / 0 | 0 / 0 | 0 / 1 |
| [063](063.txt) | Переоформлення путівки | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [064](064.txt) | Оплата за переклад | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [065](065.txt) | Журнал чергування | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [066](066.txt) | Копія протоколу | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [067](067.txt) | Уточнення до доручення | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [068](068.txt) | Два стовпці звіту | UK | 1 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 1 |
| [069](069.txt) | Запис на примірку | UK | 2 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [070](070.txt) | Оновлення страхового поліса | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 |
| [071](071.txt) | Список на пором | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [072](072.txt) | Розбіжність у виписці | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [073](073.txt) | Пересадка в аеропорту | MIX | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [074](074.txt) | Residency appointment | MIX | 2 | 0 / 1 | 2 / 1 | 0 / 0 | 0 / 0 |
| [075](075.txt) | Cross-border invoice | MIX | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [076](076.txt) | Ключ до студії | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 1 |
| [077](077.txt) | Dispatch ticket | MIX | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 1 |
| [078](078.txt) | Workshop visa letter | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [079](079.txt) | Bursary correction | MIX | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [080](080.txt) | Amended registration | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [081](081.txt) | Damaged clay order | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [082](082.txt) | Invoice export | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [083](083.txt) | Double tap | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [084](084.txt) | Community choir | EN | 2 | 1 / 1 | 0 / 0 | 1 / 1 | 1 / 1 |
| [085](085.txt) | Duplicate terminal slip | EN | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [086](086.txt) | Rejected reimbursement | EN | 3 | 2 / 2 | 0 / 0 | 1 / 1 | 1 / 1 |
| [087](087.txt) | Membership renewal | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [088](088.txt) | Refund call log | EN | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 0 |
| [089](089.txt) | Повернення за квиток | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [090](090.txt) | Гонорар за переклад | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [091](091.txt) | Сторно на касі | UK | 2 | 1 / 1 | 1 / 0 | 0 / 1 | 1 / 1 |
| [092](092.txt) | Оплата гуртожитку | UK | 3 | 3 / 3 | 0 / 0 | 0 / 0 | 0 / 0 |
| [093](093.txt) | Переказ на пошті | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [094](094.txt) | Бухгалтерія майстерні | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [095](095.txt) | Звірка терміналів | UK | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [096](096.txt) | Редакційні виплати | UK | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 0 / 2 |
| [097](097.txt) | Currency conversion | MIX | 2 | 2 / 2 | 0 / 0 | 0 / 0 | 1 / 1 |
| [098](098.txt) | Travel grant | MIX | 2 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 0 |
| [099](099.txt) | Lost wallet | MIX | 1 | 1 / 1 | 0 / 0 | 0 / 0 | 1 / 1 |
| [100](100.txt) | Signed amendment | MIX | 3 | 2 / 2 | 1 / 0 | 0 / 1 | 0 / 1 |
| [101](101.txt) | Cross-dock correction | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 2 / 3 |
| [102](102.txt) | Weather buoy download | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 3 / 4 |
| [103](103.txt) | Badge printer calibration | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 2 |
| [104](104.txt) | Bookshop returns | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 2 |
| [105](105.txt) | Workshop booking page | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [106](106.txt) | Restore staging build | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 3 / 4 |
| [107](107.txt) | Aquarium gift shop | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 2 / 3 |
| [108](108.txt) | Stage lighting inventory | EN | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 1 |
| [109](109.txt) | Партія насіння | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 2 / 3 |
| [110](110.txt) | Контроль друкарського макета | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [111](111.txt) | Лічильник у насосній | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 2 |
| [112](112.txt) | Етикетки для гербарію | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 1 |
| [113](113.txt) | Звірка вагонів | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [114](114.txt) | Відновлення відео | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 2 |
| [115](115.txt) | Квитанція з поштомата | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 2 / 3 |
| [116](116.txt) | Світлова інсталяція | UK | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 2 |
| [117](117.txt) | Self-service terminal | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 1 |
| [118](118.txt) | Підписи на карті | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 4 |
| [119](119.txt) | Label import | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 4 |
| [120](120.txt) | Перевірка автовідповідача | MIX | 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 2 |

## Differences from the key

Each target shows default / all. Positions start at zero and exclude the end. A low-tier extra is unchecked by default.

- [001.txt](001.txt) · name 93–112 → visible / partial via name 93–103 (low) · extra phone 56–67 (medium)
- [002.txt](002.txt) · name 202–212 → partial / partial via name 202–208 (medium) · name 244–254 → partial / partial via name 244–250 (medium) · extra phone 10–27 (medium) · extra name 213–221 (medium)
- [003.txt](003.txt) · name 79–90 → visible / exact via name 79–90 (low)
- [004.txt](004.txt) · extra phone 108–118 (medium)
- [006.txt](006.txt) · name 78–96 → visible / partial via name 78–88 (low) · extra phone 133–145 (medium)
- [007.txt](007.txt) · name 37–48 → visible / visible
- [009.txt](009.txt) · name 38–65 → partial / partial via name 49–65 (medium)
- [012.txt](012.txt) · extra phone 5–19 (medium)
- [014.txt](014.txt) · name 150–168 → visible / visible · extra phone 69–80 (medium)
- [015.txt](015.txt) · name 45–56 → visible / visible
- [016.txt](016.txt) · extra phone 184–194 (high)
- [017.txt](017.txt) · extra phone 88–101 (high)
- [018.txt](018.txt) · name 127–144 → visible / partial via name 122–134 (low)
- [020.txt](020.txt) · extra phone 110–122 (medium)
- [021.txt](021.txt) · extra phone 43–54 (low)
- [022.txt](022.txt) · extra phone 29–39 (high)
- [025.txt](025.txt) · name 75–88 → visible / visible
- [026.txt](026.txt) · name 109–125 → visible / partial via name 102–114 (low) · extra phone 19–29 (high)
- [028.txt](028.txt) · name 105–119 → visible / exact via name 105–119 (low)
- [029.txt](029.txt) · name 81–92 → visible / exact via name 81–92 (low)
- [030.txt](030.txt) · name 91–105 → visible / partial via name 83–96 (low) · extra phone 129–142 (low)
- [031.txt](031.txt) · extra phone 133–148 (medium)
- [033.txt](033.txt) · name 79–92 → visible / exact via name 79–92 (low) · name 102–114 → visible / exact via name 102–114 (low) · extra phone 155–167 (medium)
- [036.txt](036.txt) · extra phone 142–153 (medium)
- [037.txt](037.txt) · name 97–115 → partial / partial via name 97–110 (medium) · extra phone 23–33 (medium)
- [038.txt](038.txt) · extra phone 15–27 (high)
- [039.txt](039.txt) · name 130–140 → visible / exact via name 130–140 (low)
- [041.txt](041.txt) · extra phone 67–79 (medium)
- [043.txt](043.txt) · identity 127–138 → visible / wrong kind via phone 127–138 (low) · extra phone 164–175 (low)
- [045.txt](045.txt) · name 59–73 → visible / exact via name 59–73 (low)
- [046.txt](046.txt) · name 65–76 → visible / partial via name 61–69 (low)
- [047.txt](047.txt) · extra phone 61–72 (low)
- [048.txt](048.txt) · extra phone 6–16 (medium)
- [049.txt](049.txt) · name 20–35 → visible / partial via name 20–28 (low) · tax 148–160 → wrong kind / wrong kind via phone 148–160 (medium) · extra phone 69–81 (medium)
- [051.txt](051.txt) · extra phone 72–82 (low) · extra phone 116–126 (medium)
- [052.txt](052.txt) · identity 139–148 → visible / wrong kind via phone 139–148 (low)
- [053.txt](053.txt) · tax 82–94 → wrong kind / wrong kind via phone 82–94 (medium) · extra phone 41–53 (medium)
- [054.txt](054.txt) · name 65–77 → visible / exact via name 65–77 (low)
- [055.txt](055.txt) · extra phone 32–42 (high)
- [056.txt](056.txt) · identity 103–112 → visible / wrong kind via phone 103–112 (low) · extra phone 151–160 (low)
- [057.txt](057.txt) · extra phone 67–80 (high)
- [058.txt](058.txt) · extra phone 35–46 (low)
- [060.txt](060.txt) · extra phone 39–49 (medium)
- [061.txt](061.txt) · extra phone 102–115 (high)
- [062.txt](062.txt) · identity 112–121 → visible / wrong kind via phone 112–121 (low) · extra phone 100–109 (low)
- [065.txt](065.txt) · extra phone 54–64 (high)
- [066.txt](066.txt) · extra phone 117–128 (low)
- [068.txt](068.txt) · tax 136–146 → wrong kind / wrong kind via phone 136–146 (medium) · extra phone 125–135 (medium)
- [069.txt](069.txt) · name 10–23 → fully masked with different boundaries / fully masked with different boundaries via name 7–23 (medium) · extra phone 124–137 (high)
- [072.txt](072.txt) · extra phone 142–152 (medium)
- [073.txt](073.txt) · extra phone 54–67 (medium)
- [074.txt](074.txt) · name 105–115 → visible / exact via name 105–115 (low) · passport 118–126 → visible / visible
- [075.txt](075.txt) · extra phone 89–99 (medium)
- [076.txt](076.txt) · extra phone 57–66 (low)
- [077.txt](077.txt) · extra phone 84–96 (low)
- [079.txt](079.txt) · extra phone 49–59 (medium)
- [081.txt](081.txt) · extra card 183–202 (high)
- [082.txt](082.txt) · extra phone 102–112 (medium)
- [083.txt](083.txt) · extra phone 14–26 (medium)
- [084.txt](084.txt) · name 97–113 → partial / partial via name 97–110 (medium) · extra card 162–181 (medium)
- [085.txt](085.txt) · extra card 46–65 (high)
- [086.txt](086.txt) · name 8–22 → partial / partial via name 4–14 (high) · extra phone 130–140 (high)
- [089.txt](089.txt) · extra phone 114–127 (high)
- [090.txt](090.txt) · extra phone 133–143 (medium)
- [091.txt](091.txt) · name 46–61 → visible / partial via name 38–55 (low) · extra card 110–126 (high)
- [093.txt](093.txt) · extra card 53–72 (high)
- [094.txt](094.txt) · extra phone 73–83 (medium)
- [095.txt](095.txt) · extra card 93–112 (high)
- [096.txt](096.txt) · extra name 22–34 (low) · extra phone 154–163 (low)
- [097.txt](097.txt) · extra card 114–130 (high)
- [098.txt](098.txt) · name 13–24 → visible / exact via name 13–24 (low)
- [099.txt](099.txt) · extra card 112–131 (high)
- [100.txt](100.txt) · name 50–68 → visible / partial via name 38–58 (low) · extra phone 199–211 (low)
- [101.txt](101.txt) · extra name 47–59 (low) · extra phone 139–152 (medium) · extra phone 164–177 (medium)
- [102.txt](102.txt) · extra name 14–25 (high) · extra phone 37–47 (low) · extra phone 159–169 (medium) · extra phone 174–184 (medium)
- [103.txt](103.txt) · extra name 73–85 (low) · extra card 172–191 (low)
- [104.txt](104.txt) · extra phone 88–101 (low) · extra name 175–186 (low)
- [105.txt](105.txt) · extra name 25–35 (low)
- [106.txt](106.txt) · extra name 23–35 (low) · extra phone 45–58 (medium) · extra phone 118–128 (medium) · extra phone 152–162 (medium)
- [107.txt](107.txt) · extra name 13–24 (low) · extra card 89–106 (high) · extra card 127–144 (medium)
- [108.txt](108.txt) · extra name 18–29 (medium)
- [109.txt](109.txt) · extra name 11–22 (low) · extra phone 83–96 (high) · extra phone 119–132 (high)
- [110.txt](110.txt) · extra name 38–47 (low)
- [111.txt](111.txt) · extra name 23–35 (low) · extra phone 127–136 (low)
- [112.txt](112.txt) · extra phone 138–151 (high)
- [113.txt](113.txt) · extra name 56–67 (low)
- [114.txt](114.txt) · extra name 21–33 (low) · extra phone 176–190 (low)
- [115.txt](115.txt) · extra name 45–57 (low) · extra phone 126–138 (medium) · extra phone 151–167 (medium)
- [116.txt](116.txt) · extra name 8–19 (low) · extra card 169–188 (high)
- [117.txt](117.txt) · extra name 82–93 (low)
- [118.txt](118.txt) · extra name 13–23 (low) · extra name 109–122 (low) · extra phone 184–194 (low) · extra phone 196–206 (low)
- [119.txt](119.txt) · extra name 107–118 (low) · extra phone 119–128 (low) · extra name 138–149 (low) · extra phone 150–159 (low)
- [120.txt](120.txt) · extra name 15–25 (low) · extra phone 177–190 (high)

## Limits

All 240 direct replacement comparisons passed against independently applied substitutions. These checks verify the selected ranges. They cannot detect an unlabelled secret. The author of these fictional cases knew the earlier failure modes. The answer key has no independent human review. This is a challenge set, so percentages do not predict typical user outcomes.


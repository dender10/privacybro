# PrivacyBro complex test key

All examples are synthetic. Do not dial the phone numbers. The data deliberately reuse numeric strings across different roles. Treat all values as fictional. Ignore means the text should stay visible. Each repeated occurrence counts separately. A value that wraps across two lines counts once. Ignore initials in avatar circles, times, IDs and IP addresses. Review both coverage and extra area.

## 01-en-marina.png

Marina desk with duplicated skipper, contact drawer and booking numbers.

- **name (6)** `Cora Winters`, `Isaac Bell`, `Mina Patel`, `Noel Price`, `Mina Patel`, `Ross McBride`
- **email (1)** `mp+gannet@example.net`
- **phone (5)** `202-555-0107`, `+1 646 555 0179`, `212.555.0134`, `(310) 555-0168`, `+1 (415) 555-0108`
- **ignore (4)** `2025550107`, `5502839671`, `9112657380`, `3105550168`

## 02-uk-insurance.png

Insurance claim with payment popover and split IBAN.

- **name (2)** `Ткачук Мирослава`, `Ткачук Мирослава Іллівна`
- **email (1)** `m.tkachuk+claim@example.org`
- **phone (1)** `+380 (00) 601-39-74`
- **tax (2)** `6401852397`, `6401852397`
- **card (1)** `4111 1111 1111 1111`
- **iban (1)** `UA07 0000 0000 0000 0003 8102 9485 1`
- **ignore (1)** `6401852397`

## 03-en-radio.png

Live radio console, waveform, queue and wrapped chat address.

- **name (6)** `Grace Kim`, `Evan Brooks`, `Sienna Hall`, `Rina Kapoor`, `Toby Marsh`, `Leah Forbes`
- **email (1)** `press.relations+evening@example.com`
- **phone (4)** `4155550139`, `+1 202 555 0194`, `718 555 0161`, `+44 7700 900186`
- **ignore (2)** `203.0.113.158`, `4075126038`

## 04-uk-courier.png

Courier map with raised stop sheet, dispatch number and second contact.

- **name (2)** `Назар Литвин`, `Ірина Гай`
- **phone (2)** `+380 00 618 03 57`, `+380006754892`
- **ignore (2)** `вул. Ліни Костенко, 27`, `0061803579`

## 05-uk-royalties.png

Royalties ledger. Five pairs of identical contract and tax digits, wrapped bank accounts and status badges.

- **name (5)** `Катерина Чайка`, `Віктор Лозовий`, `Дана Кравець`, `Максим Зубко`, `Ілля Гуменюк`
- **email (6)** `k.ch@example.org`, `v.loz@example.org`, `d.kr@example.org`, `m.zub@example.org`, `i.hum@example.org`, `finance.label@example.net`
- **tax (5)** `7340652189`, `0872015663`, `4603918250`, `9027194508`, `3057928164`
- **iban (5)** `UA28 0000 0000 0000 0000 0000 1923 7`, `UA98 0000 0000 0000 0000 0000 1923 8`, `UA71 0000 0000 0000 0000 0000 1923 9`, `UA44 0000 0000 0000 0000 0000 1924 0`, `UA17 0000 0000 0000 0000 0000 1924 1`
- **ignore (5)** `7340652189`, `0872015663`, `4603918250`, `9027194508`, `3057928164`

## 06-en-dispute.png

Dispute desk with gradient card and an invoice sharing its digits.

- **name (4)** `Sofia Bennett`, `Gareth Lloyd`, `SOFIA BENNETT`, `Heather Moss`
- **email (2)** `g.lloyd@example.net`, `sofia.b@example.com`
- **phone (1)** `+44 7700 900412`
- **card (1)** `6011 1111 1111 1117`
- **iban (1)** `GB82 WEST 1234 5698 7654 32`
- **ignore (2)** `6011111111111117`, `07911650123`

## 07-uk-shifts.png

Night duty board with three simultaneous teams and a handover.

- **name (5)** `Леонід Сокіл`, `Еліна Мельничук`, `Тимур Романюк`, `Віра Левицька`, `Павло Буряк`
- **email (4)** `ne.shift@example.net`, `west.shift@example.net`, `central.shift@example.net`, `reports+night@example.org`
- **phone (4)** `+380 00 281 64 09`, `+380002719462`, `+380 (00) 590-47-81`, `+380005160843`
- **ignore (4)** `0502816409`, `0672719462`, `0955904781`, `вул. Богдана Хмельницького, 15`

## 08-en-rewards.png

Narrow rewards profile with 15-digit card and wrapped recovery address.

- **name (2)** `Hannah Walsh`, `HANNAH WALSH`
- **email (1)** `h.walsh+membership@example.net`
- **phone (1)** `+1 917 555 0116`
- **card (1)** `3782 822463 10005`
- **ignore (2)** `9175550116`, `192.0.2.117`

## 09-en-metrics.png

Control. Infrastructure dashboard with place names and card-shaped traces.

- **ignore (15)** `West Coast`, `198.51.100.52`, `2097152000`, `4000056655665556`, `21:15:06`, `Central Park`, `192.0.2.28`, `2038049261`, `378282246310005`, `21:15:08`, `East Bay`, `203.0.113.217`, `4155550122`, `6011111111111117`, `21:15:09`

## 10-uk-catalogue.png

Control. Stock cards with street names and long product codes.

- **ignore (8)** `вул. Івана Нечуя-Левицького, 3`, `0635550182`, `вул. Марка Вовчка, 12`, `0445550144`, `вул. Івана Франка, 76`, `0671235124`, `вул. Лесі Українки, 41`, `0950351780`

The companion targets.json records browser text rectangles as [left, top, right, bottom] in PNG pixels. They describe text layout, not exact ink boundaries.

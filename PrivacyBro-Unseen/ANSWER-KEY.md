# PrivacyBro unseen test key

All examples are synthetic. Do not dial the phone numbers. The data deliberately reuse numeric strings across different roles. Treat all values as fictional. Ignore means the text should stay visible. Each repeated occurrence counts separately. A value that wraps across two lines counts once. Ignore initials in avatar circles, times, IDs and IP addresses. Review both coverage and extra area.

## 01-en-vet.png

Patient calendar with identical digits for an ID and a mobile.

- **name (2)** `Jasmine Holt`, `Elliot Frost`
- **email (1)** `j.holt+vet@example.org`
- **phone (2)** `+1 415 555 0136`, `(628) 555-0174`
- **ignore (1)** `4155550136`

## 02-uk-theatre.png

Mobile theatre pass with barcode and venue address.

- **name (1)** `Ярина Гончар`
- **email (1)** `yaryna.h@example.net`
- **phone (1)** `+380 00 672 48 15`
- **ignore (2)** `6724815093`, `вул. Панаса Мирного, 8`

## 03-en-crew.png

Dark roster with phone-shaped badge numbers.

- **name (5)** `Fernanda Ruiz`, `Neil O’Shea`, `Bethany Ng`, `Darius Wells`, `Joanna Reed`
- **email (5)** `f.ruiz@example.com`, `neil.oshea@example.com`, `bethany.ng@example.com`, `dwells@example.com`, `jo.reed@example.com`
- **phone (5)** `2125550103`, `6465550184`, `7185550129`, `9175550195`, `3475550182`
- **ignore (5)** `1039846712`, `2947715890`, `6012000053`, `9175550195`, `5276104891`

## 04-uk-payroll.png

Stacked payouts with wrapped IBANs and identical tax and contract numbers.

- **name (3)** `Аліна Вернигора`, `Орест Дячук`, `Злата Ярош`
- **tax (3)** `7334219081`, `0217896534`, `3957408126`
- **iban (3)** `UA160000000000000000000008201`, `UA860000000000000000000008202`, `UA590000000000000000000008203`
- **ignore (3)** `7334219081`, `0217896534`, `3957408126`

## 05-en-wallet.png

Virtual card and a receipt with matching digits.

- **name (1)** `PHOEBE HART`
- **email (1)** `phart@example.com`
- **card (1)** `5555 5555 5555 4444`
- **iban (1)** `DE89 3704 0044 0532 0130 00`
- **ignore (1)** `5555555555554444`

## 06-uk-library.png

Reader profile and named street.

- **name (2)** `Журавель Соломія Романівна`, `Людмила Зінчук`
- **email (1)** `sol.zhuravel@example.org`
- **phone (1)** `095 717 80 64`
- **ignore (2)** `0957178064`, `вул. Григорія Сковороди, 19`

## 07-en-handover.png

Incident handover with a broken email and IP address.

- **name (2)** `Malik Owens`, `Nadia Sato`
- **email (1)** `field.ops+overnight@example.org`
- **phone (1)** `+44 7700 900327`
- **ignore (3)** `198.51.100.47`, `2027-06-03 22:08:12`, `7700900327`

## 08-uk-invoice.png

PDF viewer with serif type and grouped banking fields.

- **name (2)** `Гнатюк Емілія Олегівна`, `Вадим Рябко`
- **email (1)** `studio.h@example.net`
- **phone (1)** `+380 (00) 572-69-12`
- **tax (1)** `3075246190`
- **card (1)** `4000 0566 5566 5556`
- **iban (1)** `UA13 0000 0000 0000 0000 0080 5013 7`

## 09-en-stock.png

Inventory control with product and place names.

- **ignore (6)** `North Point`, `Rose Gold`, `378282246310005`, `6505550161`, `4111111111111111`, `192.0.2.114`

## 10-uk-tram.png

Transit control with streets named after people.

- **ignore (7)** `Площа Ринок`, `вул. Івана Мазепи`, `вул. Олени Теліги`, `вул. Максима Рильського`, `Центральний вокзал`, `0672198054`, `10.120.35.229`

The companion targets.json records browser text rectangles as [left, top, right, bottom] in PNG pixels. They describe text layout, not exact ink boundaries.

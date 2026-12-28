# PrivacyBro context test key

All examples are synthetic. Do not dial the phone numbers. The data deliberately reuse numeric strings across different roles. Treat all values as fictional. Ignore means the text should stay visible. Each repeated occurrence counts separately. A value that wraps across two lines counts once. Ignore initials in avatar circles, times, IDs and IP addresses. Review both coverage and extra area.

## 01-en-rental.png

Wide English label pairs. The phone and order ID share their digits.

- **name (2)** `Paige Hollis`, `Devon Park`
- **email (1)** `p.hollis+trips@example.net`
- **phone (2)** `2025550189`, `(503) 555-0168`
- **ignore (1)** `2025550189`

## 02-uk-creator.png

Ukrainian form with headings above the fields. Same tax ID and order number.

- **name (1)** `Роксолана Марківна Стець`
- **email (1)** `r.stets@example.org`
- **phone (1)** `+380 (00) 672-84-19`
- **tax (1)** `0006831954`
- **ignore (1)** `0006831954`

## 03-en-payout.png

Dark wallet. Same digits as a phone elsewhere now denote a tax ID. Card also appears as tracking number.

- **name (2)** `ELIAS TURNER`, `Elias Turner`
- **email (1)** `eli.t@example.org`
- **tax (1)** `2025550189`
- **card (1)** `4242424242424242`
- **ignore (1)** `4242424242424242`

## 04-uk-pickup.png

Pickup pass. A street named after a person should remain visible. The recipient phone repeats a tax number from another layout.

- **name (2)** `Іван Франко`, `Марта Біла`
- **email (1)** `m.bila@example.net`
- **phone (2)** `0006831954`, `+380 00 725 81 96`
- **ignore (2)** `8036057129`, `Івана Франка`

## 05-mixed-accreditation.png

Bilingual event check-in grid with seven unambiguous order IDs as negatives.

- **name (7)** `Kit Donovan`, `Антоніна Лісова`, `Jules Hartley`, `Любомир Яценко`, `Maya Chen`, `Христина Сокіл`, `Reese Bennett`
- **email (7)** `kd@example.net`, `a.lisova@example.org`, `jules.h@example.net`, `lyubomyr@example.org`, `mchen@example.net`, `kh.sokil@example.org`, `r.bennett@example.net`
- **phone (7)** `+1 602 555 0114`, `+380006321274`, `+1 (415) 555-0136`, `+380 00 257 32 98`, `(212) 555-0185`, `+380 (00) 284-39-72`, `+1 412 555 0129`
- **ignore (7)** `7029430810`, `7029430811`, `7029430812`, `7029430813`, `7029430814`, `7029430815`, `7029430816`

## 06-uk-grant.png

Grant draft with margin comment. IBAN and email each wrap. Proprietor reference is a single surname, outside full-name scoring.

- **name (3)** `Дарина Юріївна Верес`, `Ростислав Тимчук`, `Ростислав Тимчук`
- **email (2)** `veres.art@example.net`, `r.tymchuk@fund-office.example.org`
- **phone (1)** `+380 00 158 41 73`
- **tax (1)** `8036057129`
- **iban (1)** `UA34 3000 0400 0000 00000000 0612 9`

## 07-en-travel.png

Ticket stub with a 16-digit ticket identifier and separate card.

- **name (2)** `Nora Villanueva`, `Ari Mendoza`
- **email (1)** `ari.mendoza+rail@example.com`
- **phone (1)** `+1 (617) 555-0141`
- **card (1)** `4000 0000 0000 0002`
- **ignore (1)** `4556063221967802`

## 08-mixed-reconciliation.png

Split-view accounting tool. Two national IBAN formats and a repeated number with different roles.

- **name (2)** `Цвітанна Книш`, `Cameron Pike`
- **email (1)** `c.pike@example.com`
- **tax (1)** `0023187056`
- **iban (2)** `UA950000000000000000000605172`, `GB13 TEST 0000 0000 0000 50`
- **ignore (1)** `0023187056`

## 09-en-control.png

Negative control. No targets. Includes card-shaped identifiers, phone-shaped tracking and network data.

- **ignore (6)** `4242424242424242`, `2025550189`, `4012888888881881`, `203.0.113.125`, `192.0.2.201`, `2027-05-21 10:25:48`

## 10-uk-control.png

Negative control. No intended targets. Street text and order IDs must stay visible under current policy.

- **ignore (6)** `0006831954`, `4141414141414141`, `09.04.2027`, `вул. Лесі Українки, 12`, `вул. Івана Франка, 36`, `8036057129`

The companion targets.json records browser text rectangles as [left, top, right, bottom] in PNG pixels. They describe text layout, not exact ink boundaries.

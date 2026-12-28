# PrivacyBro mixed challenge key

All examples are synthetic. Do not dial the phone numbers. The data deliberately reuse numeric strings across different roles. Treat all values as fictional. Ignore means the text should stay visible. Each repeated occurrence counts separately. A value that wraps across two lines counts once. Ignore initials in avatar circles, times, IDs and IP addresses. Review both coverage and extra area.

## 01-interpreters.png

An interpreter, a distinct backup and three corrupted copies in chat.

- **name (3)** `original Nina Brooks`, `similar Nina Brooke`, `damaged nina broks`
- **email (3)** `original nina.b@example.org`, `similar nina.d@example.org`, `damaged nina.b@exampleorg`
- **phone (2)** `original +1 202 555 0126`, `damaged 202 55X 0126`
- **ignore (2)** `control 2025550126`, `control 2025550128`

## 02-cycling.png

Dark mobile view with local and international forms and matching lock IDs.

- **name (2)** `original Ірина Соколенко`, `similar Ірина Соколова`
- **email (2)** `original ira.ride@example.net`, `damaged ira.rideexample.net`
- **phone (3)** `original +380 67 555 01 23`, `damaged 0675550X23`, `similar +380 67 555 01 24`
- **ignore (2)** `control 0675550123`, `control 0675550124`

## 03-workshop.png

Four distinct people in a table. Badge values echo phone numbers.

- **name (5)** `original Марко Левченко`, `similar Марко Левчук`, `original Holly Finch`, `similar Molly Finch`, `damaged holly finchh`
- **email (5)** `original m.lev@example.org`, `similar m.lev2@example.org`, `original h.finch@example.net`, `similar m.finch@example.net`, `damaged h.finch@examplenet`
- **phone (5)** `original 202-555-0132`, `similar 202-555-0133`, `original +1 415 555 0165`, `similar +1 415 555 0166`, `damaged 41555X0165`
- **ignore (5)** `control 2025550132`, `control 2025550133`, `control 4155550165`, `control 4155550166`, `control 4155550165`

## 04-soundcheck.png

Two edits in each imported contact. Dotted IP and nearby stream identifiers.

- **name (1)** `original Дарина Романюк`
- **email (2)** `original d.rom@example.org`, `damaged d.rom@examp1eorg`
- **phone (2)** `original +380 50 555 01 42`, `damaged 05055X0X42`
- **ignore (3)** `control 192.168.101.242`, `control 0505550142`, `control 0505550143`

## 05-archive.png

Small softened copies on a scanned slip. Street and shelf numbers should stay visible.

- **name (3)** `original Остап Гнатюк`, `soft Остап Гнатюк`, `original Eva Grant`
- **email (3)** `original ostap@example.org`, `soft ostap@example.org`, `original eva.grant@example.org`
- **phone (3)** `original +380 93 555 0174`, `soft 093 555 01 74`, `original 202-555-0174`
- **ignore (3)** `control 0935550174`, `control вул. Івана Франка, 8`, `control 0935550175`

## 06-catering.png

A valid plus-tag neighbour, two receipts and two kinds of OCR letter substitution.

- **name (2)** `original Dylan Reed`, `damaged dylan reid`
- **email (3)** `original dylan+crew@example.com`, `similar dylan+crev@example.com`, `damaged dylan+crew@examplecom`
- **phone (3)** `original +1 303 555 0118`, `similar +1 303 555 0119`, `damaged 303555O1X8`
- **ignore (2)** `control 3035550118`, `control 3035550119`

## 07-lost-property.png

Nearly identical legitimate addresses and a shortened local number. Two bag tags echo contacts.

- **name (3)** `original Лілія Білик`, `similar Лілія Білець`, `damaged лілія біликк`
- **email (3)** `original liliia@example.net`, `similar lilia@example.net`, `damaged liliia@examplenet`
- **phone (3)** `original 067 555 01 81`, `similar 067 555 01 82`, `damaged 067555018`
- **ignore (4)** `control 0675550181`, `control 0675550182`, `control 0675550182`, `control 192.168.67.181`

## 08-printshop.png

Soft white text over teal and two errors in an email including capital I for lowercase l.

- **name (2)** `original June Wallace`, `soft June Wallace`
- **email (3)** `original j.wallace@example.org`, `soft j.wallace@example.org`, `damaged j.wallace@exampIeorg`
- **phone (3)** `original 415-555-0190`, `soft 415-555-0190`, `damaged 415-55X-0190`
- **ignore (3)** `control 4155550190`, `control 4155550191`, `control 10.120.155.190`

## 09-residency.png

Two people with similar names, mailboxes and phones. Damaged copy in a different language.

- **name (3)** `original Mira Stone`, `damaged mira stome`, `similar Myra Stone`
- **email (3)** `original mira.stone@example.net`, `damaged mira.stone@examplenet`, `similar myra.stone@example.net`
- **phone (3)** `original +1 212 555 0169`, `damaged 212555016X`, `similar 212-555-0168`
- **ignore (2)** `control 2125550169`, `control 2125550168`

## 10-telemetry.png

Negative control. Network identifiers, domains, version and phone-shaped IDs only.

- **ignore (12)** `control 2025550176`, `control 192.168.105.176`, `control 0675550169`, `control 172.16.105.169`, `control 4155550198`, `control 10.125.105.198`, `control 380675550169`, `control 12025550176`, `control 2027.05.12`, `control cache.example.org`, `control media.example.net`, `control 192.168.100.100`

The companion targets.json records browser text rectangles as [left, top, right, bottom] in PNG pixels. They describe text layout, not exact ink boundaries.

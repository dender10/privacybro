# PrivacyBro screenshot test key

All examples are synthetic. Do not dial the phone numbers. The Ukrainian-style numbers intentionally use 00 as the operator code. Each repeated occurrence counts separately. A value that wraps across two lines counts once. Ignore initials in avatar circles, times, IDs and IP addresses. Review both coverage and extra area.

## 01-english-mail.png

English email thread with a repeated name and email.

- **name (3)** `Maya Bennett`, `Ethan Brooks`, `Maya Bennett`
- **email (3)** `maya.bennett@example.org`, `ethan.brooks@example.net`, `maya.bennett@example.org`
- **phone (2)** `+1 (415) 555-0136`, `202-555-0118`

## 02-ukrainian-chat.png

Ukrainian phone conversation with a contact header and mobile numbers.

- **name (2)** `Ірина Мельник`, `Назар Кравчук`
- **email (1)** `iryna.melnyk@example.org`
- **phone (2)** `+380 (00) 234-56-78`, `000 321 45 67`

## 03-bilingual-roster.png

Twelve records in a mixed-language spreadsheet. Includes apostrophes and different phone formats.

- **name (12)** `Harper Reed`, `Юлія Савчук`, `Liam O’Connor`, `Богдан Романюк`, `Emma Clarke`, `Мар’яна Бойчук`, `Noah Ellis`, `Данило Черненко`, `Ava Patel`, `Софія Левченко`, `Miles Turner`, `Олег Іваненко`
- **email (12)** `harper.reed@example.com`, `yuliia.savchuk@example.org`, `liam.oconnor@example.net`, `b.romaniuk@example.com`, `e.clarke@example.org`, `mariana.b@example.net`, `noah.ellis@example.org`, `d.chernenko@example.com`, `a.patel@example.net`, `sofiia.l@example.org`, `miles.turner@example.net`, `oleh.ivanenko@example.com`
- **phone (12)** `+1 312 555 0105`, `+380 00 246 80 12`, `(617) 555-0184`, `000-765-43-21`, `+1 (202) 555-0177`, `+380 (00) 567-12-34`, `415.555.0162`, `+380002837465`, `+1-212-555-0196`, `000 432 10 98`, `202 555 0111`, `+380 00 418 62 79`

## 04-dark-team-chat.png

Dark desktop chat. One name and one address appear twice.

- **name (5)** `Марко Коваль`, `Erin Keller`, `Діана Шевчук`, `Finn Owens`, `Діана Шевчук`
- **email (2)** `diana.shevchuk@example.net`, `diana.shevchuk@example.net`
- **phone (2)** `+1 (646) 555-0128`, `+380 00 902 17 64`

## 05-ukrainian-contact.png

Ukrainian mobile contact, two phone fields and a name in the notes.

- **name (2)** `Ярослава Гриценко`, `Павло Литвин`
- **email (1)** `y.hrytsenko@example.org`
- **phone (2)** `+380 00 314 59 26`, `000 801 23 45`

## 06-support-ticket.png

Hard case. The yellow note contains one wrapped email and one wrapped phone. Ignore the IP addresses.

- **name (4)** `Jordan Mills`, `Катерина Соколенко`, `Jordan Mills`, `Артем Лисенко`
- **email (3)** `j.mills@example.com`, `jordan.mills@example.org`, `artem.lysenko@example.net`
- **phone (2)** `+1 303 555 0169`, `+380 00 45678-90`

## 07-control-no-contacts.png

Negative control. No people, email addresses or phone numbers. Any suggested contact mask is a false alert.

- **name (0)** 
- **email (0)** 
- **phone (0)** 

The companion targets.json records browser text rectangles as [left, top, right, bottom] in PNG pixels. They describe text layout, not exact ink boundaries.

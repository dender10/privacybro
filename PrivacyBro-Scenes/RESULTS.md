# P046 · P045 screenshot baseline

[Open the local visual review](REVIEW.html). The viewer simulates the masks from the saved coordinates. Seven default partials left at most 12 ink pixels exposed. Four left hundreds of name pixels visible. A missed category may be covered by a mask of another type.

30 synthetic screenshots in ten layout families with three variations each. The first 25 contain sensitive data. The last five contain only lookalikes. Every labelled value is counted separately. These scenarios were designed with knowledge of earlier failure modes and have no independent human scoring.

## Default selection

33/50 fully covered, 11 partial, 6 missed. 16/40 controls clear. 31 extra masks. 13/25 positive images with exposure. 0/5 negative images clean. 8/30 passed.

| Type | Covered | Extra masks |
|---|---:|---:|
| card | 2/2 | 2 |
| email | 5/5 | 0 |
| iban | 1/1 | 0 |
| identity | 2/3 | 0 |
| name | 13/24 | 7 |
| passport | 2/4 | 0 |
| phone | 5/7 | 22 |
| tax | 3/4 | 0 |

| Image | Scenario | Masks | Findings |
|---|---|---:|---|
| [01.png](01.png) | Boarding pass | 3 | 6/1397 ink pixels exposed, name partial, 2/709 ink pixels exposed, passport partial, harmless value masked, extra phone |
| [02.png](02.png) | Обмін змінами | 2 | name missed, harmless value masked, extra phone |
| [03.png](03.png) | Batch inspection | 3 | 318/577 ink pixels exposed, name partial, harmless value masked, extra phone |
| [04.png](04.png) | Заява на візу | 3 | 783/1408 ink pixels exposed, name partial, extra name |
| [05.png](05.png) | Release agreement | 2 | Pass |
| [06.png](06.png) | Часткове повернення | 3 | harmless value masked, extra card |
| [07.png](07.png) | Responder on duty | 2 | name missed, harmless value masked, 12/909 ink pixels exposed, phone partial, extra phone |
| [08.png](08.png) | Оновлення профілю | 2 | Pass |
| [09.png](09.png) | Subtitle delivery | 2 | Pass |
| [10.png](10.png) | Новий аванс | 4 | 256/855 ink pixels exposed, name partial, harmless value masked, extra phone |
| [11.png](11.png) | Електронний квиток | 4 | 2/1761 ink pixels exposed, name partial, harmless value masked, extra name, extra phone |
| [12.png](12.png) | Order support | 5 | harmless value masked, extra name, extra phone |
| [13.png](13.png) | Реєстр перепусток | 2 | Pass |
| [14.png](14.png) | Proof of identity | 2 | identity missed, extra name |
| [15.png](15.png) | Авторська угода | 2 | Pass |
| [16.png](16.png) | Disputed charge | 2 | Pass |
| [17.png](17.png) | Координатор сектору | 3 | 2/1545 ink pixels exposed, name partial, 1/1208 ink pixels exposed, phone partial, harmless value masked, extra phone |
| [18.png](18.png) | New member approval | 3 | tax missed, harmless value masked, extra phone, extra phone |
| [19.png](19.png) | Запис інтерв’ю | 2 | Pass |
| [20.png](20.png) | Bank verification | 4 | 734/1155 ink pixels exposed, name partial, harmless value masked, extra name, extra phone |
| [21.png](21.png) | Посадковий талон | 0 | name missed, passport missed |
| [22.png](22.png) | Потрібна заміна | 3 | harmless value masked, extra phone |
| [23.png](23.png) | Повернення експоната | 3 | harmless value masked, extra phone |
| [24.png](24.png) | Заява на дозвіл | 2 | Pass |
| [25.png](25.png) | Акт виконаних робіт | 3 | 1/528 ink pixels exposed, name partial, harmless value masked, extra phone |
| [26.png](26.png) | End of day | 4 | harmless value masked, harmless value masked, harmless value masked, extra card, extra phone, extra name, extra phone |
| [27.png](27.png) | Стан обладнання | 1 | harmless value masked, extra phone |
| [28.png](28.png) | Перевірка версії | 2 | harmless value masked, harmless value masked, extra phone, extra phone |
| [29.png](29.png) | Каталог стрічок | 3 | harmless value masked, harmless value masked, harmless value masked, extra name, extra phone, extra phone |
| [30.png](30.png) | Звірка залишків | 1 | harmless value masked, extra phone |

## All suggestions

34/50 fully covered, 11 partial, 5 missed. 10/40 controls clear. 38 extra masks. 12/25 positive images with exposure. 0/5 negative images clean. 5/30 passed.

| Type | Covered | Extra masks |
|---|---:|---:|
| card | 2/2 | 2 |
| email | 5/5 | 0 |
| iban | 1/1 | 0 |
| identity | 2/3 | 0 |
| name | 14/24 | 7 |
| passport | 2/4 | 0 |
| phone | 5/7 | 29 |
| tax | 3/4 | 0 |

| Image | Scenario | Masks | Findings |
|---|---|---:|---|
| [01.png](01.png) | Boarding pass | 3 | 6/1397 ink pixels exposed, name partial, 2/709 ink pixels exposed, passport partial, harmless value masked, extra phone |
| [02.png](02.png) | Обмін змінами | 3 | harmless value masked, extra phone |
| [03.png](03.png) | Batch inspection | 3 | 318/577 ink pixels exposed, name partial, harmless value masked, extra phone |
| [04.png](04.png) | Заява на візу | 3 | 783/1408 ink pixels exposed, name partial, extra name |
| [05.png](05.png) | Release agreement | 3 | harmless value masked, extra phone |
| [06.png](06.png) | Часткове повернення | 3 | harmless value masked, extra card |
| [07.png](07.png) | Responder on duty | 2 | name missed, harmless value masked, 12/909 ink pixels exposed, phone partial, extra phone |
| [08.png](08.png) | Оновлення профілю | 3 | harmless value masked, extra phone |
| [09.png](09.png) | Subtitle delivery | 2 | Pass |
| [10.png](10.png) | Новий аванс | 4 | 256/855 ink pixels exposed, name partial, harmless value masked, extra phone |
| [11.png](11.png) | Електронний квиток | 4 | 2/1761 ink pixels exposed, name partial, harmless value masked, extra name, extra phone |
| [12.png](12.png) | Order support | 5 | harmless value masked, extra name, extra phone |
| [13.png](13.png) | Реєстр перепусток | 2 | Pass |
| [14.png](14.png) | Proof of identity | 4 | identity missed, harmless value masked, extra name, extra phone, extra phone |
| [15.png](15.png) | Авторська угода | 2 | Pass |
| [16.png](16.png) | Disputed charge | 2 | Pass |
| [17.png](17.png) | Координатор сектору | 3 | 2/1545 ink pixels exposed, name partial, 1/1208 ink pixels exposed, phone partial, harmless value masked, extra phone |
| [18.png](18.png) | New member approval | 3 | tax missed, harmless value masked, extra phone, extra phone |
| [19.png](19.png) | Запис інтерв’ю | 2 | Pass |
| [20.png](20.png) | Bank verification | 4 | 734/1155 ink pixels exposed, name partial, harmless value masked, extra name, extra phone |
| [21.png](21.png) | Посадковий талон | 0 | name missed, passport missed |
| [22.png](22.png) | Потрібна заміна | 3 | harmless value masked, extra phone |
| [23.png](23.png) | Повернення експоната | 3 | harmless value masked, extra phone |
| [24.png](24.png) | Заява на дозвіл | 3 | harmless value masked, extra phone |
| [25.png](25.png) | Акт виконаних робіт | 3 | 1/528 ink pixels exposed, name partial, harmless value masked, extra phone |
| [26.png](26.png) | End of day | 4 | harmless value masked, harmless value masked, harmless value masked, extra card, extra phone, extra name, extra phone |
| [27.png](27.png) | Стан обладнання | 1 | harmless value masked, extra phone |
| [28.png](28.png) | Перевірка версії | 3 | harmless value masked, harmless value masked, harmless value masked, extra phone, extra phone, extra phone |
| [29.png](29.png) | Каталог стрічок | 3 | harmless value masked, harmless value masked, harmless value masked, extra name, extra phone, extra phone |
| [30.png](30.png) | Звірка залишків | 2 | harmless value masked, harmless value masked, extra phone, extra phone |

## Method

The unchanged Windows Rust scanner ran local OCR and person recognition on each PNG. A category passes when the union of selected masks of that category covers all foreground pixels in its labelled value area. Foreground differs from the local median by more than 45 in at least one RGB channel. A control fails if any selected mask touches its foreground. An extra mask touches no sensitive value of its own category. An extra may also trigger a control failure. A pass requires full coverage, untouched controls and no extras. The test does not measure excess margins or transcription accuracy.

Reproduce in the prepared Windows checkout using `./scripts/benchmark_screens.ps1`, then `.venv/Scripts/python.exe -B scripts/run_p046.py` and `.venv/Scripts/python.exe -B scripts/score_p046.py`. The runner checks the frozen files and compares repeated predictions.

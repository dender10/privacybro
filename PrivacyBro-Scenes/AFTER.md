# P046 · Screenshot detection comparison

[Original P045 baseline](RESULTS.md) on the same 30 fictional screenshots. The first 25 contain sensitive fields. Five contain only controls.

Strict coverage requires masks of the expected type over every ink pixel. Hidden counts complete coverage by any type. Visible ink counts pixels outside every mask. Exposed counts images with any visible sensitive ink. An extra mask touches no target of its own type. A pass requires strict coverage, all controls untouched and no extras.

[Compare both scans side by side](COMPARE.html). The viewer uses value-only ink. Unchecked suggestions stay visible by default.

The original rectangles sometimes include ink from a neighbouring label. The second comparison uses separately rendered value-only ink on the same screenshots with exactly the same masks. Comparing before and after within each section isolates detector changes from annotation changes.

The frozen baseline counts images with incomplete coverage by the expected type. Here, Exposed counts images with visible pixels even after masks of every type are combined. One original field was fully covered by a different type.

## Original rectangles

### Default selection

| Run | Strict | Partial | Missed | Hidden | Visible ink | Exposed | Clear controls | Extras | Clean negatives | Passes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Before | 33/50 | 11 | 6 | 34/50 | 7318/57883 | 12 | 16/40 | 31 | 0/5 | 8 |
| After | 41/50 | 9 | 0 | 41/50 | 34/57883 | 6 | 40/40 | 0 | 5/5 | 24 |

| Type | Targets | Strict before | Strict after | Extra before | Extra after |
|---|---:|---:|---:|---:|---:|
| card | 2 | 2 | 2 | 2 | 0 |
| email | 5 | 5 | 5 | 0 | 0 |
| iban | 1 | 1 | 1 | 0 | 0 |
| identity | 3 | 2 | 3 | 0 | 0 |
| name | 24 | 13 | 19 | 7 | 0 |
| passport | 4 | 2 | 2 | 0 | 0 |
| phone | 7 | 5 | 5 | 22 | 0 |
| tax | 4 | 3 | 4 | 0 | 0 |

Arrows show before and after. Field numbers follow the answer key. Strict gaps and visible counts measure ink pixels. Newly visible pixels are checked individually even when other parts of the same field gained coverage.

| File | Strict | Visible ink | Clear controls | Extras | Field differences and remaining gaps |
|---|---:|---:|---:|---:|---|
| [01.png](01.png) | 0 → 0 | 8 → 8 | 0 → 1 | 1 → 0 | #1 name strict gaps 6 → 6, visible 6 → 6 of 1397 · #2 passport strict gaps 2 → 2, visible 2 → 2 of 709 · #3 control ink 880 → 0 (0 newly masked) |
| [02.png](02.png) | 1 → 2 | 1553 → 0 | 0 → 1 | 1 → 0 | #1 name strict gaps 1553 → 0, visible 1553 → 0 of 1553 · #3 control ink 945 → 0 (0 newly masked) |
| [03.png](03.png) | 1 → 2 | 318 → 0 | 0 → 1 | 1 → 0 | #1 name strict gaps 318 → 0, visible 318 → 0 of 577 · #3 control ink 771 → 0 (0 newly masked) |
| [04.png](04.png) | 1 → 2 | 783 → 0 | 1 → 1 | 1 → 0 | #1 name strict gaps 783 → 0, visible 783 → 0 of 1408 |
| [05.png](05.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [06.png](06.png) | 2 → 2 | 0 → 0 | 0 → 1 | 1 → 0 | #2 control ink 1112 → 0 (0 newly masked) |
| [07.png](07.png) | 0 → 1 | 1402 → 12 | 0 → 1 | 1 → 0 | #1 name strict gaps 1390 → 0, visible 1390 → 0 of 1390 · #2 control ink 899 → 0 (0 newly masked) · #3 phone strict gaps 12 → 12, visible 12 → 12 of 909 |
| [08.png](08.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [09.png](09.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [10.png](10.png) | 1 → 2 | 256 → 0 | 0 → 1 | 1 → 0 | #1 name strict gaps 256 → 0, visible 256 → 0 of 855 · #3 control ink 741 → 0 (0 newly masked) |
| [11.png](11.png) | 1 → 1 | 2 → 2 | 0 → 1 | 2 → 0 | #1 name strict gaps 2 → 2, visible 2 → 2 of 1761 · #3 control ink 1336 → 0 (0 newly masked) |
| [12.png](12.png) | 2 → 2 | 0 → 0 | 0 → 1 | 2 → 0 | #3 control ink 1071 → 0 (0 newly masked) |
| [13.png](13.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [14.png](14.png) | 1 → 2 | 1072 → 0 | 1 → 1 | 1 → 0 | #2 identity strict gaps 1072 → 0, visible 1072 → 0 of 1072 |
| [15.png](15.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [16.png](16.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [17.png](17.png) | 0 → 0 | 3 → 3 | 0 → 1 | 1 → 0 | #1 name strict gaps 2 → 2, visible 2 → 2 of 1545 · #2 phone strict gaps 1 → 1, visible 1 → 1 of 1208 · #3 control ink 1207 → 0 (0 newly masked) |
| [18.png](18.png) | 1 → 2 | 0 → 0 | 0 → 1 | 2 → 0 | #2 tax strict gaps 985 → 0, visible 0 → 0 of 985 · #3 control ink 985 → 0 (0 newly masked) |
| [19.png](19.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [20.png](20.png) | 1 → 2 | 734 → 0 | 0 → 1 | 2 → 0 | #1 name strict gaps 734 → 0, visible 734 → 0 of 1155 · #3 control ink 976 → 0 (0 newly masked) |
| [21.png](21.png) | 0 → 0 | 1186 → 8 | 1 → 1 | 0 → 0 | #1 name strict gaps 638 → 6, visible 638 → 6 of 638 · #2 passport strict gaps 548 → 2, visible 548 → 2 of 548 |
| [22.png](22.png) | 2 → 2 | 0 → 0 | 0 → 1 | 1 → 0 | #3 control ink 676 → 0 (0 newly masked) |
| [23.png](23.png) | 2 → 2 | 0 → 0 | 0 → 1 | 1 → 0 | #3 control ink 804 → 0 (0 newly masked) |
| [24.png](24.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [25.png](25.png) | 1 → 1 | 1 → 1 | 0 → 1 | 1 → 0 | #1 name strict gaps 1 → 1, visible 1 → 1 of 528 · #3 control ink 599 → 0 (0 newly masked) |
| [26.png](26.png) | 0 → 0 | 0 → 0 | 0 → 3 | 4 → 0 | #1 control ink 710 → 0 (0 newly masked) · #2 control ink 500 → 0 (0 newly masked) · #3 control ink 507 → 0 (0 newly masked) |
| [27.png](27.png) | 0 → 0 | 0 → 0 | 2 → 3 | 1 → 0 | #2 control ink 630 → 0 (0 newly masked) |
| [28.png](28.png) | 0 → 0 | 0 → 0 | 1 → 3 | 2 → 0 | #2 control ink 698 → 0 (0 newly masked) · #3 control ink 690 → 0 (0 newly masked) |
| [29.png](29.png) | 0 → 0 | 0 → 0 | 0 → 3 | 3 → 0 | #1 control ink 663 → 0 (0 newly masked) · #2 control ink 732 → 0 (0 newly masked) · #3 control ink 841 → 0 (0 newly masked) |
| [30.png](30.png) | 0 → 0 | 0 → 0 | 2 → 3 | 1 → 0 | #2 control ink 704 → 0 (0 newly masked) |

### All suggestions

| Run | Strict | Partial | Missed | Hidden | Visible ink | Exposed | Clear controls | Extras | Clean negatives | Passes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Before | 34/50 | 11 | 5 | 36/50 | 4693/57883 | 10 | 10/40 | 38 | 0/5 | 5 |
| After | 41/50 | 9 | 0 | 41/50 | 34/57883 | 6 | 11/40 | 30 | 0/5 | 6 |

| Type | Targets | Strict before | Strict after | Extra before | Extra after |
|---|---:|---:|---:|---:|---:|
| card | 2 | 2 | 2 | 2 | 2 |
| email | 5 | 5 | 5 | 0 | 0 |
| iban | 1 | 1 | 1 | 0 | 0 |
| identity | 3 | 2 | 3 | 0 | 0 |
| name | 24 | 14 | 19 | 7 | 1 |
| passport | 4 | 2 | 2 | 0 | 0 |
| phone | 7 | 5 | 5 | 29 | 27 |
| tax | 4 | 3 | 4 | 0 | 0 |

Arrows show before and after. Field numbers follow the answer key. Strict gaps and visible counts measure ink pixels. Newly visible pixels are checked individually even when other parts of the same field gained coverage.

| File | Strict | Visible ink | Clear controls | Extras | Field differences and remaining gaps |
|---|---:|---:|---:|---:|---|
| [01.png](01.png) | 0 → 0 | 8 → 8 | 0 → 0 | 1 → 1 | #1 name strict gaps 6 → 6, visible 6 → 6 of 1397 · #2 passport strict gaps 2 → 2, visible 2 → 2 of 709 |
| [02.png](02.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [03.png](03.png) | 1 → 2 | 318 → 0 | 0 → 0 | 1 → 1 | #1 name strict gaps 318 → 0, visible 318 → 0 of 577 |
| [04.png](04.png) | 1 → 2 | 783 → 0 | 1 → 1 | 1 → 0 | #1 name strict gaps 783 → 0, visible 783 → 0 of 1408 |
| [05.png](05.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [06.png](06.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [07.png](07.png) | 0 → 1 | 1402 → 12 | 0 → 0 | 1 → 1 | #1 name strict gaps 1390 → 0, visible 1390 → 0 of 1390 · #3 phone strict gaps 12 → 12, visible 12 → 12 of 909 |
| [08.png](08.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [09.png](09.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [10.png](10.png) | 1 → 2 | 256 → 0 | 0 → 0 | 1 → 1 | #1 name strict gaps 256 → 0, visible 256 → 0 of 855 |
| [11.png](11.png) | 1 → 1 | 2 → 2 | 0 → 0 | 2 → 2 | #1 name strict gaps 2 → 2, visible 2 → 2 of 1761 |
| [12.png](12.png) | 2 → 2 | 0 → 0 | 0 → 0 | 2 → 1 | — |
| [13.png](13.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [14.png](14.png) | 1 → 2 | 0 → 0 | 0 → 0 | 3 → 1 | #2 identity strict gaps 1072 → 0, visible 0 → 0 of 1072 |
| [15.png](15.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [16.png](16.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [17.png](17.png) | 0 → 0 | 3 → 3 | 0 → 0 | 1 → 1 | #1 name strict gaps 2 → 2, visible 2 → 2 of 1545 · #2 phone strict gaps 1 → 1, visible 1 → 1 of 1208 |
| [18.png](18.png) | 1 → 2 | 0 → 0 | 0 → 0 | 2 → 1 | #2 tax strict gaps 985 → 0, visible 0 → 0 of 985 |
| [19.png](19.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [20.png](20.png) | 1 → 2 | 734 → 0 | 0 → 0 | 2 → 1 | #1 name strict gaps 734 → 0, visible 734 → 0 of 1155 |
| [21.png](21.png) | 0 → 0 | 1186 → 8 | 1 → 1 | 0 → 0 | #1 name strict gaps 638 → 6, visible 638 → 6 of 638 · #2 passport strict gaps 548 → 2, visible 548 → 2 of 548 |
| [22.png](22.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [23.png](23.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [24.png](24.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [25.png](25.png) | 1 → 1 | 1 → 1 | 0 → 0 | 1 → 1 | #1 name strict gaps 1 → 1, visible 1 → 1 of 528 |
| [26.png](26.png) | 0 → 0 | 0 → 0 | 0 → 0 | 4 → 3 | — |
| [27.png](27.png) | 0 → 0 | 0 → 0 | 2 → 2 | 1 → 1 | — |
| [28.png](28.png) | 0 → 0 | 0 → 0 | 0 → 0 | 3 → 3 | — |
| [29.png](29.png) | 0 → 0 | 0 → 0 | 0 → 1 | 3 → 2 | #1 control ink 663 → 0 (0 newly masked) |
| [30.png](30.png) | 0 → 0 | 0 → 0 | 1 → 1 | 2 → 2 | — |

## Value-only ink

### Default selection

| Run | Strict | Partial | Missed | Hidden | Visible ink | Exposed | Clear controls | Extras | Clean negatives | Passes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Before | 40/50 | 4 | 6 | 41/50 | 7284/57849 | 8 | 16/40 | 31 | 0/5 | 8 |
| After | 50/50 | 0 | 0 | 50/50 | 0/57849 | 0 | 40/40 | 0 | 5/5 | 30 |

| Type | Targets | Strict before | Strict after | Extra before | Extra after |
|---|---:|---:|---:|---:|---:|
| card | 2 | 2 | 2 | 2 | 0 |
| email | 5 | 5 | 5 | 0 | 0 |
| iban | 1 | 1 | 1 | 0 | 0 |
| identity | 3 | 2 | 3 | 0 | 0 |
| name | 24 | 17 | 24 | 7 | 0 |
| passport | 4 | 3 | 4 | 0 | 0 |
| phone | 7 | 7 | 7 | 22 | 0 |
| tax | 4 | 3 | 4 | 0 | 0 |

Arrows show before and after. Field numbers follow the answer key. Strict gaps and visible counts measure ink pixels. Newly visible pixels are checked individually even when other parts of the same field gained coverage.

| File | Strict | Visible ink | Clear controls | Extras | Field differences and remaining gaps |
|---|---:|---:|---:|---:|---|
| [01.png](01.png) | 2 → 2 | 0 → 0 | 0 → 1 | 1 → 0 | #3 control ink 880 → 0 (0 newly masked) |
| [02.png](02.png) | 1 → 2 | 1553 → 0 | 0 → 1 | 1 → 0 | #1 name strict gaps 1553 → 0, visible 1553 → 0 of 1553 · #3 control ink 945 → 0 (0 newly masked) |
| [03.png](03.png) | 1 → 2 | 318 → 0 | 0 → 1 | 1 → 0 | #1 name strict gaps 318 → 0, visible 318 → 0 of 577 · #3 control ink 771 → 0 (0 newly masked) |
| [04.png](04.png) | 1 → 2 | 783 → 0 | 1 → 1 | 1 → 0 | #1 name strict gaps 783 → 0, visible 783 → 0 of 1408 |
| [05.png](05.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [06.png](06.png) | 2 → 2 | 0 → 0 | 0 → 1 | 1 → 0 | #2 control ink 1112 → 0 (0 newly masked) |
| [07.png](07.png) | 1 → 2 | 1390 → 0 | 0 → 1 | 1 → 0 | #1 name strict gaps 1390 → 0, visible 1390 → 0 of 1390 · #2 control ink 899 → 0 (0 newly masked) |
| [08.png](08.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [09.png](09.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [10.png](10.png) | 1 → 2 | 256 → 0 | 0 → 1 | 1 → 0 | #1 name strict gaps 256 → 0, visible 256 → 0 of 855 · #3 control ink 741 → 0 (0 newly masked) |
| [11.png](11.png) | 2 → 2 | 0 → 0 | 0 → 1 | 2 → 0 | #3 control ink 1336 → 0 (0 newly masked) |
| [12.png](12.png) | 2 → 2 | 0 → 0 | 0 → 1 | 2 → 0 | #3 control ink 1071 → 0 (0 newly masked) |
| [13.png](13.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [14.png](14.png) | 1 → 2 | 1072 → 0 | 1 → 1 | 1 → 0 | #2 identity strict gaps 1072 → 0, visible 1072 → 0 of 1072 |
| [15.png](15.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [16.png](16.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [17.png](17.png) | 2 → 2 | 0 → 0 | 0 → 1 | 1 → 0 | #3 control ink 1207 → 0 (0 newly masked) |
| [18.png](18.png) | 1 → 2 | 0 → 0 | 0 → 1 | 2 → 0 | #2 tax strict gaps 985 → 0, visible 0 → 0 of 985 · #3 control ink 985 → 0 (0 newly masked) |
| [19.png](19.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [20.png](20.png) | 1 → 2 | 734 → 0 | 0 → 1 | 2 → 0 | #1 name strict gaps 734 → 0, visible 734 → 0 of 1155 · #3 control ink 976 → 0 (0 newly masked) |
| [21.png](21.png) | 0 → 2 | 1178 → 0 | 1 → 1 | 0 → 0 | #1 name strict gaps 632 → 0, visible 632 → 0 of 632 · #2 passport strict gaps 546 → 0, visible 546 → 0 of 546 |
| [22.png](22.png) | 2 → 2 | 0 → 0 | 0 → 1 | 1 → 0 | #3 control ink 676 → 0 (0 newly masked) |
| [23.png](23.png) | 2 → 2 | 0 → 0 | 0 → 1 | 1 → 0 | #3 control ink 804 → 0 (0 newly masked) |
| [24.png](24.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [25.png](25.png) | 2 → 2 | 0 → 0 | 0 → 1 | 1 → 0 | #3 control ink 599 → 0 (0 newly masked) |
| [26.png](26.png) | 0 → 0 | 0 → 0 | 0 → 3 | 4 → 0 | #1 control ink 710 → 0 (0 newly masked) · #2 control ink 500 → 0 (0 newly masked) · #3 control ink 507 → 0 (0 newly masked) |
| [27.png](27.png) | 0 → 0 | 0 → 0 | 2 → 3 | 1 → 0 | #2 control ink 630 → 0 (0 newly masked) |
| [28.png](28.png) | 0 → 0 | 0 → 0 | 1 → 3 | 2 → 0 | #2 control ink 698 → 0 (0 newly masked) · #3 control ink 690 → 0 (0 newly masked) |
| [29.png](29.png) | 0 → 0 | 0 → 0 | 0 → 3 | 3 → 0 | #1 control ink 663 → 0 (0 newly masked) · #2 control ink 732 → 0 (0 newly masked) · #3 control ink 841 → 0 (0 newly masked) |
| [30.png](30.png) | 0 → 0 | 0 → 0 | 2 → 3 | 1 → 0 | #2 control ink 704 → 0 (0 newly masked) |

### All suggestions

| Run | Strict | Partial | Missed | Hidden | Visible ink | Exposed | Clear controls | Extras | Clean negatives | Passes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Before | 41/50 | 4 | 5 | 43/50 | 4659/57849 | 6 | 10/40 | 38 | 0/5 | 5 |
| After | 50/50 | 0 | 0 | 50/50 | 0/57849 | 0 | 11/40 | 30 | 0/5 | 7 |

| Type | Targets | Strict before | Strict after | Extra before | Extra after |
|---|---:|---:|---:|---:|---:|
| card | 2 | 2 | 2 | 2 | 2 |
| email | 5 | 5 | 5 | 0 | 0 |
| iban | 1 | 1 | 1 | 0 | 0 |
| identity | 3 | 2 | 3 | 0 | 0 |
| name | 24 | 18 | 24 | 7 | 1 |
| passport | 4 | 3 | 4 | 0 | 0 |
| phone | 7 | 7 | 7 | 29 | 27 |
| tax | 4 | 3 | 4 | 0 | 0 |

Arrows show before and after. Field numbers follow the answer key. Strict gaps and visible counts measure ink pixels. Newly visible pixels are checked individually even when other parts of the same field gained coverage.

| File | Strict | Visible ink | Clear controls | Extras | Field differences and remaining gaps |
|---|---:|---:|---:|---:|---|
| [01.png](01.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [02.png](02.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [03.png](03.png) | 1 → 2 | 318 → 0 | 0 → 0 | 1 → 1 | #1 name strict gaps 318 → 0, visible 318 → 0 of 577 |
| [04.png](04.png) | 1 → 2 | 783 → 0 | 1 → 1 | 1 → 0 | #1 name strict gaps 783 → 0, visible 783 → 0 of 1408 |
| [05.png](05.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [06.png](06.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [07.png](07.png) | 1 → 2 | 1390 → 0 | 0 → 0 | 1 → 1 | #1 name strict gaps 1390 → 0, visible 1390 → 0 of 1390 |
| [08.png](08.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [09.png](09.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [10.png](10.png) | 1 → 2 | 256 → 0 | 0 → 0 | 1 → 1 | #1 name strict gaps 256 → 0, visible 256 → 0 of 855 |
| [11.png](11.png) | 2 → 2 | 0 → 0 | 0 → 0 | 2 → 2 | — |
| [12.png](12.png) | 2 → 2 | 0 → 0 | 0 → 0 | 2 → 1 | — |
| [13.png](13.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [14.png](14.png) | 1 → 2 | 0 → 0 | 0 → 0 | 3 → 1 | #2 identity strict gaps 1072 → 0, visible 0 → 0 of 1072 |
| [15.png](15.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [16.png](16.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [17.png](17.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [18.png](18.png) | 1 → 2 | 0 → 0 | 0 → 0 | 2 → 1 | #2 tax strict gaps 985 → 0, visible 0 → 0 of 985 |
| [19.png](19.png) | 2 → 2 | 0 → 0 | 1 → 1 | 0 → 0 | — |
| [20.png](20.png) | 1 → 2 | 734 → 0 | 0 → 0 | 2 → 1 | #1 name strict gaps 734 → 0, visible 734 → 0 of 1155 |
| [21.png](21.png) | 0 → 2 | 1178 → 0 | 1 → 1 | 0 → 0 | #1 name strict gaps 632 → 0, visible 632 → 0 of 632 · #2 passport strict gaps 546 → 0, visible 546 → 0 of 546 |
| [22.png](22.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [23.png](23.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [24.png](24.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [25.png](25.png) | 2 → 2 | 0 → 0 | 0 → 0 | 1 → 1 | — |
| [26.png](26.png) | 0 → 0 | 0 → 0 | 0 → 0 | 4 → 3 | — |
| [27.png](27.png) | 0 → 0 | 0 → 0 | 2 → 2 | 1 → 1 | — |
| [28.png](28.png) | 0 → 0 | 0 → 0 | 0 → 0 | 3 → 3 | — |
| [29.png](29.png) | 0 → 0 | 0 → 0 | 0 → 1 | 3 → 2 | #1 control ink 663 → 0 (0 newly masked) |
| [30.png](30.png) | 0 → 0 | 0 → 0 | 1 → 1 | 2 → 2 | — |

## Method

In the original method, foreground differs from the median of the labelled rectangle by more than 45 in at least one RGB channel. Overlapping masks count once per pixel. A single masked foreground pixel fails a control. The benchmark does not measure all surrounding text or transcription quality. To isolate the values, the renderer verified each original PNG byte for byte and took a second screenshot with only the values hidden. It compared the two renderings at the same threshold and checked that every changed pixel fell inside a labelled box. The original boxes contain 34 additional foreground pixels across nine sensitive fields. All 34 are absent from the value layer. The frozen inputs, answer key and earlier predictions remain intact.

These examples informed development and lack independent human scoring. Check the actual preview before sharing. Selecting every suggestion also hides 29 controls.

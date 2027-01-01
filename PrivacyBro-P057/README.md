# P057 · Fresh screenshot benchmark

P057 was tested unchanged on 100 newly authored screens with no private data. There are 25 layout families with four distinct tasks each. Half are apps and half are websites. English and Ukrainian each account for 50 screens. The same local scanner ran with the person model active on every screen. All predicted masks count as false positives. A wrapped detection counts once.

Quick Review selects high and medium confidence masks. Automatic applies those plus all low confidence suggestions. An affected screen has at least one selected mask in that mode.

The scanner returned 54 false masks on 34 screens. 66 screens were completely clear. Quick Review selected 50 masks across 30 screens. The remaining 4 suggestions were optional in Quick Review.

| Group | Screens | Quick Review affected | Automatic affected | Default masks | Optional masks |
|---|---:|---:|---:|---:|---:|
| All | 100 | 30 | 34 | 50 | 4 |
| app | 50 | 16 | 16 | 25 | 0 |
| web | 50 | 14 | 18 | 25 | 4 |
| en | 50 | 6 | 9 | 7 | 3 |
| uk | 50 | 24 | 25 | 43 | 1 |
| dark | 50 | 17 | 18 | 31 | 1 |
| light | 50 | 13 | 16 | 19 | 3 |
| storage | 4 | 1 | 1 | 1 | 0 |
| controls | 4 | 0 | 0 | 0 | 0 |
| editor | 4 | 2 | 2 | 2 | 0 |
| audio | 4 | 1 | 1 | 1 | 0 |
| code | 4 | 2 | 2 | 2 | 0 |
| queue | 4 | 2 | 2 | 6 | 0 |
| calendar | 4 | 0 | 0 | 0 | 0 |
| sheet | 4 | 3 | 3 | 4 | 0 |
| dialog | 4 | 2 | 2 | 3 | 0 |
| gallery | 4 | 1 | 1 | 3 | 0 |
| monitor | 4 | 1 | 1 | 1 | 0 |
| launcher | 4 | 1 | 1 | 2 | 0 |
| chat | 4 | 1 | 1 | 3 | 0 |
| search | 4 | 0 | 0 | 0 | 0 |
| video | 4 | 2 | 2 | 4 | 0 |
| market | 4 | 3 | 4 | 6 | 1 |
| article | 4 | 0 | 1 | 0 | 1 |
| stats | 4 | 2 | 2 | 3 | 0 |
| learning | 4 | 0 | 0 | 0 | 0 |
| booking | 4 | 0 | 1 | 0 | 1 |
| forum | 4 | 2 | 2 | 2 | 0 |
| menu | 4 | 2 | 3 | 5 | 1 |
| status | 4 | 0 | 0 | 0 | 0 |
| product | 4 | 1 | 1 | 1 | 0 |
| schedule | 4 | 1 | 1 | 1 | 0 |

## False detections by type

| Type | High | Medium | Low |
|---|---:|---:|---:|
| name | 6 | 43 | 4 |
| phone | 0 | 1 | 0 |

## Individual results

| Screenshot | Default | Optional |
|---|---:|---:|
| [001-storage-en.png](001-storage-en.png) | 0 | 0 |
| [002-storage-uk.png](002-storage-uk.png) | 1 | 0 |
| [003-storage-en.png](003-storage-en.png) | 0 | 0 |
| [004-storage-uk.png](004-storage-uk.png) | 0 | 0 |
| [005-controls-en.png](005-controls-en.png) | 0 | 0 |
| [006-controls-uk.png](006-controls-uk.png) | 0 | 0 |
| [007-controls-en.png](007-controls-en.png) | 0 | 0 |
| [008-controls-uk.png](008-controls-uk.png) | 0 | 0 |
| [009-editor-en.png](009-editor-en.png) | 0 | 0 |
| [010-editor-uk.png](010-editor-uk.png) | 1 | 0 |
| [011-editor-en.png](011-editor-en.png) | 0 | 0 |
| [012-editor-uk.png](012-editor-uk.png) | 1 | 0 |
| [013-audio-en.png](013-audio-en.png) | 0 | 0 |
| [014-audio-uk.png](014-audio-uk.png) | 0 | 0 |
| [015-audio-en.png](015-audio-en.png) | 0 | 0 |
| [016-audio-uk.png](016-audio-uk.png) | 1 | 0 |
| [017-code-en.png](017-code-en.png) | 0 | 0 |
| [018-code-uk.png](018-code-uk.png) | 0 | 0 |
| [019-code-en.png](019-code-en.png) | 1 | 0 |
| [020-code-uk.png](020-code-uk.png) | 1 | 0 |
| [021-queue-en.png](021-queue-en.png) | 0 | 0 |
| [022-queue-uk.png](022-queue-uk.png) | 3 | 0 |
| [023-queue-en.png](023-queue-en.png) | 0 | 0 |
| [024-queue-uk.png](024-queue-uk.png) | 3 | 0 |
| [025-calendar-en.png](025-calendar-en.png) | 0 | 0 |
| [026-calendar-uk.png](026-calendar-uk.png) | 0 | 0 |
| [027-calendar-en.png](027-calendar-en.png) | 0 | 0 |
| [028-calendar-uk.png](028-calendar-uk.png) | 0 | 0 |
| [029-sheet-en.png](029-sheet-en.png) | 1 | 0 |
| [030-sheet-uk.png](030-sheet-uk.png) | 2 | 0 |
| [031-sheet-en.png](031-sheet-en.png) | 1 | 0 |
| [032-sheet-uk.png](032-sheet-uk.png) | 0 | 0 |
| [033-dialog-en.png](033-dialog-en.png) | 0 | 0 |
| [034-dialog-uk.png](034-dialog-uk.png) | 1 | 0 |
| [035-dialog-en.png](035-dialog-en.png) | 0 | 0 |
| [036-dialog-uk.png](036-dialog-uk.png) | 2 | 0 |
| [037-gallery-en.png](037-gallery-en.png) | 0 | 0 |
| [038-gallery-uk.png](038-gallery-uk.png) | 0 | 0 |
| [039-gallery-en.png](039-gallery-en.png) | 0 | 0 |
| [040-gallery-uk.png](040-gallery-uk.png) | 3 | 0 |
| [041-monitor-en.png](041-monitor-en.png) | 0 | 0 |
| [042-monitor-uk.png](042-monitor-uk.png) | 0 | 0 |
| [043-monitor-en.png](043-monitor-en.png) | 1 | 0 |
| [044-monitor-uk.png](044-monitor-uk.png) | 0 | 0 |
| [045-launcher-en.png](045-launcher-en.png) | 0 | 0 |
| [046-launcher-uk.png](046-launcher-uk.png) | 2 | 0 |
| [047-launcher-en.png](047-launcher-en.png) | 0 | 0 |
| [048-launcher-uk.png](048-launcher-uk.png) | 0 | 0 |
| [049-chat-en.png](049-chat-en.png) | 0 | 0 |
| [050-chat-uk.png](050-chat-uk.png) | 3 | 0 |
| [051-chat-en.png](051-chat-en.png) | 0 | 0 |
| [052-chat-uk.png](052-chat-uk.png) | 0 | 0 |
| [053-search-en.png](053-search-en.png) | 0 | 0 |
| [054-search-uk.png](054-search-uk.png) | 0 | 0 |
| [055-search-en.png](055-search-en.png) | 0 | 0 |
| [056-search-uk.png](056-search-uk.png) | 0 | 0 |
| [057-video-en.png](057-video-en.png) | 0 | 0 |
| [058-video-uk.png](058-video-uk.png) | 2 | 0 |
| [059-video-en.png](059-video-en.png) | 0 | 0 |
| [060-video-uk.png](060-video-uk.png) | 2 | 0 |
| [061-market-en.png](061-market-en.png) | 0 | 1 |
| [062-market-uk.png](062-market-uk.png) | 1 | 0 |
| [063-market-en.png](063-market-en.png) | 1 | 0 |
| [064-market-uk.png](064-market-uk.png) | 4 | 0 |
| [065-article-en.png](065-article-en.png) | 0 | 0 |
| [066-article-uk.png](066-article-uk.png) | 0 | 0 |
| [067-article-en.png](067-article-en.png) | 0 | 1 |
| [068-article-uk.png](068-article-uk.png) | 0 | 0 |
| [069-stats-en.png](069-stats-en.png) | 0 | 0 |
| [070-stats-uk.png](070-stats-uk.png) | 1 | 0 |
| [071-stats-en.png](071-stats-en.png) | 0 | 0 |
| [072-stats-uk.png](072-stats-uk.png) | 2 | 0 |
| [073-learning-en.png](073-learning-en.png) | 0 | 0 |
| [074-learning-uk.png](074-learning-uk.png) | 0 | 0 |
| [075-learning-en.png](075-learning-en.png) | 0 | 0 |
| [076-learning-uk.png](076-learning-uk.png) | 0 | 0 |
| [077-booking-en.png](077-booking-en.png) | 0 | 0 |
| [078-booking-uk.png](078-booking-uk.png) | 0 | 0 |
| [079-booking-en.png](079-booking-en.png) | 0 | 0 |
| [080-booking-uk.png](080-booking-uk.png) | 0 | 1 |
| [081-forum-en.png](081-forum-en.png) | 0 | 0 |
| [082-forum-uk.png](082-forum-uk.png) | 1 | 0 |
| [083-forum-en.png](083-forum-en.png) | 0 | 0 |
| [084-forum-uk.png](084-forum-uk.png) | 1 | 0 |
| [085-menu-en.png](085-menu-en.png) | 0 | 1 |
| [086-menu-uk.png](086-menu-uk.png) | 0 | 0 |
| [087-menu-en.png](087-menu-en.png) | 2 | 0 |
| [088-menu-uk.png](088-menu-uk.png) | 3 | 0 |
| [089-status-en.png](089-status-en.png) | 0 | 0 |
| [090-status-uk.png](090-status-uk.png) | 0 | 0 |
| [091-status-en.png](091-status-en.png) | 0 | 0 |
| [092-status-uk.png](092-status-uk.png) | 0 | 0 |
| [093-product-en.png](093-product-en.png) | 0 | 0 |
| [094-product-uk.png](094-product-uk.png) | 0 | 0 |
| [095-product-en.png](095-product-en.png) | 0 | 0 |
| [096-product-uk.png](096-product-uk.png) | 1 | 0 |
| [097-schedule-en.png](097-schedule-en.png) | 0 | 0 |
| [098-schedule-uk.png](098-schedule-uk.png) | 1 | 0 |
| [099-schedule-en.png](099-schedule-en.png) | 0 | 0 |
| [100-schedule-uk.png](100-schedule-uk.png) | 0 | 0 |

## Reproduction and scope

Open [index.html](index.html) locally for the interactive gallery. The manifest gives image hashes, dimensions, theme, language, layout family and expected masks. Results contain categories, confidence tiers, geometry and model status. Recognized strings are excluded.

From the project root with the project dependencies installed, use the Windows commands below. The frozen PNGs are the reference. Rendering with another browser version or font set may produce different pixels. The scanner verifies the hashes first. A subsequent scan compares against the saved baseline without replacing it.

```powershell
.venv/Scripts/python.exe -B -X utf8 scripts/p057.py
node scripts/p057-report.mjs
```

To reproduce the fixtures, run `node scripts/p057.mjs` with Edge in a clean copy. They use locally authored HTML, CSS and Lucide icons. No live apps, browser history, real accounts or network requests are needed. The language label indicates the main interface language. Some screens include mixed-language controls. Code, counts, prices, public transit times and generic file names are deliberate distractors.

Treat these counts as regression data. Related layouts, shared content, theme choices and synthetic examples limit generalization. Screens with no private information cannot measure recall.

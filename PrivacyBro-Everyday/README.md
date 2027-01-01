# Everyday screenshot benchmark

Each of 30 synthetic tasks has an English and a Ukrainian version. These are 15 layout families with two tasks each. The 60 screens contain no private data. All predicted masks count as false positives. A wrapped detection counts once.

Quick Review selects high and medium confidence masks. Automatic applies those plus all low confidence suggestions. An affected screen has at least one selected mask in that mode.

| Metric | P055 | P056 |
|---|---:|---:|
| Quick Review affected screens | 21 | 0 |
| Automatic affected screens | 22 | 0 |
| Default masks | 42 | 0 |
| Optional suggestions | 1 | 0 |

## P055 breakdown

| Group | Screens | Quick Review affected | Automatic affected | Default masks | Optional masks |
|---|---:|---:|---:|---:|---:|
| All | 60 | 21 | 22 | 42 | 1 |
| app | 30 | 12 | 12 | 29 | 0 |
| web | 30 | 9 | 10 | 13 | 1 |
| en | 30 | 7 | 8 | 10 | 1 |
| uk | 30 | 14 | 14 | 32 | 0 |
| light | 30 | 13 | 13 | 22 | 0 |
| dark | 30 | 8 | 9 | 20 | 1 |
| metrics | 4 | 3 | 3 | 6 | 0 |
| settings | 4 | 2 | 2 | 3 | 0 |
| files | 4 | 4 | 4 | 6 | 0 |
| board | 4 | 2 | 2 | 12 | 0 |
| audio | 4 | 0 | 0 | 0 | 0 |
| translation | 4 | 1 | 1 | 2 | 0 |
| clock | 4 | 0 | 0 | 0 | 0 |
| chat | 4 | 1 | 1 | 3 | 0 |
| catalog | 4 | 1 | 2 | 1 | 1 |
| search | 4 | 1 | 1 | 1 | 0 |
| guide | 4 | 3 | 3 | 4 | 0 |
| departures | 4 | 3 | 3 | 4 | 0 |
| weather | 4 | 0 | 0 | 0 | 0 |
| reference | 4 | 0 | 0 | 0 | 0 |
| plans | 4 | 0 | 0 | 0 | 0 |

## P055 false detections by type

| Type | High | Medium | Low |
|---|---:|---:|---:|
| name | 4 | 38 | 0 |
| phone | 0 | 0 | 1 |

## P055 individual results

| Screenshot | Default | Optional |
|---|---:|---:|
| [01-processes-en.png](01-processes-en.png) | 0 | 0 |
| [01-processes-uk.png](01-processes-uk.png) | 3 | 0 |
| [02-resources-en.png](02-resources-en.png) | 1 | 0 |
| [02-resources-uk.png](02-resources-uk.png) | 2 | 0 |
| [03-sound-en.png](03-sound-en.png) | 0 | 0 |
| [03-sound-uk.png](03-sound-uk.png) | 2 | 0 |
| [04-display-en.png](04-display-en.png) | 0 | 0 |
| [04-display-uk.png](04-display-uk.png) | 1 | 0 |
| [05-files-en.png](05-files-en.png) | 1 | 0 |
| [05-files-uk.png](05-files-uk.png) | 1 | 0 |
| [06-archive-en.png](06-archive-en.png) | 2 | 0 |
| [06-archive-uk.png](06-archive-uk.png) | 2 | 0 |
| [07-board-en.png](07-board-en.png) | 0 | 0 |
| [07-board-uk.png](07-board-uk.png) | 9 | 0 |
| [08-study-en.png](08-study-en.png) | 0 | 0 |
| [08-study-uk.png](08-study-uk.png) | 3 | 0 |
| [09-music-en.png](09-music-en.png) | 0 | 0 |
| [09-music-uk.png](09-music-uk.png) | 0 | 0 |
| [10-sounds-en.png](10-sounds-en.png) | 0 | 0 |
| [10-sounds-uk.png](10-sounds-uk.png) | 0 | 0 |
| [11-translation-en.png](11-translation-en.png) | 0 | 0 |
| [11-translation-uk.png](11-translation-uk.png) | 0 | 0 |
| [12-dictionary-en.png](12-dictionary-en.png) | 2 | 0 |
| [12-dictionary-uk.png](12-dictionary-uk.png) | 0 | 0 |
| [13-timer-en.png](13-timer-en.png) | 0 | 0 |
| [13-timer-uk.png](13-timer-uk.png) | 0 | 0 |
| [14-focus-en.png](14-focus-en.png) | 0 | 0 |
| [14-focus-uk.png](14-focus-uk.png) | 0 | 0 |
| [15-assistant-en.png](15-assistant-en.png) | 0 | 0 |
| [15-assistant-uk.png](15-assistant-uk.png) | 0 | 0 |
| [16-comparison-en.png](16-comparison-en.png) | 0 | 0 |
| [16-comparison-uk.png](16-comparison-uk.png) | 3 | 0 |
| [17-shop-en.png](17-shop-en.png) | 0 | 0 |
| [17-shop-uk.png](17-shop-uk.png) | 1 | 0 |
| [18-catalog-en.png](18-catalog-en.png) | 0 | 1 |
| [18-catalog-uk.png](18-catalog-uk.png) | 0 | 0 |
| [19-search-en.png](19-search-en.png) | 0 | 0 |
| [19-search-uk.png](19-search-uk.png) | 0 | 0 |
| [20-help-en.png](20-help-en.png) | 0 | 0 |
| [20-help-uk.png](20-help-uk.png) | 1 | 0 |
| [21-recipe-en.png](21-recipe-en.png) | 2 | 0 |
| [21-recipe-uk.png](21-recipe-uk.png) | 1 | 0 |
| [22-tutorial-en.png](22-tutorial-en.png) | 0 | 0 |
| [22-tutorial-uk.png](22-tutorial-uk.png) | 1 | 0 |
| [23-transit-en.png](23-transit-en.png) | 1 | 0 |
| [23-transit-uk.png](23-transit-uk.png) | 0 | 0 |
| [24-flights-en.png](24-flights-en.png) | 1 | 0 |
| [24-flights-uk.png](24-flights-uk.png) | 2 | 0 |
| [25-weather-en.png](25-weather-en.png) | 0 | 0 |
| [25-weather-uk.png](25-weather-uk.png) | 0 | 0 |
| [26-forecast-en.png](26-forecast-en.png) | 0 | 0 |
| [26-forecast-uk.png](26-forecast-uk.png) | 0 | 0 |
| [27-docs-en.png](27-docs-en.png) | 0 | 0 |
| [27-docs-uk.png](27-docs-uk.png) | 0 | 0 |
| [28-reference-en.png](28-reference-en.png) | 0 | 0 |
| [28-reference-uk.png](28-reference-uk.png) | 0 | 0 |
| [29-pricing-en.png](29-pricing-en.png) | 0 | 0 |
| [29-pricing-uk.png](29-pricing-uk.png) | 0 | 0 |
| [30-internet-en.png](30-internet-en.png) | 0 | 0 |
| [30-internet-uk.png](30-internet-uk.png) | 0 | 0 |

## Reproduction and scope

Open [index.html](index.html) locally for the interactive gallery. The manifest gives image hashes, dimensions, theme, language, layout family and expected masks. Results contain categories, confidence tiers, geometry and model status. Recognized strings are excluded.

From the project root with the project dependencies installed, use the Windows commands below. The frozen PNGs are the reference. Rendering with another browser version or font set may produce different pixels. The scanner verifies the hashes first. The negative-only check compares against p056.json. The original P055 baseline stays in results.json. To include the original 153 screenshots and 540 texts, run scripts/p056.py with the same Python interpreter.

```powershell
.venv/Scripts/python.exe -B -X utf8 scripts/everyday.py
node scripts/everyday-report.mjs
```

To reproduce the fixtures, run `node scripts/everyday.mjs` with Edge in a clean copy. They use locally authored HTML, CSS and Lucide icons. No live apps, browser history, real accounts or network requests are needed. The language label indicates the main interface language. Translation screens contain both languages.

Treat these counts as regression data. Related layouts, shared content, theme choices and synthetic examples limit generalization. Screens with no private information cannot measure recall.

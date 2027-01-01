# PrivacyBro

A Windows desktop editor for checking screenshots and plain text before sharing. PrivacyBro looks for saved profile entries, optional general names, email addresses, phone numbers, bank cards, IBANs and labelled passport, ID card and tax numbers in English and Ukrainian. Always review the result. Detection can miss information.

## Personal protection on Windows

Open **Profile** (the person icon in the header). Enter one value per line and choose **Save**. All fields are optional. Add names and alternate spellings, phone numbers, addresses, usernames or custom phrases. There is no automatic import from your Windows account, clipboard or a document. Use **Delete profile** to remove the saved file and reset general name detection to off.

The editor checks the encrypted file after saving. Another open copy picks up saved changes on the next scan. If another window changed the profile while you were editing, the app keeps your draft visible and blocks a stale save or deletion. Note your pending edits, cancel and reopen Profile to review the current values. The empty adjacent lock file coordinates writers and contains no profile data.

**Detect other people’s names** is off by default. Turn it on to include general name and author suggestions for documents about other people. Structured checks such as emails, phones and bank cards remain active either way. An empty profile with general detection off offers no general name protection. New scans use the latest saved settings. Existing results and pending captures keep their original masks. Reopen an image or edit and rescan text after changing settings.

For a fabricated demo, save `Sofia Reed` and `Софія Рід` on separate lines. Try `SOFIA REED and Софія Рід • demo@example.org` in text and as a screenshot. Review each occurrence. Exact profile matches are preselected. An existing mask may already cover a match.

- Up to 64 entries of 160 characters each. Matching ignores case, repeated horizontal spaces and common apostrophe and hyphen variations. Usernames work with or without @. Phone numbers use 7–15 digits with common separators. Ukrainian 0 and +380 forms are interchangeable for ten-digit national numbers.
- Save a two-part name in given-name then surname order. The matcher also checks surname first, dotted initials with a full surname of four or more letters, common Ukrainian case endings and Latin or Ukrainian equivalents. Unusual spellings, long names and irregular forms may need explicit entries. Initials and transliterations can match someone else.
- Saved pairs can also match filenames such as `CV_Sofia_Reed.pdf` and adjacent fields such as `firstName="Sofia", lastName="Reed"`. In a screenshot the whole OCR word may be covered, including the extension. A Ukrainian greeting can match a regular vocative form such as `Привіт, Софіє!` if the matching Ukrainian full name is saved. Someone else with the same given name can trigger that rule.
- A saved username split across touching OCR words needs an @ marker or a username label. A few ambiguous mixed-script values can receive a second local OCR reading. A new mask from that reading still requires a profile match. The app cannot recover text that both readings miss. Scan the original image whenever possible. Existing review boxes can interfere with recognition.
- For a full name of at least nine characters, one component can have a limited reading error such as a repeated glyph or a lookalike character when the other component matches exactly. Phone digits, usernames and house numbers do not get this tolerance.
- A street and a plain house number can change order or use a comma or house marker. A single line break can separate fields or split a phone number or username. In screenshots, adjacent rows must be close and aligned. Review both rectangles of a wrapped match. Text beyond these patterns and OCR errors can still be missed.
- The profile is encrypted using Windows DPAPI for the current user in `%LOCALAPPDATA%\app.privacybro.desktop\profile.dpapi`. Only profile entries and the general-name switch are saved there. Anyone using your unlocked account can view the profile in the editor. This protection does not isolate secrets from software running as you. A corrupt or unreadable profile blocks scanning until restored or explicitly deleted. Deleting the profile does not erase backups or previous exports.

## Run this checkout

To launch without a terminal, double-click `src-tauri/target/debug/privacybro.exe` in File Explorer after building. To rebuild and run from PowerShell at the project root, use `npm.cmd start`. The prepared checkout already has its own Python environment, weights and compiler. Keep the checkout in place. The executable depends on this folder. Quit an older running copy from the tray before rebuilding.

### Capture a region on Windows

Open PrivacyBro once. Close the editor window to keep it in the notification area. Click the tray icon to reopen it, or right-click for **Capture region**, **Capture settings**, **Open PrivacyBro** and **Quit PrivacyBro**. Quitting releases the shortcut. Closing to the tray keeps your current document in memory. Clear it first if you want to discard it.

If Windows loses the WebView2 editor process, PrivacyBro tries to reopen a fresh editor. A document held only in the failed process cannot be restored. If **Open editor** fails while the review preview is still available, retry from the preview. The preview closes after the editor accepts the screenshot. If the window stays blank, reopen it from the tray after a few seconds. Use **Quit PrivacyBro** and relaunch only after copying any preview you need to keep.

To check recovery on Windows, build the UI with `npm run build` and run `node scripts/cargo.mjs test --recovery`. The test disconnects a hidden test controller, opens a fabricated crop in a replacement editor and checks timeout, cancellation and retry. It does not use the system clipboard.

Press **Ctrl+Shift+S**, drag over the area you want and release. PrivacyBro freezes the desktop in memory at the start of selection. Drag the crosshair in any direction. The area outside the selection dims. No size label is drawn. Only the chosen rectangle from the clean frame goes to the scanner and editor. Press **Esc** or right-click to cancel before copying. If the shortcut is taken, PrivacyBro tries **Ctrl+Alt+Shift+S**. Check the active shortcut on the home screen or in Capture settings. The tray and home screen buttons also work when both combinations are taken.

Use the capture icon next to the gauge or choose **Capture settings** in the tray.

| Workflow | After selection |
| --- | --- |
| **Quick Review** (default) | Check the floating redacted preview. Low-confidence suggestions remain visible. Press the shortcut again or click **Copy redacted**. Click the image or **Open editor** to adjust the masks. |
| **Automatic** | Copy a flattened PNG with every suggestion covered, including low-confidence matches. This can hide extra content. |
| **Manual** | Open the selected region in the editor, scan and choose masks before copying. |

Use **Ctrl+V** in your destination after confirmation. PrivacyBro never automatically pastes. If no mask is selected, scanning fails or the name pass reports missing or partial coverage, the overlay leaves copying disabled. Open the editor to check the image or draw masks. A successful scan can still miss information. Review sensitive images before sharing.

The capture setting is saved separately in `capture-mode.json`. The app uses Windows hotkey registration without recording typed keys. The clean and dimmed desktop frames exist only in memory during selection and cropping. They are released on completion or cancellation. The picker supports a combined desktop of up to 64 megapixels and 32,767 pixels on each axis. The selected area is limited to 24 megapixels and 16,384 pixels on each axis. Windows clipboard history and sync can apply to the final copy. Protected windows may appear blank. Switching to the editor starts the normal editor scan again.

### Scanner settings

Open the gauge button next to the language switch and choose **Save**. The setting applies to text and screenshots and persists across launches.

| Mode | Worker behavior |
| --- | --- |
| Performance | Load OCR at launch and retain the worker. The optional name model loads on demand. |
| Balanced (default) | Load OCR at launch. Release the shared worker after 15 minutes without a scan. Later scans reload what they need. |
| Memory Saver | Start a temporary worker only when needed and release it after each scan. Frequent scans may take longer. |

Text and screenshots share one local name model when the worker stays loaded. Requests to that worker run one at a time. Text-only scans on demand skip OCR initialization. See the [P053.2 measurements](PrivacyBro-Performance-P053.2/P053.2.md).

Preloading runs in the background. A scan started immediately after launch can still wait for initialization. Switching modes lets scans already in progress finish. The setting does not change detection thresholds. Idle time starts when loading or the latest scan completes. Releasing a worker does not clear the document currently open in the editor.

Only the mode name is saved in `engine-mode.json` in the Tauri app configuration directory. Missing or invalid settings use Balanced. These modes operate while PrivacyBro is running. They do not register the app for Windows startup.

### Redact plain text

1. Choose **Text**. Type, use **Paste** or Ctrl+V, or choose **Try sample text**. The sample has two copies of the same address and an order number to leave visible.
2. Choose **Find sensitive data**. In **Review**, checked items are highlighted in green. Amber suggestions start unchecked. Click a row's text to find that occurrence, then use its checkbox to change the selection.
3. Drag across any other text and choose **Hide selection**. To change an existing range, click its pencil, select the new range and choose **Update**. It becomes a manual redaction. The trash button in a manual row removes it. Escape cancels an adjustment.
4. Choose **Preview redactions**. Check every line, especially any unchecked suggestions. Overlapping selected ranges become one `████` marker. **Copy redacted text** writes the displayed result to the system clipboard. At least one selection is required. Clipboard history and sync settings belong to Windows.
5. **Edit** returns to the original. Changing it clears the old review. Switching tabs keeps both sessions in memory. Use the bottom trash button to clear the text when finished.

The text limit is 100,000 UTF-16 code units. An emoji can use two or more. Embedded null characters are unsupported. Local rules check the whole draft. If there are optional names, a separate local Python process uses the same person model as the screenshot scanner to check their boundaries. An exact confirmation moves an optional name to the checked list. The first scan can take longer while the model loads. If it is unavailable or times out, the rule results remain usable. For long texts only the first eight overlapping 512-token windows get AI confirmation. The detector can miss unusual names, unlabelled documents and values split across lines. It may suggest ordinary capitalized phrases. If the scan fails, you can still select ranges manually.

Number scoring uses nearby field names, punctuation and grouping. For example, **Phone** and **Build number** can give the very same digits different meanings. Misleading labels can hide a real number from the list. Check IDs and phone numbers in the original even when there are no suggestions.

P044 treats ambiguous numbers in prose as unchecked suggestions. A reference can look like a phone or pass a bank card checksum. Check the surrounding words and select a suggestion only if you want it hidden. Unchecked text stays visible in Preview and Copy. Confidence tiers are rules for review, not calibrated probabilities.

[See the P044 comparison across 420 texts](PrivacyBro-Text-P044/AFTER.md). In the prepared Windows checkout, run `./scripts/benchmark_text.ps1 -P044` followed by `node scripts/check_p042.mjs --p044 --verify`. To test individual checkboxes in Edge, run `npm.cmd run build` and `node scripts/test.mjs --text-exports --p044`. Earlier detector comparisons below refer to their original versions.

[See the P043 before and after results](PrivacyBro-Text-P043/AFTER.md). To reproduce them in the prepared Windows checkout, run `./scripts/benchmark_text.ps1 -P043` and then `node scripts/check_p042.mjs --p043 --verify`. The harness checks frozen fictional files and fails if the local worker falls back during the benchmark.

### Redact a screenshot

1. Choose **Try a sample screenshot** or open, drop or paste a PNG, JPEG or WebP. Ctrl+V pastes and Ctrl+O opens a file. Each new image replaces the current session.
2. In **Review**, green regions are selected. Dashed amber regions are unchecked. Click a region or its row to change the selection. Drag a corner to resize. Use + and − to zoom and click the percentage to fit.
3. Choose **Draw mask** and drag over anything the scanner missed, including names, avatars or account numbers. Escape cancels drawing. Remove a manual box with its trash button.
4. Choose **Preview** to see the flattened result. Return to Review for corrections. Choose **Export PNG** (Ctrl+S) and pick a new filename, or **Copy image**. Copy replaces your clipboard. The original remains wherever you opened it.
5. Close the image with × to clear the editor. Switch between English and Ukrainian at the top. The OCR always reads both.

Screenshots now use the same numerical context checks as plain text alongside OCR layout and local name recognition. For example, a job reference resembling a telephone number can appear as a dashed suggestion while the same digits beside **Phone** are selected. Review each amber box before exporting. Selecting everything may hide useful information.

[See the P045 screenshot comparison](SAMPLE_RESULTS.md#p045--screenshot-confidence) or [compare the P046 screenshots side by side](PrivacyBro-Scenes/COMPARE.html).

A number can take its meaning from a short label above it or a nearby label to its left. The scanner also looks for initials, surname particles and reversed names. A second pass can recover missing rows on sparse forms. When letters extend past a detected word, the mask can grow along that edge. Inspect accents, the ends of names, and numbers near column boundaries before exporting. Optional suggestions stay visible until checked.

## Fresh Windows development setup

Use 64-bit Windows with WebView2 Runtime, Node.js 24 and npm, Rust stable (tested with 1.93), Visual Studio C++ Build Tools with the Windows SDK, and [uv](https://docs.astral.sh/uv/). The initial setup uses the internet.

```powershell
npm.cmd ci
npm.cmd run setup
npm.cmd start
```

Setup uses uv to create a Python 3.12 virtual environment, installs pinned binary wheels, downloads the two OCR weights plus the quantized ONNX model, tokenizer and label configuration from pinned revisions and verifies their SHA-256 hashes. A missing reader or version mismatch fails the check. For an existing .venv, use Python 3.12. Close the app before repairing dependencies. If the scanner cannot run, the editor still supports manual masks.

On this machine the Microsoft linker was absent. The included launcher detects a local WinLibs compiler in `.tools/mingw64/bin` and uses Rust's `stable-x86_64-pc-windows-gnu` toolchain instead. Both are already prepared here. On another PC this option requires that toolchain via rustup and the verified WinLibs archive from REFERENCES.md extracted inside .tools. The launcher also supports a local uv in `.tools/bin`. Tools and downloaded weights are ignored by Git. No installer is included.

Run `node scripts/cargo.mjs test --capture` for the isolated Windows tray and hidden preview test with fabricated pixels. Run `npm.cmd test` for the TypeScript build, Python tests, isolated headless Microsoft Edge editor test and Rust tests. Windows Arial and Edge are used in testing. The Rust integration test starts the real worker twice through one persistent connection. See DEVELOPMENT_LOG.md for observed results and gaps.

## How it works

- **Editor** in `ui/main.ts` routes input and shortcuts, updates the bilingual checklist and connects the screenshot modules. `ui/screenshot.ts` holds the source and selections in memory. `ui/desktop.ts` handles the four native image calls.
- **Canvas** in `ui/canvas.ts` converts pointer positions from display coordinates to original pixels. The green outlines are review aids. Preview and export both call `paint` in `ui/image.ts`, which replaces every selected pixel with opaque dark ink. Export starts with a fresh canvas, so there is no editable overlay or source metadata in the PNG. Transparency is flattened to white.
- **Rust** in `src-tauri/src/main.rs` receives PNG bytes and manages clipboard and save operations. `worker.rs` sends a four-byte little-endian length followed by PNG data through a private pipe (the first byte marks OCR-only scans and is restored before decoding) to Python. A timeout or failed reply discards the worker. Only suggested regions, their matched strings and timing fields return to the editor. The UI embeds only ui/dist. No local web server is needed.
- **Python** in `worker/ocr.py` prepares grayscale or colored backgrounds, enlarges small text, reads Tesseract TSV words and rounds their boxes outwards. It reuses a bilingual page reader and an English line reader. Retry uses two or more key/value rows, a word confidence below 80 and improved average confidence. This threshold is a first implementation choice. It needs evaluation, particularly for Cyrillic rows.
- **Rules** in `src-tauri/src/rules.rs` coordinate detection. `rules/contacts.rs` identifies email and phone ranges in a string, including the labelled tax number case. `rules/ocr_line.rs` maps ranges to whole OCR words and pads the rectangles. A label and value in one word may share a box. Only low-confidence suggestions carry a badge and start unchecked. High and medium suggestions start checked without a badge. These tiers guide review and do not give numerical probabilities. An uncertain 9-digit number can be an ID.

- **Plain text** uses `rules/text.rs`, `rules/text_numbers.rs`, `text_commands.rs`, `text_scan.rs` and `worker/text_people.py`. Rust returns only ranges, categories and review tiers. `ui/text.ts` preserves line endings and builds a fresh string from the selected intervals. `ui/text-editor.ts` manages the draft, review and preview. Neither range matching nor text copy needs a screenshot. See the [P038 implementation and tests](DEVELOPMENT_LOG.md#p038-editable-plain-text).

## Spreadsheet photos

For a bright, tilted screen the worker tries to find the quadrilateral, fit its four edges and straighten the screen in memory. It looks for a ruled grid and reads early rows for name, email, phone, tax ID or IBAN headings. A populated cell below a recognized heading gets its own medium-priority **Table cell** suggestion. The program can cover a wrapped address this way even if OCR cannot spell it correctly. The number after # is the suggestion number. Each box maps back onto the original photo. Rotation can make the rectangular boxes overlap adjacent cells. Check the full preview and resize any overly wide boxes.

This works best with clear borders, readable headings and a single bright screen. Glare, missing lines, small headings, strong perspective, dark themes and unusual layouts can still cause misses. A heading may also cover unrelated values farther down the page. There is no dedicated detector for financial information.

## Limits and privacy

The application has no upload step, OCR cache, screenshot history or product log. The clipboard, operating system, save dialog, crash dumps and any sync or clipboard history settings remain outside the app's control. Clearing the image releases references without guaranteeing forensic memory erasure. Avoid real personal data in demonstrations.

The input guard limits decoded images to 24 million pixels and 16,384 pixels per side, and files to 100 MB. Large or unusually dense images can still exhaust memory or time out. OCR may miss small, colored, handwritten, skewed or split text. The detector can confuse IDs with phones, join adjacent numbers or miss malformed addresses. Repeated recognizable values get separate suggestions. When a damaged copy resembles a detected email or phone, check the unchecked suggestions. Always review the **entire** image at a readable zoom.

Read [the student demo and disclosure](SUBMISSION.md), [development record](DEVELOPMENT_LOG.md), [AI credits](AI_USAGE.md), [human review status](HUMAN_CONTRIBUTIONS.md) and [sources](REFERENCES.md). Keep the private prompt files out of any shared copy.

### Wrapped addresses and dense interfaces

An incomplete email ending around @ or within the domain can continue at the start of a nearby aligned line. Both rectangles share a checkbox. Drag their corners separately to adjust them. Partial addresses with a missing @, a break before the @, a domain already valid on line one or a large indent may need manual correction. The worker also reads small light colored panels on images up to six megapixels. Dense UI text can be lost or misread. Compound OCR words use exact character alignment where available and otherwise retain whole-word coverage. A valid IPv4 address or timestamp is no longer intentionally treated as a phone number. Use manual masks for these.


## Personal documents and IBANs

Look for **Passport**, **ID card**, **Tax ID** and **IBAN** in Review. Each checked field gets its own mask. For these fields the list shows only the last four digits or characters, or a table cell label. Check the full number in the image, including the second line of a wrapped IBAN.

The same digits can occur in an order and an ID card. PrivacyBro uses English and Ukrainian labels beside or above the value and headings in ruled tables to tell them apart. Passport and ID card rules look for one or two Latin or Ukrainian letters followed by six to eight digits, or eight or nine digits. Nine digits can be grouped in threes. Tax numbers normally require ten digits and a tax label. These are recognition heuristics, not document validation. Unlabelled numbers, unusual formats, damaged labels and unfamiliar layouts may require manual masks. Check that order and device identifiers stay visible if you intend to share them.

## Reviewing damaged email and phone repeats

An OCR error can turn a second copy of a contact into text the normal rules miss. For example, the scanner can recognize a complete email and then suggest another copy with its domain dot missing. It can also find a phone number with a digit misread as X. Each recovered occurrence starts unchecked. Select its row to hide it and confirm the result in Preview.

Rust compares candidates with high or medium contacts from the same screenshot. It ignores email case and spaces in recognized addresses, removes phone punctuation and supports local forms of +1 and +380 numbers. The comparison allows up to two character edits. An independently valid address or number keeps its original confidence. A weak suggestion cannot generate more suggestions.

The search expects a single address-like token with a dot or @, or a number-like group with at least eight readable digits. It can miss split text or badly damaged copies. Two similar contacts may also belong to different people. Inspect the full image before sharing.

## Names and phone coverage

Open the sample in English. Compare **Alice Morgan** with the signature **alice morgun**. In Preview, the signature stays visible until you select its low-confidence row. Check that the first name stays masked when you toggle the signature. Close the image and switch to Ukrainian to try **Олена Коваленко** and **олена ковалинко**.

Only high and medium names can suggest close spellings. For two or three adjacent words, one word may differ by one insertion, deletion or substitution. Two edits are allowed when both spellings of that word have at least six characters. The other words must match after normalization. All words must have 3–36 characters. The detector skips patterns with more than 64 possible spellings. A similar spelling could belong to someone else, so this rule only adds unchecked suggestions. Independent evidence such as a name label can still select a name.

With general name detection enabled, the Python worker loads a local quantized multilingual DistilBERT model when a line has a possible capitalized name. It scores words in groups of up to 20 with limited context. Rust combines those scores with field labels, word spacing, capitalization, common given names and Ukrainian surname and patronymic endings. It searches again for the same name with different capitalization. Each occurrence has its own checkbox. A name column in a ruled table gets whole-cell suggestions. A field label or recognized person can produce a checked mask. A weak match is shown unchecked.

The first scan with names includes model initialization. The worker reuses the session. Each screenshot scoring pass budgets 2,048 model tokens. On images up to six megapixels a warm model can start scoring during OCR retries. The final pass reuses scores only for unchanged groups within that image. Dense contact rows can use an additional English reader until the worker is released. See [screenshot timings](PrivacyBro-Performance-P053.4/P053.4.md). Unavailable models and over-budget text fall back to rules with a review notice. No input text is sent to the model host. Ukrainian was outside the fine-tuning languages. Names can be missed or confused with places and headings. Check names in both languages manually before sharing.

Phone matching now excludes dotted IPv4 spans before scanning for numbers, including spaces around dots. It allows several dash styles and some OCR substitutions next to digits. A likely number continued on the next aligned line can get two rectangles under one checkbox. These corrections cannot recover digits that are entirely missing from OCR. Add manual masks for IP addresses and inspect the final digits of each number.

## Bank cards and IBANs

The scanner looks for compact card numbers of 13 to 19 digits and common groups separated by spaces or hyphens. It uses Luhn for cards and mod 97 for IBANs, with length checks for common national formats including Ukraine. The checks guide review priority. An OCR error can break a checksum, so strongly formatted candidates can still start selected. The app checks no account or issuer online.

Each financial selection covers the full detected number. Its review row shows only the last four characters. Check the original image and preview for split lines, partially hidden cards, small print, unsupported country formats and misread characters. Long IDs can look like cards. Use manual masks for missing details, including standalone account numbers, expiration dates and security codes.

## Ukrainian fields and compact layouts

An ІПН or РНОКПП label near ten digits, or a recognized tax column, creates a Tax ID suggestion. The review list hides all but the last four digits of an inline identifier. A bare number can still look like a phone. In a table, the heading and occupied area are evidence for a suggestion even if the OCR text is damaged. An occluded cell or a misread header can give the wrong result.

Two printed lines can share one checkbox and have separate rectangles. For ordinary IBAN text the program checks line alignment and length, with a checksum or a Ukrainian numeric layout. No address category is available. The name rules skip likely street text after common Ukrainian street markers. Draw a manual mask over addresses and any exposed card security codes before sharing.

## Field context

The Rust classifier in src-tauri/src/rules/context.rs interprets English and Ukrainian field labels. An inline label has priority. When OCR divides a wide row, the scanner keeps the previous section for context. It can also use a separate label beside a field or a nearby heading directly above it. Intervening text generally stops inheritance. The same ten digits can become a phone or a tax ID, or be skipped as an order number. Explicit phone punctuation can override weak evidence from a network or order field.

For a labelled Ukrainian IBAN the scanner also considers a small length error from OCR. A detected value is a masking suggestion, never proof of a valid account. Adjacent fields, misleading labels and damaged text can still cause false alerts or missed numbers. Review the preview before sharing.

For regression checks use the standard test command and scripts/check_samples.py. The original eight-layout report records a pre-tuning baseline. Keep it separate from subsequent scores.

## Spatial and table checks

English and Ukrainian labels can be separated from their values by large gaps, an indentation or an OCR block boundary. The scanner looks for nearby headings and checks for intervening words. A ruled table can mark a specific column as order identifiers. A generic ID heading alone does not trigger this rule. A compact payment card split by OCR can be rejoined when both pieces share a baseline, are close and pass the Luhn check together.

A misread heading can still hide an unrelated value or leave a real contact visible. Inspect all columns, particularly inside overlapping windows. The classifier uses layout rules with the existing local models.

To rerun the ten context screens, pass the native test executable path and --regression to scripts/check_context.py. This keeps the baseline in PrivacyBro-Context and writes the new report and offline viewer to PrivacyBro-Context/After.

## Checking mixed layouts and damaged repeats

On a screenshot with a contact, OCR can mistake an avatar for a letter or skip the name beside it. For images up to six million pixels, the worker can retry up to eight crops beside small coloured circles near email addresses. A mixed-script replacement requires evidence from the mailbox. Up to six short, unusually wide tokens can be reread as local phone numbers when a matching international number is already present. These retries use the existing readers.

In Review, inspect every dashed suggestion before exporting. An unchecked suggestion stays visible in the output. The [offline challenge viewer](PrivacyBro-Challenge/After/Review.html) lets you switch the score between the default selection and all suggestions. The switch changes the evaluation only.

The [stress viewer](PrivacyBro-Stress/After/Review.html) shows how the detector handles small print, similar contacts and repeated documents. A copy panel can inherit a document type from an exact match on the same screen. Check labels and nearby numbers when a table is blurry or a column heading is missing.

The [final layout viewer](PrivacyBro-Finale/After/Review.html) includes a tilted fax, a thermal receipt and mixed-script names. The document retry runs on images up to six million pixels. It uses local line crops to recover faint repeats and misread headings. A skewed form with long tilted lines can trigger a second OCR pass. Short numbers still need context because order numbers and personal IDs can look identical. OCR substitutions help locate masks and can change the recognized characters. Always compare the preview with the original before sharing.

For the 85-image synthetic regression check, run `npm.cmd test` and then `node scripts/test.mjs --exports "<test-executable>"` with the native test path printed by Cargo. Keep all nine fixture folders in the project root. The test checks individual categories, labelled controls, unmatched alerts and pixel replacement. It also checks a second export for any screen with unchecked suggestions. The browser test intercepts Save and Copy in memory.

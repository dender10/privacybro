# PrivacyBro P037 | Refactor for text mode

**Historical handoff** — P037 implemented the screenshot refactor. P038 subsequently added [editable plain text](README.md#redact-plain-text). The proposal below preserves the original planning record. See the [P037 verification record](SAMPLE_RESULTS.md#p037-screenshot-regression).

## Where to start for P038

Confirm whether Copy means redacting pasted plain text or extracting text from a screenshot. For plain text, start with a repeated address in an editable string. Keep one immutable input snapshot per scan and invalidate both the choices and preview on edit. Require an explicit user action to write the reviewed result to the clipboard.

### From a string to a screenshot

1. In `src-tauri/src/rules/contacts.rs`, `Emails::find(text).matches()` yields one contact per occurrence. A match contains a kind, a starting confidence tier and a half-open UTF-8 byte range. Use `&text[contact.span]` on the same string. For example, two identical addresses have two distinct ranges. Raw email candidates still reserve their digits against competing rules.
2. `rules/context.rs` classifies inline labels. Screenshot context also looks left and above a word. `banking::find` uses labels and email exclusions to return document and banking ranges. The screenshot pipeline blocks those ranges before `contacts::phones` runs. Phone matching uses the original string for boundaries and a byte-aligned search string for candidates. The caller supplies the field at each start position.
3. `rules/ocr_line.rs` joins OCR words, keeps their offsets, corrects likely phone glyphs in a search copy and maps matches back to padded rectangles. It can lower a contact tier when OCR confidence is weak. `rules.rs` coordinates wrapped lines, cell masks, overlapping results, document copies and the final sort. Name recovery and approximate repeats still depend on word positions and nearby fields.
4. In `ui/main.ts`, startup connects a `ScreenshotSession` to `attachCanvas`. The session owns the image, scan status and selections. Canvas owns zoom, hovering, dragging and mode changes. `ui/image.ts` decodes and flattens the image and paints the same selections for Preview and output. `ui/desktop.ts` calls the four existing Tauri commands. Rust still accepts image bytes for Scan, Save and Copy.

### Text-specific decisions still open

- Route paste and shortcuts in `ui/main.ts` according to the active editor before the screenshot handler prevents the browser default. Use a separate text session. Keep OCR, image clipboard operations and canvas state out of it.
- Match the exact original string. Decide how to handle line breaks around dots and @, IP exclusions and overlapping fields. The existing patterns tolerate OCR spacing. Avoid applying OCR glyph corrections to pasted text. Preserve original offsets across line boundaries.
- JavaScript counts UTF-16 code units. Convert at the boundary or do replacements in Rust. The Unicode test in `rules/contacts.rs` selects just the second address after an emoji, Ukrainian text and a CRLF. It models this conversion in Rust. Browser selection and clipboard tests remain for P038.
- Maintain independent text selections and test manual redactions and overlap handling. Collect edits from the unchanged input so earlier replacements cannot shift later spans.

## Original P037 goal

Make the code easier to navigate and reuse. A pasted email and an email in a screenshot can use the same validation rules. Only the screenshot needs OCR, word boxes, zoom, Canvas and PNG export. Keep these responsibilities separate.

Follow AGENTS.md for the competition requirements, private prompt archive and credits. Check that AI_PROMPTS.md is ignored before work. Use fabricated examples only. Keep inputs and recognized text in memory. Never log them. Keep the frontend build and dev server restricted to ui/.

## Original P037 implementation order

1. **Protect current behavior.** Inspect the workspace and preserve existing edits. Trace one screenshot from input to export. Add focused tests around any logic being moved, especially repeated matches, confidence tiers, mixed Ukrainian and English text, and order or device IDs that share digits with personal IDs.
2. **Separate matching from coordinates.** Inspect src-tauri/src/rules.rs and rules/{banking,context,names,repeats}.rs. Start with one reusable path such as email matching. Have a pure Rust function return matches in the original string using documented UTF-8 byte ranges. Keep word-box mapping, OCR corrections and geometric padding in the screenshot path. Reuse existing helpers where they fit. Preserve the current Tauri response and avoid reconstructing pasted text from OCR words.
3. **Simplify the editor.** In ui/main.ts separate screenshot state, canvas interactions and native input/output where that reduces coupling. Reuse ui/image.ts and ui/strings.ts. Keep startup and mode switching easy to trace. Review src-tauri/src/main.rs for clipboard boundaries. Keep image commands working and avoid introducing unused text commands.
4. **Verify each extraction.** Keep the current Windows, Rust, Tauri 2, plain TypeScript, Canvas 2D and Python 3.12 stack. Avoid detector tuning, OCR default changes, fixture regeneration and broad rewrites. If a regression appears, isolate the responsible extraction and fix it before proceeding.
5. **Finish the milestone.** Document the module boundaries, changed files, test outcomes and any remaining coupling. Update the project logs and private archive as required. Explain the refactor in language a student can use in a presentation.

## Reproduce the P037 checks

Run from the project root. Use the configured Windows toolchain. If needed, use the existing src-tauri/target/holdout Cargo target directory. Take the actual test executable path from Cargo output.

```powershell
npm.cmd test
node scripts/test.mjs --exports "<path to the Rust test executable>"
```

Compare each suite with the [P036 results](SAMPLE_RESULTS.md#p036-document-recovery-and-85-screen-regression). The export check also verifies each initial checkbox and compares the ordered mask arrays with `scripts/p036-masks.json`. Keep this baseline and the original reports and frozen keys intact. Deliberate detector changes in a later milestone will need separate review.

| P036 baseline | Expected |
|---|---:|
| Synthetic screenshots across nine suites | 85 |
| Correct default coverage | 672/717 |
| Correct coverage with suggestions | 717/717 |
| Clear controls | 245/245 |
| Unmatched masks | 0 |
| Unchecked suggestions across 20 screens | 45 |
| Default masked pixels | 2,065,674 |
| Standard Rust and Python tests | 30 and 17 |

The editor test checks preview, Save and Copy in memory. Report native clipboard testing separately. These are known synthetic cases. They do not establish accuracy on unfamiliar inputs.

## P038 proposal | Copy redacted text

The user mentioned text copying. Confirm the intended workflow before implementing P038. The working assumption is pasting editable plain text, reviewing sensitive spans, previewing the result and explicitly copying the redacted text. Extracting text from screenshots is a different workflow.

- Preserve untouched text, punctuation, spacing, newlines, emoji and Ukrainian characters. Test UTF-8 versus JavaScript UTF-16 offsets. Invalidate prior matches when input changes.
- Reuse matching logic for names, emails, phones, payment cards, IBANs, tax IDs, passports and personal ID cards. Preserve operational IDs. Let the user review each occurrence and add manual redactions.
- Copy only the reviewed output on explicit action. Test with an intercepted clipboard and fabricated text. Keep both languages available. Defer reversible pseudonymization and persistent mappings to a separate decision.


# PrivacyBro · English working draft

## Problem and design

Sharing a screenshot of a club message can expose contact information twice, in the message and in the signature. Someone editing by hand may cover one occurrence and miss the other. PrivacyBro scans the image on the computer and leaves the final decision with the person sharing it.

The initial plan from the project brief was an image editor with a review step. This diagram records the first implemented design retrospectively.

```text
Open / paste ──► in-memory canvas ──► bilingual OCR ──► Rust rules
                         │                                  │
                         └─────► manual boxes + checklist ◄─┘
                                           │
                               opaque preview and PNG
```

The Windows app uses Rust, Tauri 2 and WebView2, a TypeScript Canvas editor and a local Python 3.12 worker. Tesseract reads words and their positions. Rules use the words to locate contact information. A user can adjust each box before writing the selected pixels into a new image. See README.md for technical choices and DEVELOPMENT_LOG.md for iterations. Add actual team roles, hardware details and human testing before submission.

## Short live demonstration

1. Open the built-in club example. Point out that the contact address appears twice. Explain why a signature is easy to overlook.
2. Turn off one email, select Preview, and show that just one occurrence becomes visible. Turn it back on.
3. Return to Review. Draw a box around the club name and resize it. Explain why unrecognized content needs manual review.
4. Switch to Ukrainian. Preview the complete image and export a new PNG. Explain that the program writes solid pixel values over each selected region. The original file remains separate.
5. Point out the unchecked spelling variation in the sample. Show the difference before and after selecting it. Tiny text can still cause recognition errors, so the person sharing the image should inspect every section.

### Explaining P037

An address can appear twice. The rule gives each occurrence its own start and end in the string. With a screenshot, we use those positions to find the words to cover. If the address wraps onto a second line, one checkbox can control two rectangles. Keeping the string positions separate from the rectangles lets us reuse the rule later for editable text. The current app copies images.

Credit OpenAI Codex GPT-6 for the P037 Rust and TypeScript refactor, automated checks and documentation. The [test record](SAMPLE_RESULTS.md) uses fictional screenshots already known to the project. Independent review is still needed.

### Demonstrating P038

Open **Text**, use the fictional sample and run **Find sensitive data**. Click the second email in the list to locate it. Uncheck that one occurrence, preview and explain why it remains readable. Return to Review, select it again and manually hide another phrase. Verify that the order number stays visible. Use **Copy redacted text** only after reviewing the result.

The plain text editor works directly with the characters the user supplied. Rust returns the start and end of each match in the units Windows WebView2 uses for text selection. This matters when an emoji precedes a Ukrainian name. The program builds the result once from the reviewed ranges. Editing the draft invalidates those ranges because their positions may have shifted.

Credit OpenAI Codex GPT-6 and its delegated Rust agent for P038 detection, editor implementation, automated testing and documentation. The plain text name rules can mistake a heading for a name. Human checking remains essential.

## Credit to include in the presentation

“OpenAI Codex using GPT-6 helped implement the application, create the interface and synthetic examples, run automated tests and draft the documentation. The project prompt register identifies the task request as P001 and the detailed implementation brief as P002. Tesseract 5.5.4 uses the English and Ukrainian tessdata_fast models locally. AI_USAGE.md and REFERENCES.md describe the assistance and model sources.”

Add the student's own verified contributions and limitations in their own words after review. This is a draft. It has not been submitted.

For the revised presentation, credit Codex GPT-6 for answering the name-detection question (P003) and developing spreadsheet masks from the reported photo and screenshot misses (P004 and P005). Use a fabricated spreadsheet to illustrate the feature.

Credit P006 to Codex GPT-6 for the two-line email and mask coverage changes. Demonstrate with a fabricated address split after the @ sign.

### Updated demonstration and disclosure

Show the built-in example in English and Ukrainian. Toggle the name and explain how word positions connect model predictions to image pixels. Cover the final digits of a fabricated phone and review the whole image. Explain that Ukrainian was outside the name model’s fine-tuning languages and requires independent checks.

Credit OpenAI Codex GPT-6 for P007–P010, covering launch advice, the interrupted and resumed bilingual name request and the phone and IP improvements. Credit the Davlan multilingual DistilBERT NER model, Xenova quantized ONNX export, ONNX Runtime and Hugging Face Tokenizers alongside Tesseract. See AI_USAGE.md and REFERENCES.md.

P011 credits OpenAI Codex GPT-6 for authoring synthetic screenshot layouts and expected contact annotations. These examples are test inputs, not measured results.

Credit Codex GPT-6 for P012 detector fixes and the automated regression comparison. Label the seven screenshots as development samples used for tuning, not independent evaluation.

P014 iteration. A user caught menu labels being marked as people. Codex GPT-6 helped filter UI terms, separate windows and retry small text. The seven tuned examples retained full target coverage. Dense overlapping windows and unusual names still need human review.

P015. The student requested financial identifiers. Codex GPT-6 implemented and tested local card and IBAN checks. Demonstrate using fabricated data. Explain why an OCR digit error can cause a failed checksum and why strongly formatted matches still start selected.

P016. The student simplified the review design. Codex GPT-6 implemented the low-confidence indicator and tested its visibility in both languages.

P017. A user showed a mask extending from a contact name into the next row. Codex GPT-6 added and tested a targeted second read for stacked contacts. Small annotated images can still lose text.

P018. The student requested fresh bilingual layouts. GPT-6 created and scored eight synthetic screens before further tuning. Correct-category coverage was 66/69. Two control alerts show why human review matters. See PrivacyBro-Holdout/RESULTS.md. These fixtures are now known and should be reported as regression tests after any tuning.

P019. The student found classification errors in dense Ukrainian layouts. Codex GPT-6 helped use field headings, street markers and line geometry for more precise suggestions. Address redaction remains manual.

P020. The student selected context-aware classification. Codex GPT-6 implemented and tested rules for nearby English and Ukrainian labels and field positions. Demonstrate the same fictional digits under different labels. The eight previously unseen layouts were used for tuning in this iteration and need a separate fresh evaluation.

P021. Fresh test after context classification. Ten synthetic layouts, 53/59 correctly categorized and covered, 56/59 covered regardless of category. Fourteen of 26 marked controls were hidden. This deliberately difficult set does not estimate performance on the population. Preserve as a baseline before tuning.

P022. The student chose spatial and table understanding. Codex GPT-6 added rules for alignment across OCR blocks, order columns, split card numbers and field labels. All three synthetic sets have informed the implementation and should now be presented as regression checks.

## P042 · Checking uncertain names and numeric references

A useful demonstration is to paste [the warranty case](PrivacyBro-Text-P041/085.txt) into Text and compare the serial number with the phone number. Both contain ten digits. The label beside each number helps the program decide which one needs protection. Then show [the ferry request](PrivacyBro-Text-P041/001.txt). The optional passenger name now starts selected because the local model confirmed the same boundaries as the rules. Review can still change every selection.

The student selected the approach after comparing local AI with rules. Credit OpenAI Codex GPT-6 for the implementation, synthetic fixtures, testing and documentation, and the Davlan multilingual DistilBERT model and Xenova quantized ONNX export for local name confirmation. See REFERENCES.md and AI_USAGE.md. The same examples informed development. On these 180 documents precision improved from 91.9% to 98.4% and recall from 79.2% to 89.9%. In 35 documents some sensitive content remained visible by default. These measurements do not establish performance on new users’ documents.

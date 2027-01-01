# Human contributions and review

The user provided a written brief with the problem, milestone order, language requirements, previous prototype settings and privacy and competition constraints. The brief is the source of the historical configuration. No prior code or benchmark evidence was supplied. Authorship of the historical work has not been independently verified.

No student implementation, manual test, language review, supervisor review or sign-off has been reported for this checkout. Automated checks and AI-operated tests are recorded separately. No student or supervisor names were supplied.

## Record future work here

For each actual human contribution, add the date, contributor, decision or code change, files, synthetic example, expected and observed behavior, failures and follow-up. Include the student's own explanation of the coordinate mapping and opaque overwrite. Test Ukrainian OCR and wording with a fluent reviewer. Review all third-party notices, the competition rules, project license and AI citations before release.

The user reported detection failures and supplied two examples for local troubleshooting. No human confirmation of the revision has been recorded.

The user supplied paired examples and flagged over-coverage and broken-line addresses. No user review of the P006 revision is recorded.

The user reported false IP alerts and incomplete phone masking and prioritized bilingual name detection. No student verification of the revised detector has been reported.

The user requested English and Ukrainian screenshots for independent testing. No human results for P011 have been reported.

P012 was requested by the user. The comparison was automated. No manual student review was reported.

P014. The user reported interface labels mistaken for people and provided visual examples. No student review of the revised build has been reported.

P015. The student requested bank card and IBAN support and supplied a prior example. No student review of this change has been reported.

P016. The student proposed limiting confidence labels to low-confidence suggestions. Review of the new version is pending.

P017. The user provided a close-up showing a selection error. No subsequent human verification reported.

P018. The user requested fresh bilingual testing. The result has not yet received student review.

P019. The student identified a street-name false positive, tax IDs reported as phones, split IBAN misses and excess coverage. They supplied examples. No review of the revised build has been reported.

P020. The student chose context-aware classification as the next milestone. No manual student review of the new build has been reported.

P021. The student requested an unseen English and Ukrainian test of the contextual classifier. Review of this set is pending.

P022. The student requested spatial and table improvements and a full retest. No manual confirmation of this update has been reported.

P023. The user requested fresh English and Ukrainian layouts and an independent scan. Codex designed and scored them. No human verification of this set recorded yet.

P024. The user prioritized numeric classification and excessive masking and requested a full rerun. Codex implemented and tested the revisions. Human review of this revision is pending.

P025. The user requested more complex, new bilingual cases and an evaluation. Codex authored and scored them. Human review is pending.

P026. The user prioritized layout interpretation, wrapped IBANs and smaller masks and requested a complete rerun. Codex implemented and verified the changes. Human review pending.

P027. The user requested a review and continuation from P026. Codex chose the pixel verification task, wrote the test and ran it. No independent human review reported.

P028. The user asked to continue development. Codex chose the name-repeat scope, thresholds and examples, implemented the rule and ran the checks. No student review reported.

P029. The user requested approximate email and phone repeats and a rerun of all 45 screenshots. Codex chose the matching safeguards, implemented the changes and ran the automated checks. No independent human review reported.

P030. The user specified ten new mixed English and Ukrainian cases with OCR mistakes, similar contacts and misleading identifiers. Codex designed the content, labelled the examples and evaluated the unchanged scanner. Human inspection of the key and findings is pending.

P031. The user specified passports, ID cards, tax numbers and IBANs as sensitive and chose to leave order and device identifiers visible. Codex implemented, illustrated and tested that distinction. No independent human review of the masks reported.

P032. The user requested repairs to the mixed challenge and a full 65-screen regression run. Codex diagnosed the failure cases, implemented the changes, ran the checks and inspected the offline viewer. No independent human sign-off has been reported.

P033. The user specified ten new, harder screenshots with every supported category and an unchanged detector. Codex created, labelled and scored the examples. Independent review is pending.

The user requested P034 repairs and a regression run, then asked to pause. Human review is pending.

P034. The user requested resuming repairs and checking all 75 screenshots. The distinction between personal IDs and operational IDs came from the user. Codex implemented and tested the changes. Independent human review remains pending.

P035. The user requested a harder untouched first pass with all categories and unfamiliar layouts. Codex designed and scored the synthetic examples. Human validation remains pending.

P036. The user requested fixes for the final ten layouts and a full 85-image regression run. Codex implemented and tested the changes. Independent human validation remains pending.

P037 planning. The user requested a new-chat milestone and easier maintenance through refactoring. Codex proposed the sequence. The exact text copying workflow remains open.

P037 implementation. The user requested a maintainability refactor, preservation of screenshot behavior, a full 85-screen rerun and preparation for text copying and redaction. Codex and its delegated editor agent implemented and tested the changes and wrote the technical records. No student code review, manual clipboard test, independent scoring or presenter rehearsal was observed. The intended text workflow is still open.

P038. The user resolved the workflow decision by specifying editable plain text and the paste, review, adjust, preview and copy steps. Codex and its Rust agent supplied implementation, automated tests and documentation. There is no record of a person validating the text detector, checking the Windows clipboard or rehearsing the updated demo.

P038 user review, December 28, 2026. The user tried the text workflow and reported one low-confidence name suggestion in the fictional address “24 Example Street, Apartment 7” from the mixed-language chat. The exact highlighted span was not confirmed. Keep this example for future address testing. No detector change or independent rerun.

P039. The user requested a pre-fix benchmark and had previously reported the address example revisited in file 22. No human scoring of the new cases was observed.

P039 fixes. The user chose name detection and requested before and after results on both sets. Their earlier report informed the address case. Codex implemented and tested the changes. No independent review of the revised results was reported.

P040. The user requested a harder set and results before fixes. No independent review of the new labels was reported.

P040 fixes. The user chose to address the observed P040 failures and requested the full 60-text and 85-screenshot comparison. Codex implemented the changes and performed the automated checks. No independent human assessment of the new results was reported.

P041. The user requested a larger evaluation on unseen text. Codex chose the document count, cases and labels and ran the checks. There has been no independent human scoring of these new examples.

P041 method review. The user raised the question of whether the detection approach explains the false positives and clarified that the request was for discussion. No new human annotation was provided.

P042. The user chose to benchmark the existing AI against rules and hybrid detection across all 180 documents before changing the application. Codex chose the experimental settings, implemented the comparison and ran the checks. No human evaluation of the resulting predictions has been recorded.

P042 implementation. The user selected AI confirmation and numerical context scoring and requested the 180-text and 85-screenshot regression check. Codex chose the numeric scoring weights and the inference budget, integrated the changes and ran the automated checks. The student has not reported a manual review of this version.

P043. The user requested a fresh 120-document evaluation before fixes. No human review of the new labels or results has been reported.

P043 fixes. The user requested a general approach to numerical classification and regression checks on all 300 texts. Codex selected the parsing strategy and ran the tests. No new human scoring was reported.


## 2026-12-28 · Repository backup through P043

The project owner selected the GitHub repository and requested a backup before continuing P044. A restore on a second computer has not been confirmed.

## P044 · Unfamiliar names and numerical contexts · 2026-12-29

The project owner requested new cases emphasizing unfamiliar names and difficult numerical contexts and asked for results before changes to the app. No independent human review of the P044 labels or scores has been reported.

## P044 · Numerical context and name boundaries

The project owner proposed leaving suspected false positives unchecked until the reviewer explicitly chooses them. The implementation uses the existing low-confidence checkbox behavior. Independent human validation of the new selection thresholds is still pending.

## P045 · Screenshot confidence

The project owner proposed bringing the plain text confidence policy to screenshot detection. The current review controls were retained. No human assessment of the eight new synthetic screenshots has been reported.

## P046 · Screenshot baseline

The owner requested unfamiliar layouts, difficult names and numeric contexts and a baseline before fixes. No human review of the new labels has been reported.

## P046 · Screenshot improvements

The project owner chose the three changes after the initial benchmark. They asked for better association between labels and numbers, complete international names, and padding based on character size and visible ink. The revised annotations, examples and results have automated checks. No independent human assessment of the changes has been reported.

## P047 · Unseen screenshot baseline

The project owner requested fresh layouts, international names and numerical ambiguity before any fixes. No human validation of these labels has been reported.

## P048 · Detection review

The project owner asked for general numerical classification, international name detection, better suggestions and a comparison across the existing corpora. No independent human review of the new rules, labels or output is recorded. Implementation and automated verification were performed by Codex.

## P049 · Text suggestion review

The project owner selected false text suggestions as the priority, requested a general approach and required coverage preservation across 420 texts. Codex implemented and tested the change. No independent human review was reported.

## P050 · Fresh text challenge

The owner requested fresh texts and a test. Codex chose the size, language mix and cases, annotated them and ran the benchmark. No independent human assessment of the examples or labels was reported.

## P051 · International names and text suggestions

The user chose international names, fewer false suggestions and preservation of coverage as the priorities and requested a comparison on all 540 texts. Codex implemented and ran the checks. No independent human review of the revised scanner or the synthetic labels has been recorded.

## P052 · Performance baseline

The user prioritized fast, unobtrusive desktop protection and requested timing across the full text and screenshot suites. Codex implemented and ran the measurements. No human evaluation of perceived latency or review of the results has been recorded.

## P053 · Scanner optimization

The user requested faster scanning with no loss of coverage, plus a before and after comparison on 540 texts and 153 screenshots. Codex implemented and evaluated the changes. No independent human review or timing study has been reported.

## P053.1 · Scanner lifecycle modes

The user requested Performance, Balanced and Memory Saver and selected Balanced as the default. Codex chose a shared idle deadline for both workers, on-demand loading after expiry and a locally stored preference. No human usability assessment is recorded.

## P053.2 · Shared local model

The user requested lower memory across all three modes with unchanged speed and coverage, and specified both complete test sets. Codex chose the shared process design and the alternating timing check. No human review of this implementation or of the resulting masks has been recorded.

## P053.3 · Screenshot latency

The user prioritized reducing screenshot latency. Codex selected the scheduling changes and verification method. No human timing or visual review of this revision is recorded.

## P053.4 · Screenshot speed

The user requested a GitHub checkpoint first, set the sub-second median target and required unchanged coverage on 153 screenshots. Codex selected the input method and scheduling changes. No human inspection of this revision or timing review was recorded.

## P054 · Windows region capture

The user proposed a two-press workflow with ordinary paste and requested a Windows tray, global shortcuts, region capture, floating preview and three workflows with Quick Review as default. Codex chose the conflict fallback, cancellation behavior and handling of optional suggestions. No human review of the live desktop interaction has been recorded.

## P054.1 · Windows startup

The user requested startup without a terminal. No human verification is recorded.

## P054.2 · Clean region selection

The user identified the size marker and green lines in the output and asked for smoother capture with the existing shortcut. Codex selected the frozen-frame design and temporary memory tradeoff. No human review of the updated build has been recorded.

## P054.3 · False positives in performance tables

The user supplied a marked screenshot and identified ordinary interface text and numbers as false positives. Codex diagnosed the issue, chose the layout checks and verified the development build with automated tests. Human review of this build is pending.

## P054.4 · Empty table cells in screenshots

The user supplied the marked screenshot, confirmed the false detections and requested a restart. Codex investigated the duplicate highlights, chose the matching conditions and ran verification. No human assessment of the new build is recorded.

## P055 · Everyday screens without private data

The user requested new screenshots of everyday apps and websites without private data to measure false detections. Codex chose the sample size, languages, interface categories, examples and scoring method. No human validation of the generated corpus or annotations is recorded.

## P056 · Distinguishing interface labels from people

The user proposed using the role of a headline or interface label to distinguish it from a person's name, and requested retaining prior coverage. Codex chose the geometric and contextual checks and ran the automated verification. No human assessment of the new detections is recorded.

## P057 · Browser controls and social context

The user shared five field-test examples and asked for contextual fixes with a focused check. Codex chose the safeguards for handles, link identifiers and publication credits. No human review of the P057 build is recorded.

## P057 fresh benchmark of 100 screenshots (2026-12-31)

The project owner requested 100 new realistic app and website screenshots without private information to evaluate P057. Codex created the fixtures, executed the benchmark and checked the report. No human review of this new batch has been recorded.

## P058 | Context for everyday screenshots (2026-12-31)

The project owner chose the P058 objective, requested a direct comparison and raised the risk of endless tuning. Codex implemented the rules, automated tests, scanner comparisons and local report. No human review of the revised build or of the results is recorded here.

## P059 | New UI layouts and independent checks (2026-12-31)

The project owner questioned whether coverage alone captured improvements and requested a fresh screenshot batch with broader reporting. Codex chose the sample split, authored the synthetic layouts and tests, implemented the changes, and ran the checks. No manual review by the project owner is claimed.

## P060 | Offline contextual features and training data (2026-12-31)

The owner chose to build local contextual features and training data, prioritized speed and coverage, and asked about CPU and token costs. Codex designed the split, implemented the extractors and checks, and generated the dataset. No human label review, classifier training or user testing of P060 has been recorded.

## P061 | 2026-12-31 | Local name classifiers

The project owner requested a three-model local comparison, prioritized preserving coverage and asked for a plain-language explanation. Codex implemented and tested the experiment. No human verification of labels, deployment approval or human performance measurements are recorded for P061.

## P062 | 2026-12-31 | Frozen ensemble evaluation

The project owner specified the new batch size and required a comparison of false alarms, coverage, speed and RAM. Codex created and tested the fixtures. No new human label review or field testing recorded.

## P063 | 2027-01-01 | Personal protection

The project owner proposed voluntary local enrollment of personal names and selected other details, keeping broad structured checks and making general name detection opt-in. Codex implemented the feature and ran automated checks. A human usability review, real personal enrollment and independent evaluation have not been recorded.

## P063 | 2027-01-01 | Local profile behavior check

The project owner supplied the settings and requested ten screenshot and fifty text checks. Codex generated and scored the examples. No independent human review was recorded.

## P064 | 2027-01-01 | Personal matching variants

The owner selected the personal protection features and requested a comparison on the previous profile cases. Codex designed the matching rules and executed the checks. No independent human evaluation or change to the saved profile is recorded.

## P064 | 2027-01-01 | Profile save correction

The owner reported missing settings after an explicit save. Codex reproduced one way a stale instance could undo a successful save and verified the fix. No edit history exists to establish the precise sequence of the original event. No subsequent human validation is recorded.

## P064 | 2027-01-01 | Windows editor recovery

The owner reported a white editor alongside a working review preview and supplied a screenshot. That observation led to separate checks of the two windows. Codex implemented and tested the recovery. Human verification of the repaired build is still pending.

## P064 | 2027-01-01 | GitHub checkpoint

The owner requested a GitHub checkpoint and advice on the next milestone. No new user acceptance test or approval of a future milestone is recorded here.

## P064.1 | 2027-01-01 | Context for saved values

The owner identified issues in review screenshots and supplied clean originals plus another example for comparison. The owner requested general matching improvements without lost coverage. The comparison regions and interpretation were prepared by Codex. Independent human review of these results is pending.

# P050 · Fresh text challenge

Open [the offline viewer](REVIEW.html) or [the detailed results](RESULTS.md). The 120 numbered files contain only fabricated examples. The unchanged P049 detector processed them after the UTF-16 labels were frozen. The author knew earlier failure patterns. These labels have no independent human review.

The set contains 48 English, 48 Ukrainian and 24 mixed-language texts. Cases 001–040 cover international names, 041–080 contacts and documents, 081–100 payments and 101–120 harmless controls. A repeated value can have a different role in each occurrence. The 161 sensitive targets span eight categories. Another 158 labels mark content to keep visible.

By default 137 targets matched exactly and 139 were fully hidden. Enabling all suggestions gave 146 exact matches and 149 fully hidden. Of 64 optional suggestions, 48 fell entirely outside sensitive targets, including 39 names, eight phones and one card. Even with every suggestion enabled, nine names remained partly visible, two names and a phone were missed completely, and one identity number was hidden as a phone. Review 005, 019, 049 and 062 in particular.

Frozen.json contains file digests. targets.json contains the annotations. predictions.json contains positions, categories and confidence tiers. Ranges start at zero and exclude the end. Turn on all suggestions only to inspect the tradeoff.

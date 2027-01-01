"""General text features for the offline benchmark. No clipboard or OCR access."""
from bisect import bisect_left
from collections import Counter
from dataclasses import dataclass
import re

WORD = re.compile(r"[^\W\d_]+(?:[-'’ʼ][^\W\d_]+)*", re.UNICODE)
TOKEN = re.compile(r"\S+")
LABEL = re.compile(
    r"\b(?:name|surname|given name|contact|sender|author|recipient|patient|user|employee|"
    r"customer|ім['’ʼ]я|прізвище|піб|автор|користувач|одержувач|контакт|клієнт)\s*[:=]?\s*$", re.I)
GREETING = re.compile(r"\b(?:hi|hello|dear|mr|mrs|ms|dr|привіт|вітаю|пан|пані)[,.!]?\s*$", re.I)
PHONE = re.compile(r"(?<!\d)\+?\d(?:[ \-().]*\d){8,14}(?!\d)")
LINK = re.compile(r"(?:https?://|www\.)", re.I)
EMAIL = re.compile(r"[\w.+-]+@[\w.-]+\.\w+")
BREAK = re.compile(r"[\n\r\u2028\u2029]")


def offsets(text):
    """Code-point boundary to UTF-16 offset, including surrogate pairs."""
    result = [0]
    for char in text:
        result.append(result[-1] + (2 if ord(char) > 65535 else 1))
    return result


@dataclass
class Document:
    text: str

    def __post_init__(self):
        self.units = offsets(self.text)
        self.tokens = list(WORD.finditer(self.text))
        self.freq = Counter(m[0].casefold() for m in self.tokens)
        self.lower = Counter(m[0].casefold() for m in self.tokens if m[0].islower())

    def features(self, start, end):
        a, b = bisect_left(self.units, start), bisect_left(self.units, end)
        if not 0 <= a < b < len(self.units) or self.units[a] != start or self.units[b] != end:
            raise ValueError("Invalid UTF-16 interval")
        value = self.text[a:b]
        words = WORD.findall(value)
        # Bounded context with explicit line boundaries, excluding the candidate.
        left, right = self.text[max(0,a-120):a], self.text[b:b+120]
        pre, post = BREAK.split(left)[-1], BREAK.split(right)[0]
        near = left + "\n" + right
        peers = TOKEN.findall(pre + " " + post)
        return {
            "words":len(words),
            "letters":sum(c.isalpha() for c in value),
            "capitals":sum(c.isupper() for c in value),
            "upper_tokens":sum(w.isupper() for w in words),
            "joined":sum(any(c in "-'’ʼ" for c in w) for w in words),
            "initials":sum(len(w)==1 for w in words),
            "repeated":sum(max(0,self.freq[w.casefold()]-1) for w in words),
            "lowercase_repeats":sum(self.lower[w.casefold()]-int(w.islower()) for w in words),
            "line_start":int(not pre.strip()),
            "line_end":int(not post.strip()),
            "same_row":len(peers),
            "short_peers":sum(len(p)<=2 for p in peers),
            "numeric_peers":sum(any(c.isdigit() for c in p) for p in peers),
            "nearby_numbers":len(re.findall(r"\d+",near)),
            "nearby_label":int(bool(LABEL.search(pre) or LABEL.search(left))),
            "greeting":int(bool(GREETING.search(pre))),
            "nearby_email":len(EMAIL.findall(near)),
            "nearby_phone":len(PHONE.findall(near)),
            "nearby_link":len(LINK.findall(near)),
            "nearby_handle":len(re.findall(r"(?<!\w)@\w+",near)),
            "nearby_amount":sum(c in "$£€₴¥" for c in near),
            "nearby_time":len(re.findall(r"\b\d{1,2}:\d{2}\b",near)),
            "nearby_percent":near.count("%"),
            "preceding_colon":int(pre.rstrip().endswith(":")),
            "followed_by_colon":int(post.lstrip().startswith(":")),
            "row_separators":sum(c in "|\t•" for c in pre+post),
            "in_quotes":int(pre.rstrip().endswith(('"',"«","“")) and
                            post.lstrip().startswith(('"',"»","”"))),
        }

    def candidates(self, hits):
        """Actual name suggestions plus generic title-case runs before filtering."""
        actual={(h["start"],h["end"]) for h in hits if h["kind"]=="name"}
        spans=set(actual)
        for i, word in enumerate(self.tokens):
            if not word[0][0].isupper() or len(word[0])<2:
                continue
            a, b=word.span()
            if (a and self.text[a-1] in "@_/") or self.text[b:b+1] in ("@", "_", "/"):
                continue
            for nxt in self.tokens[i+1:i+4]:
                if not nxt[0][0].isupper() or not re.fullmatch(" {1,3}",self.text[b:nxt.start()]):
                    break
                b=nxt.end()
            span=self.units[a],self.units[b]
            if not any(start<span[1] and end>span[0] for start,end in actual):
                spans.add(span)
        for a,b in sorted(spans):
            yield (a,b), (a,b) in actual, self.features(a,b)

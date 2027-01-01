"""A private stdin/stdout pipe. Only the parent process receives OCR text."""
import os
os.environ["OMP_THREAD_LIMIT"] = "2"

import json
import re
import struct
import sys
from pathlib import Path
from time import perf_counter

import cv2
import numpy as np
from concurrent.futures import ThreadPoolExecutor
import tesserocr as tess

# Isolated Python (-I) excludes the script directory from imports.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from people import People

cv2.setNumThreads(1)
DATA = str(Path(__file__).resolve().parent / "tessdata")


def channel_range(rgb):
    """Equivalent to the RGB peak-to-peak range, with one shared minimum."""
    r, g, b = cv2.split(rgb)
    low = cv2.min(cv2.min(r, g), b)
    high = cv2.max(cv2.max(r, g), b)
    return cv2.subtract(high, low), low


def saturated(rgb):
    sample = rgb[::3, ::3]
    mask = (channel_range(sample)[0] > 39).astype(np.uint8)
    stats = cv2.connectedComponentsWithStats(mask)[2][1:]
    w, h, area = stats[:, 2:].T
    return np.any((w >= 50) & (w < .94 * mask.shape[1]) &
                  (h >= 13) & (area > .62 * w * h))


def preprocess(rgb):
    gray = cv2.cvtColor(rgb, cv2.COLOR_RGB2GRAY)
    scale = 1
    if saturated(rgb):
        background = cv2.blur(rgb, (17, 17))
        local = cv2.blur(gray, (17, 17))
        light = (local < 142) | ((local < 185) & (channel_range(background)[0] > 80))
        delta = np.where(light, cv2.subtract(gray, local), cv2.subtract(local, gray))
        gray = 255 - cv2.add(delta, delta)
        scale = 1.5
    else:
        if np.median(gray[::12, ::12]) < 125:
            gray = 255 - gray
        binary = cv2.threshold(gray, 0, 255, cv2.THRESH_BINARY_INV | cv2.THRESH_OTSU)[1]
        stats = cv2.connectedComponentsWithStats(binary)[2][1:]
        w, h, area = stats[:, 2:].T
        letters = h[(h >= 5) & (h <= 28) & (w >= 2) & (w <= 22) &
                    (area >= 9) & (w <= 1.5 * h)]
        if len(letters) >= 20 and np.median(letters) <= 9:
            scale = 1.65
    if scale == 1:
        return gray, gray
    return gray, cv2.resize(gray, None, fx=scale, fy=scale, interpolation=cv2.INTER_CUBIC)


def read_lines(reader, image, original_shape, offset=(0, 0)):
    """TSV columns 1..4 identify a line. Round box edges outwards."""
    h, w = original_shape
    ih, iw = image.shape
    lines = {}
    # PIL's BMP handoff supplied 96 DPI. Without it, Tesseract can
    # change line segmentation. Pack strided grayscale crops row by row.
    pixels = image.tobytes()
    reader.SetImageBytes(pixels, iw, ih, 1, iw)
    reader.SetSourceResolution(96)
    try:
        for row in reader.GetTSVText(0).splitlines():
            cols = row.split("\t", 11)
            if len(cols) != 12 or cols[0] != "5" or not cols[11].strip():
                continue
            x, y, width, height = map(int, cols[6:10])
            word = dict(text=cols[11].strip(), conf=float(cols[10]),
                        x=offset[0] + x*w//iw, y=offset[1] + y*h//ih,
                        right=offset[0] + ((x+width)*w+iw-1)//iw,
                        bottom=offset[1] + ((y+height)*h+ih-1)//ih)
            lines.setdefault(tuple(cols[1:5]), []).append(word)
        split_fields(reader, lines, image.shape, original_shape, offset)
    finally:
        reader.Clear()
        reader.ClearAdaptiveClassifier()
    return list(lines.values())


def split_fields(reader, lines, shape, original_shape, offset):
    """Use OCR glyph positions for labels and values fused into one TSV word."""
    candidates = [(key, i, word) for key, words in lines.items()
                  for i, word in enumerate(words)
                  if re.search(r'[:=,;]', word["text"]) and
                  ("@" in word["text"] or sum(c.isdigit() for c in word["text"]) >= 9)]
    if not candidates:
        return
    ih, iw = shape
    h, w = original_shape
    symbols = []
    for row in reader.GetBoxText(0).splitlines():
        fields = row.rsplit(" ", 5)
        if len(fields) != 6:
            continue
        char, left, low, right, high, _ = fields
        symbols.append((char, offset[0]+int(left)*w//iw, offset[1]+(ih-int(high))*h//ih,
                        offset[0]+(int(right)*w+iw-1)//iw, offset[1]+((ih-int(low))*h+ih-1)//ih))
    for key, i, word in reversed(candidates):
        glyphs = [s for s in symbols if word["x"] <= (s[1]+s[3])/2 < word["right"]
                  and word["y"] <= (s[2]+s[4])/2 < word["bottom"]]
        # A loose TSV rectangle can include neighbouring symbols. Use only
        # a unique, exact alignment so a repeated value cannot move a mask.
        sequence = "".join(s[0] for s in glyphs)
        start = sequence.find(word["text"])
        if start < 0 or start != sequence.rfind(word["text"]):
            continue
        glyphs = glyphs[start:start+len(word["text"])]
        if "".join(s[0] for s in glyphs) != word["text"]:
            continue
        parts = []
        for match in re.finditer(r'[^:=,;]+|[:=,;]', word["text"]):
            group = glyphs[match.start():match.end()]
            parts.append(dict(word, text=match.group(), x=min(s[1] for s in group),
                              right=max(s[3] for s in group)))
        lines[key][i:i+1] = parts


def assignment(line):
    return re.match(r"^\s*[\w.-]+\s*[:=]", " ".join(w["text"] for w in line))


def quality(line):
    return sum(w["conf"] for w in line) / len(line)


def retry_assignments(lines, gray, reader):
    if sum(bool(assignment(line)) for line in lines) < 2:
        return
    for i, line in enumerate(lines):
        if not assignment(line) or min(w["conf"] for w in line) >= 80:
            continue
        x = max(0, min(w["x"] for w in line) - 6)
        y = max(0, min(w["y"] for w in line) - 4)
        crop = gray[y:max(w["bottom"] for w in line)+4, x:max(w["right"] for w in line)+6]
        for scale in (2, 1.5):
            enlarged = cv2.resize(crop, None, fx=scale, fy=scale, interpolation=cv2.INTER_CUBIC)
            retry = read_lines(reader, enlarged, crop.shape, (x, y))
            if retry and assignment(retry[0]) and quality(retry[0]) > quality(lines[i]):
                lines[i] = retry[0]
            if min(w["conf"] for w in lines[i]) >= 80:
                break


def screen(gray):
    """Return a straightened bright screen and the transform back to the photo."""
    h,w = gray.shape
    contours = cv2.findContours((gray > 170).astype(np.uint8), cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_NONE)[0]
    if not contours:
        return
    contour = max(contours, key=cv2.contourArea)
    if not .14*h*w < cv2.contourArea(contour) < .90*h*w:
        return
    corners = cv2.approxPolyDP(contour, .025*cv2.arcLength(contour, True), True)
    if len(corners) != 4 or not cv2.isContourConvex(corners):
        return
    points = contour[:,0].astype(float)
    quad = corners[:,0].astype(float)
    quad = np.roll(quad, -np.argmin(quad.sum(axis=1)), axis=0)
    # Fit straight sides away from rounded screen corners.
    edges = []
    for a,b in zip(quad,np.roll(quad,-1,axis=0)):
        d = b-a
        t = (points-a)@d/(d@d)
        subset = points[(t>.15)&(t<.85)&(np.linalg.norm(points-a-t[:,None]*d,axis=1)<.06*min(h,w))]
        if len(subset)<30:
            return
        vx,vy,x,y = cv2.fitLine(subset,cv2.DIST_L1,0,.01,.01).flatten()
        edges.append([-vy,vx,vy*x-vx*y])
    cross = np.cross(np.roll(edges,1,axis=0), edges)
    if np.min(abs(cross[:,2])) < .7:
        return
    src = cross[:,:2]/cross[:,2:]
    if np.max(abs(src-quad)) > .12*min(w,h):
        return
    width = int(np.linalg.norm(src[3]-src[0]))
    height = int(np.linalg.norm(src[1]-src[0]))
    if min(width,height)<180 or width*height>5000000:
        return
    dst = np.float32([[0,0],[0,height],[width,height],[width,0]])
    matrix = cv2.getPerspectiveTransform(src.astype(np.float32),dst)
    return cv2.warpPerspective(gray,matrix,(width,height),flags=cv2.INTER_CUBIC), np.linalg.inv(matrix)

def grid_lines(gray):
    """Locate long horizontal rules. Transpose the sheet to find vertical rules."""
    # Compare thin dark rules with the background on both sides.
    delta = cv2.morphologyEx(gray,cv2.MORPH_BLACKHAT,np.ones((5,1),np.uint8))
    score = ((delta>10)&(gray>145)).mean(axis=1)
    hits = np.flatnonzero(score>.39)
    return [int(group[np.argmax(score[group])]) for group in np.split(hits,np.where(np.diff(hits)>2)[0]+1) if len(group)]


def connected_grid(sheet, rows, cols):
    """At least two adjacent cells must share several horizontal rules."""
    # Rounded input fields often line up, but their borders stop at the gutter.
    supported = np.zeros(len(rows), dtype=np.int32)
    for left, right in zip(cols, cols[1:]):
        if right-left < 30:
            continue
        for i, y in enumerate(rows):
            if y < 3 or y+3 >= sheet.shape[0]:
                continue
            band = sheet[y-3:y+4, left+3:right-3].astype(np.int16)
            contrast = np.maximum(band[0], band[-1])-band[2:5].min(axis=0)
            if np.mean(contrast > 9) > .85:
                supported[i] += 1
    return np.count_nonzero(supported >= 2) >= 3


def table_layout(gray):
    """Look for labeled spreadsheet cells, including wrapped and damaged text."""
    warped = screen(gray)
    sheet, inverse = warped if warped else (gray, np.eye(3))
    rows = grid_lines(sheet)
    if not 6 <= len(rows) <= 300:
        return None
    cols = grid_lines(sheet.T)
    if not 3 <= len(cols) <= 60:
        return None
    # A sidebar with nested borders is not a sheet. Require multiple usable
    # column intervals spread across the image before trusting a heading.
    if cols[-1]-cols[0] < .45*sheet.shape[1] or np.count_nonzero(np.diff(cols) >= 32) < 2:
        return None
    if not warped and not connected_grid(sheet, rows, cols):
        return None
    return bool(warped), sheet, inverse, rows, cols


def table_regions(gray, reader, rgb=None, page_lines=(), layout=None):
    grid = layout.result() if layout is not None else table_layout(gray)
    if grid is None:
        return []
    warped, sheet, inverse, rows, cols = grid
    # Read only the probable header strips. Always restore the shared page reader.
    try:
        reader.SetPageSegMode(tess.PSM.SINGLE_BLOCK)
        for index, (top, bottom) in enumerate(zip(rows[:9], rows[1:])):
            if not 12 <= bottom-top <= 100:
                continue
            strip = sheet[top+2:bottom-1].copy()
            for x in cols:
                strip[:, max(0,x-3):x+4] = 255
            scale = min(3, 5000/strip.shape[1])
            enlarged = cv2.resize(strip, None, fx=scale, fy=scale, interpolation=cv2.INTER_CUBIC)
            header = read_lines(reader, enlarged, strip.shape)
            # The strip pass sometimes loses a whole cell. Supplement it
            # with text centred inside the same header in the page pass.
            if not warped:
                header.append([w for line in page_lines for w in line
                               if top*2 < w["y"]+w["bottom"] < bottom*2])
            labels = {}
            headings = {}
            for word in (w for line in header for w in line):
                label = word["text"].casefold().strip("().:").replace("-", "")
                latin = label.translate(str.maketrans("іванрокп", "ibahpokn"))
                mid = (word["x"] + word["right"]) / 2
                col = int(np.searchsorted(cols, mid))-1
                if 0 <= col < len(cols)-1:
                    headings.setdefault(col, []).append(label)
                    if latin in ("iban", "ibah", "lban", "1ban") or label == "рахунку":
                        labels[col] = "iban"
                    elif latin in ("ipn", "inn", "phoknn", "rnokpp") or label in ("іпн", "рнокпп"):
                        labels[col] = "tax"
                    elif label in ("email", "пошта", "пошти"):
                        labels[col] = "email"
                    elif label in ("виконавець", "name", "names", "піб", "ім'я", "ім’я", "прізвище"):
                        labels[col] = "name"
                    elif label in ("phone", "telephone", "телефон", "телефону"):
                        labels[col] = "phone"
            # Combine heading words within one ruled column. Never infer
            # an order column from an ambiguous standalone ID or number.
            for col, parts in headings.items():
                heading = " ".join(dict.fromkeys(parts))
                if heading in ("passport", "passport number", "паспорт", "номер паспорта"):
                    labels[col] = "passport"
                elif heading in ("identity card", "id card", "national id", "idкартка", "іdкартка",
                                 "іркартка", "і0картка", "ідкартка", "іокартка", "ioкартка"):
                    labels[col] = "identity"
                elif heading in ("tax id", "tax number", "податковий номер"):
                    labels[col] = "tax"
                if col not in labels and ("договір" in parts or heading in (
                        "device id", "device 1d", "order 1d", "код пристрою", "koa пристрою", "номер пристрою",
                        "договір №", "договір", "booking id", "order id", "order number", "ticket number", "tracking number",
                        "invoice number", "номер замовлення", "код замовлення",
                        "номер накладної", "номер заявки")):
                    labels[col] = "order"
            # A lone heading between form borders is weak evidence. Require
            # repeated cell rows before using it to override ordinary OCR.
            if len(labels) == 1:
                col = next(iter(labels))
                if len(rows[index+1:]) < 4 or cols[col+1]-cols[col] > sheet.shape[1]*.55:
                    continue
            if labels:
                return cells(sheet, inverse, rows[index+1:], cols, labels, gray.shape, None if warped else rgb)
    finally:
        reader.SetPageSegMode(tess.PSM.AUTO)
    return []


def cells(sheet, inverse, rows, cols, labels, shape, rgb=None):
    height, width = shape
    regions = []
    for top, bottom in zip(rows, rows[1:]):
        if bottom-top < 8:
            continue
        if bottom-top > 160 or (regions and bottom-top <= 12):
            break
        for col, kind in labels.items():
            left, right = cols[col:col+2]
            if right-left <= 8:
                continue
            interior = sheet[top+2:bottom-2, left+3:right-3]
            if rgb is not None and kind in ("iban", "tax", "order", "identity", "passport"):
                # A floating coloured note can cover a spreadsheet column.
                patch = rgb[top+2:bottom-2, left+3:right-3]
                if np.median(channel_range(patch)[0]) > 22:
                    continue
            ink = interior < 150
            if np.count_nonzero(ink) < 12:
                continue
            # Keep wrapped lines independently adjustable under one checkbox.
            ys = np.flatnonzero(ink.any(axis=1))
            groups = np.split(ys, np.where(np.diff(ys) > 2)[0]+1)
            if len(groups) != 2 or min(map(len, groups)) < 5:
                groups = [ys]
            boxes = []
            for group in groups:
                xs = np.flatnonzero(ink[group].any(axis=0))
                x1, x2 = left+3+xs[0], left+4+xs[-1]
                y1, y2 = top+2+group[0], top+3+group[-1]
                corners = np.float32([[[x1,y1],[x2,y1],[x2,y2],[x1,y2]]])
                points = cv2.perspectiveTransform(corners,inverse)[0]
                x,y,w,h = cv2.boundingRect(points)
                boxes.append(dict(column=kind, text="", conf=0, x=max(0,x-2), y=max(0,y-2),
                                  right=min(width,x+w+2), bottom=min(height,y+h+2)))
            regions.append(boxes)
    return regions


def note_regions(rgb, gray):
    # Highlighted notes are often skipped by full-page segmentation.
    if gray.size > 6_000_000:
        return
    spread, low = channel_range(rgb)
    mask = ((spread >= 24) & (low >= 110)).astype(np.uint8)
    mask = cv2.morphologyEx(mask, cv2.MORPH_CLOSE, np.ones((5,5),np.uint8))
    stats = cv2.connectedComponentsWithStats(mask)[2][1:]
    for x,y,w,h,area in sorted(stats, key=lambda s:-int(s[4]))[:12]:
        if w < 80 or h < 30 or int(w)*h > min(320_000,gray.size*.15) or area < w*h*.62:
            continue
        yield x, y, w, h


def note_lines(rgb, gray, reader, layout=None):
    regions = layout.result() if layout is not None else note_regions(rgb, gray)
    for x, y, w, h in regions:
        crop = gray[y:y+h,x:x+w]
        enlarged = cv2.resize(crop,None,fx=3,fy=3,interpolation=cv2.INTER_CUBIC)
        reader.SetPageSegMode(tess.PSM.SINGLE_BLOCK)
        try:
            yield from read_lines(reader, enlarged, crop.shape, (int(x),int(y)))
        finally:
            reader.SetPageSegMode(tess.PSM.SINGLE_LINE)


def trim_blank_edges(lines, gray):
    """On plain white panels OCR can extend a box through empty line spacing.
    Trim only blank outer scanlines. Keep the full range of actual ink."""
    for row in lines:
        for word in row:
            x, y, r, b = (word[k] for k in ("x", "y", "right", "bottom"))
            if not (14 <= b-y <= 48 and 12 <= r-x <= 450):
                continue
            patch = gray[y:b, x:r]
            if patch.size == 0 or np.median(patch) < 232:
                continue
            ink = np.flatnonzero(np.min(patch, axis=1) < 214)
            if len(ink) >= 6 and ink[-1]-ink[0]+1 < b-y-3:
                word["y"] = y + int(ink[0])
                word["bottom"] = y + int(ink[-1])+1


def retry_stacked(lines, gray, ink, page):
    """A narrow column can merge two baselines into one tall TSV word.
    Retry aligned rows, keeping only confirmed pairs and corrected name rows."""
    joined = cv2.dilate(ink, np.ones((1, 9), np.uint8))
    runs = [(int(x), int(y), int(w), int(h))
            for x, y, w, h, _ in cv2.connectedComponentsWithStats(joined)[2][1:]
            if 7 <= h <= 17 and 38 <= w <= 295]
    if len(runs) > 1200:
        return
    by_left = {}
    for run in runs:
        by_left.setdefault(run[0], []).append(run)
    # A short field label may be separated by just one blank column.
    for x, y, w, h in runs.copy():
        if w < 78:
            for edge in range(x+w, x+w+3):
                for right in by_left.get(edge, []):
                    if abs(y-right[1]) <= 2:
                        runs.append((x, y, edge-x+right[2], max(h, right[3])))
    cache = {}

    def read(run):
        if run not in cache:
            if len(cache) >= 24:
                return []
            x, y, w, h = run
            top = max(0, y-2)
            crop = gray[top:y+h+2, x:x+w]
            if np.median(crop) < 142:
                crop = 255 - crop
            enlarged = cv2.resize(crop, None, fx=3, fy=3, interpolation=cv2.INTER_CUBIC)
            rows = read_lines(page, enlarged, crop.shape, (x, top))
            cache[run] = rows[0] if len(rows) == 1 else []
        return cache[run]

    mode = page.GetPageSegMode()
    try:
        page.SetPageSegMode(tess.PSM.SINGLE_LINE)
        # A collapsed country prefix can leave the leading digits exposed.
        # Re-read the local baseline and widen only an identical token.
        for row in lines:
            for i, a in enumerate(row):
                if not re.fullmatch(r"\+\d{1,4}", a["text"]) or a["right"]-a["x"] >= 2*len(a["text"]):
                    continue
                phone = row[i:i+3]
                if len(phone) < 2 or phone[-1]["right"] - a["x"] > 200:
                    continue
                top = min(b["y"] for b in phone)
                height = max(b["bottom"] for b in phone)-top
                if not 6 <= height <= 20:
                    continue
                left = max(0, a["x"]-3*height)
                retry = read((left, top, phone[-1]["right"]+5-left, height))
                for b in retry:
                    if (a["text"] == b["text"] and b["x"] <= a["x"] < b["right"]
                            and b["right"] <= phone[1]["x"]+2):
                        a.update(b)
                        break
        for x, y, w, h in runs:
            if w < 78 or len(cache) >= 24:
                continue
            # The second row of a wrapped address is usually shorter.
            aligned = [r for left in range(x-4, x+5) for r in by_left.get(left, [])]
            tails = [r for r in aligned if -1 <= r[1]-y-h <= 8 and r[2] < w]
            if not tails:
                continue
            prefix = read((x, y, w, h))
            if not prefix or not re.fullmatch(r"[\w.+-]+@(?:[\w.-]*-)?", prefix[-1]["text"]):
                continue
            tail = read(min(tails, key=lambda r: r[1]))
            if len(tail) != 1 or not re.fullmatch(r"[\w-]+(?:\.[a-zA-Z]{2,})+[.,]?", tail[0]["text"]):
                continue
            lines.extend([prefix, tail])

            # Only replace a damaged heading when its new baseline reads as
            # two capitalized words and the original box reaches the email.
            above = [r for r in aligned if -1 <= y-r[1]-r[3] <= 9]
            if not above:
                continue
            heading = max(above, key=lambda r: r[1])
            left, top, width, height = heading
            def in_heading(a):
                return (left <= (a["x"]+a["right"])/2 <= left+width and
                        top-2 <= a["y"] < top+height and "@" not in a["text"] and
                        not any(c.isdigit() for c in a["text"]))
            if not any(in_heading(a) and a["bottom"] > y+2 for row in lines for a in row):
                continue
            name = read(heading)
            if len(name) < 2 or not all(a["text"].istitle() and a["text"].isalpha() for a in name[:2]):
                continue
            for row in lines:
                row[:] = [a for a in row if not (in_heading(a) and
                         name[0]["x"]-2 <= (a["x"]+a["right"])/2 <= name[1]["right"]+2)]
            lines.append(name[:2])
        lines[:] = [row for row in lines if row]
    finally:
        page.SetPageSegMode(mode)


def contact_ink(gray):
    local = cv2.blur(gray, (17, 17))
    mask = (np.where(local < 142, cv2.subtract(gray, local),
                     cv2.subtract(local, gray)) > 39).astype(np.uint8)
    components = cv2.connectedComponentsWithStats(mask)[2][1:]
    if len(components) > 40000:
        return
    ink = np.zeros_like(mask)
    for x, y, w, h, area in components:
        if 2 <= h <= 16 and w <= 28 and area >= 3:
            ink[y:y+h, x:x+w] = 1
    return ink


def contact_rows(reader, gray, box):
    x, y, w, h = box
    left, top = max(0, x-1), max(0, y-2)
    crop = gray[top:y+h+2, left:x+w+1]
    if np.median(crop) < 142:
        crop = 255 - crop
    enlarged = cv2.resize(crop, None, fx=3, fy=3, interpolation=cv2.INTER_CUBIC)
    return read_lines(reader, enlarged, crop.shape, (left, top))


def retry_contacts(lines, gray, reader, page=None, layout=None, batch=None):
    """Recover small contacts and repair merged headings in mixed layouts."""
    if len(lines) < 3:
        return
    # Group small glyphs horizontally, without joining the next baseline.
    if gray.size > 6_000_000:
        return
    ink = layout.result() if layout is not None else contact_ink(gray)
    if ink is None:
        return
    if page is not None:
        retry_stacked(lines, gray, ink, page)
    if len(lines) < 12 or not any("@" in w["text"] for row in lines for w in row):
        return
    runs = cv2.connectedComponentsWithStats(cv2.dilate(ink, np.ones((1, 6), np.uint8)))[2][1:]
    if len(runs) > 8000:
        return
    words = [word for row in lines for word in row]
    hints = [a for a in words if "@" in a["text"] or "+" in a["text"]]
    budget = 28
    # Read likely contact rows before window titles and buttons.
    def priority(run):
        x, y, w, h, _ = run
        hinted = any(y <= (a["y"]+a["bottom"])/2 <= y+h
                     and x <= (a["x"]+a["right"])/2 <= x+w for a in hints)
        return hinted, w / max(h, 1)

    candidates = [tuple(map(int, r)) for r in runs
                  if 7 <= r[3] <= 16 and 55 <= r[2] <= 330 and r[2] >= 4*r[3]]
    selected = []
    for x, y, w, h, _ in sorted(candidates, key=priority, reverse=True):
        if not budget:
            break
        nearby = [a for a in words if y <= (a["y"]+a["bottom"])/2 <= y+h
                  and x <= (a["x"]+a["right"])/2 <= x+w]
        if any(re.search(r"@\S+\.[a-zA-Z]{2,}|[+]\d{11,}", a["text"]) for a in nearby):
            continue
        if nearby and all(a["conf"] > 75 and "@" not in a["text"] and not any(c.isdigit() for c in a["text"]) for a in nearby):
            continue
        budget -= 1
        selected.append((x, y, w, h))

    if batch is not None and len(selected) >= 4:
        results = batch(gray, selected)
    else:
        results = (contact_rows(reader, gray, box) for box in selected)
    for (x, y, w, h), rows in zip(selected, results, strict=True):
        for row in rows:
            for word in row:
                token = word["text"].strip("(),.;")
                if re.fullmatch(r"[\w.+-]+@[\w.-]+\.[a-zA-Z]{2,}|\+380\d{9}", token):
                    lines.append([word])
                elif re.fullmatch(r"[\w-]+(?:\.[a-zA-Z]{2,})+", token) and any(
                        a["text"].endswith(("-", "@")) and "@" in a["text"]
                        and 0 < y-a["y"] <= 2*max(h, a["bottom"]-a["y"]) + 3 and abs(x-a["x"]) < 14*h for a in words):
                    lines.append([word])


def retry_contact_gaps(lines, rgb, gray, page, reader):
    """Check for omitted avatar names and badly compressed phone rows."""
    if gray.size > 6_000_000:
        return
    words = [w for row in lines for w in row if "column" not in w]
    emails = [w for w in words if "@" in w["text"] and "." in w["text"]]
    if not emails:
        return

    # A two-letter OCR result spanning a whole number is suspicious.
    # Accept only a clean local repeat of an international phone already seen.
    numbers = set()
    for row in lines:
        text = " ".join(w["text"] for w in row)
        for match in re.finditer(r"\+(?:38|1)(?:[ ()-]*[0-9]){10}\b", text):
            numbers.add(re.sub(r"\D", "", match[0])[-10:])
    budget = 6
    for w in words:
        if not budget or not numbers:
            break
        x, y, right, bottom = (w[k] for k in ("x", "y", "right", "bottom"))
        h = bottom-y
        if not (7 <= h <= 16 and right-x >= 5*h and w["conf"] < 55 and len(w["text"]) <= 4):
            continue
        budget -= 1
        left, top = max(0, x-h//2), max(0, y-h//2)
        crop = gray[top:bottom+h//2, left:right+h]
        if np.median(crop) < 128:
            crop = 255-crop
        enlarged = cv2.resize(crop, None, fx=2, fy=2, interpolation=cv2.INTER_CUBIC)
        for row in read_lines(reader, enlarged, crop.shape, (left, top)):
            if "".join(part["text"] for part in row) in numbers:
                # Keep the original rectangle as well as the retry's edges.
                w.update(text=" ".join(part["text"] for part in row),
                         x=min(x, row[0]["x"]), right=max(right, row[-1]["right"]),
                         y=min(y, min(part["y"] for part in row)),
                         bottom=max(bottom, max(part["bottom"] for part in row)))

    # Only inspect small round colour components next to contact information.
    colour = (channel_range(rgb)[0] > 70).astype(np.uint8)
    shapes = cv2.connectedComponentsWithStats(colour)[2][1:]
    budget = 8
    mode = page.GetPageSegMode()
    try:
        page.SetPageSegMode(tess.PSM.SINGLE_LINE)
        for x, y, w, h, area in shapes:
            x, y, w, h, area = map(int, (x, y, w, h, area))
            if not budget:
                break
            if not (24 <= h <= 64 and abs(w-h) <= 2 and .52*w*h < area < .83*w*h):
                continue
            if not any((abs(e["x"]-x) < 2*h and y+h <= e["y"] <= y+3*h)
                       or (x+w < e["x"] < x+14*h and y < e["y"] < y+h)
                       for e in emails):
                continue
            left, top = x+w+3, y+h//10
            crop = gray[top:y+h-h//10, left:left+8*h]
            if crop.shape[1] < h:
                continue
            if np.median(crop) < 128:
                crop = 255-crop
            columns = np.flatnonzero(np.min(crop, axis=0) < np.median(crop)-45)
            if not len(columns) or columns[0] > h:
                continue
            # Stop at the first column gap wider than a word space.
            run = np.split(columns, np.flatnonzero(np.diff(columns) > h//2)+1)[0]
            if run[-1]-run[0] < h:
                continue
            crop = crop[:, :run[-1]+8]
            present = [a for a in words if left <= (a["x"]+a["right"])/2 < left+crop.shape[1]
                       and top <= (a["y"]+a["bottom"])/2 < top+crop.shape[0]]
            mixed = len(present)==2 and all(a["text"].isalpha() for a in present) and (
                present[0]["text"].isascii() != present[1]["text"].isascii())
            if present and not mixed:
                continue
            budget -= 1
            enlarged = cv2.resize(crop, None, fx=2, fy=2, interpolation=cv2.INTER_CUBIC)
            for row in read_lines(page, enlarged, crop.shape, (left, top)):
                if len(row) != 2 or not all(a["text"].isalpha() and a["text"].istitle()
                                             and a["conf"] >= 65 for a in row):
                    continue
                if mixed:
                    # Require independent support from the email local part.
                    if not any(all(a["text"].lower() in e["text"].split("@")[0].lower()
                                   for a in row) for e in emails):
                        continue
                    for original, new in zip(present, row):
                        original["text"] = new["text"]
                else:
                    lines.append(row)
                break
    finally:
        page.SetPageSegMode(mode)


def retry_display_names(lines, gray, reader):
    """Restore low-confidence title case on dark backgrounds for exact repeats."""
    budget = 4
    for row in lines:
        if not budget or len(row)!=2 or min(w["conf"] for w in row)>=50:
            continue
        if not all(w["text"].istitle() for w in row):
            continue
        a,b = row
        h = a["bottom"]-a["y"]
        if h<15 or abs(a["y"]-b["y"])>h//3 or b["x"]-a["right"]>h:
            continue
        left,top = max(0,a["x"]-8), max(0,a["y"]-5)
        patch = gray[top:max(a["bottom"],b["bottom"])+6,left:b["right"]+8]
        if not patch.size or np.median(patch)>=128:
            continue
        budget -= 1
        for retry in read_lines(reader,cv2.resize(255-patch,None,fx=3,fy=3,
                                interpolation=cv2.INTER_CUBIC),patch.shape,(left,top)):
            if len(retry)==2 and all(w["text"].istitle() for w in retry):
                # Require a second occurrence on the page before replacing text.
                if any(len(other)==2 and all(w["text"].casefold()==v["text"].casefold()
                       for w,v in zip(other,retry)) for other in lines if other is not row):
                    row[:] = retry
                    break


def retry_mail_rows(lines, gray, reader):
    """Retry broken mailbox groups and a missing small phone below a mailbox."""
    budget = 12
    recovered = []
    for row in lines:
        if not row or not budget or any("column" in w for w in row):
            continue
        for a, b in zip(row, row[1:]):
            h = max(a["bottom"], b["bottom"]) - min(a["y"], b["y"])
            if not (budget and 9 <= h <= 28 and 0 <= b["x"]-a["right"] <= h//2
                    and 6*h < b["right"]-a["x"] < 22*h
                    and ("@" in b["text"] or (a["conf"] < 55 and b["conf"] < 55))):
                continue
            budget -= 1
            left, top = max(0,a["x"]-5), max(0,min(a["y"],b["y"])-5)
            patch = gray[top:max(a["bottom"],b["bottom"])+5,left:b["right"]+6]
            if np.median(patch)<128:
                patch = 255-patch
            enlarged = cv2.resize(patch,None,fx=2,fy=2,interpolation=cv2.INTER_CUBIC)
            for retry in read_lines(reader,enlarged,patch.shape,(left,top)):
                token = "".join(w["text"] for w in retry)
                # Require an address spanning the gap, not a preceding label.
                if (re.fullmatch(r"[\w.-]+\+[\w.-]+@[\w.-]+", token)
                        and retry[0]["x"] < a["right"] and retry[-1]["right"] > b["x"]
                        and ("@" not in b["text"] or len(token.split("@")[0]) > len(a["text"]))
                        and ("@" not in b["text"] or (b["conf"]<50 and token.lower().startswith(a["text"].lower())))):
                    recovered.append([dict(retry[0],text=token,right=retry[-1]["right"])])
    lines.extend(recovered)
    # A blurred line can be absent from the page TSV. Require all its
    # digits to match a clean copy already seen elsewhere on the page.
    known = set()
    for row in lines:
        text = " ".join(w["text"] for w in row)
        for match in re.finditer(r"[0-9](?:[ ()-]*[0-9]){9,11}\b",text):
            known.add(re.sub(r"\D","",match[0])[-10:])
    if not known:
        return
    words = [w for row in lines for w in row]
    for w in words:
        if not budget:
            break
        h = w["bottom"]-w["y"]
        if "@" not in w["text"] or not 8<=h<=17:
            continue
        x, y = w["x"], w["bottom"]
        if any(abs(v["x"]-x)<h and y<=v["y"]<=y+h for v in words):
            continue
        left, top = max(0,x-6), y+1
        patch = gray[top:y+2*h,left:w["right"]+5]
        if not patch.size or int(patch.max())-int(patch.min())<50:
            continue
        budget -= 1
        if np.median(patch)<128:
            patch = 255-patch
        enlarged = cv2.resize(patch,None,fx=3,fy=3,interpolation=cv2.INTER_CUBIC)
        for retry in read_lines(reader,enlarged,patch.shape,(left,top)):
            token = "".join(v["text"] for v in retry)
            if re.fullmatch(r"[+()0-9-]+",token) and re.sub(r"\D","",token)[-10:] in known:
                lines.append(retry)


def retry_bank_fields(lines, gray, reader):
    """Recover damaged short banking rows before parsing in Rust."""
    budget = 10
    for row in lines:
        if not budget or not 1 <= len(row) <= 5:
            continue
        first, last = row[0], row[-1]
        h = max(8, first["bottom"]-first["y"])
        x, y = first["x"], first["y"]
        width = last["right"]-x
        if width < 7*h or width > 26*h or any("@" in w["text"] for w in row):
            continue
        # Country and check digits can disappear before several clean groups.
        broken_prefix = (len(row)>=3 and (not any(c.isdigit() for c in first["text"])
                         or (first["conf"]<55 and re.fullmatch(r"[A-Za-z]{3}\d{2}", first["text"])))
                         and all(re.fullmatch(r"\d{4}",w["text"]) for w in row[1:]))
        # Only retry low-confidence values across from an explicit card label.
        broken_card = first["conf"] < 55 and any(
            w["text"].lower().strip(":") in ("card","картка","картки","pan")
            and 0 <= x-w["right"] < 48*h and abs(w["y"]-y)<h
            for line in lines for w in line)
        if not (broken_prefix or broken_card):
            continue
        budget -= 1
        left, top = max(0,x-h), max(0,y-h//2)
        crop = gray[top:first["bottom"]+h//2+1,left:last["right"]+h]
        if np.median(crop)<128:
            crop = 255-crop
        large = cv2.resize(crop,None,fx=3,fy=3,interpolation=cv2.INTER_CUBIC)
        for retry in read_lines(reader,large,crop.shape,(left,top)):
            compact = "".join(w["text"] for w in retry)
            # Only the first two letters of a Ukrainian IBAN are alphabetic.
            if broken_prefix and compact.startswith("UA") and retry[0]["text"].startswith("UA"):
                retry[0]["text"] = retry[0]["text"].replace("O","0").replace("o","0")
                compact = "".join(w["text"] for w in retry)
            if re.fullmatch(r"[A-Z]{2}\d{10,24}|\d{15,19}",compact):
                row[:] = retry
                break


def retry_card_rows(lines, gray, reader):
    """Retry damaged four-group rows on the original luminance."""
    for row in lines:
        if len(row) != 4 or not all(len(w["text"]) == 4 for w in row):
            continue
        if not 2 <= sum(w["text"].isdigit() for w in row) < 4:
            continue
        h = max(w["bottom"]-w["y"] for w in row)
        if any(not 0 <= b["x"]-a["right"] <= 2*h for a,b in zip(row,row[1:])):
            continue
        x, y = max(0,row[0]["x"]-h), max(0,min(w["y"] for w in row)-h//2)
        crop = gray[y:max(w["bottom"] for w in row)+h//2, x:row[-1]["right"]+h*2]
        if np.median(crop)<128:
            crop = 255-crop
        for retry in read_lines(reader,crop,crop.shape,(x,y)):
            if len(retry)==4 and all(len(w["text"])==4 and w["text"].isdigit() for w in retry):
                row[:] = retry
                break


def barcode_caption(gray, word):
    """Plain digits directly under a dense band of continuous vertical bars."""
    if not (9 <= len(word["text"]) <= 15 and word["text"].isascii() and word["text"].isdigit()):
        return False
    x, y = word["x"], word["y"]
    h = max(6, word["bottom"]-y)
    if y < 2*h:
        return False
    band = gray[y-2*h:y-h, x:word["right"]]
    if band.shape[1] < 3*h:
        return False
    dark = np.max(band, axis=0) < 90
    light = np.min(band, axis=0) > 170
    return bool(np.mean(dark | light) > .85 and np.mean(light) > .2
                and np.count_nonzero(np.diff(dark)) >= 16)


def normalize_fields(lines):
    for row in lines:
        # Quoted JSON values may contain a printed zero read as @.
        quoted = any(v["text"] == ":" for v in row)
        for i,v in enumerate(row):
            t = v["text"]
            if quoted and any(c in t for c in '“”"'):
                t = t.strip('“”",„«»')
                if i == 0 and re.fullmatch(r".{2,4}-картка", t, re.I):
                    t = "ID-картка"
                if i == 0 and re.fullmatch(r"[a-z]{6,7}",t,re.I) and t.lower().startswith("phok"):
                    t = "РНОКПП"
                if re.fullmatch(r"[0-9@]{9,19}", t):
                    t = t.replace("@","0")
                v["text"] = t
            # UA check digits in a compact or wrapped account.
            if re.fullmatch(r"UA[OoQGgqBSsZzIilL]\d", t) and i+2<len(row) and row[i+1]["text"].isdigit():
                v["text"] = t[:2]+"0"+t[3:]
            if re.fullmatch(r"[А-ЯІЇЄ]{2}\d{26,29}", t, re.I) and v["conf"]<55:
                v["text"] = "UA"+t[2:]
            if (re.fullmatch(r"UA\d{2}",t) and i+7<len(row)
                    and all(re.fullmatch(r"\d{4}",w["text"]) for w in row[i+1:i+7])
                    and re.fullmatch(r"[А-Яа-яІі]",row[i+7]["text"])):
                # Preserve the last box without inventing a check digit.
                row[i+6]["right"] = row[i+7]["right"]


def text_regions(gray):
    # Join neighbouring glyphs on a baseline, not adjacent form columns.
    ink = (cv2.subtract(cv2.blur(gray, (19, 19)), gray) > 32).astype(np.uint8)
    merged = cv2.morphologyEx(ink, cv2.MORPH_CLOSE, np.ones((3, 15), np.uint8))
    for x, y, w, h, area in cv2.connectedComponentsWithStats(merged)[2][1:]:
        if 6 <= h <= 22 and 28 <= w <= 480 and area > w*2:
            yield tuple(map(int,(x,y,w,h)))

def tilted_form(gray):
    # Long, tilted rules are a cue for a scanned form. Re-read its individual
    # baselines so that no inverse rotation or interpolated mask is needed.
    skew = False
    if np.median(gray[::10, ::10]) > 180 and gray.shape[1] >= 600:
        segments = cv2.HoughLinesP(cv2.Canny(gray, 40, 100), 1, np.pi/720, 100,
                                   minLineLength=gray.shape[1]*.45, maxLineGap=15)
        if segments is not None:
            slopes = [float(b-y)/(a-x) for x,y,a,b in segments[:,0] if a-x > gray.shape[1]*.45]
            skew = any(sum(.012 < sign*s < .06 for s in slopes) >= 5 for sign in (1,-1))
    return skew


def retry_document_rows(lines, gray, page, reader, skew=None, pool=None):
    """Recover small secondary print and skewed forms, in original coordinates."""
    if gray.size > 6_000_000:
        return
    groups = ["".join(w["text"] for w in row) for row in lines]
    if skew is None:
        skew = tilted_form(gray)
    if not skew and not any(re.search(r"\d{13}", s) for s in groups):
        return

    def crop(x, y, w, h, engine):
        l, t = max(0,x-6), max(0,y-5)
        patch = gray[t:y+h+5,l:x+w+6]
        if np.median(patch) < 128:
            patch = 255-patch
        large = cv2.resize(patch, None, fx=3, fy=3, interpolation=cv2.INTER_CUBIC)
        return [v for row in read_lines(engine, large, patch.shape, (l,t)) for v in row]

    def compact(row):
        return "".join(v["text"] for v in row)

    regions = sorted(text_regions(gray), key=lambda rect: rect[1])
    if len(regions) > 220:
        return
    words = [w for row in lines for w in row if "column" not in w]
    budget = 24
    page.SetPageSegMode(tess.PSM.SINGLE_LINE)
    try:
        if skew and 12 <= len(regions) <= 65:
            fresh = []
            for x,y,w,h in regions:
                # Allow a separated international dialling prefix.
                if w > 7*h and h >= 11 and x > 36 and np.min(gray[y:y+h,x-34:x-12]) < 100:
                    x, w = x-34, w+34
                row = crop(x,y,w,h,page)
                if row:
                    fresh.append(row)
            if (sum(len(compact(row)) for row in fresh) > sum(map(len, groups))
                    and any(re.fullmatch(r"UA\d{27}", compact(row)) for row in fresh)):
                lines[:] = fresh
                words = [v for row in lines for v in row]

        # Re-read low-contrast repeats. Only forward numbers corroborated
        # elsewhere. A document still needs a typed seed in Rust.
        digits = ["".join(re.findall(r"\d",compact(row))) for row in lines]
        for x,y,w,h in regions:
            if budget <= 0:
                break
            ink = gray[y:y+h,x:x+w]
            if not (h <= 13 and 45 <= w <= 225 and 108 <= ink.min() <= 175):
                continue
            budget -= 1
            row = crop(x,y,w,h,page)
            token = compact(row)
            if not row:
                continue
            if re.fullmatch(r"[+()\d-]{9,19}", token):
                number = re.sub(r"\D","",token)
                if not any(number[-10:] in d for d in digits):
                    continue
                row = [dict(row[0],text=token,x=x,y=y,right=x+w,bottom=y+h)]
            elif 7 <= len(token) <= 9 and sum(c.isdigit() for c in token) >= 4:
                alt = compact(crop(x,y,w,h,reader))
                # A little extra left context can disambiguate a series
                # from its serial in a skewed photocopy.
                wide = compact(crop(max(0,x-34),y,w+min(x,34),h,page)) if skew else ""
                suffix = next((s[-6:] for s in (token,alt,wide) if s[-6:].isdigit()
                               and any(s[-6:] in d for d in digits)),None)
                if not suffix:
                    continue
                row = [dict(row[0],text=token[:2]+suffix,x=x,y=y,right=x+w,bottom=y+h)]
            elif not (len(row)==2 and all(v["text"].isalpha() for v in row)
                      and any(v["text"].lower() in s.lower() for v in row for s in groups)):
                continue
            lines.append(row)

        # Short, damaged field labels on pale forms. Trust only a narrow
        # vocabulary and keep the new heading separate from the value.
        for x,y,w,h in regions:
            if budget <= 0:
                break
            if not (28 <= w <= 125 and h <= 15 and 35 <= gray[y:y+h,x:x+w].min() <= 110):
                continue
            nearby = [v for v in words if abs(v["x"]-x)<6 and abs(v["y"]-y)<7]
            if nearby and nearby[0]["conf"] >= 90 and len(nearby[0]["text"]) != 4:
                continue
            budget -= 1
            # Keep the bilingual result first. The English fallback uses
            # its own reader and may run while the bilingual crop is read.
            pending = pool.submit(crop, x, y, w, h, reader) if pool else None
            try:
                primary = crop(x, y, w, h, page)
            finally:
                if pending is not None and not pending.cancel():
                    pending.exception()  # Join even if the primary read failed.
            for first in (True, False):
                if first:
                    row = primary
                elif pending is not None and not pending.cancelled():
                    row = pending.result()
                else:
                    row = crop(x, y, w, h, reader)
                label = compact(row).lower()
                if label in ("паспорт","passport","idcard","id-картка","чек№","чек","id-kartka","iban") or (
                        label.startswith("id-") and len(label) in (8,9)):
                    label = "ID card" if label.startswith("id") else label
                    if label == "чек":
                        label = "Order ID"
                    for v in words:
                        if x-4 <= v["x"] < x+w and abs(v["y"]-y)<7:
                            if v in nearby:
                                if label != "ID card" or v["right"] >= x+w-5:
                                    v["text"] = label
                            elif label == "ID card":
                                v["text"] = "card"
                        if (label == "ID card" and v["x"] > x+w and v["y"] < y
                                and v["bottom"] > y+h and v["bottom"]-v["y"] > 3*h
                                and re.fullmatch(r"\d{9}",v["text"])):
                            # The tall box was merged into the preceding
                            # baseline. Move it onto its own aligned line.
                            for old in lines:
                                if v in old:
                                    old.remove(v)
                                    break
                            v["y"],v["bottom"] = y,y+h
                            lines.append([v])
                    lines.append([dict(row[0],text=label,x=x,y=y,right=x+w,bottom=y+h)])
                    break
    finally:
        page.SetPageSegMode(tess.PSM.AUTO)


def retry_sparse_page(lines, gray, reader):
    """Retry isolated print when automatic segmentation found almost nothing."""
    if len(lines) > 2 or gray.size > 6_000_000:
        return
    regions = list(text_regions(gray))
    if not 4 <= len(regions) <= 48:
        return
    # Multiple vertically aligned pairs suggest a form. A logo or a few
    # disconnected marks are insufficient to trigger a second OCR pass.
    pairs = [(a, b) for a in regions for b in regions
             if abs(a[0]-b[0]) < max(a[3], b[3])
             and 0 < b[1]-a[1]-a[3] <= 2*max(a[3], b[3])]
    if len(pairs) < 2:
        return
    reader.SetPageSegMode(tess.PSM.SINGLE_LINE)
    try:
        for x, y, w, h in sorted({box for pair in pairs for box in pair}, key=lambda a:(a[1],a[0]))[:16]:
            if any(t["x"] < x+w and t["right"] > x and t["y"] < y+h and t["bottom"] > y
                   for line in lines for t in line):
                continue
            l, top = max(0, x-6), max(0, y-4)
            patch = gray[top:y+h+4, l:x+w+6]
            if np.median(patch) < 128:
                patch = 255-patch
            enlarged = cv2.resize(patch, None, fx=2, fy=2)
            for row in read_lines(reader, enlarged, patch.shape, (l, top)):
                if any(word["conf"] >= 55 for word in row):
                    lines.append(row)
    finally:
        reader.SetPageSegMode(tess.PSM.AUTO)


def capital_tail(gray, word, bg):
    """Follow the end of a clipped uppercase word up to a word-sized gap."""
    x, y, r, b = (word[k] for k in ("x", "y", "right", "bottom"))
    h = b - y
    text = word.get("text", "")
    if not (len(text) >= 3 and text.isalpha() and text.isupper() and r-x >= h):
        return r
    # Uppercase strokes share a baseline. Only follow a run that starts
    # inside the OCR box, and never bridge a normal space to the next word.
    start = max(x, r-h)
    strip = gray[y:b, start:r+4*h]
    ink = cv2.absdiff(strip, bg) > 45
    active = np.flatnonzero(ink.sum(axis=0) >= max(2, h//6))
    before = active[active < r-start]
    if not len(before):
        return r
    end = int(before[-1])
    for col in active[active >= r-start]:
        if col-end > 1+max(1, h//5):
            break
        end = int(col)
    if start+end+1 <= r or end == strip.shape[1]-1:
        return r
    # Ignore underlines and rules crossing a text box.
    tail = ink[:, r-start:end+1]
    if np.count_nonzero(tail.any(axis=1)) < h*.6:
        return r
    return start+end+1


def ink_extensions(lines, gray):
    """Return only clipped glyphs. Original word geometry stays intact for layout."""
    result = []
    for row in lines:
        for word in row:
            x, y, r, b = (word[k] for k in ("x", "y", "right", "bottom"))
            h = b-y
            if "column" in word or not 8 <= h <= 96 or not 4 <= r-x <= 1200:
                continue
            radius = min(14, max(4, round(h * .45)))
            left, top = max(0, x-radius), max(0, y-radius)
            patch = gray[top:b+radius, left:r+radius]
            if not patch.size:
                continue
            # Reject patterned or split backgrounds. A neighbour separated
            # by a whitespace gap cannot extend a detected glyph.
            border = np.concatenate((patch[0], patch[-1]))
            bg = int(np.median(border))
            if np.count_nonzero(np.abs(border.astype(np.int16)-bg) > 25) > len(border)//5:
                continue
            ink = (cv2.absdiff(patch, bg) > 36).astype(np.uint8)
            stats = cv2.connectedComponentsWithStats(ink)[2]
            bounds = [x, y, r, b]
            for u, v, w, t, area in stats[1:].tolist():
                a, c = u+left, v+top
                if a >= r or c >= b or a+w <= x or c+t <= y:
                    continue
                if a >= x and c >= y and a+w <= r and c+t <= b:
                    continue
                if area < 5 or w > 2*h or t > 1.6*h:
                    continue
                if u == 0 or v == 0 or u+w == ink.shape[1] or v+t == ink.shape[0]:
                    continue
                # Most of the component must already be inside this word.
                if (min(r,a+w)-max(x,a))*(min(b,c+t)-max(y,c))*2 < w*t:
                    continue
                bounds = [min(bounds[0], a), min(bounds[1], c),
                          max(bounds[2], a+w), max(bounds[3], c+t)]
            bounds[2] = max(bounds[2], capital_tail(gray, word, bg))
            if max(x-bounds[0], y-bounds[1], bounds[2]-r, bounds[3]-b) >= 3:
                result.append([x, y, r, b, *bounds])
    return result


def profile_rereads(lines, gray, page, latin):
    """Reread a few script conflicts. Only Rust can accept a saved value."""
    candidates = []
    for row in lines:
        for i, word in enumerate(row):
            if word["conf"] >= 75 or word.get("column"):
                continue
            token = word["text"]
            if len(token) > 80 or sum(c.isalpha() for c in token) < 4:
                continue
            prev = row[i-1]["text"] if i else ""
            after = row[i+1] if i+1 < len(row) else None
            cyrillic = re.search("[А-Яа-яІіЇїЄєҐґ]", token)
            english = re.search("[a-zA-Z]", token)
            # A mixed-script handle or value beside a Latin field label.
            labelled = prev.rstrip().endswith((":", "=")) and re.search("[a-zA-Z]", prev)
            username = "@" in token or any(c.isdigit() for c in token)
            # A corrupted street before a short number in Cyrillic prose.
            street = (english and after and word["conf"] < 55
                      and re.search("[А-Яа-яІіЇїЄєҐґ]", prev)
                      and re.fullmatch(r"\d{1,6}[.,]?", after["text"]))
            if not (street or (cyrillic and (labelled or username))
                    or (labelled and username and english)):
                continue
            last = after if street else word
            h = word["bottom"] - word["y"]
            if not 6 <= h <= 100 or last["right"]-word["x"] > 600:
                continue
            if street and (last["x"]-word["right"] > h or abs(last["y"]-word["y"]) > h//2):
                continue
            pad = max(2, h//4)
            x, y = max(0, word["x"]-pad), max(0, min(word["y"], last["y"])-pad)
            right = min(gray.shape[1], last["right"]+pad)
            bottom = min(gray.shape[0], max(word["bottom"],last["bottom"])+pad)
            if x < right and y < bottom:
                candidates.append((word["conf"], bool(street), x, y, right, bottom))
    if not candidates:
        return []
    mode = page.GetPageSegMode()
    output = []
    try:
        page.SetPageSegMode(tess.PSM.SINGLE_LINE)
        for _, street, x, y, right, bottom in sorted(candidates)[:6]:
            crop = gray[y:bottom, x:right]
            if np.median(crop) < 125:
                crop = 255 - crop
            output.extend(read_lines(page if street else latin, crop, crop.shape, (x, y)))
    finally:
        page.SetPageSegMode(mode)
    return output


class Readers:
    def __init__(self):
        if not tess.tesseract_version().startswith("tesseract 5.5.4"):
            raise RuntimeError("Expected Tesseract 5.5.4")
        self.layout = ThreadPoolExecutor(max_workers=1)
        self.contact_reader = None
        self.page = tess.PyTessBaseAPI(path=DATA, lang="eng+ukr", psm=tess.PSM.AUTO)
        self.line = tess.PyTessBaseAPI(path=DATA, lang="eng", psm=tess.PSM.SINGLE_LINE)
        if not {"eng", "ukr"}.issubset(self.page.GetLoadedLanguages()):
            raise RuntimeError("Missing OCR language")

    def _other_contacts(self, gray, boxes):
        # Only the single layout thread uses this optional English reader.
        if self.contact_reader is None:
            self.contact_reader = tess.PyTessBaseAPI(path=DATA, lang="eng", psm=tess.PSM.SINGLE_LINE)
        return [contact_rows(self.contact_reader, gray, box) for box in boxes]

    def contact_batch(self, gray, boxes):
        # The ranking and the budget are fixed before dispatch. Interleave
        # results in the original order regardless of which reader finishes first.
        other = self.layout.submit(self._other_contacts, gray, boxes[1::2])
        try:
            even = [contact_rows(self.line, gray, box) for box in boxes[::2]]
        finally:
            if not other.cancel():
                other.exception()
        if other.cancelled() or other.exception() is not None:
            odd = [contact_rows(self.line, gray, box) for box in boxes[1::2]]
        else:
            odd = other.result()
        rows = [None] * len(boxes)
        rows[::2], rows[1::2] = even, odd
        return rows

    def scan(self, png, edges=None, warm_names=None, profile_rows=None):
        rgb = cv2.imdecode(np.frombuffer(png, np.uint8), cv2.IMREAD_COLOR_RGB)
        if rgb is None or rgb.shape[0] * rgb.shape[1] > 24_000_000:
            raise ValueError("Invalid screenshot")
        gray, ready = preprocess(rgb)
        # Reuse the geometry thread while Tesseract reads the page. Keep
        # reader calls in their original order and limit live image buffers.
        original = cv2.cvtColor(rgb, cv2.COLOR_RGB2GRAY)
        layout = self.layout.submit(tilted_form, original) if original.size <= 6_000_000 else None
        grid = notes = contacts = None
        if layout is not None:
            grid = self.layout.submit(table_layout, original)
            notes = self.layout.submit(lambda: list(note_regions(rgb, original)))
            contacts = self.layout.submit(contact_ink, original)
        lines = read_lines(self.page, ready, gray.shape)
        if warm_names and layout is not None:
            warm_names(self.layout, lines)
        retry_assignments(lines, gray, self.line)
        # Table detection is supplemental. Keep the ordinary OCR result on failure.
        try:
            retry_sparse_page(lines, original, self.page)
            retry_display_names(lines, original, self.line)
            retry_bank_fields(lines, original, self.line)
            retry_card_rows(lines, original, self.line)
            if len(lines) >= 12:
                trim_blank_edges(lines, original)
            lines.extend(table_regions(original, self.page, rgb, lines, grid))
            lines.extend(note_lines(rgb, original, self.line, notes))
            retry_contacts(lines, original, self.line, self.page, contacts, self.contact_batch)
            retry_contact_gaps(lines, rgb, original, self.page, self.line)
            retry_mail_rows(lines, original, self.line)
            if layout is not None:
                retry_document_rows(lines, original, self.page, self.line, layout.result(), self.layout)
            normalize_fields(lines)
            lines[:] = [row for row in lines if row]
            for row in lines:
                if len(row)==1 and barcode_caption(original,row[0]):
                    row[0]["column"]="order"
        except (cv2.error, RuntimeError, ValueError, np.linalg.LinAlgError):
            pass
        if profile_rows is not None and original.size <= 6_000_000:
            try:
                profile_rows.extend(profile_rereads(lines, original, self.page, self.line))
            except (cv2.error, RuntimeError, ValueError):
                pass
        if edges is not None:
            # An optional refinement must not discard successful OCR.
            try:
                edges.extend(ink_extensions(lines, original))
            except (cv2.error, ValueError):
                pass
        return lines


class ImageScanner:
    def __init__(self):
        start = perf_counter()
        self.readers = Readers()
        self.setup = round((perf_counter() - start) * 1000)
        self.first = True

    def request(self, png, people, profile_retry=False):
        start = perf_counter()
        edges = []
        readers = self.readers
        # OCR retries can replace whole lines. Only immutable token groups
        # with identical final context qualify for reuse, within this request.
        pending = None
        cache = {}

        def warm_names(pool, rows):
            nonlocal pending
            if people.session is not None and not people.unavailable and len(rows) >= 3:
                snapshot = [[{"text": w["text"]} for w in row] for row in rows]
                pending = pool.submit(people.score, snapshot, cache)

        profile_rows = [] if profile_retry else None
        try:
            lines = readers.scan(png, edges, warm_names if people is not None else None, profile_rows)
        finally:
            if pending is not None:
                pending.result()
        result = dict(lines=lines, edges=edges, first=self.first,
                      setup_ms=self.setup if self.first else 0,
                      scan_ms=round((perf_counter() - start) * 1000))
        status, init, inference = people.score(result["lines"], cache) if people is not None else ("idle", 0, 0)
        if profile_rows:
            result["profile_rows"] = profile_rows
        result.update(ner=status, ner_setup_ms=init, ner_ms=inference)
        self.first = False
        return result


if __name__ == "__main__":
    if "--check" in sys.argv:
        Readers()
        People().load()
        print(tess.tesseract_version(), "eng+ukr and local NER loaded")
    else:
        from text_people import serve
        serve()

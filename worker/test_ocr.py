import io
import unittest
from unittest.mock import patch
from ocr import normalize_fields, retry_document_rows
import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from ocr import barcode_caption, Readers, preprocess, retry_mail_rows, saturated


def fixture(dark=False):
    img = Image.new("RGB", (850, 320), "#182434" if dark else "white")
    draw = ImageDraw.Draw(img)
    font = ImageFont.truetype("arial.ttf", 30)
    for i, line in enumerate(["Contact details", "Email: ada@example.org",
                              "Телефон: +380 67 123 45 67", "Пошта: ada@example.org"]):
        draw.text((40, 30 + i*64), line, font=font, fill="white" if dark else "#162238")
    data = io.BytesIO()
    img.save(data, format="PNG")
    return data.getvalue()


def bank_screen():
    """Fictional payment screen, rendered and scanned in memory."""
    img = Image.new("RGB", (860, 330), "#152133")
    draw = ImageDraw.Draw(img)
    font = ImageFont.truetype("arial.ttf", 32)
    for i, line in enumerate(["4111 1111 1111 1111", "UA62 0000 0000 0000 0000 0000 0000 1",
                              "+1 (202) 555-0147"]):
        draw.text((40, 40 + 90*i), line, font=font, fill="white")
    data = io.BytesIO()
    img.save(data, format="PNG")
    return data.getvalue()


def contacts(language):
    """Fictional contacts for testing the real OCR-to-mask pipeline."""
    rows = {
        "en": ["Contact details", "Name: Alice Morgan", "Daniel Hart", "Sarah Lewis",
               "Phone: +1 (202) 555-0147", "IP: 192.0.2.123", "Account Settings", "alice morgun"],
        "uk": ["Контактні дані", "ПІБ: Олена Коваленко", "Іван Петренко", "Марія Бондар",
               "Телефон: +380 (67) 123-45-67", "IP: 203.0.113.222", "Налаштування", "олена ковалинко"],
    }[language]
    rows.extend(["ada@example.org", "ada@exampleorg",
                 "20255501X7" if language == "en" else "06712345X7"])
    img = Image.new("RGB", (830, 730), "white")
    draw = ImageDraw.Draw(img)
    font = ImageFont.truetype("arial.ttf", 30)
    for index, row in enumerate(rows):
        draw.text((40, 18+index*62), row, font=font, fill="black")
    data = io.BytesIO()
    img.save(data, format="PNG")
    return data.getvalue()


class OcrTests(unittest.TestCase):
    def test_contact_gaps(self):
        from ocr import retry_contact_gaps
        img = Image.new("RGB", (560, 235), "white")
        draw = ImageDraw.Draw(img)
        draw.ellipse((30, 20, 69, 59), fill="#2856bd")
        draw.text((83, 26), "Anna Stone", font=ImageFont.truetype("arial.ttf", 20), fill="black")
        draw.text((30, 132), "093 555 0174", font=ImageFont.truetype("arial.ttf", 14), fill="black")
        rgb = np.asarray(img)
        gray = cv2.cvtColor(rgb, cv2.COLOR_RGB2GRAY)
        readers = Readers()
        def token(text, x, y, width):
            return dict(text=text, x=x, y=y, right=x+width, bottom=y+12, conf=20)
        for matches in (False, True):
            phone = token("xx", 30, 134, 85)
            lines = [[token("a@example.org", 30, 85, 140)],
                     [token("+380935550174" if matches else "+380935550175", 30, 185, 130)],
                     [phone]]
            retry_contact_gaps(lines, rgb, gray, readers.page, readers.line)
            self.assertEqual(len(lines), 4)
            self.assertEqual(len(lines[-1]), 2)
            self.assertEqual(phone["text"] != "xx", matches)

    def test_barcode_caption(self):
        gray = np.full((90, 200), 255, np.uint8)
        word = dict(x=40, right=160, y=60, bottom=75, text="2025550145")
        self.assertFalse(barcode_caption(gray, word))
        gray[5:55, ::4] = 0
        self.assertTrue(barcode_caption(gray, word))
        self.assertFalse(barcode_caption(gray, dict(word, text="+12025550145")))

    def test_stacked_sidebar(self):
        from ocr import retry_contacts
        image = Image.new("L", (245, 140), 31)
        draw = ImageDraw.Draw(image)
        for i, text in enumerate(["Олена Коваленко (Dev)", "email: alice@demo-", "example.org"]):
            draw.text((16, 12+18*i), text, fill=235, font=ImageFont.truetype("arial.ttf", 14))
        readers = Readers()
        lines = [[dict(text="Коваленко", x=60, right=125, y=15, bottom=43, conf=30)],
                 [dict(text="a@example.org", x=10, right=95, y=105, bottom=116, conf=90)]]
        lines.append([])
        mode = readers.page.GetPageSegMode()
        retry_contacts(lines, np.array(image), readers.line, readers.page)
        self.assertEqual(mode, readers.page.GetPageSegMode())
        self.assertTrue(any(row[-1]["text"].endswith("@demo-") for row in lines if row))
        self.assertTrue(any(row[0]["text"] == "example.org" for row in lines if row))
        self.assertTrue(any(len(row) == 2 and row[0]["x"] < 20 and row[1]["bottom"] < 32
                            for row in lines))

    def test_small_dark_retry(self):
        from ocr import retry_contacts
        image = Image.new("L", (300, 80), 31)
        ImageDraw.Draw(image).text((14, 22), "ada@example.org", fill=245,
                                  font=ImageFont.truetype("arial.ttf", 14))
        # Simulate a first pass missing the dot.
        lines = [[dict(text="ada@exampleorg", conf=30, x=14, y=24,
                       right=124, bottom=38)]] + [[] for _ in range(11)]
        retry_contacts(lines, np.array(image), Readers().line)
        self.assertTrue(any(w["text"] == "ada@example.org" for row in lines for w in row))
        self.assertLess(lines[-1][0]["bottom"], 43)

    def test_missing_ner(self):
        from people import People
        from pathlib import Path
        lines = [[dict(text="Ada"), dict(text="Morgan")]]
        self.assertEqual(People(Path("missing-fixture-model")).score(lines)[0], "rules")
        self.assertEqual(lines[0][0], dict(text="Ada"))

    def test_mixed_and_dark(self):
        readers = Readers()
        for dark in (False, True):
            with self.subTest(dark=dark):
                lines = readers.scan(fixture(dark))
                words = [w for line in lines for w in line]
                text = " ".join(w["text"] for w in words)
                self.assertIn("Телефон", text)
                self.assertEqual(text.count("ada@example.org"), 2, text)
                self.assertIn("380671234567", text.replace(" ", ""))
                for word in words:
                    self.assertTrue(0 <= word["x"] < word["right"] <= 850)
                    self.assertTrue(0 <= word["y"] < word["bottom"] <= 320)

    def test_spreadsheet_and_screen_photo(self):
        sheet = Image.new("RGB", (610, 780), "white")
        draw = ImageDraw.Draw(sheet)
        for x in (20, 150, 410, 590):
            draw.line((x, 70, x, 730), fill="#bbbbbb", width=2)
        for y in range(70, 731, 60):
            draw.line((20, y, 590, y), fill="#bbbbbb", width=2)
        font = ImageFont.truetype("arial.ttf", 20)
        for x, label in [(30, "Team"), (160, "Email"), (420, "Phone")]:
            draw.text((x, 85), label, font=font, fill="black")
        for y in (135, 195, 255):
            draw.text((160, y), "demo@\nexample.org", font=font, fill="black")
            draw.text((420, y), "+1 202 555 0147", font=font, fill="black")
        matrix = cv2.getPerspectiveTransform(
            np.float32([[0,0],[610,0],[610,780],[0,780]]),
            np.float32([[170,50],[760,120],[650,890],[60,810]]))
        photo = cv2.warpPerspective(np.asarray(sheet), matrix, (850,950))
        readers = Readers()
        for image in (np.asarray(sheet), photo):
            lines = readers.scan(cv2.imencode(".png", image)[1].tobytes())
            cells = [line[0]["column"] for line in lines if line and "column" in line[0]]
            self.assertEqual(cells.count("email"), 3)
            self.assertEqual(cells.count("phone"), 3)

    def test_document_columns(self):
        image = Image.new("RGB", (890, 590), "white")
        draw = ImageDraw.Draw(image)
        font = ImageFont.truetype("arial.ttf", 22)
        for x in range(20, 861, 210):
            draw.line((x, 30, x, 550), fill="#bbbbbb", width=2)
        for y in range(30, 551, 65):
            draw.line((20, y, 860, y), fill="#bbbbbb", width=2)
        for i, (label, number) in enumerate([("Passport", "EX501281"), ("ID card", "076534812"),
                                             ("Tax ID", "3957120631"), ("Device ID", "076534812")]):
            draw.text((35+i*210, 45), label, font=font, fill="black")
            for y in (110, 175, 240):
                draw.text((35+i*210, y), number, font=font, fill="black")
        data = io.BytesIO()
        image.save(data, format="PNG")
        lines = Readers().scan(data.getvalue())
        columns = [line[0]["column"] for line in lines if line and "column" in line[0]]
        for kind in ("passport", "identity", "tax", "order"):
            self.assertEqual(columns.count(kind), 3, kind)

    def test_panel_borders_are_not_a_grid(self):
        from ocr import connected_grid
        image = np.full((310, 610), 255, np.uint8)
        rows, cols = [10,60,110,160,210,260], [10,300,600]
        image[:,cols] = 175
        image[rows,24:255] = 175
        image[rows,355:580] = 175
        self.assertFalse(connected_grid(image, rows, cols))
        image[rows,10:601] = 175
        self.assertTrue(connected_grid(image, rows, cols))

    def test_wrapped_iban_and_tax_grid(self):
        from ocr import cells
        image = np.full((115, 320), 255, np.uint8)
        image[10:20, 14:172] = 40
        image[26:36, 14:90] = 40
        image[14:25, 192:288] = 40
        image[52:59, 14:62] = 40  # sheet tab, below a thin scroll bar
        result = cells(image, np.eye(3), [0, 46, 56, 96], [0,180,319],
                       {0:"iban",1:"tax"}, image.shape)
        self.assertEqual([len(r) for r in result], [2,1])
        self.assertLess(result[0][1]["right"],100)
        self.assertGreater(result[1][0]["y"], 8)

    def test_order_column_is_distinct_from_phone(self):
        from ocr import table_regions
        sheet = Image.new("L", (760, 430), 255)
        draw = ImageDraw.Draw(sheet)
        for x in (15, 250, 485, 735):
            draw.line((x, 12, x, 412), fill=183, width=2)
        for y in range(12, 413, 50):
            draw.line((15, y, 735, y), fill=183, width=2)
        font = ImageFont.truetype("arial.ttf", 19)
        for x, label in [(30,"Phone"),(265,"Order ID"),(500,"ID")]:
            draw.text((x,24), label, fill=0, font=font)
            for y in (75,125,175):
                draw.text((x,y), "2025550172", fill=0, font=font)
        cells = table_regions(np.asarray(sheet), Readers().page)
        self.assertEqual([r[0]["column"] for r in cells], ["phone","order"]*3)

    def test_saturated(self):
        pixels = np.full((120, 300, 3), 255, np.uint8)
        pixels[15:100, 30:240] = [12, 96, 140]
        self.assertTrue(saturated(pixels))
        self.assertEqual(preprocess(pixels)[1].shape, (180, 450))

    def test_small(self):
        pixels = np.full((100, 400, 3), 255, np.uint8)
        for x in range(0, 300, 12):
            pixels[10:18, x:x+5] = 0
        self.assertEqual(preprocess(pixels)[1].shape, (165, 660))

    def test_mail_retry_requires_a_plus_address_across_both_boxes(self):
        gray = np.zeros((80, 220), np.uint8)
        left = dict(text="oversegmented", x=8, right=80, y=8, bottom=25, conf=31)
        right = dict(text="fragment", x=84, right=175, y=8, bottom=25, conf=42)
        for address, x, expected in [("ada+tag@example.org", 9, 2),
                                     ("ada+tag@example.org", 84, 1),
                                     ("ada@example.org", 9, 1)]:
            lines = [[left, right]]
            with patch("ocr.read_lines", return_value=[[dict(right, x=x, text=address)]]):
                retry_mail_rows(lines, gray, None)
            self.assertEqual(len(lines), expected)

    def test_quoted_numbers_do_not_rewrite_mailboxes(self):
        rows = [[dict(text=t, conf=80) for t in ('“card_number”', ':', '“42@2424242424242”,')],
                [dict(text=t, conf=80) for t in ('“email”', ':', '“test@example.org”,')]]
        normalize_fields(rows)
        self.assertEqual(rows[0][-1]["text"], "4202424242424242")
        self.assertEqual(rows[1][-1]["text"], "test@example.org")

    def test_document_retry_restores_page_mode_on_failure(self):
        from unittest.mock import Mock
        from ocr import tess
        page = Mock()
        lines = [[dict(text="4242424242424242", x=4, y=15)]]
        gray = np.full((80, 220), 255, np.uint8)
        gray[15:24, 4:104] = 140
        with patch("ocr.text_regions", return_value=[(4,15,100,9)]), \
                patch("ocr.read_lines", side_effect=RuntimeError):
            with self.assertRaises(RuntimeError):
                retry_document_rows(lines, gray, page, None)
        page.SetPageSegMode.assert_called_with(tess.PSM.AUTO)

    def test_clipped_glyph_ignores_separate_neighbours(self):
        from ocr import ink_extensions
        gray = np.full((70, 110), 255, np.uint8)
        row = [dict(x=20, y=20, right=68, bottom=40)]
        gray[22:45, 56:60] = 10
        gray[20:40, 71:74] = 10
        for image in (gray, 255-gray):
            self.assertEqual(ink_extensions([row], image),
                             [[20, 20, 68, 40, 20, 20, 68, 45]])
        gray[40:, :] = 255
        self.assertEqual(ink_extensions([row], gray), [])

    def test_clipped_uppercase_word_stops_before_next_word(self):
        from ocr import ink_extensions
        font = ImageFont.truetype("arialbd.ttf", 22)
        img = Image.new("L", (360, 72), 255)
        draw = ImageDraw.Draw(img)
        draw.text((18, 10), "SORENSEN", font=font, fill=0)
        y, x = np.where(np.array(img) < 210)
        left, top, end, bottom = map(int, (x.min(), y.min(), x.max()+1, y.max()+1))
        clip = left + int(font.getlength("SOREN"))
        draw.text((end+6, 10), "WINS", font=font, fill=0)
        row = [dict(text="SOREN", x=left, y=top, right=clip, bottom=bottom)]
        for gray in (np.array(img), 255-np.array(img)):
            edges = ink_extensions([row], gray)
            self.assertEqual(len(edges), 1)
            self.assertGreaterEqual(edges[0][6], end-1)
            self.assertLess(edges[0][6], end+6)

    def test_clipped_email_descenders_at_multiple_sizes(self):
        from ocr import ink_extensions
        for size in (24, 32, 40, 48):
            for bg in (0, 255):
                with self.subTest(size=size, background=bg):
                    img = Image.new("L", (620, 150), bg)
                    draw = ImageDraw.Draw(img)
                    font = ImageFont.truetype("arial.ttf", size)
                    draw.text((30, 20), "gaby@example.org", font=font, fill=255-bg)
                    y, x = np.where(abs(np.array(img, dtype=int)-bg) > 45)
                    l, t, r, b = map(int, (x.min(), y.min(), x.max()+1, y.max()+1))
                    draw.text((r+6, 20), "OK", font=font, fill=255-bg)
                    # Simulate an OCR word ending above the tails of g, p and y.
                    clipped = b - max(4, size//6)
                    row = [dict(x=l, y=t, right=r, bottom=clipped)]
                    self.assertGreater(np.count_nonzero(y >= clipped+3), 0)
                    self.assertEqual(ink_extensions([row], np.array(img)),
                                     [[l, t, r, clipped, l, t, r, b]])

    def test_sparse_retry_skips_existing_words_and_restores_page_mode(self):
        from unittest.mock import Mock
        from ocr import retry_sparse_page, tess
        reader = Mock()
        regions = [(x, y, 50, 15) for x in (10, 110) for y in (5, 30)]
        rows = [[dict(x=10, y=5, right=60, bottom=20)]]
        gray = np.full((80, 180), 255, np.uint8)
        with patch("ocr.text_regions", return_value=regions), patch("ocr.read_lines", return_value=[]) as read:
            retry_sparse_page(rows, gray, reader)
            self.assertEqual(read.call_count, 3)
            reader.SetPageSegMode.assert_called_with(tess.PSM.AUTO)
            read.side_effect = RuntimeError
            with self.assertRaises(RuntimeError):
                retry_sparse_page(rows, gray, reader)
            reader.SetPageSegMode.assert_called_with(tess.PSM.AUTO)

    def test_channel_range_matches_numpy_on_crops(self):
        from ocr import channel_range
        rgb = np.random.default_rng(53).integers(0, 256, (49, 81, 3), dtype=np.uint8)
        for patch in (rgb, rgb[::3, ::3], rgb[:1, :1]):
            spread, low = channel_range(patch)
            np.testing.assert_array_equal(low, patch.min(axis=2))
            np.testing.assert_array_equal(spread, np.ptp(patch, axis=2))

    def test_utf16_candidate_keeps_adjacent_words_across_boundaries(self):
        from text_people import WORD, relevant_words
        text = "🎨 one two Sara Vega three four"
        units = [0]
        for char in text:
            units.append(units[-1] + 1 + (ord(char) > 65535))
        start = units[text.index("Sara")]
        words = list(WORD.finditer(text))
        self.assertEqual(relevant_words(words, units, [(start, start + 9)]), {2, 3, 4, 5})

    def test_sparse_windows_keep_both_overlapping_observations(self):
        from types import SimpleNamespace
        from unittest.mock import Mock
        from text_people import person_ranges
        windows = [SimpleNamespace(ids=[0,1,2,3], word_ids=ids, attention_mask=[1]*4)
                   for ids in ([0,1,2,3], [3,4,5,6], [6,7,8,9])]
        windows[0].overflowing = windows[1:]
        model = Mock(person=[1,2])
        model.tokenizer.encode.return_value = windows[0]
        model.session.run.return_value = [np.zeros((1,4,5))]
        person_ranges(model, "a b c d e f g h i j", [(2,5)])
        self.assertEqual(model.session.run.call_count, 2)

    def test_name_reuse_requires_exact_context_and_respects_budget(self):
        from types import SimpleNamespace
        from unittest.mock import Mock
        from people import People

        model = People()
        model.session = Mock()
        model.person = [1, 2]
        model.tokenizer = Mock()
        model.tokenizer.encode.return_value = SimpleNamespace(
            ids=[0, 1, 2, 3], attention_mask=[1]*4, word_ids=[None, 0, 1, None])
        model.session.run.return_value = [np.zeros((1, 4, 3))]
        cache = {}

        def row(last):
            return [{"text": "Ada"}, {"text": last}]

        original = row("Hill")
        self.assertEqual(model.score([original], cache)[0], "model")
        final = [row("Hill"), row("Hall")]
        self.assertEqual(model.score(final, cache)[0], "model")
        self.assertEqual(final[0], original)
        self.assertEqual(model.session.run.call_count, 2)
        repeated = [row("Hill") for _ in range(513)]
        self.assertEqual(model.score(repeated, cache)[0], "partial")
        self.assertIn("person", repeated[511][0])
        self.assertNotIn("person", repeated[512][0])
        self.assertEqual(model.session.run.call_count, 2)

    def test_profile_rereads_are_bounded_and_do_not_mutate_the_page(self):
        from ocr import profile_rereads
        from unittest.mock import Mock
        import copy
        page, latin = Mock(), Mock()
        gray = np.zeros((150, 250), dtype=np.uint8)
        def word(text, x, conf):
            return dict(text=text, x=x, right=x+60, y=20, bottom=34, conf=conf)
        rows = [[word("Handle:", 3, 90), word("тест345", 70, 45)] for _ in range(9)]
        saved = copy.deepcopy(rows)
        with patch("ocr.read_lines", return_value=[]) as read:
            profile_rereads(rows, gray, page, latin)
            self.assertEqual(read.call_count, 6)
            self.assertEqual(saved, rows)
            read.reset_mock()
            profile_rereads([[word("Hello", 4, 80), word("world", 68, 90)]], gray, page, latin)
            read.assert_not_called()
        with patch("ocr.read_lines", side_effect=RuntimeError("fixture")):
            with self.assertRaises(RuntimeError):
                profile_rereads(rows, gray, page, latin)
        page.SetPageSegMode.assert_called_with(page.GetPageSegMode.return_value)

    def test_screenshot_does_not_reuse_another_requests_names(self):
        from ocr import ImageScanner
        from unittest.mock import Mock

        scanner = ImageScanner()
        model = Mock(unavailable=False)
        model.score.return_value = ("model", 0, 0)
        for _ in range(2):
            scanner.request(fixture(), model)
        caches = [call.args[1] for call in model.score.call_args_list]
        self.assertEqual(len(caches), 4)
        self.assertIs(caches[0], caches[1])
        self.assertIs(caches[2], caches[3])
        self.assertIsNot(caches[1], caches[2])

    def test_grayscale_handoff_matches_pillow_on_strided_crops(self):
        from ocr import read_lines
        readers = Readers()
        for dark in (False, True):
            gray = cv2.imdecode(np.frombuffer(fixture(dark), np.uint8), cv2.IMREAD_GRAYSCALE)
            crop = gray[8:293, 11:826]
            self.assertFalse(crop.flags.c_contiguous)
            actual = read_lines(readers.page, crop, crop.shape)
            self.assertTrue(actual)
            class PillowReader:
                def SetImageBytes(self, data, width, height, channels, stride):
                    readers.page.SetImage(Image.fromarray(crop))

                def SetSourceResolution(self, dpi):
                    pass

                def __getattr__(self, name):
                    return getattr(readers.page, name)

            expected = read_lines(PillowReader(), crop, crop.shape)
            self.assertTrue(actual == expected)

    def test_contact_batch_preserves_priority_and_recovers_from_reader_error(self):
        readers = Readers()
        boxes = [(i, 2, 80, 14) for i in range(7)]
        def recognize(engine, gray, box):
            return box[0]
        with patch("ocr.contact_rows", side_effect=recognize):
            self.assertEqual(readers.contact_batch(None, boxes), list(range(7)))
            with patch.object(readers, "_other_contacts", side_effect=RuntimeError):
                self.assertEqual(readers.contact_batch(None, boxes), list(range(7)))

    def test_empty(self):
        black = np.zeros((100, 100, 3), np.uint8)
        gray, ready = preprocess(black)
        self.assertEqual(ready.shape, gray.shape)
        self.assertTrue(np.all(gray == 255))


if __name__ == "__main__":
    unittest.main()

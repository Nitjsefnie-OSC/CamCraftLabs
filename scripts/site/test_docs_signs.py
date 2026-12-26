"""Tests that the right-to-left guides keep signs, ranges, points, code words and units in order (docs_signs.py, #768).

Provenance: our own tests. They read the marks in the page; docs-signs-test.mjs measures what a browser draws.
"""

import re
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import docs_lib as dl  # noqa: E402
import docs_signs as sg  # noqa: E402

WORDS = {"ar": ("عند", "تدور"), "he": ("ציר", "נע"), "fa": ("محور", "است")}
# Each is one run: a browser draws it in another order without the mark.
ONE_RUN = (
    "-0.375", "\u22121", "+0.5", "\u00b1200", "\u00b10.02 mm", "+/-180", "-360000",  # minus, plus, plus-minus
    "1,000+", "-90..90", "-45..225 deg", "1\u20135", "0-9", "10-25 GB", "50\u20139000 rpm", "0.0001-0.0005 mm",  # ranges
    "+X", "-Z", "X+", "X-", "+X, -Y, +Z",  # an axis with its side
    "(-20, 0)", "(-20, 0) / (20, 0)", "-0.5, -0.16", "-1.00, 0", "1, 0, 0", "0 / 0 / 90",  # points, directions, angles
    "1/8 in", "3/4 in", "1/5", "3+1", "4x2", "6 x 2 x 1.5", "100 \u00d7 60 \u00d7 20 mm",  # fractions and sizes
    "0.680 in", "0.5 mm", "100 mm/s", "8 in/min", "45\u00b0", "-5%", "90 deg", "1 000 mm",  # units
)
# A browser has the order of these right by itself; a mark on them is allowed, a mark inside them is not.
WHOLE = ("G43 H1", "G54", "G54 X0", "X0 Y-21", "G53 G0 Z0", "A-90", "G54\u2013G59", "G05.1 Q1", "M30", "T12", "Ra 0.35 \u00b5m",
         "A -90", "G41/G42", "G2/G3")


def runs(html: str, lang: str = "ar") -> list[str]:
    return re.findall(r'<bdi dir="ltr">(.*?)</bdi>', sg.put(html, lang))


class SignTests(unittest.TestCase):
    def test_every_right_to_left_language_is_in(self):
        self.assertEqual(set(WORDS), set(dl.RTL))
        self.assertEqual(set(sg.LANGS), set(dl.RTL))

    def test_a_text_that_a_browser_turns_is_one_run(self):
        for lang, (before, after) in WORDS.items():
            for text in ONE_RUN:
                with self.subTest(lang=lang, text=text):
                    self.assertEqual(runs(f"<p>{before} {text} {after}</p>", lang), [text])
                    self.assertEqual(runs(f"<td>{text}</td>", lang), [text])

    def test_code_words_are_never_cut(self):
        for lang, (before, after) in WORDS.items():
            for text in WHOLE:
                with self.subTest(lang=lang, text=text):
                    self.assertIn(runs(f"<p>{before} {text} {after}</p>", lang), ([], [text]))

    def test_a_number_in_a_code_mark_keeps_its_unit_and_its_range(self):
        for lang, (before, after) in WORDS.items():
            for text in ("<code>0.30</code> mm", "<code>1</code>\u2013<code>1000</code>", "<code>G54</code>-<code>G59</code>",
                         "<code>G41</code> / <code>G42 H&lt;n&gt;</code>"):
                with self.subTest(lang=lang, text=text):
                    self.assertEqual(runs(f"<p>{before} {text} {after}</p>", lang), [text])

    def test_a_sign_directly_after_a_letter_of_the_language(self):
        self.assertEqual(runs("<p>عند -1 و-0.375 وبين +Xو-Z</p>"), ["-1", "-0.375", "+X", "-Z"])

    def test_a_hebrew_prefix_is_not_a_minus(self):
        self.assertEqual(runs("<p>ב-0.5 mm</p>", "he"), ["0.5 mm"])
        self.assertEqual(runs("<p>ב--0.5 mm</p>", "he"), ["-0.5 mm"])
        self.assertEqual(sg.put("<p>ל-12 כלים</p>", "he"), "<p>ל-12 כלים</p>")

    def test_a_run_ends_at_a_sentence_and_at_a_bracket_of_the_sentence(self):
        self.assertEqual(runs("<p>عند -0.5 mm. X- نص</p>"), ["-0.5 mm", "X-"])
        self.assertEqual(runs("<p>نص (2D Pocket), 2D Adaptive نص</p>"), ["2D Pocket", "2D Adaptive"])
        self.assertEqual(runs("<p>نص (نص 5 mm) نص</p>"), ["5 mm"])

    def test_other_text_stays(self):
        for html in ("<p>من 3 إلى 12 و0.250</p>", "<p>0.250, 0.170, 0.145 نص</p>", "<p>Tormach نص</p>", "<p>&#39;نص&#39;</p>",
                     '<p><a href="../a-1/#p-2">نص</a></p>', "<pre>G0 X-1</pre>", "<p><code>-0.5</code></p>",
                     "<p><code>0.5</code> نص</p>", '<bdi dir="rtl">-1</bdi>'):
            with self.subTest(html=html):
                self.assertEqual(sg.put(html, "ar"), html)

    def test_no_text_is_lost_and_no_other_language_changes(self):
        html = ('<h2 id="a-1">من -1 إلى 3</h2>\n<p>A <strong>-90..90</strong> / <code>-2</code> mm &lt;tool&gt; &amp; &quot;X-&quot; '
                "&#8206;5 (6 mm) [7] 1/8&nbsp;in\u2026</p>")
        for lang in dl.RTL:
            self.assertEqual(re.sub(r"</?bdi[^>]*>", "", sg.put(html, lang)), html)
        self.assertEqual(sg.put(html, "de"), html)

    def test_a_character_that_the_builder_uses_itself_is_an_error(self):
        with self.assertRaises(dl.DocsError):
            sg.put("<p>\ue001 نص</p>", "ar")


if __name__ == "__main__":
    unittest.main()

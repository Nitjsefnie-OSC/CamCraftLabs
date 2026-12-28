"""Tests of the picture at the top of each tool page (CamCraftLabs#1490).

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No network and no tool is run: the tool answers are the fixtures below, in the shape the real
commands and the site-hero command give. The pictures they make are checked for the words of the
real answer, for the sketch drawn to the computed sizes, and for what goes into the pages.
"""

import json
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import heroes  # noqa: E402

# The shape of the nc-lint JSON answer for the seeded example, fanuc-0if-mc (one finding of two).
NC = {
    "schema_version": 1,
    "findings": [
        {
            "rule_id": "FANUC-0IF-MC-01",
            "severity": "will_fail",
            "what": "no decimal point: X55",
            "location": {"file": "crates/nclint-web/web/example.nc", "line": 5,
                         "block": "G01 X55 Y10. F200."},
            "why": {"source": {"document": "D74F-0210-PB11-02.1-2018", "page": 98}},
        }
    ],
}
# The shape of the post checker JSON the page reads (one error and one warning of the example).
POST = {
    "findings": [
        {"line": 10, "block": "G2 X1 Y0 I0.6 J0", "check": "arc-radius", "severity": "warning",
         "message": "radii differ", "cite": {"source": "Tormach UM10564", "page": 173}},
        {"line": 12, "block": "G83 X2 Y0 Z-0.5 R0.1 F5", "check": "cycle-words", "severity": "error",
         "message": "G83 with no Q given in this cycle run",
         "cite": {"source": "Tormach Knowledge Base: Programming - 1100MX", "page": 18}},
    ],
}
# The shape of the site-hero formulas answer for scallop-height with R = 5 and s = 6.
FORM = {
    "info": {
        "id": "scallop-height",
        "title": "Cusp height from stepover (ball end, flat floor)",
        "relation": "h = R - sqrt(R^2 - (s/2)^2)",
        "source": "Qu, Xiuzhi; Stucker, Brent E. (2001)",
        "page": "4",
    },
    "compute": {"ok": True, "id": "scallop-height",
                "results": [{"sym": "h", "label": "cusp (scallop) height", "unit": "mm", "value": 1.0}]},
}
PAGE = ('<!doctype html>\n<html><head><title>t</title></head>\n<body>\n<h1>tool</h1>\n'
        "<p class=\"lead\">lead</p>\n<section>\n<label>x</label>\n</section>\n</body></html>\n")
HOME = ('<html><head><title>CamCraft Labs</title></head><body><ul class="tool-list">\n'
        '<li><a class="tool" href="nclint-web/">nc-lint</a></li>\n'
        '<li><a class="tool" href="postcheck-web/">Post checker</a></li>\n'
        '<li><a class="tool" href="formulas-web/">Formulas</a></li>\n'
        '<li><a class="tool" href="machinability/">Machinability</a></li>\n'
        '<li><a class="tool" href="moldability/">Moldability</a></li>\n'
        "</ul></body></html>\n")
RENDER_PAGE = ('<html><head><title>machinability: p.brep.json</title></head><body>'
               '<h2>Pictures</h2>\n'
               '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 440" width="640" height="440" '
               'role="img" aria-label="p.brep.json seen from the Iso view, 3 finding(s) marked">'
               "<rect/></svg>\n<svg viewBox=\"0 0 10 10\"><rect/></svg></body></html>\n")


class TextHeroes(unittest.TestCase):
    def test_nc_lint_hero_shows_the_line_and_the_finding(self):
        hero = heroes.nclint_hero(NC)
        self.assertIn("G01 X55 Y10. F200.", hero)
        self.assertIn(">5</span>", hero)
        self.assertIn("Will fail", hero)
        self.assertIn("no decimal point: X55", hero)
        self.assertIn("D74F-0210-PB11-02.1-2018 p.98", hero)
        self.assertIn('class="labs-hero"', hero)
        self.assertIn("<figcaption>", hero)

    def test_postcheck_hero_shows_the_refused_block_with_the_manual_page(self):
        hero = heroes.postcheck_hero(POST)
        self.assertIn("G83 X2 Y0 Z-0.5 R0.1 F5", hero)  # the error, not the warning before it
        self.assertNotIn("G2 X1 Y0", hero)
        self.assertIn("G83 with no Q given in this cycle run", hero)
        self.assertIn("Tormach Knowledge Base: Programming - 1100MX p.18", hero)

    def test_postcheck_hero_needs_an_error(self):
        with self.assertRaises(heroes.HeroError):
            heroes.postcheck_hero({"findings": [POST["findings"][0]]})

    def test_formulas_hero_shows_the_formula_and_the_computed_result(self):
        hero = heroes.formulas_hero(FORM["info"], FORM["compute"])
        self.assertIn("h = R - sqrt(R^2 - (s/2)^2)", hero)
        self.assertIn("R = 5 mm, s = 6 mm", hero)
        self.assertIn("h = 1 mm", hero)
        self.assertIn("Qu, Xiuzhi; Stucker, Brent E. (2001), p.4", hero)

    def test_formulas_hero_needs_a_computed_result(self):
        with self.assertRaises(heroes.HeroError):
            heroes.formulas_hero(FORM["info"], {"ok": False, "error": "R must be > 0"})

    def test_sketch_is_drawn_to_the_computed_sizes(self):
        svg = heroes.sketch_svg(5, 6, 1)
        k = 12.0
        self.assertIn('viewBox="0 0 252 156"', svg)  # everything inside the box
        self.assertIn("h = 1 mm", svg)
        self.assertIn("s = 6 mm", svg)
        self.assertIn("R = 5 mm", svg)
        # The cusp mark stands h*k above the floor, and the balls have radius r*k.
        self.assertIn(f'y2="{140.0 - 1 * k:g}"', svg)
        self.assertIn(f"A {5 * k:g} {5 * k:g}", svg)
        for x in (44, 104, 116, 140, 176, 236):  # every coordinate inside the viewBox
            self.assertLessEqual(x, 252)


class PartHeroes(unittest.TestCase):
    def test_part_hero_takes_the_first_svg_and_names_the_part(self):
        hero = heroes.part_hero(RENDER_PAGE, "p.brep.json", "the part", "the part", "caption")
        self.assertIn('aria-label="the part seen from the Iso view, 3 finding(s) marked"', hero)
        self.assertNotIn("p.brep.json", hero)
        self.assertNotIn('width="640"', hero)  # the CSS gives the size
        self.assertNotIn("w3.org", hero)  # an SVG in HTML needs no namespace; the page names no other host
        self.assertIn("<rect/></svg>", hero)  # the first SVG only, not the second
        self.assertIn("<figcaption>caption</figcaption>", hero)

    def test_part_hero_needs_its_svg(self):
        with self.assertRaises(heroes.HeroError):
            heroes.part_hero("<html><body>no svg</body></html>", "p.brep.json", "n", "l", "c")

    def test_part_hero_needs_the_input_it_names(self):
        with self.assertRaises(heroes.HeroError):
            heroes.part_hero(RENDER_PAGE, "other.brep.json", "n", "l", "c")

    def test_thumbs_of_the_program_pages_are_short(self):
        for thumb in (heroes.nclint_thumb(NC), heroes.postcheck_thumb(POST)):
            self.assertIn('viewBox="0 0 240 52"', thumb)
            for text in thumb.split("<text")[1:]:
                words = text.split(">")[1].split("<")[0]
                self.assertLessEqual(len(words) * 6.6 + 6, 240)  # monospace 11px fits the box


class IntoPages(unittest.TestCase):
    def test_inject_goes_before_the_first_section(self):
        out = heroes.inject(PAGE, "<figure>x</figure>", "tool")
        self.assertLess(out.index("<figure>"), out.index("<section"))
        self.assertIn("<p class=\"lead\">lead</p>", out)

    def test_inject_replaces_an_earlier_hero(self):
        hero_x = '<figure class="labs-hero">x</figure>'
        hero_y = '<figure class="labs-hero">y</figure>'
        once = heroes.inject(PAGE, hero_x, "tool")
        twice = heroes.inject(once, hero_y, "tool")
        self.assertEqual(once.replace(hero_x, hero_y), twice)
        self.assertEqual(1, twice.count("<figure"))

    def test_inject_needs_a_section(self):
        with self.assertRaises(heroes.HeroError):
            heroes.inject("<html><body>no section</body></html>", "<figure/>", "tool")

    def test_home_thumb_goes_at_the_start_of_the_line(self):
        out = heroes.home_thumb(HOME, "nclint-web/", "<svg class=\"labs-thumb\"></svg>")
        self.assertIn('<li><svg class="labs-thumb"></svg><a class="tool" href="nclint-web/"', out)

    def test_home_thumb_needs_one_link(self):
        with self.assertRaises(heroes.HeroError):
            heroes.home_thumb(HOME, "support/", "<svg/>")
        with self.assertRaises(heroes.HeroError):
            heroes.home_thumb(HOME + '<li><a class="tool" href="nclint-web/">x</a></li>',
                              "nc-lint-web/", "<svg/>")

    def test_link_css_is_added_once(self):
        once = heroes.link_css(PAGE)
        self.assertIn(f'<link rel="stylesheet" href="{heroes.CSS_NAME}">', once)
        self.assertEqual(once, heroes.link_css(once))


class Check(unittest.TestCase):
    def write_site(self, root: Path) -> None:
        for tool in heroes.TOOLES:
            folder = root / tool
            folder.mkdir(parents=True)
            page = heroes.link_css(heroes.inject(PAGE, '<figure class="labs-hero">x</figure>', tool), "../")
            (folder / "index.html").write_text(page, encoding="utf-8")
        html = heroes.link_css(HOME)
        for tool in heroes.TOOLES:
            html = heroes.home_thumb(html, f"{tool}/", '<svg class="labs-thumb"/>')
        (root / "index.html").write_text(html, encoding="utf-8")
        (root / heroes.CSS_NAME).write_text("/* x */", encoding="utf-8")

    def test_a_complete_site_has_no_problem(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            self.write_site(root)
            self.assertEqual([], heroes.check(root))

    def test_a_missing_picture_is_a_problem(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            self.write_site(root)
            (root / "nclint-web" / "index.html").write_text(PAGE, encoding="utf-8")
            (root / heroes.CSS_NAME).unlink()
            html = (root / "index.html").read_text(encoding="utf-8").replace(
                '<svg class="labs-thumb"/>', "", 1)
            (root / "index.html").write_text(html, encoding="utf-8")
            bad = heroes.check(root)
            self.assertTrue(any("nclint-web" in b for b in bad))
            self.assertTrue(any(heroes.CSS_NAME in b for b in bad))
            self.assertTrue(any("small pictures" in b for b in bad))


if __name__ == "__main__":
    unittest.main()

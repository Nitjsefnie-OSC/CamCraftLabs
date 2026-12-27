# Provenance: checks the agent translations of the product terms, data/glossary/<lang>-products-agent.tsv (CamCraftLabs#756); our own code.
import os
import re
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import camcraft_terms  # noqa: E402
import termbase as tb  # noqa: E402

AGENT_FILE = re.compile(r'^([a-z]{2}(?:-CN)?)-products-agent\.tsv$')
# the tag names the model that gave the word (CamCraftLabs#1430: not only claude models write rows)
SOURCE = re.compile(r'^agent [a-z0-9][a-z0-9-]* \d{4}-\d{2}-\d{2}$')


def files():
    return {m.group(1): tb.tsv(os.path.join(tb.GLOSSARY, m.group(0)))
            for m in map(AGENT_FILE.match, sorted(os.listdir(tb.GLOSSARY))) if m}


class ProductAgentTerms(unittest.TestCase):
    def setUp(self):
        self.terms = tb.tsv(os.path.join(tb.GLOSSARY, 'terms-products.tsv'))
        self.files = files()
        self.assertTrue(self.files)

    def test_each_file_has_every_product_term_once_in_order(self):
        want = [(t['rank'], t['term'], t['meaning']) for t in self.terms]
        for lang, cells in self.files.items():
            self.assertEqual([(c['rank'], c['term'], c['meaning']) for c in cells], want, lang)
            self.assertEqual({c['language'] for c in cells}, {lang})

    def test_a_row_names_the_model_and_claims_no_source(self):
        for lang, cells in self.files.items():
            for c in cells:
                name = lang + ' ' + c['term']
                self.assertRegex(c['source'], SOURCE, name)
                self.assertIn(c['confidence'], {'agent', 'agent-doubt'}, name)
                self.assertTrue(c['native_term'] and len(c['native_term']) <= 60, name + ': a term, not a text')
                self.assertNotRegex(c['native_term'], r'[?|;]|^\s|\s$', name)

    def test_a_word_in_another_script_has_no_english_left_in_it(self):
        """Half a translation (`円弧 milling`) is no word. Short codes (EDM, CNC, 3D) may stay in Latin letters."""
        for lang in ('ar', 'bg', 'hi', 'ja', 'ko', 'ru', 'uk', 'zh-CN'):
            for c in self.files[lang]:
                self.assertNotRegex(c['native_term'], r'[A-Za-z]{4,}', lang + ' ' + c['term'])

    def test_circular_milling_is_built_on_the_word_for_milling(self):
        """The first words for it held stems that no such language has (fi `fyyläys`, nl `vraaien`) (CamCraftLabs#1430)."""
        stems = {'bg': 'фрезоване', 'cs': 'frézování', 'da': 'fræsning', 'fi': 'jyrsintä', 'hu': 'marás', 'ja': 'フライス加工',
                 'ko': '밀링', 'nl': 'frezen', 'no': 'fresing', 'ro': 'frezare', 'sv': 'fräsning', 'tr': 'frezeleme', 'zh-CN': '铣削'}
        for lang, stem in stems.items():
            word = next(c['native_term'] for c in self.files[lang] if c['term'] == 'circular milling')
            self.assertIn(stem, word, lang)
            own = {r['native_term'] for r in tb.language_rows(tb.GLOSSARY, lang) if r['term'] == 'milling'}
            self.assertIn(stem, own, lang + ': the stem is the glossary\'s own word')

    def test_one_word_for_two_product_terms_is_said_in_a_note(self):
        """German `Speiser` is both riser and feeder. A translator must see that, or two terms read as one."""
        for lang, cells in self.files.items():
            words = {}
            for c in cells:
                words.setdefault(c['native_term'].lower(), []).append(c)
            for same in words.values():
                if len(same) > 1:
                    self.assertTrue(any('the same' in c['note'] for c in same), (lang, [c['term'] for c in same]))

    def test_an_agent_row_is_last_and_never_hides_a_sourced_row(self):
        for kind, conf in (('books', 'low'), ('solidcraft', 'app UI string'), ('native-review', 'unsure')):
            sourced = {'origin': kind, 'confidence': conf}
            agent = {'origin': 'agent', 'confidence': 'agent'}
            self.assertEqual(sorted([agent, sourced], key=tb.order), [sourced, agent])
        rows = tb.language_rows(tb.GLOSSARY, 'de')
        gate = [r for r in rows if r['term'] == 'gate']
        self.assertTrue(gate)
        self.assertEqual((gate[-1]['native_term'], gate[-1]['origin']), ('Anschnitt', 'agent'))
        self.assertTrue(all(r['origin'] != 'agent' for r in gate[:-1]))

    def test_no_agent_term_reaches_a_camcraft_proposal(self):
        own = {t['term'] for t in self.terms}
        for lang in self.files:
            self.assertEqual(own & set(camcraft_terms.resolve(tb.GLOSSARY, lang)), set(), lang)


if __name__ == '__main__':
    unittest.main()

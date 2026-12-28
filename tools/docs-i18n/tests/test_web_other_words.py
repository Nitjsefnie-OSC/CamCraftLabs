# Provenance: tests that a word of the web pass of 2026-12-27 does not make another right word an error; our own text (CamCraftLabs#756).
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from glossary import Glossary, uses  # noqa: E402

FOLDER = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', 'data', 'glossary')

# Terms that the check looks for: language, term, English text, a right translation that must not be reported.
RIGHT = [
    ('nl', 'through', 'Drill a through hole.', 'Boor een doorgaand gat.'),
    ('nl', 'through', 'Drill a through hole.', 'Boor een doorlopend gat.'),
    ('sv', 'blind', 'The hole is blind.', 'Hålet är ej genomgående.'),
    ('sv', 'blind', 'The hole is blind.', 'Hålet är icke genomgående.'),
    ('sv', 'blind', 'The hole is blind.', 'Hålet är ett bottenhål.'),
    ('sv', 'nesting', 'Sheet nesting', 'Nästling på plåt'),
    ('sv', 'wire EDM', 'Mount a wire EDM machine.', 'Montera en trådgnistmaskin.'),
    ('ro', 'start point', 'Pick the start point.', 'Alegeți punctul de pornire.'),
    ('ro', 'start point', 'Pick the start point.', 'Alegeți punctul de start.'),
    ('fr', 'setup sheet', 'Print the setup sheet.', 'Imprimez la fiche de réglage.'),
    ('fr', 'setup sheet', 'Print the setup sheet.', 'Imprimez la feuille de réglage.'),
    ('ja', 'wire EDM', 'Wire EDM', 'ワイヤー放電加工'),
    ('ja', 'wire EDM', 'Wire EDM', 'ワイヤ放電加工'),
    ('ja', 'soft jaws', 'Cut the soft jaws.', 'ソフトジョーを切削します。'),
]

# Terms that the check does not look for in a text yet: language, term, the word that was read, another right word.
# The card of the term must not tell the translator to use the first one only.
NOT_ALONE = [
    ('nl', '5-axis', 'vijfassig', '5-assig'), ('nl', 'punch', 'pons', 'stempel'),
    ('sv', 'sprue', 'nedlopp', 'ingöt'), ('sv', 'parting line', 'formdelningslinje', 'delningslinje'),
    ('sv', 'stainless', 'rostfritt stål', 'rostfri'), ('sv', 're-clamp', 'omspänning', 'spänna om'),
    ('sv', 'T-slot cutter', 'T-spårsfräs', 'T-spårfräs'), ('sv', 'abrasive', 'abrasivt medel', 'abrasiv'),
    ('sv', 'punch', 'stans', 'stämpel'),
    ('ro', 'runner', 'canal de curgere', 'canal de distribuție'),
    ('ro', 'injection molding', 'injectare în matriță', 'injectare'), ('ro', 'junction', 'îmbinare', 'intersecție de pereți'),
    ('ro', 'full thread', 'filet cu spire complete', 'filet complet'), ('ro', 'punch', 'poanson', 'a perfora'),
    ('fr', 'runner', 'canal secondaire', 'canal de coulée'), ('fr', 'sprue', 'carotte', 'trou de coulée'),
    ('fr', 'clearance hole', 'trou de passage pour vis', 'trou de passage'),
    ('fr', 'sinker EDM', 'électroérosion par enfonçage', 'électro-érosion par enfonçage'),
    ('fr', 'punch', 'poinçon', 'percer'),
    ('es', 'waterjet', 'corte por chorro de agua abrasivo', 'corte por chorro de agua'),
    ('es', 'coordinate rotation', 'giro del sistema de coordenadas', 'giro de coordenadas'),
    ('es', 'punch', 'punzón', 'perforar'),
    ('de', 'incremental', 'Kettenmaß', 'inkremental'), ('de', 'punch', 'Stempel', 'lochen'),
    ('ja', 'core pin', '中子ピン', 'コアピン'), ('ja', 'sinker EDM', '形彫り放電加工', '形彫放電加工'),
    ('ja', 'draft angle', '抜き勾配', '抜勾配'), ('ja', 'rotational molding', '回転成形法', '回転成形'),
    ('ja', 'silicone mold', 'シリコーン型', 'シリコン型'), ('ja', 'two-plate mold', 'ツープレート金型', '2プレート金型'),
    ('ja', 'three-plate mold', 'スリープレート金型', '3プレート金型'), ('ja', 'ejector pin', 'エジェクタピン', 'エジェクターピン'),
    ('ja', 'sprue', 'スプルー', '湯口'), ('ja', 'pouring basin', '湯溜り', '湯溜まり'),
    ('ja', 'riser', '押湯', '押し湯'), ('ja', 'feeder', '押湯', '押し湯'), ('ja', 'hardening', '焼入れ', '焼き入れ'),
    ('ja', 'waterjet cutting', 'ウォータージェット切断', 'ウォータジェット切断'), ('ja', 'punch', 'パンチ', '打ち抜く'),
    ('zh-CN', 'draft angle', '起模斜度', '拔模斜度'), ('zh-CN', 'injection molding', '注塑成型', '注塑'),
    ('zh-CN', 'silicone mold', '硅胶模具', '硅胶模'), ('zh-CN', 'snap fit', '卡扣连接', '卡扣'),
    ('zh-CN', 'T-slot cutter', 'T型槽铣刀', 'T形槽铣刀'), ('zh-CN', 'incremental', '增量坐标', '增量'),
    ('zh-CN', 'punch', '冲头', '冲孔'),
]


class WebOtherWords(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.made = {lang: Glossary(FOLDER, lang) for lang in {r[0] for r in RIGHT + NOT_ALONE}}

    def test_a_right_translation_is_not_reported(self):
        for lang, term, english, native in RIGHT:
            with self.subTest(lang=lang, term=term, text=native):
                g = self.made[lang]
                self.assertIn(term, g.find(english), 'the sentence has to use the term')
                self.assertNotIn(term, g.violations(english, native, []))

    def test_a_card_does_not_give_one_of_two_right_words_as_the_only_one(self):
        for lang, term, word, other in NOT_ALONE:
            with self.subTest(lang=lang, term=term, word=word):
                e = self.made[lang].entries[term]
                self.assertIn(word, e.words + e.hints, 'the record stays')
                self.assertFalse(uses(other, word, lang), 'the pair shows nothing: the check takes both')
                self.assertTrue(not e.words or any(uses(other, w, lang) for w in e.words))


if __name__ == '__main__':
    unittest.main()

"""Tests that the parts of the corpus run are the whole of it, each design once. Original code."""
import contextlib
import copy
import io
import json
import os
import re
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import corpus_shards as shards  # noqa: E402

CI = os.path.join(HERE, "..", "..", "..", ".github", "workflows", "ci.yml")
NAMES = [f"d{k}.sc" for k in range(9)]
SECONDS = {"d3.sc": 900, "d1.sc": 500, "d7.sc": 400}
# d3 has 7 groups; its 3 pieces change the first 5.
CONFIG = {"expected_count": 9, "in_pieces": {"d3.sc": [2, 2, 1]},
          "expected": [{"design": "d3.sc", "result": "incomplete", "because": "groups not run"}]}
GOOD = [f"g{k}" for k in range(7)]


def row(unit):
    out = {"design": unit[0], "result": "nothing", "failures": [], "limits": [], "moves": []}
    if unit[2] > 1:
        tried = shards.share(GOOD, unit, [2, 2, 1])
        out.update(piece=unit[1:], good=GOOD, tried=tried, inputs=9, groups=8, ticked=8, applied=7, returns=len(tried),
                   refused=0, not_run=8 - len(tried), changed={"ok": len(tried), "fail": 0},
                   seconds=10.0 * unit[1], result="incomplete")
        if unit[1] == 1:
            out["button_ok"] = True
    return out


def reports(count=3):
    """The reports of a good run in `count` parts."""
    found = shards.units(CONFIG, NAMES)
    return [{"repository": "r", "commit": "0123456789", "solidcraft_cli": "cli", "count": len(NAMES),
             "found": found, "shard": k + 1, "shards": count, "designs": [row(u) for u in part]}
            for k, part in enumerate(shards.deal(found, count, SECONDS))]


class Deal(unittest.TestCase):
    found = shards.units(CONFIG, NAMES)

    def test_each_unit_is_in_one_part_for_every_number_of_parts(self):
        for count in range(1, 14):
            parts = shards.deal(self.found, count, SECONDS)
            self.assertEqual(len(parts), count)
            self.assertEqual(sorted(u for part in parts for u in part), sorted(self.found))

    def test_a_new_design_lands_in_a_part_without_a_list(self):
        found = shards.units(CONFIG, [*NAMES, "new.sc"])
        parts = shards.deal(found, 3, SECONDS)
        self.assertEqual(sum(["new.sc", 1, 1] in part for part in parts), 1)

    def test_the_long_ones_are_apart(self):
        for part in shards.deal(self.found, 3, SECONDS):
            self.assertEqual(sum(u[0] == "d3.sc" for u in part), 1)

    def test_a_part_is_k_of_n(self):
        self.assertEqual(shards.parse("2/4"), (2, 4))
        for text in ("0/4", "5/4", "4", "a/b", "", "-1/4", "1/"):
            with self.assertRaises(SystemExit):
                shards.parse(text)

    def test_the_pieces_share_the_groups_and_a_whole_design_has_all(self):
        for sizes in ([1, 1], [2, 2, 1], [1, 4, 2], [3, 0, 1], [5, 6], [1] * 9):
            got = [shards.share(GOOD, ["d", k + 1, len(sizes)], sizes) for k in range(len(sizes))]
            self.assertEqual(sorted(g for part in got for g in part), GOOD[:sum(sizes)])
            if sum(sizes) <= len(GOOD):
                self.assertEqual([len(part) for part in got], sizes)
        self.assertEqual(shards.share(GOOD, ["d", 1, 1], None), GOOD)

    def test_the_seconds_may_be_of_each_piece(self):
        parts = shards.deal(self.found, 3, {**SECONDS, "d3.sc": [900, 900, 600]})
        self.assertEqual([sum(u[0] == "d3.sc" for u in part) for part in parts], [1, 1, 1])
        self.assertEqual(sum(len(p) for p in shards.deal(self.found, 3, {"d3.sc": [900]})), len(self.found))


class Whole(unittest.TestCase):
    def found(self, change, config=CONFIG):
        r = copy.deepcopy(reports())
        change(r)
        return shards.problems(r, config) + (shards.merged(r, config)[1] if r else [])

    @staticmethod
    def piece(r, k):
        return next(x for part in r for x in part["designs"] if x.get("piece") == [k, 3])

    def test_a_whole_run_has_no_problem(self):
        self.assertEqual(self.found(lambda r: None), [])

    def test_a_missing_or_doubled_part_is_found(self):
        self.assertTrue(self.found(lambda r: r.pop()))
        self.assertTrue(self.found(lambda r: r.append(r[0])))
        self.assertTrue(self.found(lambda r: r.clear()))

    def test_a_unit_that_ran_twice_never_or_is_unknown_is_found(self):
        self.assertIn("runs 0 times", "".join(self.found(lambda r: r[0]["designs"].pop())))
        self.assertIn("runs 2 times", "".join(self.found(lambda r: r[1]["designs"].append(r[0]["designs"][-1]))))
        self.assertIn("not in the checkout", "".join(self.found(lambda r: r[0]["designs"].append(row(["x", 1, 1])))))

    def test_a_group_that_a_piece_did_not_change_or_two_did_is_found(self):
        self.assertIn("changed 0 times", "".join(self.found(lambda r: self.piece(r, 2)["tried"].pop())))
        self.assertIn("changed 2 times", "".join(self.found(lambda r: self.piece(r, 2)["tried"].append("g0"))))
        self.assertTrue(self.found(lambda r: self.piece(r, 2)["tried"].append("g6")))
        self.assertTrue(self.found(lambda r: self.piece(r, 2).pop("tried")))
        self.assertTrue(self.found(lambda r: self.piece(r, 2).update(good=GOOD[:6])))
        self.assertTrue(self.found(lambda r: self.piece(r, 1).pop("button_ok")))

    def test_fewer_groups_than_the_config_wants_are_found(self):
        more = {**CONFIG, "in_pieces": {"d3.sc": [3, 3, 2]}}
        self.assertIn("7 groups to change, not 8", "".join(self.found(lambda r: None, more)))

    def test_other_pieces_than_the_config_has_are_found(self):
        self.assertIn("the list of units is not the config's",
                      self.found(lambda r: None, {**CONFIG, "in_pieces": {"d3.sc": [3, 2]}}))

    def test_a_failure_in_one_piece_fails_the_whole(self):
        failure = {"parameter": "p", "inputs": [], "step": "change", "why": "does not return"}
        self.assertIn("does not return", "".join(self.found(lambda r: self.piece(r, 3)["failures"].append(failure))))

    def test_parts_of_different_runs_are_found(self):
        for key in shards.SAME:
            self.assertTrue(shards.problems([{**r, **({key: None} if k else {})} for k, r in enumerate(reports())],
                                            CONFIG), key)

    def test_the_count_of_the_config_holds(self):
        self.assertEqual(self.found(lambda r: None, {**CONFIG, "expected_count": 10}),
                         ["9 designs in the checkout, not 10"])

    def test_the_pieces_are_one_row_in_the_report(self):
        whole = shards.merged(reports(), CONFIG)[0]
        self.assertEqual([r["design"] for r in whole["designs"]], NAMES)
        joined = whole["designs"][3]
        self.assertEqual((joined["changed"]["ok"], joined["returns"]), (5, 5))
        self.assertEqual((joined["not_run"], joined["seconds"]), (3, 30.0))
        self.assertEqual((joined["result"], "piece" in joined), ("incomplete", False))

    def test_merge_writes_the_report_and_fails_on_a_hole(self):
        for drop, code in ((0, 0), (1, 1)):
            with tempfile.TemporaryDirectory() as d:
                config, out = os.path.join(d, "config.json"), os.path.join(d, "out")
                with open(config, "w", encoding="utf-8") as f:
                    json.dump(CONFIG, f)
                for r in reports()[drop:]:
                    os.makedirs(os.path.join(d, "in", str(r["shard"])))
                    with open(os.path.join(d, "in", str(r["shard"]), "corpus.json"), "w", encoding="utf-8") as f:
                        json.dump(r, f)
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(shards.main(["x", "merge", "--config", config, "--reports",
                                                  os.path.join(d, "in"), "--out", out]), code)
                self.assertEqual(shards.load(os.path.join(out, "corpus.json"))["expected_count"], len(NAMES))


class TheWorkflow(unittest.TestCase):
    def setUp(self):
        with open(CI, encoding="utf-8") as f:
            self.jobs = dict(re.findall(r"(?ms)^  ([\w-]+):\n(.*?)(?=^  [\w-]+:\n|\Z)", f.read()))

    def test_the_matrix_is_every_part(self):
        job = self.jobs["corpus_parts"]
        parts = re.search(r"(?m)^        part: \[(.*)\]$", job).group(1).split(", ")
        count = re.search(r'--shard "\$PART/(\d+)"', job).group(1)
        self.assertEqual(parts, [str(k + 1) for k in range(int(count))])
        self.assertIn("fail-fast: false", job)

    def test_the_last_job_merges_the_parts(self):
        self.assertRegex(self.jobs["corpus"], r"needs: \[changes, corpus_parts\]")
        self.assertIn("corpus_shards.py\" merge", self.jobs["corpus"])

    def test_the_pieces_of_a_design_are_each_in_a_part_of_their_own(self):
        config = shards.load(os.path.join(HERE, "corpus.json"))
        count = int(re.search(r'--shard "\$PART/(\d+)"', self.jobs["corpus_parts"]).group(1))
        seconds = shards.load(shards.SECONDS)["seconds"]
        for part in shards.deal(shards.units(config, list(seconds)), count, seconds):
            for name in config["in_pieces"]:
                self.assertLessEqual(sum(u[0] == name for u in part), 1)


if __name__ == "__main__":
    unittest.main()

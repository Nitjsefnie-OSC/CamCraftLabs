"""The parts of the corpus run that run side by side in CI, and the check that they are the whole.

    python3 -I corpus_shards.py merge --config corpus.json --reports DIR --out DIR

corpus_check.py --shard K/N runs the units that `mine` gives to part K. A unit is one design, or one
piece of a design that is too long for one job (the config's `in_pieces`): each piece opens and scans the
design and applies all its groups, and then changes its own share of the new parameters; the first one
also applies the ticked groups. The units are
dealt out by the seconds that they took in earlier runs (corpus-seconds.json), the longest first, each
to the part with the least so far. A design without a time gets DEFAULT seconds, so a new one needs no
list. The times only balance the parts: a wrong one makes a part longer and leaves nothing out.
`merge` reads the report of each part (DIR/*/corpus.json) and fails unless the parts are 1 to N of one
N, all saw the same units and as many designs as the config counts, each unit has a row in exactly one
part, and the pieces of a design together changed each parameter that they had to exactly once. Then it
judges the whole designs as corpus_check.py does, and writes the report of the whole run. Original code.
"""
import glob
import json
import os
import sys
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "..", "machinability-plugin", "ci"))
import corpus_compare as cmp  # noqa: E402
import corpus_report  # noqa: E402
import plugin_ci  # noqa: E402

SECONDS = os.path.join(HERE, "corpus-seconds.json")
# For a design that no run has timed.
DEFAULT = 60
# What all parts of one run must agree on.
SAME = ("repository", "commit", "solidcraft_cli", "count", "found", "shards")


def load(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def designs(config, repo):
    """The config's designs in the checkout, as paths from its top."""
    found = [os.path.relpath(p, repo) for g in config["designs"]
             for p in sorted(glob.glob(os.path.join(repo, g)))]
    return list(dict.fromkeys(found))


def units(config, names):
    """What there is to run, as [design, piece, pieces]; a design in one piece has 1 of 1."""
    pieces = config.get("in_pieces", {})
    return [[name, k + 1, n] for name in names for n in [len(pieces.get(name, [0]))] for k in range(n)]


def deal(found, count, seconds):
    """The units `found` in `count` parts, each in the order of `found`. `seconds` has one number for a
    design, or a list with one for each piece."""
    def cost(unit):
        known = seconds.get(unit[0], DEFAULT)
        if isinstance(known, list):
            return known[unit[1] - 1] if len(known) == unit[2] else max(known)
        return known

    parts, total = [[] for _ in range(count)], [0.0] * count
    for unit in sorted(found, key=lambda u: (-cost(u), u)):
        k = total.index(min(total))
        parts[k].append(unit)
        total[k] += cost(unit)
    return [[u for u in found if u in part] for part in parts]


def parse(text):
    """(K, N) of "K/N"."""
    k, _, n = text.partition("/")
    if not (k.isdigit() and n.isdigit() and 1 <= int(k) <= int(n)):
        raise SystemExit(f"--shard is K/N with K from 1 to N, not {text}")
    return int(k), int(n)


def mine(found, shard):
    """The units of the part `shard`, a (K, N)."""
    return deal(found, shard[1], load(SECONDS)["seconds"])[shard[0] - 1]


def share(groups, unit, sizes):
    """The groups whose parameter this unit changes: all of them, or for a piece as many as `sizes` has
    for it. The groups go to the pieces in turn, so that slow neighbours are not in one piece."""
    if unit[2] == 1:
        return groups
    turns = [k for turn in range(max(sizes)) for k, size in enumerate(sizes, 1) if turn < size]
    return [g for g, k in zip(groups, turns) if k == unit[1]]


def unit_of(row):
    return [row["design"], *row.get("piece", [1, 1])]


def problems(reports, config):
    """One line per reason why `reports` are not one whole run."""
    if not reports:
        return ["no report of any part"]
    first = reports[0]
    out = [f"the parts do not agree on `{key}`" for key in SAME
           if any(r.get(key) != first.get(key) for r in reports)]
    shards = first.get("shards") or 0
    if sorted(r.get("shard") or 0 for r in reports) != list(range(1, shards + 1)):
        out.append(f"the parts are {[r.get('shard') for r in reports]}, not 1 to {shards}")
    if first.get("count") != config["expected_count"]:
        out.append(f"{first.get('count')} designs in the checkout, not {config['expected_count']}")
    found = first.get("found") or []
    if found != units(config, list(dict.fromkeys(u[0] for u in found))) or \
            len({u[0] for u in found}) != first.get("count"):
        out.append("the list of units is not the config's")
    ran = Counter(tuple(unit_of(row)) for r in reports for row in r["designs"])
    want = [tuple(u) for u in found]
    out += [f"{u}: runs {ran[u]} times" for u in want if ran[u] != 1]
    out += [f"{u}: not in the checkout" for u in sorted(set(ran) - set(want))]
    return out


def joined(rows, plan):
    """The row of a design from the rows of its pieces, and why they are not the whole of it."""
    name, good = rows[0]["design"], rows[0].get("good")
    if any("tried" not in r or r["good"] != good for r in rows):
        return {**rows[0], "result": "fail"}, [f"{name}: a piece did not get to its share, or applied other groups"]
    if rows[0]["ticked"] and "button_ok" not in rows[0]:
        return {**rows[0], "result": "fail"}, [f"{name}: the ticked groups were not applied"]
    tried = Counter(g for r in rows for g in r["tried"])
    planned = good[:sum(plan)]
    why = [f"{name}: parameter of group {g}: changed {tried[g]} times" for g in planned if tried[g] != 1]
    if len(planned) != sum(plan) or set(tried) - set(planned):
        why.append(f"{name}: {len(planned)} groups to change, not {sum(plan)}, or others were changed")
    out = {k: v for k, v in rows[0].items() if k not in ("piece", "sizes", "good", "tried")}
    for key in ("failures", "limits", "moves"):  # What each piece found before its share is listed once.
        out[key] = [x for i, r in enumerate(rows) for x in r[key]
                    if not any(x in earlier[key] for earlier in rows[:i])]
    out["changed"] = {k: sum(r["changed"][k] for r in rows) for k in rows[0]["changed"]}
    for key in ("returns", "refused"):
        out[key] = sum(r[key] for r in rows)
    out["not_run"] = rows[0]["not_run"] + len(rows[0]["tried"]) - sum(len(r["tried"]) for r in rows)
    out["out_of_time"] = any(r.get("out_of_time") for r in rows)
    out["seconds"] = max(r["seconds"] for r in rows)
    out["result"] = cmp.design_result(out)
    return out, why


def merged(reports, config):
    """The report of the whole run, its designs in the order of the checkout, and what is wrong."""
    first, by_design, why = reports[0], {}, []
    for row in sorted((row for r in reports for row in r["designs"]), key=unit_of):
        by_design.setdefault(row["design"], []).append(row)
    listed = []
    for name in dict.fromkeys(u[0] for u in first["found"]):
        rows = by_design.get(name, [])
        if name in config.get("in_pieces", {}) and rows:
            row, bad = joined(rows, config["in_pieces"][name])
            why += bad
            listed.append(row)
        else:
            listed += rows[:1]
    for row in listed:
        why += cmp.unexpected(row, config["expected"])
    return {"repository": first["repository"], "commit": first["commit"],
            "solidcraft_cli": first["solidcraft_cli"], "expected_count": config["expected_count"],
            "totals": corpus_report.totals(listed), "designs": listed}, why


def main(argv):
    if argv[1:2] != ["merge"]:
        raise SystemExit("usage: corpus_shards.py merge --config FILE --reports DIR --out DIR")
    f = plugin_ci.flags(argv[2:], ["--config", "--reports", "--out"])
    config = load(f["--config"])
    reports = [load(p) for p in sorted(glob.glob(os.path.join(f["--reports"], "*", "corpus.json")))]
    fails = problems(reports, config)
    if reports:
        whole, why = merged(reports, config)
        fails += why
        os.makedirs(f["--out"], exist_ok=True)
        corpus_report.write(whole, f["--out"])
        print(f"{len(whole['designs'])} designs, {len(reports[0]['found'])} units in {len(reports)} parts")
    for line in fails:
        print("FAIL", line)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

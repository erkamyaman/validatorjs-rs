"""Prints each function's best median ns per call on both sides and the speedup."""

import glob
import json
import math
import sys

out = sys.argv[1]


def best(side):
    runs = [json.load(open(f)) for f in sorted(glob.glob(f"{out}/{side}-*.json"))]
    return {f: min(r[f]["ns"] for r in runs) for f in runs[0]}, runs[0]


js, meta = best("node")
rs, _ = best("rust")
rows = sorted(
    ((f, meta[f]["inputs"], js[f], rs[f], js[f] / rs[f]) for f in js), key=lambda r: -r[4]
)
print(f"{'function':18} {'inputs':>6} {'validator.js':>12} {'validatorjs-rs':>14} {'speedup':>8}")
for f, n, a, b, x in rows:
    print(f"{f:18} {n:6} {a:10.1f}ns {b:12.1f}ns {x:7.2f}x")
geomean = math.exp(sum(math.log(r[4]) for r in rows) / len(rows))
faster = sum(r[4] > 1 for r in rows)
print(f"geometric mean {geomean:.2f}x, faster on {faster} of {len(rows)}")

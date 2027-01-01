#!/usr/bin/env python3
"""How many covered pixels can be blended before the next latch.

The reverse of precomposition-budget.py, which gives the time left. Usage and
input format: precomposition-max-covered-README.md.

    python3 -I scripts/precomposition-max-covered.py FILE [FILE ...]

Exit 0: table printed. 1: bad input, nothing on stdout. 2: usage or read error.
"""
import importlib.util
import json
import os
import sys
from decimal import ROUND_CEILING, ROUND_FLOOR, Decimal, localcontext


def load_budget():
    """The budget script as a module; its file name prevents a plain import."""
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                        "precomposition-budget.py")
    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location("precomposition_budget", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


budget = load_budget()
BadInput = budget.BadInput
NM = budget.NOT_MEASURED
MS_TO_NS = Decimal("1e6")


def parse_frame(where, raw):
    if not isinstance(raw, dict) or set(raw) != {"width", "height"}:
        raise BadInput('%s: frame must be {"width": W, "height": H}' % where)
    for number in raw.values():
        if (not isinstance(number, Decimal) or not 1 <= number <= 1000000
                or number != number.to_integral_value()):
            raise BadInput("%s: frame sizes are whole numbers from 1 to 1000000"
                           % where)
    return int(raw["width"]), int(raw["height"])


def parse_cost(where, raw):
    """{name: Term or None (not measured)}; per_call only if it was given."""
    if (not isinstance(raw, dict) or "per_pixel" not in raw
            or set(raw) - {"per_pixel", "per_call"}):
        raise BadInput('%s: cost must be an object with "per_pixel" and '
                       'optionally "per_call"' % where)
    cost = {k: budget.parse_term("%s: %s" % (where, k), v)
            for k, v in raw.items()}
    per_pixel = cost["per_pixel"]
    if per_pixel is not None and per_pixel.lo <= 0:
        raise BadInput("%s: per_pixel must be above 0" % where)
    return cost


def parse_scenario(where, raw):
    if not isinstance(raw, dict):
        raise BadInput("%s: want an object" % where)
    rest = dict(raw)
    absent = [k for k in ("frame", "cost") if k not in rest]
    if absent:
        raise BadInput("%s: %s absent" % (where, ", ".join(absent)))
    frame = parse_frame(where, rest.pop("frame"))
    cost = parse_cost(where, rest.pop("cost"))
    terms = rest.get("terms")
    if isinstance(terms, dict):
        if "t_blend" in terms:
            raise BadInput("%s: give cost, not t_blend" % where)
        rest["terms"] = dict(terms, t_blend=NM)
    name, producer, one_cpu, terms = budget.parse_scenario(where, rest)
    del terms["t_blend"]
    return name, producer, one_cpu, terms, frame, cost


def load(path):
    try:
        with open(path, encoding="utf-8") as f:
            text = f.read()
    except (OSError, UnicodeDecodeError) as err:
        print("precomposition-max-covered: %s: %s" % (path, err),
              file=sys.stderr)
        sys.exit(2)
    try:
        data = json.loads(text, parse_float=Decimal, parse_int=Decimal,
                          parse_constant=budget.no_constant,
                          object_pairs_hook=budget.no_duplicates)
    except (ValueError, ArithmeticError, RecursionError) as err:
        raise BadInput("%s: not JSON: %s" % (path, err))
    except BadInput as err:
        raise BadInput("%s: %s" % (path, err))
    if (not isinstance(data, dict) or set(data) != {"scenarios"}
            or not isinstance(data["scenarios"], list) or not data["scenarios"]):
        raise BadInput('%s: want {"scenarios": [...]} with at least one' % path)
    return [parse_scenario("%s: scenario %d" % (path, i), s)
            for i, s in enumerate(data["scenarios"], 1)]


def time_left(terms, producer, one_cpu):
    """(best, worst) ms under every condition that applies; None without T."""
    lefts = [budget.condition(terms, producer, False)]
    if one_cpu:
        lefts.append(budget.condition(terms, producer, True))
    if lefts[0] is None:
        return None
    return min(x[0] for x in lefts), min(x[1] for x in lefts)


def pixels(left, fixed, per_pixel):
    """Largest whole number n with fixed + n * per_pixel <= left, or 0."""
    room = left - fixed
    return 0 if room < 0 else int(room // per_pixel)


def share(count, frame, bound):
    percent = Decimal(count) * 100 / (frame[0] * frame[1])
    percent = percent.quantize(Decimal("0.1"),
                               ROUND_CEILING if bound else ROUND_FLOOR)
    return "%s%%" % percent


def ns_cell(term):
    if term is None:
        return NM
    lo, hi = ("{:f}".format((v * MS_TO_NS).normalize())
              for v in (term.lo, term.hi))
    return lo if lo == hi else "%s to %s" % (lo, hi)


def row(name, producer, one_cpu, terms, frame, cost):
    inputs = dict(terms, **cost)
    missing = [k for k, v in inputs.items() if v is None]
    bound = bool(missing)
    left = time_left(terms, producer, one_cpu)
    per_pixel = cost["per_pixel"]
    fixed = cost.get("per_call")
    fixed_lo, fixed_hi = (0, 0) if fixed is None else (fixed.lo, fixed.hi)

    label = "upper bound " if bound else ""
    counts = ["n/a", "n/a"]
    shares = ["n/a", "n/a"]
    if left is not None and per_pixel is not None:
        best, worst = left
        values = (pixels(worst, fixed_hi, per_pixel.hi),
                  pixels(best, fixed_lo, per_pixel.lo))
        counts = [label + str(n) for n in values]
        shares = [label + share(n, frame, bound) for n in values]

    if "per_call" in cost:
        fixed_text = budget.term_cell(fixed)
    else:
        fixed_text = "none given"
    return ([name.replace("\\", "\\\\").replace("|", "\\|"),
             "%dx%d" % frame,
             "n/a" if left is None else budget.span(*left, bound),
             ns_cell(per_pixel), fixed_text]
            + counts + shares
            + [budget.weakest_tag(inputs), ", ".join(missing) or "none"])


HEADER = ["scenario", "frame", "time left for the blend (ms)",
          "cost per covered pixel (ns)", "fixed cost per call (ms)",
          "covered pixels, worst case", "covered pixels, best case",
          "share of frame, worst case", "share of frame, best case",
          "tag (weakest input)", "not measured"]


def main(argv):
    if not argv or argv[0].startswith("-"):
        print("usage: precomposition-max-covered.py FILE [FILE ...]",
              file=sys.stderr)
        return 2
    try:
        with localcontext() as ctx:
            ctx.prec = 40  # as precomposition-budget.py: sums stay exact
            rows = [row(*s) for path in argv for s in load(path)]
    except (BadInput, ArithmeticError) as err:
        print("precomposition-max-covered: %s" % err, file=sys.stderr)
        return 1
    for cells in [HEADER, ["---"] * len(HEADER)] + rows:
        print("| " + " | ".join(cells) + " |")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

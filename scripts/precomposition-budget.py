#!/usr/bin/env python3
"""Compute the pre-composition latch budget from its terms.

docs/precomposition-latch-budget.md section 2. Usage and input format:
precomposition-budget-README.md.

    python3 -I scripts/precomposition-budget.py FILE [FILE ...]

Exit 0: table printed. 1: bad input, nothing on stdout. 2: usage or read error.
"""
import datetime
import json
import sys
from decimal import ROUND_CEILING, ROUND_HALF_EVEN, Decimal, localcontext

TERMS = ("T", "t_blend", "g", "d", "r", "p", "e", "m_pre", "m_post", "c")
UNITS = {"ns": Decimal("0.000001"), "us": Decimal("0.001"), "ms": Decimal(1)}
# Weakest last.
TAGS = ("observed", "read from source", "inferred")
NOT_MEASURED = "not measured"


class BadInput(Exception):
    pass


class Term:
    """A measured or derived term: a range lo..hi in ms, its tag and dates."""

    def __init__(self, lo, hi, tag, date):
        self.lo, self.hi, self.tag, self.date = lo, hi, tag, date


def no_duplicates(pairs):
    out = {}
    for key, value in pairs:
        if key in out:
            raise BadInput("duplicate key %r" % key)
        out[key] = value
    return out


def no_constant(text):
    raise BadInput("%s is not a number" % text)


def parse_term(where, raw):
    if raw == NOT_MEASURED:
        return None
    if not isinstance(raw, dict):
        raise BadInput('%s: want an object or "%s"' % (where, NOT_MEASURED))
    extra = set(raw) - {"value", "min", "max", "unit", "tag", "date"}
    if extra:
        raise BadInput("%s: unknown key(s) %s" % (where, ", ".join(sorted(extra))))
    if "value" in raw and "min" not in raw and "max" not in raw:
        lo = hi = raw["value"]
    elif "value" not in raw and "min" in raw and "max" in raw:
        lo, hi = raw["min"], raw["max"]
    else:
        raise BadInput('%s: want "value", or "min" and "max"' % where)
    for number in (lo, hi):
        if not isinstance(number, Decimal) or not 0 <= number <= Decimal("1e15"):
            raise BadInput("%s: want a number from 0 to 1e15" % where)
    if lo > hi:
        raise BadInput("%s: min is above max" % where)
    unit = raw.get("unit")
    if not isinstance(unit, str) or unit not in UNITS:
        raise BadInput("%s: unit must be ns, us or ms" % where)
    tag = raw.get("tag")
    if not isinstance(tag, str) or tag not in TAGS:
        raise BadInput("%s: tag must be one of %s" % (where, ", ".join(TAGS)))
    date = raw.get("date")
    if tag == "observed":
        if not isinstance(date, str) or not is_date(date):
            raise BadInput("%s: observed needs a date, YYYY-MM-DD" % where)
    elif date is not None:
        raise BadInput("%s: only an observed term has a date" % where)
    return Term(lo * UNITS[unit], hi * UNITS[unit], tag, date)


def is_date(text):
    parts = text.split("-")
    if [len(p) for p in parts] != [4, 2, 2] or not all(p.isdigit() for p in parts):
        return False
    try:
        datetime.date(*map(int, parts))
    except ValueError:
        return False
    return True


def parse_scenario(where, raw):
    if not isinstance(raw, dict):
        raise BadInput("%s: want an object" % where)
    extra = set(raw) - {"name", "producer", "one_cpu", "terms"}
    if extra:
        raise BadInput("%s: unknown key(s) %s" % (where, ", ".join(sorted(extra))))
    name = raw.get("name")
    if not isinstance(name, str) or not name.strip() or not name.isprintable():
        raise BadInput("%s: name must be a non-empty one-line string" % where)
    where = "%s (%s)" % (where, name)
    producer = raw.get("producer")
    if producer not in ("released", "advance"):
        raise BadInput('%s: producer must be "released" or "advance"' % where)
    one_cpu = raw.get("one_cpu")
    if not isinstance(one_cpu, bool):
        raise BadInput("%s: one_cpu must be true or false" % where)
    terms = raw.get("terms")
    if not isinstance(terms, dict):
        raise BadInput("%s: terms must be an object" % where)
    extra = set(terms) - set(TERMS)
    if extra:
        raise BadInput("%s: unknown term(s) %s" % (where, ", ".join(sorted(extra))))
    if producer == "released" and "r" in terms:
        raise BadInput("%s: producer released has r = d + p; do not give r" % where)

    needed = ["T", "t_blend", "g", "d", "e", "m_pre", "m_post", "c"]
    needed.append("r" if producer == "advance" else "p")
    if producer == "advance" and one_cpu:
        needed.append("p")
    # A needed term that is left out is an error, not a zero.
    absent = [t for t in needed if t not in terms]
    if absent:
        raise BadInput('%s: term(s) %s absent; give a value or "%s"'
                       % (where, ", ".join(absent), NOT_MEASURED))
    parsed = {t: parse_term("%s: %s" % (where, t), terms[t]) for t in terms}
    period = parsed["T"]
    if period is not None and period.lo <= 0:
        raise BadInput("%s: T must be above 0" % where)
    return name, producer, one_cpu, {t: parsed[t] for t in TERMS if t in needed}


def load(path):
    try:
        with open(path, encoding="utf-8") as f:
            text = f.read()
    except (OSError, UnicodeDecodeError) as err:
        print("precomposition-budget: %s: %s" % (path, err), file=sys.stderr)
        sys.exit(2)
    try:
        data = json.loads(text, parse_float=Decimal, parse_int=Decimal,
                          parse_constant=no_constant,
                          object_pairs_hook=no_duplicates)
    except (ValueError, ArithmeticError, RecursionError) as err:
        raise BadInput("%s: not JSON: %s" % (path, err))
    except BadInput as err:
        raise BadInput("%s: %s" % (path, err))
    if (not isinstance(data, dict) or set(data) != {"scenarios"}
            or not isinstance(data["scenarios"], list) or not data["scenarios"]):
        raise BadInput('%s: want {"scenarios": [...]} with at least one' % path)
    return [parse_scenario("%s: scenario %d" % (path, i), s)
            for i, s in enumerate(data["scenarios"], 1)]


def total(terms, names, end):
    """Sum of the known terms among names, at end "lo" or "hi"."""
    return sum((getattr(terms[n], end) for n in names if terms[n] is not None),
               Decimal(0))


def condition(terms, producer, one_cpu_condition):
    """(best, worst) time left for the blend in ms, from the known terms.

    None when T is not measured. A term that is not measured is left out of
    what is subtracted, which makes the result an upper bound; the caller
    labels it so.
    """
    period = terms["T"]
    if period is None:
        return None
    result = []
    for t_end, cost_end in (("hi", "lo"), ("lo", "hi")):
        left = getattr(period, t_end)
        if one_cpu_condition:
            left -= total(terms, ("p", "e", "m_pre", "m_post", "c"), cost_end)
        else:
            left -= total(terms, ("g", "e", "m_pre", "m_post", "c"), cost_end)
            if producer == "released":  # max(d, r) = d + p
                left -= total(terms, ("d", "p"), cost_end)
            else:  # max(d, r); one known side is still a lower bound
                left -= max(total(terms, ("d",), cost_end),
                            total(terms, ("r",), cost_end))
        result.append(left)
    return tuple(result)


def ms(value, bound=False):
    """Milliseconds with 3 to 6 decimals; an upper bound is rounded up."""
    text = str(value.quantize(Decimal("0.000001"),
                              ROUND_CEILING if bound else ROUND_HALF_EVEN))
    whole, frac = text.split(".")
    text = whole + "." + frac.rstrip("0").ljust(3, "0")
    return "0.000" if text == "-0.000" else text


def span(best, worst, bound):
    if best == worst:
        text = ms(best, bound)
    else:
        text = "worst %s, best %s" % (ms(worst, bound), ms(best, bound))
    return "upper bound %s" % text if bound else text


def judge(left, blend, missing):
    """(margin text, verdict) for one condition."""
    if left is None:
        return "n/a", "no verdict"
    best, worst = left
    if blend is None:
        return "n/a", "does not fit" if best < 0 else "no verdict"
    margin_best, margin_worst = best - blend.lo, worst - blend.hi
    text = span(margin_best, margin_worst, missing)
    if margin_best < 0:
        return text, "does not fit"
    if missing:
        return text, "no verdict"
    if margin_worst >= 0:
        return text, "fits"
    return text, "depends on the range"


def term_cell(term):
    if term is None:
        return NOT_MEASURED
    if term.lo == term.hi:
        return ms(term.lo)
    return "%s to %s" % (ms(term.lo), ms(term.hi))


def weakest_tag(terms):
    known = [t for t in terms.values() if t is not None]
    if not known:
        return "none (nothing measured)"
    tag = max((t.tag for t in known), key=TAGS.index)
    if tag != "observed":
        return tag
    return "observed " + ", ".join(sorted({t.date for t in known}))


def row(name, producer, one_cpu, terms):
    missing = [t for t, v in terms.items() if v is None]
    lefts = [condition(terms, producer, False)]
    if one_cpu:
        lefts.append(condition(terms, producer, True))
    blend = terms["t_blend"]
    judged = [judge(left, blend, bool(missing)) for left in lefts]

    cells = []
    for left, (margin, verdict) in zip(lefts, judged):
        left_text = "n/a" if left is None else span(*left, bool(missing))
        cells.append("left %s; margin %s; %s" % (left_text, margin, verdict))
    if not one_cpu:
        cells.append("n/a (not one CPU)")

    # Both conditions must hold: the blend gets the smaller of the two.
    if lefts[0] is None:
        overall = None
    else:
        overall = (min(left[0] for left in lefts), min(left[1] for left in lefts))
    margin = judge(overall, blend, bool(missing))[0]
    verdicts = [verdict for _, verdict in judged]
    for verdict in ("does not fit", "no verdict", "depends on the range", "fits"):
        if verdict in verdicts:
            break

    values = [term_cell(terms[t]) if t in terms else "n/a" for t in TERMS]
    return ([name.replace("\\", "\\\\").replace("|", "\\|"), producer]
            + values + cells
            + ["n/a" if overall is None else span(*overall, bool(missing)),
               margin, verdict, weakest_tag(terms),
               ", ".join(missing) or "none"])


HEADER = (["scenario", "producer"] + list(TERMS)
          + ["latch condition", "one-CPU condition", "time left for the blend",
             "margin", "verdict", "tag (weakest input)", "not measured"])


def main(argv):
    if not argv or argv[0].startswith("-"):
        print("usage: precomposition-budget.py FILE [FILE ...]", file=sys.stderr)
        return 2
    try:
        with localcontext() as ctx:
            ctx.prec = 40  # sums of accepted values stay exact
            rows = [row(*s) for path in argv for s in load(path)]
    except (BadInput, ArithmeticError) as err:
        print("precomposition-budget: %s" % err, file=sys.stderr)
        return 1
    print("All times in ms.\n")
    for cells in [HEADER, ["---"] * len(HEADER)] + rows:
        print("| " + " | ".join(cells) + " |")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

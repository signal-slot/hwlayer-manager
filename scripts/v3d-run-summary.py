#!/usr/bin/env python3
"""Summarise a v3d producer board run (v3d-probe, fences, implicit logs).

    v3d-run-summary.py [--probe LOG] [--fences LOG] [--implicit LOG]

Same logic and table as panthor-run-summary.py (loaded from the same
directory), with the v3d profile: V3D-PROBE checks from
docs/fences/v3d-producer-design.md section 6, source `v3d`, final line
`V3D_RUN_VERDICT PASS|FAIL|BLOCKED <reason>`. Exit: 0 PASS, 1 FAIL,
3 BLOCKED, 2 usage / unreadable input. Portability evidence only; claims
nothing about M1..M3. See v3d-run-summary-README.md.
"""
import importlib.util
import os
import sys

_here = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location(
    "panthor_run_summary", os.path.join(_here, "panthor-run-summary.py"))
base = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(base)

base.SOURCE = "v3d"
base.PROBE_TAG = "V3D-PROBE"
base.PROG = "v3d-run-summary.py"
base.VERDICT_TAG = "V3D_RUN_VERDICT"
base.CHECKS = ("ident", "calibrate", "hold", "cpu-release", "progress", "runout",
               "stall-status", "after-stall")

if __name__ == "__main__":
    sys.exit(base.main(sys.argv))

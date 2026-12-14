#!/usr/bin/env python3
"""Mark refused-commit, flip-timeout and underrun lines in a VOP2/vc4 dmesg.

  drm-dmesg-scan.py [DMESG|-] --soc rk3588|rk3572|bcm2711|bcm2712

Reads a dmesg text capture (file or stdin) and prints one line per matching
kernel line:

  <lineno>: <category>: <the kernel line>

Categories: flip_done timeout, commit_done timeout, vblank wait timeout,
VOP2 POST_BUF_EMPTY / underrun, vc4 underrun or FIFO, atomic check refusal,
Cluster AFBC quirk (rk3572), AFBC alignment warning (rk3572), cursor refusal
(rk3572), other drm error. Then one summary line:

  DMESG-SCAN: <soc> clean
  DMESG-SCAN: <soc> <N> findings

Exit status: 0 = clean, 1 = findings, 2 = bad usage (unknown --soc, missing
or unreadable file). The pattern strings are listed, with their kernel file
and revision, in drm-dmesg-scan-README.md. Python 3, standard library only.
"""
import re
import sys

# rk3572 is treated like rk3588: both use the Rockchip VOP2 DRM driver
# (`rockchip`), and the patterns below are per driver, not per board.
GENERIC = ("rk3588", "rk3572", "bcm2711", "bcm2712")
RK = ("rk3588", "rk3572")
# Strings that exist only in the Rockchip vendor tree (develop-6.12 pin of the
# RK3572 page), not in mainline v6.18.55: applied to rk3572 only.
RK3572 = ("rk3572",)
VC4 = ("bcm2711", "bcm2712")

# (category, regex, socs). First match per line wins; order matters.
PATTERNS = [
    ("flip_done timeout", r"\[CRTC:\d+:[^\]]+\] flip_done timed out", GENERIC),
    ("commit_done timeout",
     r"\[(CRTC|CONNECTOR|PLANE):\d+:[^\]]+\] commit wait timed out", GENERIC),
    ("commit_done timeout", r"\[CRTC:\d+:[^\]]+\] cleanup_done timed out",
     GENERIC),
    ("commit_done timeout", r"Timed out waiting for commit", VC4),
    ("vblank wait timeout", r"\[CRTC:\d+:[^\]]+\] vblank wait timed out",
     GENERIC),
    ("VOP2 POST_BUF_EMPTY / underrun", r"POST_BUF_EMPTY irq err at vp\d+", RK),
    ("VOP2 POST_BUF_EMPTY / underrun", r"\bBUS_ERROR irq err", RK),
    ("vc4 underrun or FIFO", r"\bHVS underrun", VC4),
    ("vc4 underrun or FIFO", r"(?i)\bvc4\b.*\b(underrun|fifo)\b", VC4),
    ("atomic check refusal",
     r"Invalid size: \d+x\d+->\d+x\d+, min size is 4x4", RK),
    ("atomic check refusal", r"Invalid source: \d+x\d+\. max input", RK),
    ("atomic check refusal",
     r"Invalid Source: Yuv format not support odd xpos", RK),
    ("atomic check refusal", r"Unsupported format modifier 0x[0-9a-fA-F]+", RK),
    ("atomic check refusal", r"Only support 32 bpp format with afbc", RK),
    ("atomic check refusal", r"vp\d+ \S+ act_w\[\d+\] MODE 16 == 1", RK),
    ("atomic check refusal", r"vp\d+ \S+ actual_w\[\d+\] not 4 pixel aligned",
     RK),
    ("atomic check refusal", r"vp\d+ \S+ stride\[\d+\] not 64 pixel aligned",
     RK),
    ("Cluster AFBC quirk",
     r"Cluster1 should not be enabled before Cluster0", RK3572),
    ("AFBC alignment warning",
     r"actual_w\[\d+\] should align as 4 pixel when enable afbc", RK3572),
    ("AFBC alignment warning",
     r"stride\[\d+\] must align as 64 pixel when enable xmirror", RK3572),
    ("atomic check refusal",
     r"Unsupported linear rotation\(\d+\) format at", RK3572),
    ("atomic check refusal",
     r"Unsupported x/y mirror or rotation\(\d+\) tiled format at", RK3572),
    ("atomic check refusal", r"Can't rotate 90 and 270 at the same time",
     RK3572),
    ("atomic check refusal",
     r"afbc and tiled format can't be enabled at same time", RK3572),
    ("atomic check refusal",
     r"Can't support yuv format with afbc in two win mode", RK3572),
    ("cursor refusal", r"Cursor must at the top layer", RK3572),
    ("atomic check refusal", r"Unsupported FB tiling flag 0x", VC4),
    ("atomic check refusal", r"SAND height too large \(\d+\)", VC4),
    ("atomic check refusal", r"Doublescan mode rejected", VC4),
    ("atomic check refusal", r"Invalid crtc state", VC4),
    ("other drm error", r"Out of lbm_handles", VC4),
    ("other drm error", r"Failed to allocate (LBM|UPM) entry", VC4),
    ("other drm error", r"Failed to allocate DLIST entry", VC4),
    ("other drm error", r"unsupported format\[[0-9a-fA-F]+\]", RK),
    ("other drm error", r"display LUT RAM enable timeout", RK),
    ("other drm error", r"failed to enable dclk for video port\d+", RK),
    ("other drm error", r"\*ERROR\*", GENERIC),
]
COMPILED = [(c, re.compile(p), s) for c, p, s in PATTERNS]
SOCS = GENERIC


def usage(msg):
    sys.stderr.write("drm-dmesg-scan.py: %s\n" % msg)
    sys.stderr.write(
        "usage: drm-dmesg-scan.py [DMESG|-] --soc rk3588|rk3572|bcm2711|bcm2712\n")
    return 2


def classify(line, soc):
    for cat, rx, socs in COMPILED:
        if soc in socs and rx.search(line):
            return cat
    return None


def main(argv):
    soc = None
    path = None
    i = 0
    while i < len(argv):
        a = argv[i]
        if a == "--soc":
            i += 1
            if i >= len(argv):
                return usage("--soc needs a value")
            soc = argv[i]
        elif a.startswith("--soc="):
            soc = a[6:]
        elif a in ("-h", "--help"):
            sys.stdout.write(__doc__)
            return 0
        elif a == "-" or not a.startswith("-"):
            if path is not None:
                return usage("more than one input given")
            path = a
        else:
            return usage("unknown option %s" % a)
        i += 1
    if soc not in SOCS:
        return usage("--soc must be one of %s" % ", ".join(SOCS))
    try:
        if path is None or path == "-":
            text = sys.stdin.read()
        else:
            with open(path, "r", errors="replace") as f:
                text = f.read()
    except OSError as e:
        return usage("cannot read input: %s" % e.strerror)
    n = 0
    for no, line in enumerate(text.splitlines(), 1):
        cat = classify(line, soc)
        if cat:
            n += 1
            print("%d: %s: %s" % (no, cat, line.strip()))
    if n:
        print("DMESG-SCAN: %s %d findings" % (soc, n))
        return 1
    print("DMESG-SCAN: %s clean" % soc)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

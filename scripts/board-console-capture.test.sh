#!/bin/sh
# Self-test for board-console-capture.py.
# Run: sh scripts/board-console-capture.test.sh
# A pseudo-terminal stands in for the board. SYNTHETIC: every console byte
# below is made up; nothing is a board run and no serial device is used.
here=$(cd "$(dirname "$0")" && pwd)
command -v python3 >/dev/null 2>&1 || { echo "skip: python3 missing"; exit 0; }
work=$(mktemp -d "${TMPDIR:-/tmp}/console-capture-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM

python3 -I - "$here/board-console-capture.py" "$work" <<'PY'
import os, pty, select, subprocess, sys, time

script, work = sys.argv[1:]
failed = []


def check(cond, name):
    print(("ok: " if cond else "FAIL: ") + name)
    if not cond:
        failed.append(name)


def read_file(path):
    with open(path, "rb") as f:
        return f.read()


def wait_for(test):
    end = time.monotonic() + 10
    while time.monotonic() < end:
        if test():
            return True
        time.sleep(0.01)
    return False


def run(name, chunks, done="BENCH-DONE", timeout="10", extra=(), env_dev=True,
        stale=b"", hangup=False, out=None):
    """Start the script on a new pty, send chunks once it is ready."""
    master, slave = pty.openpty()
    dev = os.ttyname(slave)
    out = out or os.path.join(work, name + ".log")
    env = dict(os.environ)
    env.pop("UART_DEVICE", None)
    cmd = [sys.executable, "-I", script, "--out", out, "--done", done,
           "--timeout", timeout] + list(extra)
    if env_dev:
        env["UART_DEVICE"] = dev
    else:
        cmd += ["--device", dev]
    if stale:
        os.write(master, stale)
    p = subprocess.Popen(cmd, env=env, stderr=subprocess.PIPE,
                         stdout=subprocess.PIPE)
    err = b""
    while b"\n" not in err:
        if not select.select([p.stderr], [], [], 10)[0]:
            break
        got = os.read(p.stderr.fileno(), 4096)
        if not got:
            break
        err += got
    sent = b""
    if b"ready" in err:
        for chunk in chunks:
            os.write(master, chunk)
            sent += chunk
            if len(chunks) > 1 and chunk is not chunks[-1]:
                # The next chunk goes out only after this one was read.
                check(wait_for(lambda: read_file(out) == sent),
                      name + ": first part read on its own")
    if hangup:
        wait_for(lambda: read_file(out) == sent)
        os.close(master)
    try:
        sout, rest = p.communicate(timeout=20)
    except subprocess.TimeoutExpired:
        p.kill()
        sout, rest = p.communicate()
    err += rest
    if not hangup:
        os.close(master)
    os.close(slave)
    check(dev.encode() not in err + sout, name + ": no device path printed")
    data = read_file(out) if os.path.exists(out) else None
    check(data is None or dev.encode() not in data,
          name + ": no device path in the log")
    return p.returncode, data, err


log = (b"*** Booting Zephyr OS build v4.5.0 ***\r\n"
       b"BENCH-END cases=1\r\nBENCH-DONE status=ok errors=0\r\n")
rc, data, err = run("normal", [log + b"after the done line\r\n"],
                    stale=b"BENCH-DONE status=fail errors=9\r\n")
check(rc == 0 and data == log, "normal log: exit 0, bytes unchanged, stale dropped")

bad = b"MEM-DONE status=fail cases=0 errors=1\n"
rc, data, _ = run("failed", [bad], done="MEM-DONE", env_dev=False)
check(rc == 1 and data == bad, "failed status: exit 1, log kept, --device")

part = b"CHECK-DONE status=ok cases=1 failed=0"
rc, data, err = run("timeout", [b"boot\n" + part], done="CHECK-DONE", timeout="1")
check(rc == 2 and data == b"boot\n" + part and b"timeout" in err,
      "timeout: incomplete done line, exit 2, bytes kept")

a, b = b"x\r\n[00:00:01] <inf> app: CHECK-DO", b"NE status=ok cases=2 failed=0\r\n"
rc, data, _ = run("split", [a, b], done="CHECK-DONE")
check(rc == 0 and data == a + b, "done line split over two reads: exit 0")

raw = b"\x00\xff\xfe\x80 noise\r\x03\x11\x13\n\xc3BENCH-DONE status=ok errors=0\n"
rc, data, _ = run("binary", [raw])
check(rc == 0 and data == raw, "bytes that are not UTF-8: unchanged")

old = os.path.join(work, "old.log")
with open(old, "wb") as f:
    f.write(b"earlier run\n")
rc, data, err = run("exists", [log], out=old)
check(rc == 2 and data == b"earlier run\n" and b"--force" in err,
      "existing output file: refused, unchanged")
rc, data, _ = run("forced", [log], out=old, extra=["--force"])
check(rc == 0 and data == log, "existing output file with --force: overwritten")

rc, data, err = run("lost", [b"half a li"], hangup=True)
check(rc == 2 and data == b"half a li" and b"lost" in err,
      "lost port: exit 2, bytes kept")

# A bad device or command line: nothing created, no path echoed.
gone = os.path.join(work, "no-such-device")
for name, args in (("missing device", ["--device", gone]),
                   ("device as positional", [gone]),
                   ("device as baud", ["--baud", gone])):
    out = os.path.join(work, "setup.log")
    r = subprocess.run([sys.executable, "-I", script, "--out", out, "--done",
                        "BENCH-DONE"] + args, capture_output=True,
                       env=dict(os.environ, UART_DEVICE=gone), timeout=20)
    check(r.returncode == 2 and not os.path.exists(out)
          and gone.encode() not in r.stdout + r.stderr,
          name + ": exit 2, no file, path not printed")

sys.exit(1 if failed else 0)
PY

#!/usr/bin/env python3
"""Capture a board serial console, from reset to a done line, into a file.

See board-console-capture-README.md. Exit: 0 done line with status=ok, 1 done
line with any other status, 2 timeout, lost port or setup error.
"""
import argparse
import os
import re
import select
import signal
import sys
import termios
import time

PROG = "board-console-capture"
DEVICE_ENV = "UART_DEVICE"


def say(text):
    print("%s: %s" % (PROG, text), file=sys.stderr, flush=True)


class Parser(argparse.ArgumentParser):
    def error(self, message):
        # argparse quotes bad arguments back, and one may be the device path.
        if not message.startswith("the following arguments are required"):
            message = "bad command line (arguments are not echoed; see --help)"
        self.print_usage(sys.stderr)
        say(message)
        sys.exit(2)


def parse_args():
    p = Parser(prog="board-console-capture.py", description=__doc__.split("\n")[0],
               allow_abbrev=False)
    p.add_argument("--device", help="serial device; default $" + DEVICE_ENV)
    p.add_argument("--baud", type=int, default=115200)
    p.add_argument("--out", required=True, help="file for the received bytes")
    p.add_argument("--done", required=True, help="done-line prefix, e.g. BENCH-DONE")
    p.add_argument("--timeout", type=float, default=300.0,
                   help="total seconds to wait (default 300)")
    p.add_argument("--force", action="store_true",
                   help="overwrite existing output files")
    p.add_argument("--times", help="file for the arrival time of each line")
    a = p.parse_args()
    a.device = a.device or os.environ.get(DEVICE_ENV)
    if not a.device:
        say("no serial device: use --device or set " + DEVICE_ENV)
        sys.exit(2)
    if not a.done or a.done.split() != [a.done]:
        say("--done must be one word")
        sys.exit(2)
    if not 0 < a.timeout <= 86400:
        say("--timeout must be above 0 and at most 86400 seconds")
        sys.exit(2)
    if not hasattr(termios, "B%d" % a.baud):
        say("unsupported baud rate %d" % a.baud)
        sys.exit(2)
    return a


def open_port(device, baud):
    """Raw 8N1, no flow control; input that arrived earlier is discarded."""
    fd = os.open(device, os.O_RDONLY | os.O_NOCTTY | os.O_NONBLOCK)
    speed = getattr(termios, "B%d" % baud)
    cc = termios.tcgetattr(fd)[6]
    cc[termios.VMIN] = 1
    cc[termios.VTIME] = 0
    cflag = termios.CS8 | termios.CREAD | termios.CLOCAL
    termios.tcsetattr(fd, termios.TCSANOW, [0, 0, cflag, 0, speed, speed, cc])
    termios.tcflush(fd, termios.TCIFLUSH)
    return fd


def write_all(fd, data):
    while data:
        data = data[os.write(fd, data):]


class Times:
    """One "<seconds since ready> <line number>" line per newline received."""

    def __init__(self, fd):
        self.fd = fd
        self.ready = 0.0
        self.lines = 0

    def add(self, data, arrival):
        entries = []
        for _ in range(data.count(b"\n")):
            self.lines += 1
            entries.append("%.6f %d\n" % (arrival - self.ready, self.lines))
        if entries:
            write_all(self.fd, "".join(entries).encode("ascii"))


def capture(port, out, done, timeout, times=None):
    """Copy port to out up to the end of the done line; return the exit code."""
    # The keyword may follow a log prefix or line noise on the same line.
    keyword = re.compile(re.escape(done.encode()) + rb"(?=\s|$)([^\r\n]*)")
    deadline = time.monotonic() + timeout
    line = b""
    total = 0
    while True:
        left = deadline - time.monotonic()
        if left <= 0:
            say("timeout, no %s line; %d bytes kept" % (done, total))
            return 2
        if not select.select([port], [], [], left)[0]:
            continue
        try:
            data = os.read(port, 4096)
        except BlockingIOError:
            continue
        except OSError:
            data = b""
        # Every line that ends in these bytes arrived now.
        arrival = time.monotonic()
        if not data:
            say("lost the serial port; %d bytes kept" % total)
            return 2
        start = 0
        while True:
            end = data.find(b"\n", start) + 1
            if not end:
                break
            found = keyword.search(line + data[start:end])
            if found:
                write_all(out, data[:end])
                if times:
                    times.add(data[:end], arrival)
                total += end
                ok = b"status=ok" in found.group(1).split()
                say("%s line, status %s; %d bytes"
                    % (done, "ok" if ok else "not ok", total))
                return 0 if ok else 1
            line = b""
            start = end
        write_all(out, data)
        if times:
            times.add(data, arrival)
        total += len(data)
        line = (line + data[start:])[-65536:]


def interrupted(signum, frame):
    raise KeyboardInterrupt


def main():
    a = parse_args()
    exists = "the output file exists; use --force to overwrite it"
    times_exists = "the times file exists; use --force to overwrite it"
    same = "--times and --out must be different files"
    if not a.force and os.path.lexists(a.out):
        say(exists)
        return 2
    if a.times is not None:
        if os.path.realpath(a.times) == os.path.realpath(a.out):
            say(same)
            return 2
        if not a.force and os.path.lexists(a.times):
            say(times_exists)
            return 2
    signal.signal(signal.SIGTERM, interrupted)
    # The port first: a bad device must not leave or truncate an output file.
    try:
        port = open_port(a.device, a.baud)
    except (OSError, termios.error) as e:
        # Only the reason: the full exception text holds the device path.
        say("cannot set up the serial port: %s" % e.args[-1 if isinstance(e, termios.error) else 1])
        return 2
    flags = os.O_WRONLY | os.O_CREAT | (os.O_TRUNC if a.force else os.O_EXCL)
    try:
        out = os.open(a.out, flags, 0o644)
    except FileExistsError:
        say(exists)
        return 2
    except OSError as e:
        say("cannot create the output file: %s" % e.strerror)
        return 2
    times = None
    if a.times is not None:
        problem = None
        try:
            times = Times(os.open(a.times, flags, 0o644))
            # Two names of one file (a hard link) would mix times into the log.
            if os.path.samestat(os.fstat(out), os.fstat(times.fd)):
                problem = same
        except FileExistsError:
            problem = times_exists
        except OSError as e:
            problem = "cannot create the times file: %s" % e.strerror
        if problem:
            say(problem)
            if not a.force:
                os.unlink(a.out)  # created above, still empty
            return 2
        times.ready = time.monotonic()
    say("ready: reset the board now (waiting for %s, %g s)" % (a.done, a.timeout))
    try:
        return capture(port, out, a.done, a.timeout, times)
    except KeyboardInterrupt:
        say("interrupted; what was received is kept")
        return 2
    except OSError as e:
        say("I/O error: %s" % e.strerror)
        return 2


if __name__ == "__main__":
    sys.exit(main())

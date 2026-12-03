#!/usr/bin/env python3 -I
"""Time link opens end to end, the way a click does: macOS launches the app
and hands it the URL, until the picker panel is up. Prints each step per run,
then median, p90 and worst, and fails when the median is over budget.

Usage: scripts/bench-launch.py [--runs N] [--budget-ms MS] [--app PATH]
Each run pops the panel up and takes keyboard focus for a moment.
"""
import argparse
import statistics
import subprocess
import tempfile
import time
from pathlib import Path

STEPS = [
    "launched",
    "will finish launching",
    "link received",
    "choices found",
    "views built",
    "rows built",
    "panel shown",
]


def main():
    args = parse_args()
    app = Path(args.app).resolve()
    totals = [one_run(app, run) for run in range(1, args.runs + 1)]
    report(totals, args.budget_ms)


def parse_args():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--runs", type=int, default=10)
    parser.add_argument("--budget-ms", type=float, default=300.0)
    parser.add_argument("--app", default="target/Doorman.app")
    return parser.parse_args()


def one_run(app, run):
    with tempfile.NamedTemporaryFile("r", suffix=".log") as log:
        started = time.time() * 1000
        open_link(app, log.name, f"https://example.com/?bench={run}")
        marks = wait_for_panel(Path(log.name))
        quit_app(app)
    steps = "  ".join(f"{step} {marks[step] - started:6.1f}" for step in STEPS if step in marks)
    print(f"run {run:2}: {steps}")
    return marks["panel shown"] - started


def open_link(app, log_path, url):
    env = "DOORMAN_TIMING=1"
    subprocess.run(["open", "-n", "--env", env, "--stderr", log_path, "-a", str(app), url], check=True)


def wait_for_panel(log, timeout_s=5.0):
    deadline = time.time() + timeout_s
    while time.time() < deadline:
        marks = read_marks(log)
        if "panel shown" in marks:
            return marks
        time.sleep(0.01)
    raise SystemExit(f"no panel within {timeout_s}s; log: {log.read_text()!r}")


def read_marks(log):
    marks = {}
    # The app may be mid-write: only lines that end in a newline are whole.
    for line in log.read_text().split("\n")[:-1]:
        if line.startswith("doorman timing "):
            _, _, ms, step = line.split(" ", 3)
            marks[step] = float(ms)
    return marks


def quit_app(app):
    subprocess.run(["pkill", "-f", f"{app}/Contents/MacOS/doorman"], check=False)
    time.sleep(0.3)


def report(totals, budget_ms):
    totals.sort()
    median = statistics.median(totals)
    p90 = totals[min(len(totals) - 1, int(len(totals) * 0.9))]
    print(f"click to panel: median {median:.1f} ms, p90 {p90:.1f} ms, worst {totals[-1]:.1f} ms")
    if median > budget_ms:
        raise SystemExit(f"over budget: median {median:.1f} ms > {budget_ms:.0f} ms")


if __name__ == "__main__":
    main()

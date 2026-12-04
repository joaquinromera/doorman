#!/usr/bin/env python3 -I
"""Time link opens end to end, the way a click does: macOS launches the app
and hands it the URL, until the picker panel is up. Prints each step per run,
then median, p90 and worst, and fails when the median is over budget.

With --resident, one instance stays running and gets every link, to compare
against starting the app for each one. Finder is brought forward to dismiss
each panel, and the app's memory is printed after the first and last run.

Usage: scripts/bench-launch.py [--runs N] [--budget-ms MS] [--app PATH]
       [--resident]
Each run pops the panel up and takes keyboard focus for a moment. Do not click
links meanwhile: they may reach the app being measured.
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
    bench = bench_resident if args.resident else bench_launches
    totals = bench(app, args.runs)
    report(totals, args.budget_ms)


def parse_args():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--runs", type=int, default=10)
    parser.add_argument("--budget-ms", type=float, default=300.0)
    parser.add_argument("--app", default="target/Doorman.app")
    parser.add_argument("--resident", action="store_true")
    return parser.parse_args()


def bench_launches(app, runs):
    return [launch_run(app, run) for run in range(1, runs + 1)]


def launch_run(app, run):
    with tempfile.NamedTemporaryFile("r", suffix=".log") as log:
        started = time.time() * 1000
        launch_with_link(app, log.name, bench_url(run))
        marks = wait_for_mark(Path(log.name), "panel shown")
        quit_app(app)
    return print_run(run, marks, started)


def bench_url(run):
    return f"https://example.com/?bench={run}"


def print_run(run, marks, started):
    """Print each step of a run and return its click to panel time."""
    steps = "  ".join(f"{step} {marks[step] - started:6.1f}" for step in STEPS if step in marks)
    print(f"run {run:2}: {steps}")
    return marks["panel shown"] - started


def launch_with_link(app, log_path, url):
    env = "DOORMAN_TIMING=1"
    subprocess.run(["open", "-n", "--env", env, "--stderr", log_path, "-a", str(app), url], check=True)


def bench_resident(app, runs):
    # Links go to whichever instance is running, so it has to be ours alone.
    if running_pids("Contents/MacOS/doorman"):
        raise SystemExit("Doorman is already running; quit it first")
    with tempfile.NamedTemporaryFile("r", suffix=".log") as log:
        try:
            start_resident(app, log.name)
            wait_for_mark(Path(log.name), "will finish launching")
            time.sleep(0.5)
            return resident_runs(app, Path(log.name), runs)
        finally:
            quit_app(app)


def start_resident(app, log_path):
    env = ["--env", "DOORMAN_TIMING=1", "--env", "DOORMAN_RESIDENT=1"]
    subprocess.run(["open", "-n", *env, "--stderr", log_path, "-a", str(app)], check=True)


def resident_runs(app, log, runs):
    totals = []
    for run in range(1, runs + 1):
        totals.append(resident_run(app, log, run))
        if run in (1, runs):
            print_memory(app, run)
    return totals


def resident_run(app, log, run):
    offset = len(log.read_text())
    started = time.time() * 1000
    subprocess.run(["open", "-a", str(app), bench_url(run)], check=True)
    marks = wait_for_mark(log, "panel shown", offset)
    dismiss_panel(log, offset)
    return print_run(run, marks, started)


def dismiss_panel(log, offset):
    # Activation is asynchronous: let the panel get the keyboard first.
    time.sleep(0.3)
    # The panel loses focus and cancels, so no browser opens.
    subprocess.run(["open", "-b", "com.apple.finder"], check=True)
    wait_for_mark(log, "picker closed", offset)
    time.sleep(0.3)


def print_memory(app, run):
    for pid in running_pids(f"{app}/Contents/MacOS/doorman"):
        ps = subprocess.run(["ps", "-o", "rss=", "-p", pid], capture_output=True, text=True, check=True)
        print(f"memory after run {run}: {int(ps.stdout) / 1024:.1f} MB resident")


def running_pids(pattern):
    return subprocess.run(["pgrep", "-f", pattern], capture_output=True, text=True).stdout.split()


def wait_for_mark(log, step, offset=0, timeout_s=5.0):
    """Wait until `step` is logged past `offset`, and return the marks there."""
    deadline = time.time() + timeout_s
    while time.time() < deadline:
        marks = read_marks(log, offset)
        if step in marks:
            return marks
        time.sleep(0.01)
    raise SystemExit(f"no {step!r} within {timeout_s}s; log: {log.read_text()!r}")


def read_marks(log, offset=0):
    marks = {}
    # The app may be mid-write: only lines that end in a newline are whole.
    for line in log.read_text()[offset:].split("\n")[:-1]:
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

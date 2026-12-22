#!/usr/bin/env python3
"""Check Alouette against its performance budgets (Linux and macOS).

    python3 scripts/perf-budget.py target/dist/alouette

Budgets for 1.0:
  * startup: building ten windows and drawing the first frame takes under 300 ms
  * memory: ten windows open use under 60 MB
  * idle: sitting idle in a terminal for 10 s costs under 1% of one CPU
  * size: the binary is under 40 MiB
"""
import os
import pty
import resource
import subprocess
import sys
import tempfile
import time

BUDGET_STARTUP_S = 0.30
BUDGET_MEMORY_MB = 60
BUDGET_IDLE_CPU = 0.01
BUDGET_SIZE_MB = 40

URLS = [
    "about:welcome", "about:tasks", "about:help", "about:keys", "about:settings",
    "about:history", "about:alouette", "about:minuet", "demo:jobs", "demo:hello",
]


def children_cpu():
    r = resource.getrusage(resource.RUSAGE_CHILDREN)
    return r.ru_utime + r.ru_stime


def max_rss_mb():
    r = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    # Linux reports KiB, macOS bytes.
    return r / (1024 * 1024) if sys.platform == "darwin" else r / 1024


def main():
    exe = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else "target/dist/alouette")
    home = tempfile.mkdtemp(prefix="alouette-perf-")
    env = dict(os.environ, ALOUETTE_HOME=home, TERM="xterm-256color")
    failures = []

    # Warm the file cache, then time the best of five runs.
    cmd = [exe, "--dump-screen", "120x40", *URLS]
    subprocess.run(cmd, env=env, stdout=subprocess.DEVNULL, check=True)
    times = []
    for _ in range(5):
        t0 = time.monotonic()
        subprocess.run(cmd, env=env, stdout=subprocess.DEVNULL, check=True)
        times.append(time.monotonic() - t0)
    best = min(times)
    rss = max_rss_mb()
    print(f"startup  {best * 1000:6.0f} ms   (budget {BUDGET_STARTUP_S * 1000:.0f} ms)")
    print(f"memory   {rss:6.1f} MB   (budget {BUDGET_MEMORY_MB} MB, ten windows)")
    if best > BUDGET_STARTUP_S:
        failures.append("startup")
    if rss > BUDGET_MEMORY_MB:
        failures.append("memory")

    # Idle: run the real UI in a pseudo-terminal for twelve seconds and count its CPU time,
    # start-up included.
    before = children_cpu()
    pid, fd = pty.fork()
    if pid == 0:
        os.execve(exe, [exe, "--no-splash", "about:welcome", "about:tasks"], env)
    end = time.monotonic() + 12
    while time.monotonic() < end:
        try:
            os.read(fd, 65536)  # keep the terminal drained
        except OSError:
            break
        time.sleep(0.05)
    os.kill(pid, 15)
    os.waitpid(pid, 0)
    used = children_cpu() - before
    share = used / 12
    print(f"idle     {share * 100:6.2f} %    (budget {BUDGET_IDLE_CPU * 100:.0f} %, {used:.2f} s CPU in 12 s)")
    if share > BUDGET_IDLE_CPU:
        failures.append("idle CPU")

    size = os.path.getsize(exe) / (1024 * 1024)
    print(f"size     {size:6.1f} MiB  (budget {BUDGET_SIZE_MB} MiB)")
    if size > BUDGET_SIZE_MB:
        failures.append("size")

    if failures:
        print("over budget: " + ", ".join(failures))
        sys.exit(1)
    print("all budgets met")


if __name__ == "__main__":
    main()

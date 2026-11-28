#!/usr/bin/env python3
"""Run the ignored Linux storage latency regressions in fresh owned fixtures.

Compile crates/http/tests/support/storage_delay.c as a shared library first.
Pass the newly compiled storage_runtime test executable and library explicitly;
the listing case additionally needs strace with syscall delay injection.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import signal
import subprocess
import tempfile
import threading
import time


CASES = {
    "write": ("slow_upload_writes_keep_two_workers_available", "write", 2),
    "fsync": ("slow_upload_fsync_keeps_two_workers_available", "fsync", 2),
    "cancel-write": ("cancellation_during_write_cleans_stage_before_the_future_ends", "write", 1),
    "cancel-fsync": ("cancellation_during_fsync_cleans_stage_before_the_future_ends", "fsync", 1),
    "list": ("large_listings_keep_two_workers_available", "list", 0),
}


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def completed_getdents(trace: str) -> list[str]:
    """Associate an unfinished syscall with the completion from the same TID."""
    pending: dict[str, str] = {}
    completed = []
    for line in trace.splitlines():
        fields = line.split(maxsplit=1)
        if len(fields) != 2:
            continue
        tid, call = fields
        if "getdents64(" in call and "<unfinished ...>" in call:
            pending[tid] = line.split("<unfinished ...>", 1)[0]
        elif "<... getdents64 resumed>" in call:
            original = pending.pop(tid, None)
            if original is not None:
                completed.append(original + call.split("<... getdents64 resumed>", 1)[1])
        elif "getdents64(" in call:
            completed.append(line)
    return completed


def run_case(args: argparse.Namespace, name: str) -> dict:
    test, mode, count = CASES[name]
    output = args.output / name
    output.mkdir(exist_ok=False)
    scratch = Path(tempfile.mkdtemp(prefix="storage-io-", dir=output)).resolve()
    share = scratch / "share"
    for directory in ["a", "b", "listing-a", "listing-b"]:
        (share / directory).mkdir(parents=True)
    if mode == "list":
        for directory in ["listing-a", "listing-b"]:
            for index in range(4096):
                (share / directory / f"file-{index:05}").write_bytes(b"fixture")
    environment = os.environ.copy()
    environment.pop("LD_PRELOAD", None)
    environment.update(
        INOUT_TEST_STORAGE_GATE=str(scratch),
        INOUT_TEST_STORAGE_MODE=mode,
        INOUT_TEST_STORAGE_LIMIT=str(count),
        RUST_BACKTRACE="0",
    )
    argv = [str(args.test_binary), "--ignored", "--exact", test, "--nocapture", "--test-threads=1"]
    if mode == "list":
        environment["INOUT_TEST_STORAGE_TRACE"] = str(output / "getdents.log")
        argv = [
            str(args.strace), "-f", "-qq", "-yy", "-ttt", "-T", "-e", "trace=getdents64",
            "-e", "inject=getdents64:delay_enter=1500ms:when=1",
            "-o", str(output / "getdents.log"), *argv,
        ]
    else:
        environment["LD_PRELOAD"] = str(args.delay_library)
    record = dict(
        name=name, test=test, mode=mode, expected_gates=count, argv=argv,
        started_epoch=time.time(), scratch=str(scratch),
        test_binary_sha256=digest(args.test_binary), driver_sha256=digest(Path(__file__)),
        delay_library_sha256=digest(args.delay_library) if mode != "list" else None,
        strace_sha256=digest(args.strace) if mode == "list" else None,
        timed_out=False, watchdog=[],
    )
    (output / "intent.json").write_text(json.dumps(record, indent=2) + "\n")
    finished = threading.Event()

    def release_gate() -> None:
        observed_at = None
        requested_at = None
        while not finished.is_set():
            now = time.monotonic()
            if count and all((scratch / f"entered-{slot}").is_file() for slot in range(1, count + 1)):
                if observed_at is None:
                    observed_at = now
                    record["watchdog"].append(dict(event="all_gates_entered", elapsed=now - started))
            if (scratch / "release-request").is_file() and requested_at is None:
                requested_at = now
            delay = 0.25 if name.startswith("cancel-") else 0
            requested = requested_at is not None and now - requested_at >= delay
            expired = observed_at is not None and now - observed_at >= 1.5
            safety = now - started >= 12
            if requested or expired or safety:
                (scratch / "release").write_bytes(b"controller release")
                record["watchdog"].append(dict(event="released", reason="requested" if requested else "deadline", elapsed=now - started))
                return
            finished.wait(0.005)

    started = time.monotonic()
    watcher = threading.Thread(target=release_gate, name="owned-storage-gate", daemon=True)
    process = None
    try:
        with (output / "stdout.log").open("wb") as stdout, (output / "stderr.log").open("wb") as stderr:
            process = subprocess.Popen(argv, env=environment, stdout=stdout, stderr=stderr, start_new_session=True)
            record["pid"] = record["pgid"] = process.pid
            watcher.start()
            try:
                record["exit"] = process.wait(timeout=20)
            except subprocess.TimeoutExpired:
                record["timed_out"] = True
                (scratch / "release").write_bytes(b"timeout release")
                os.killpg(process.pid, signal.SIGTERM)
                try:
                    process.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    os.killpg(process.pid, signal.SIGKILL)
                    process.wait()
                record["exit"] = process.returncode
        finished.set()
        watcher.join(timeout=1)
        observations = output / "observations"
        observations.mkdir()
        for path in scratch.iterdir():
            if path.is_file():
                shutil.copyfile(path, observations / path.name)
        entries = [path.read_text() for path in sorted(observations.glob("entered-*"))]
        completions = [path.read_text() for path in sorted(observations.glob("finished-*"))]
        record["gate_entries"] = entries
        record["gate_completions"] = completions
        if mode == "list":
            trace = (output / "getdents.log").read_text()
            calls = completed_getdents(trace)
            record["directory_gate_lines"] = [line for line in calls if "listing-" in line]
            record["gates_valid"] = all(
                any(f"/share/{directory}>" in line and "DELAYED" in line for line in calls)
                for directory in ["listing-a", "listing-b"]
            )
        else:
            record["gates_valid"] = len(entries) == count and len(completions) == count and all(
                f"operation={mode}\n" in entry and f"target={share}/" in entry and "/INOUTTMP/" in entry
                for entry in entries
            )
        files = []
        stages = []
        for directory in ["a", "b"]:
            for path in (share / directory).rglob("*"):
                if path.is_file():
                    item = dict(path=str(path.relative_to(share)), bytes=path.stat().st_size, sha256=digest(path))
                    (stages if "INOUTTMP" in path.parts else files).append(item)
        record["files_before_cleanup"] = files
        record["stages_before_cleanup"] = stages
        record["listener_released"] = (observations / "listener-released").is_file()
        record["stdout_sha256"] = digest(output / "stdout.log")
        record["stderr_sha256"] = digest(output / "stderr.log")
        record["test_pass"] = record["exit"] == 0 and not record["timed_out"]
        record["pass"] = record["test_pass"] and record["gates_valid"] and record["listener_released"] and not stages
        record["classification"] = "accepted" if record["pass"] else (
            "behavioral_failure" if record["gates_valid"] and not record["timed_out"] else "fixture_setup_failure"
        )
    finally:
        finished.set()
        if watcher.is_alive():
            watcher.join(timeout=1)
        if process is not None and process.poll() is None:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
        shutil.rmtree(scratch)
        record["scratch_removed"] = not scratch.exists()
        record["finished_epoch"] = time.time()
        (output / "result.json").write_text(json.dumps(record, indent=2) + "\n")
    print(f"{name}: {record['classification']}, exit={record['exit']}, gates={record['gates_valid']}, cleanup={record['scratch_removed']}")
    return record


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--test-binary", required=True, type=Path)
    parser.add_argument("--delay-library", type=Path)
    parser.add_argument("--strace", type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--case", choices=["all", *CASES], default="all")
    args = parser.parse_args()
    parser.error("controlled storage fixtures require Linux") if platform.system() != "Linux" else None
    names = list(CASES) if args.case == "all" else [args.case]
    args.test_binary = args.test_binary.resolve(strict=True)
    if any(name != "list" for name in names):
        if args.delay_library is None:
            parser.error("write/fsync cases require --delay-library")
        args.delay_library = args.delay_library.resolve(strict=True)
    if "list" in names:
        if args.strace is None:
            parser.error("the list case requires --strace")
        args.strace = args.strace.resolve(strict=True)
    args.output = args.output.resolve()
    args.output.mkdir(parents=True, exist_ok=False)
    source = Path(__file__).resolve().parents[1] / "crates/http/tests/support/storage_delay.c"
    (args.output / "helper.c").write_bytes(source.read_bytes())
    (args.output / "driver.py").write_bytes(Path(__file__).read_bytes())
    results = [run_case(args, name) for name in names]
    (args.output / "results.json").write_text(json.dumps(results, indent=2) + "\n")
    return 0 if all(result["pass"] for result in results) else 1


if __name__ == "__main__":
    raise SystemExit(main())

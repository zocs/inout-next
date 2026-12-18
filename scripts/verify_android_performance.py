#!/usr/bin/env python3
"""Compare inspected release APKs on one isolated Android emulator, without screenshots."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import time
import traceback
import xml.etree.ElementTree as ET

from verify_android_runtime import Probe, sign_for_emulator

PACKAGE = "io.github.zocs.inoutnext"


def percentile(values, percent):
    if not values:
        return None
    values = sorted(values)
    position = (len(values) - 1) * percent / 100
    lower = int(position)
    upper = min(lower + 1, len(values) - 1)
    return round(values[lower] + (values[upper] - values[lower]) * (position - lower), 3)


def frames(text):
    rendered = re.search(r"Total frames rendered:\s*([0-9]+)", text)
    janky = re.search(r"Janky frames:\s*([0-9]+)", text)
    if not rendered or not janky:
        raise ValueError("gfxinfo did not provide frame counters")
    total, bad = int(rendered[1]), int(janky[1])
    if bad > total:
        raise ValueError("Invalid gfxinfo frame counters")
    durations = []
    header = None
    for line in text.splitlines():
        columns = line.strip().strip(",").split(",")
        if "IntendedVsync" in columns and "FrameCompleted" in columns:
            header = {name: index for index, name in enumerate(columns)}
            continue
        if header is None or not columns[0].isdigit():
            continue
        try:
            intended = int(columns[header["IntendedVsync"]])
            completed = int(columns[header["FrameCompleted"]])
            flags = int(columns[header["Flags"]])
        except (ValueError, IndexError, KeyError):
            continue
        if flags == 0 and 0 < intended <= completed < 2**63 - 1:
            durations.append((completed - intended) / 1_000_000)
    if total and not durations:
        raise ValueError("Rendered frames lack usable framestats timestamps")
    return {"rendered_frames": total, "janky_frames": bad,
            "janky_percent": round(100 * bad / total, 3) if total else 0,
            "timestamp_samples": len(durations),
            "frame_ms_p50": percentile(durations, 50),
            "frame_ms_p95": percentile(durations, 95),
            "frame_ms_max": max(durations) if durations else None}


def memory(text):
    matches = re.findall(r"TOTAL PSS:\s*([0-9]+)", text)
    if not matches:
        matches = re.findall(r"^\s*TOTAL\s+([0-9]+)\s", text, re.M)
    if not matches:
        raise ValueError("meminfo did not provide total PSS")
    return {"app_pss_kib": sum(map(int, matches))}


def cpu(text, pid):
    index = None
    result = None
    for line in text.splitlines():
        line = line.replace("S[%CPU]", "S %CPU")
        fields = line.split()
        names = [field.strip("[]") for field in fields]
        if "PID" in names and "%CPU" in names:
            index = names.index("%CPU")
        elif index is not None and fields and fields[0] == str(pid):
            result = float(fields[index].rstrip("%"))
    if result is None:
        raise ValueError("top did not provide the main-process CPU sample")
    return result


def system_idle(text):
    capacity = re.findall(r"([0-9]+)%cpu", text)
    idle = re.findall(r"([0-9]+)%idle", text)
    if not capacity or not idle or int(capacity[-1]) <= 0:
        raise ValueError("top did not report system CPU capacity/idle")
    return round(int(idle[-1]) / int(capacity[-1]), 3)


def inspected(apk, report_path):
    report = json.loads(report_path.read_text())
    inspection = report.get("inspection", {})
    digest = hashlib.sha256(apk.read_bytes()).hexdigest()
    if (not report.get("passed") or not report.get("build_performed")
            or not inspection.get("passed") or inspection.get("sha256") != digest
            or inspection.get("abis") != ["x86_64"]
            or inspection.get("manifest", {}).get("application_id") != PACKAGE):
        raise ValueError("Performance input must match an inspected x86_64 direct build")
    return {"sha256": digest, "version_code": inspection["manifest"]["version_code"]}


class PerformanceProbe(Probe):
    def tree(self):
        # First launch with normal animations may not be idle yet; uiautomator
        # can exit zero without writing XML. Never read a previous dump.
        for _ in range(4):
            self.samples += 1
            remote = "/data/local/tmp/inout-performance-" + str(self.samples) + ".xml"
            output = self.command("shell", "uiautomator", "dump", remote, check=False)
            (self.directory / ("accessibility-" + str(self.samples) + ".log")).write_text(output)
            try:
                xml = self.command("shell", "cat", remote)
                root = ET.fromstring(xml)
                (self.directory / ("accessibility-" + str(self.samples) + ".xml")).write_text(xml)
                return root
            except RuntimeError as error:
                if "No such file" not in str(error):
                    raise
                time.sleep(0.5)
        raise RuntimeError("Animated UI did not produce accessibility XML; see dump diagnostics")

    def point(self, label):
        for node in self.tree().iter("node"):
            if label not in (node.get("text"), node.get("content-desc")) or node.get("clickable") != "true":
                continue
            bounds = list(map(int, re.findall(r"[0-9]+", node.get("bounds", ""))))
            if len(bounds) == 4 and bounds[2] > bounds[0] and bounds[3] > bounds[1]:
                return (bounds[0] + bounds[2]) // 2, (bounds[1] + bounds[3]) // 2
        raise RuntimeError("Visible performance control missing: " + label)

    def tap(self, point):
        self.command("shell", "input", "tap", *point)
        time.sleep(0.15)

    def sample(self, name, callback):
        self.command("shell", "dumpsys", "gfxinfo", self.package, "reset")
        started = time.monotonic()
        callback()
        elapsed = time.monotonic() - started
        output = self.command("shell", "dumpsys", "gfxinfo", self.package, "framestats")
        (self.directory / (name + "-gfxinfo.log")).write_text(output)
        return {"seconds": round(elapsed, 3), **frames(output)}

    def resources(self, name):
        mem = self.command("shell", "dumpsys", "meminfo", self.package)
        (self.directory / (name + "-meminfo.log")).write_text(mem)
        pid = self.command("shell", "pidof", self.package).split()[0]
        top = self.command("shell", "top", "-b", "-n", "2", "-d", "1", "-p", pid)
        (self.directory / (name + "-top.log")).write_text(top)
        context = self.command("shell", "top", "-b", "-n", "2", "-d", "1")
        (self.directory / (name + "-system-top.log")).write_text(context)
        return {**memory(mem), "main_cpu_percent": cpu(top, pid)}


def trial(apk, sdk, serial, directory):
    directory.mkdir()
    probe = PerformanceProbe(sdk / "platform-tools/adb", serial, PACKAGE, directory)
    log_stream = (directory / "logcat.log").open("w")
    logcat = subprocess.Popen([str(probe.adb), "-s", serial, "logcat", "-v", "threadtime"],
                              stdout=log_stream, stderr=subprocess.STDOUT)
    try:
        signed = sign_for_emulator(apk, sdk, directory)
        probe.command("uninstall", PACKAGE, check=False)
        probe.command("install", signed)
        probe.command("shell", "pm", "grant", PACKAGE, "android.permission.POST_NOTIFICATIONS")
        probe.launch()
        startup = []
        for _ in range(3):
            probe.command("shell", "am", "force-stop", PACKAGE)
            started = time.monotonic()
            output = probe.command("shell", "am", "start", "-W", "-n", PACKAGE + "/io.github.zocs.inoutnext.MainActivity")
            match = re.search(r"TotalTime:\s*([0-9]+)", output)
            if not match:
                raise RuntimeError("Android did not report Activity launch time")
            probe.wait_label("Start sharing")
            startup.append({"activity_total_ms": int(match[1]),
                            "automation_ready_ms": round((time.monotonic() - started) * 1000, 3)})
        probe.click("Settings")
        probe.wait_label("Ocean")
        ocean, slate, close = probe.point("Ocean"), probe.point("Slate"), probe.point("Close")
        def choices():
            for _ in range(12):
                probe.tap(ocean)
                probe.tap(slate)
        settings = probe.sample("settings", choices)
        probe.tap(close)
        probe.click("Start sharing")
        probe.wait_label("Stop sharing")
        origin, _ = probe.origin()
        def idle():
            for _ in range(12):
                if probe.request(origin, "GET", "/api/v1/status")[0] != 200:
                    raise RuntimeError("Sharing stopped during idle sampling")
                time.sleep(1)
        idle_frames = probe.sample("idle", idle)
        idle_resources = probe.resources("idle")
        width, height = probe.size()
        def scroll():
            for _ in range(6):
                for first, last in [(0.75, 0.25), (0.25, 0.75)]:
                    probe.command("shell", "input", "swipe", width // 2, int(height * first),
                                  width // 2, int(height * last), 250)
                    time.sleep(0.15)
        scrolling = probe.sample("scroll", scroll)
        active_resources = probe.resources("after-scroll")
        if settings["timestamp_samples"] < 10 or scrolling["timestamp_samples"] < 10:
            raise RuntimeError("Too few rendered settings/scroll frames to compare")
        if probe.request(origin, "GET", "/api/v1/status")[0] != 200:
            raise RuntimeError("Sharing stopped during scroll sampling")
        return {"startup": startup, "settings": settings, "idle": idle_frames,
                "idle_resources": idle_resources, "scroll": scrolling, "after_scroll_resources": active_resources}
    finally:
        logcat.terminate()
        try:
            logcat.wait(timeout=2)
        except subprocess.TimeoutExpired:
            logcat.kill()
            logcat.wait(timeout=2)
        log_stream.close()
        for port in probe.forwarded:
            try:
                probe.command("forward", "--remove", "tcp:" + str(port), check=False)
            except (OSError, RuntimeError):
                pass
        try:
            probe.command("shell", "am", "force-stop", PACKAGE, check=False)
        except (OSError, RuntimeError):
            pass


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate", type=Path, required=True)
    parser.add_argument("--candidate-report", type=Path, required=True)
    parser.add_argument("--baseline", type=Path, required=True)
    parser.add_argument("--baseline-report", type=Path, required=True)
    parser.add_argument("--sdk", type=Path, required=True)
    parser.add_argument("--serial", default="emulator-5554")
    parser.add_argument("--report-dir", type=Path, required=True)
    parser.add_argument("--display-comparison", action="store_true",
                        default=os.environ.get("PERFORMANCE_DISPLAY_COMPARISON") == "true")
    args = parser.parse_args()
    directory = args.report_dir.resolve()
    directory.mkdir(parents=True, exist_ok=False)
    probe = Probe(args.sdk / "platform-tools/adb", args.serial, PACKAGE, directory)
    report = {"passed": False, "physical_device": False, "trials": [],
              "notes": ["ABBA order; clean install per trial; same emulator and graphics mode",
                        "gfxinfo measures Android HWUI frames, not browser-only FPS",
                        "framestats uses a finite timestamp ring; idle with zero frames is valid",
                        "CPU samples are main-process only; renderer/system/host costs are separate",
                        "Activity TotalTime differs from UI readiness; automation_ready_ms includes adb and accessibility overhead"]}
    animation_settings = {}
    display_settings = {}
    try:
        if not args.serial.startswith("emulator-") or probe.command("shell", "getprop", "ro.kernel.qemu") != "1":
            raise RuntimeError("Performance probe requires an isolated emulator")
        if probe.command("shell", "getprop", "sys.boot_completed") != "1":
            raise RuntimeError("Emulator is not booted")
        report["candidate"] = inspected(args.candidate, args.candidate_report)
        report["baseline"] = inspected(args.baseline, args.baseline_report)
        report["comparison"] = "display pixels at fixed APK" if args.display_comparison else "APK versions"
        # Google-image first boot runs background initialization. Record and
        # bound the settling period instead of treating its load as app cost.
        settled = 0
        report["warmup_idle_ratios"] = []
        for attempt in range(30):
            output = probe.command("shell", "top", "-b", "-n", "2", "-d", "1")
            (directory / ("warmup-" + str(attempt + 1) + ".log")).write_text(output)
            idle = system_idle(output)
            report["warmup_idle_ratios"].append(idle)
            settled = settled + 1 if idle >= 0.7 else 0
            if settled >= 2:
                break
            time.sleep(2)
        report["system_settled"] = settled >= 2
        for name in ["size", "density"]:
            display_settings[name] = probe.command("shell", "wm", name)
        for name in ["window_animation_scale", "transition_animation_scale", "animator_duration_scale"]:
            animation_settings[name] = probe.command("shell", "settings", "get", "global", name)
            probe.command("shell", "settings", "put", "global", name, "1")
        report["animation_scale"] = 1
        report["environment"] = {"android_api": probe.command("shell", "getprop", "ro.build.version.sdk"),
            "model": probe.command("shell", "getprop", "ro.product.model"),
            "graphics": probe.command("shell", "getprop", "ro.hardware.egl"),
            "display": display_settings,
            "host_system": platform.platform(), "host_cpu_count": os.cpu_count(),
            "webview": probe.command("shell", "dumpsys", "webviewupdate")}
        plan = ["native", "scaled", "scaled", "native"] if args.display_comparison else ["baseline", "candidate", "candidate", "baseline"]
        size = re.findall(r"([0-9]+)x([0-9]+)", display_settings["size"])[-1]
        density = int(re.findall(r"([0-9]+)", display_settings["density"])[-1])
        for index, name in enumerate(plan):
            scale = 2 / 3 if name == "scaled" else 1
            trial_size = [round(int(value) * scale) for value in size]
            trial_density = round(density * scale)
            if args.display_comparison:
                probe.command("shell", "wm", "size", str(trial_size[0]) + "x" + str(trial_size[1]))
                probe.command("shell", "wm", "density", trial_density)
            apk = args.candidate if args.display_comparison else getattr(args, name)
            value = trial(apk, args.sdk, args.serial, directory / (str(index + 1) + "-" + name))
            report["trials"].append({"candidate": name, "display_px": trial_size,
                                     "density": trial_density, **value})
            (directory / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        report["passed"] = True
    except Exception as error:
        report["error"] = str(error)
        (directory / "failure.log").write_text(traceback.format_exc())
    finally:
        if args.display_comparison:
            for name, text in display_settings.items():
                override = re.search(r"Override " + name + r": ([0-9x]+)", text)
                try:
                    probe.command("shell", "wm", name, override[1] if override else "reset")
                except (OSError, RuntimeError) as error:
                    report["cleanup_error"] = str(error)
        for name, value in animation_settings.items():
            try:
                if value == "null":
                    probe.command("shell", "settings", "delete", "global", name)
                else:
                    probe.command("shell", "settings", "put", "global", name, value)
            except (OSError, RuntimeError) as error:
                report["cleanup_error"] = str(error)
    (directory / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())

#!/usr/bin/env python3
"""Interact with an installed release APK on an isolated Android emulator."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import socket
import subprocess
import tempfile
import time
import traceback
import urllib.error
import urllib.request
import xml.etree.ElementTree as ET


class Probe:
    def __init__(self, adb, serial, package, directory):
        self.adb, self.serial, self.package, self.directory = adb, serial, package, directory
        self.samples = 0
        self.forwarded = []
        self.dump_prefix = "/data/local/tmp/inout-validation-" + secrets.token_hex(8)

    def command(self, *args, check=True):
        result = subprocess.run([str(self.adb), "-s", self.serial, *map(str, args)],
                                text=True, capture_output=True, timeout=30, check=False)
        if check and result.returncode:
            raise RuntimeError("Android command failed: " + result.stderr[-1000:])
        return result.stdout.strip()

    def tree(self):
        for _ in range(4):
            self.samples += 1
            remote = self.dump_prefix + "-" + str(self.samples) + ".xml"
            output = self.command("shell", "uiautomator", "dump", remote, check=False)
            (self.directory / f"accessibility-{self.samples:03}.log").write_text(output)
            try:
                xml = self.command("shell", "cat", remote)
                root = ET.fromstring(xml)
                (self.directory / f"accessibility-{self.samples:03}.xml").write_text(xml)
                return root
            except RuntimeError as error:
                if "No such file" not in str(error):
                    raise
                time.sleep(0.5)
        raise RuntimeError("Android did not produce fresh accessibility XML; see dump diagnostics")

    def click(self, label, package=None, ensure_checked=False):
        width, height = self.size()
        for attempt in range(10):
            nodes = [n for n in self.tree().iter("node")
                     if label in (n.get("text"), n.get("content-desc"))
                     and (package is None or n.get("package") == package)]
            nodes.sort(key=lambda n: n.get("clickable") != "true")
            for node in nodes:
                if ensure_checked and node.get("checked") == "true":
                    return
                bounds = list(map(int, re.findall(r"[0-9]+", node.get("bounds", ""))))
                if len(bounds) == 4 and bounds[2] > bounds[0] and bounds[3] > bounds[1]:
                    self.command("shell", "input", "tap", (bounds[0] + bounds[2]) // 2,
                                 (bounds[1] + bounds[3]) // 2)
                    time.sleep(0.3)
                    return
            first, last = (0.8, 0.3) if attempt < 5 else (0.3, 0.8)
            self.command("shell", "input", "swipe", width // 2, int(height * first),
                         width // 2, int(height * last), 300)
        raise RuntimeError("Native control was not reachable: " + label)

    def size(self):
        sizes = re.findall(r"([0-9]+)x([0-9]+)", self.command("shell", "wm", "size"))
        if not sizes:
            raise RuntimeError("Android did not report display dimensions")
        return tuple(map(int, sizes[-1]))

    def wait_label(self, label):
        for _ in range(10):
            if any(label in (n.get("text"), n.get("content-desc")) for n in self.tree().iter("node")):
                return
            time.sleep(0.4)
        raise RuntimeError("Native control did not appear: " + label)

    def compact_action(self, label):
        width, _ = self.size()
        for node in self.tree().iter("node"):
            if label not in (node.get("text"), node.get("content-desc")) or node.get("clickable") != "true":
                continue
            bounds = list(map(int, re.findall(r"[0-9]+", node.get("bounds", ""))))
            if len(bounds) == 4 and bounds[2] > bounds[0] and bounds[3] > bounds[1]:
                action_width = bounds[2] - bounds[0]
                if action_width >= width * 0.75:
                    raise RuntimeError("Sharing action still stretches across the mobile screen")
                return {"screen_width_px": width, "width_px": action_width, "height_px": bounds[3] - bounds[1]}
        raise RuntimeError("Compact sharing action was not visible: " + label)

    def launch(self):
        self.command("shell", "am", "start", "-n",
                     self.package + "/io.github.zocs.inoutnext.MainActivity")
        self.wait_label("Start sharing")

    def origin(self):
        width, height = self.size()
        for _ in range(10):
            root = self.tree()
            text = " ".join(n.get("text", "") + " " + n.get("content-desc", "") for n in root.iter("node"))
            match = re.search(r"http://127[.]0[.]0[.]1:([0-9]+)", text)
            if match:
                device_port = int(match.group(1))
                host_port = int(self.command("forward", "tcp:0", "tcp:" + str(device_port)))
                self.forwarded.append(host_port)
                return "http://127.0.0.1:" + str(host_port), device_port
            self.command("shell", "input", "swipe", width // 2, int(height * 0.25), width // 2, int(height * 0.7), 300)
        raise RuntimeError("The running host did not expose its local address")

    @staticmethod
    def request(origin, method, path, body=None, headers=None):
        request = urllib.request.Request(origin + path, data=body, method=method, headers=headers or {})
        try:
            with urllib.request.urlopen(request, timeout=5) as response:
                return response.status, response.read()
        except urllib.error.HTTPError as response:
            return response.code, response.read()

    def stopped(self, origin):
        for _ in range(20):
            try:
                self.request(origin, "GET", "/api/v1/status")
            except (OSError, urllib.error.URLError):
                return
            time.sleep(0.25)
        raise RuntimeError("Stop left the listener available")


def sign_for_emulator(apk, sdk, directory):
    signed = directory / "emulator-only.apk"
    with tempfile.TemporaryDirectory(prefix="inout-emulator-signing-") as temporary:
        root = Path(temporary)
        password = root / "password"
        password.write_text(secrets.token_urlsafe(48))
        password.chmod(0o600)
        key_password = root / "key-password"
        key_password.write_text(password.read_text())
        key_password.chmod(0o600)
        store = root / "emulator.jks"
        subprocess.run(["keytool", "-genkeypair", "-keystore", str(store), "-storetype", "JKS",
                        "-storepass:file", str(password), "-keypass:file", str(key_password),
                        "-alias", "emulator-only", "-keyalg", "RSA", "-keysize", "2048",
                        "-validity", "2", "-dname", "CN=Inout Emulator Validation"],
                       capture_output=True, check=True)
        signer = sdk / "build-tools/36.0.0/apksigner"
        subprocess.run([str(signer), "sign", "--ks", str(store), "--ks-key-alias", "emulator-only",
                        "--ks-pass", "file:" + str(password), "--key-pass", "file:" + str(key_password),
                        "--out", str(signed), str(apk)], capture_output=True, check=True)
        subprocess.run([str(signer), "verify", str(signed)], capture_output=True, check=True)
    return signed


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--apk", type=Path, required=True)
    parser.add_argument("--sdk", type=Path, default=Path(os.environ.get("ANDROID_HOME", "/opt/android-sdk")))
    parser.add_argument("--serial", default="emulator-5554")
    parser.add_argument("--channel", choices=("preview", "direct"), default="preview")
    parser.add_argument("--report-dir", type=Path, required=True)
    args = parser.parse_args()
    directory = args.report_dir.resolve()
    directory.mkdir(parents=True, exist_ok=False)
    package = "io.github.zocs.inoutnext.preview" if args.channel == "preview" else "io.github.zocs.inoutnext"
    probe = Probe(args.sdk / "platform-tools/adb", args.serial, package, directory)
    report = {"passed": False, "physical_device": False, "release_signature": False, "cases": []}
    safe_emulator = False
    original_activity_policy = None
    logcat = None
    log_stream = None
    try:
        if not args.serial.startswith("emulator-") or probe.command("shell", "getprop", "ro.kernel.qemu") != "1":
            raise RuntimeError("This probe may only modify an isolated Android emulator")
        safe_emulator = True
        if probe.command("shell", "getprop", "sys.boot_completed") != "1":
            raise RuntimeError("Wait for the emulator to finish booting")
        log_stream = (directory / "logcat.log").open("w")
        logcat = subprocess.Popen([str(probe.adb), "-s", args.serial, "logcat", "-v", "threadtime"],
                                  stdout=log_stream, stderr=subprocess.STDOUT)
        badging = subprocess.check_output([str(args.sdk / "build-tools/36.0.0/aapt2"),
                                           "dump", "badging", str(args.apk)], text=True)
        if not re.search("package: name='" + re.escape(package) + "'", badging):
            raise RuntimeError("APK identity differs from the isolated test channel")
        signed = sign_for_emulator(args.apk, args.sdk, directory)
        probe.command("uninstall", package, check=False)
        probe.command("install", str(signed))
        probe.command("shell", "pm", "grant", package, "android.permission.POST_NOTIFICATIONS")
        original_activity_policy = probe.command("shell", "settings", "get", "global", "always_finish_activities")
        probe.command("shell", "settings", "put", "global", "always_finish_activities", "1")
        probe.launch()
        probe.click("Settings")
        probe.wait_label("English")
        probe.click("Ocean")
        probe.click("Slate")
        probe.click("Close")
        probe.wait_label("Start sharing")
        report["start_action"] = probe.compact_action("Start sharing")
        report["cases"].append("native settings choices and dismissal")
        probe.click("Allow uploads", ensure_checked=True)
        probe.click("Start sharing")
        probe.wait_label("Stop sharing")
        report["stop_action"] = probe.compact_action("Stop sharing")
        origin, device_port = probe.origin()
        assert probe.request(origin, "GET", "/api/v1/status")[0] == 200
        assert json.loads(probe.request(origin, "GET", "/api/v1/context")[1])["permissions"]["upload"]
        payload = bytes(range(251)) * 8356
        path = "/api/v1/content?path=android-native.bin"
        assert probe.request(origin, "PUT", path, payload)[0] == 201
        assert probe.request(origin, "GET", path)[1] == payload
        assert probe.request(origin, "GET", path, headers={"Range": "bytes=-64"}) == (206, payload[-64:])
        assert probe.request(origin, "PUT", path, b"collision")[0] == 409
        report["cases"].append("native upload/download, suffix Range and collision protection")
        probe.click("Copy address http://127.0.0.1:" + str(device_port))
        probe.wait_label("Address copied")
        probe.click("Open http://127.0.0.1:" + str(device_port))
        time.sleep(2)
        activity = probe.command("shell", "dumpsys", "activity", "activities")
        resumed = "\n".join(line for line in activity.splitlines() if "ResumedActivity" in line)
        if not ("chrome" in resumed.lower() or "browser" in resumed.lower()):
            raise RuntimeError("The local address did not open an external browser")
        assert probe.request(origin, "GET", "/api/v1/status")[0] == 200
        probe.command("shell", "input", "keyevent", 3)
        time.sleep(2)
        assert probe.request(origin, "GET", "/api/v1/status")[0] == 200
        services = probe.command("shell", "dumpsys", "activity", "services", package)
        assert "SharingService" in services and "isForeground=true" in services
        background_started = time.monotonic()
        background_checks = 0
        while time.monotonic() - background_started < 30:
            assert probe.request(origin, "GET", "/api/v1/status")[0] == 200
            assert probe.request(origin, "GET", path, headers={"Range": "bytes=-64"}) == (206, payload[-64:])
            background_checks += 1
            time.sleep(1)
        report["background_probe_seconds"] = round(time.monotonic() - background_started, 2)
        report["background_status_and_range_checks"] = background_checks
        report["cases"].append("native copy/open, transfers and sharing after browser/Home")
        probe.command("shell", "cmd", "statusbar", "expand-notifications")
        time.sleep(0.5)
        probe.click("Stop sharing", package="com.android.systemui")
        probe.stopped(origin)
        probe.command("shell", "cmd", "statusbar", "collapse")
        probe.launch()
        probe.click("Start sharing")
        probe.wait_label("Stop sharing")
        origin, device_port = probe.origin()
        # WebView reports this HTML checkbox as checkable=false/checked=false
        # even when enabled. Returning may reuse the page and its checked draft.
        # Confirm effective permissions through the normal API, then toggle only
        # through the stopped UI when the retained draft is actually disabled.
        if not json.loads(probe.request(origin, "GET", "/api/v1/context")[1])["permissions"]["upload"]:
            probe.click("Stop sharing")
            probe.wait_label("Start sharing")
            probe.click("Allow uploads")
            probe.click("Start sharing")
            probe.wait_label("Stop sharing")
            origin, device_port = probe.origin()
        assert probe.request(origin, "GET", path)[1] == payload
        assert json.loads(probe.request(origin, "GET", "/api/v1/context")[1])["permissions"]["upload"]
        host_port = int(origin.rsplit(":", 1)[1])
        with socket.create_connection(("127.0.0.1", host_port), timeout=5) as partial:
            header = ("PUT /api/v1/content?path=incomplete.bin HTTP/1.1\r\nHost: 127.0.0.1:" + str(device_port)
                      + "\r\nContent-Length: 16777216\r\n\r\n").encode()
            partial.sendall(header + b"a" * 65536)
            probe.click("Stop sharing")
            probe.wait_label("Start sharing")
        probe.click("Start sharing")
        probe.wait_label("Stop sharing")
        origin, _ = probe.origin()
        assert probe.request(origin, "GET", "/api/v1/content?path=incomplete.bin")[0] == 404
        probe.click("Stop sharing")
        probe.wait_label("Start sharing")
        probe.stopped(origin)
        report["cases"].append("notification Stop, persistence and incomplete-upload cleanup")
        report.update(passed=True, payload_bytes=len(payload), payload_sha256=hashlib.sha256(payload).hexdigest(),
                      android_api=probe.command("shell", "getprop", "ro.build.version.sdk"),
                      emulator_runtime_verified=True, notification_permission="granted for this probe")
        report["background_activity_destruction"] = "always_finish_activities enabled"
    except Exception as error:
        report["error"] = str(error) or type(error).__name__
        (directory / "failure.log").write_text(traceback.format_exc())
    finally:
        for port in probe.forwarded:
            try:
                probe.command("forward", "--remove", "tcp:" + str(port), check=False)
            except (OSError, subprocess.SubprocessError, RuntimeError):
                pass
        if safe_emulator:
            try:
                if original_activity_policy is not None:
                    if original_activity_policy == "null":
                        probe.command("shell", "settings", "delete", "global", "always_finish_activities")
                    else:
                        probe.command("shell", "settings", "put", "global", "always_finish_activities", original_activity_policy)
                probe.command("shell", "am", "force-stop", package, check=False)
            except (OSError, subprocess.SubprocessError, RuntimeError) as error:
                report["cleanup_error"] = str(error)
                pass
        if logcat is not None:
            logcat.terminate()
            try:
                logcat.wait(timeout=2)
            except subprocess.TimeoutExpired:
                logcat.kill()
                logcat.wait(timeout=2)
        if log_stream is not None:
            log_stream.close()
        (directory / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())

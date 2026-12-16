#!/usr/bin/env python3
"""Build, inspect and exercise real Apple host controls with XCUITest.

iOS uses an unsigned XcodeGen composition around the existing Rust/Tauri
library for simulator tests or device compilation. It needs no physical-device
tooling or signing account. This is not a store archive, a replacement Rust
renderer, or physical-device validation.
"""

import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import plistlib
import shutil
import socket
import subprocess

PROJECT = Path(__file__).resolve().parents[1]
NATIVE = PROJECT / "apps/desktop/src-tauri"


def target_dir():
    configured = Path(os.environ.get("CARGO_TARGET_DIR", str(NATIVE / "target")))
    return configured if configured.is_absolute() else PROJECT / configured


def execute(command, records, directory, name, *, env=None):
    print(f"{name}: starting", flush=True)
    log = directory / (name + ".log")
    with log.open("x") as stream:
        result = subprocess.run(command, cwd=PROJECT, env=env, stdout=stream,
                                stderr=subprocess.STDOUT, timeout=1800, check=False)
    records.append({"step": name, "command": command, "exit_code": result.returncode})
    (directory / "steps.json").write_text(json.dumps(records, indent=2) + "\n")
    if result.returncode:
        raise RuntimeError(f"{name} failed; see {log}")
    print(f"{name}: passed", flush=True)


def inspect_resources(app, target):
    resources = app / ("Contents/Resources/web" if target == "macos" else "assets/web")
    expected = PROJECT / "apps/web/out"
    source = {p.relative_to(expected): p.read_bytes() for p in expected.rglob("*") if p.is_file()}
    actual = {p.relative_to(resources): p.read_bytes() for p in resources.rglob("*") if p.is_file()}
    if not source or actual != source:
        raise RuntimeError("Built application resources differ from the current static export")
    return {"files": len(source), "bytes": sum(map(len, source.values()))}


def inspect_controls(summary_path):
    try:
        summary = json.loads(summary_path.read_text())
    except (OSError, ValueError) as error:
        raise RuntimeError("Could not read the native test-result summary") from error
    if not isinstance(summary, dict) or summary.get("result") != "Passed" or any(
        summary.get(key) != count for key, count in {
            "totalTestCount": 3, "passedTests": 3, "failedTests": 0,
            "skippedTests": 0, "expectedFailures": 0}.items()
    ):
        raise RuntimeError("Native controls require three passing tests with no skipped or expected failures")
    return summary


def ios_project(directory, identity, architecture, triple=None):
    config = json.loads((NATIVE / "tauri.ios.conf.json").read_text())["bundle"]["iOS"]
    triple = triple or ("x86_64-apple-ios" if architecture == "x86_64" else "aarch64-apple-ios-sim")
    library = target_dir() / triple / "release/libshare_desktop_lib.a"
    assets = directory / "assets"
    shutil.copytree(PROJECT / "apps/web/out", assets / "web")
    with (NATIVE / "Info.ios.plist").open("rb") as stream:
        info = plistlib.load(stream)
    product = json.loads((PROJECT / "product.json").read_text())
    info.update({"CFBundleDisplayName": product["name"], "CFBundleShortVersionString": product["version"],
                 "CFBundleVersion": config["bundleVersion"], "LSRequiresIPhoneOS": True,
                 "UILaunchScreen": {}, "UISupportedInterfaceOrientations": [
                     "UIInterfaceOrientationPortrait", "UIInterfaceOrientationLandscapeLeft",
                     "UIInterfaceOrientationLandscapeRight"]})
    frameworks = ["UIKit", "WebKit", "Metal", "MetalKit", "QuartzCore", "CoreGraphics", "Security"]
    spec = {"name": "AppleHost", "options": {"deploymentTarget": {"iOS": config["minimumSystemVersion"]}},
            "targets": {"AppleHost": {"type": "application", "platform": "iOS",
                "sources": [{"path": str(PROJECT / "apps/desktop/apple/main.mm")},
                            {"path": str(assets), "type": "folder", "buildPhase": "resources"}],
                "info": {"path": "Info.plist", "properties": info},
                "settings": {"base": {"PRODUCT_BUNDLE_IDENTIFIER": identity["application_id"],
                    "PRODUCT_NAME": identity["product_name"], "ARCHS": architecture, "CODE_SIGNING_ALLOWED": "NO",
                    "ENABLE_USER_SCRIPT_SANDBOXING": "NO", "CLANG_CXX_LANGUAGE_STANDARD": "c++17",
                    "OTHER_LDFLAGS": ["$(inherited)", str(library), "-lswiftCore", "-lswiftFoundation",
                                      "-lswiftDispatch", "-lswiftCompatibility56"],
                    "LIBRARY_SEARCH_PATHS": ["$(inherited)", str(library.parent), "$(SDKROOT)/usr/lib/swift",
                        "$(DEVELOPER_DIR)/Toolchains/XcodeDefault.xctoolchain/usr/lib/swift/$(PLATFORM_NAME)"]}},
                "dependencies": [{"sdk": f + ".framework"} for f in frameworks]}}}
    path = directory / "ios-project.json"
    path.write_text(json.dumps(spec, indent=2) + "\n")
    return path


def ui_project(directory, target, app, identifier, port):
    sources = directory / "UITests"
    sources.mkdir()
    shutil.copy(PROJECT / "tests/apple/HostUITests.swift", sources)
    constants = {"applicationPath": str(app), "applicationIdentifier": identifier,
                 "testPort": str(port), "sharedFixturePath": str(directory / "shared")}
    (sources / "Configuration.swift").write_text("\n".join(
        "let " + key + " = " + json.dumps(value, ensure_ascii=False) for key, value in constants.items()) + "\n")
    apple_platform = "macOS" if target == "macos" else "iOS"
    spec = {"name": "AppleControls", "options": {"deploymentTarget": {apple_platform: "15.0"}},
            "settings": {"base": {"SWIFT_VERSION": "5.0", "CODE_SIGN_IDENTITY": "-",
                "CODE_SIGNING_ALLOWED": "YES", "GENERATE_INFOPLIST_FILE": "YES"}},
            "targets": {"HostUITests": {"type": "bundle.ui-testing", "platform": apple_platform,
                "sources": [{"path": str(sources)}],
                "info": {"path": "UITests-Info.plist", "properties": {
                    "NSAppTransportSecurity": {"NSAllowsLocalNetworking": True}}},
                "settings": {"base": {"PRODUCT_BUNDLE_IDENTIFIER": "io.github.zocs.inoutnext.uitests"}}}},
            "schemes": {"AppleControls": {"build": {"targets": {"HostUITests": ["test"]}},
                "test": {"targets": ["HostUITests"], "gatherCoverageData": False}}}}
    path = directory / "ui-project.json"
    path.write_text(json.dumps(spec, indent=2) + "\n")
    return path


def macos_launch(app, directory, records):
    relocated = directory / "relocated" / app.name
    shutil.copytree(app, relocated, symlinks=True)
    with (relocated / "Contents/Info.plist").open("rb") as stream:
        info = plistlib.load(stream)
    executable = relocated / "Contents/MacOS" / info["CFBundleExecutable"]
    with (directory / "macos-launch.log").open("x") as stream:
        process = subprocess.Popen([str(executable)], cwd=relocated.parent, stdout=stream, stderr=stream)
        try:
            execute(["swift", str(PROJECT / "tests/apple/WindowProbe.swift"), str(process.pid), info["CFBundleIdentifier"]],
                    records, directory, "macos-window")
            result = process.wait(timeout=20)
            if result != 0:
                raise RuntimeError("Relocated macOS host did not exit cleanly after native termination")
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=10)
    return {"relocated": True, "visible_window": True, "native_termination_exit_code": result,
            "sharing_controls": "not exercised by the launch probe"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--platform", choices=["macos", "ios"], required=True)
    parser.add_argument("--simulator", help="Available booted simulator UDID; required for iOS")
    parser.add_argument("--skip-build", action="store_true")
    parser.add_argument("--reuse-web-export", action="store_true", help="Build hosts against an existing verified static export")
    parser.add_argument("--app", type=Path, help="Existing .app for --skip-build")
    parser.add_argument("--launch-only", action="store_true", help="macOS window/relocation/quit probe; no control-interaction claim")
    parser.add_argument("--device-build-only", action="store_true", help="Compile an unsigned iOS arm64 device app; no installation/runtime claim")
    parser.add_argument("--report-dir", type=Path)
    args = parser.parse_args()
    if platform.system() != "Darwin":
        parser.error("Apple validation requires macOS/Xcode")
    if args.platform == "ios" and not args.simulator and not args.device_build_only:
        parser.error("--simulator is required for iOS")
    if args.skip_build and not args.app:
        parser.error("--skip-build requires --app")
    if args.launch_only and args.platform != "macos":
        parser.error("--launch-only applies only to macOS")
    if args.device_build_only and (args.platform != "ios" or args.simulator or args.skip_build):
        parser.error("--device-build-only requires iOS, a fresh build and no simulator")
    directory = (args.report_dir or PROJECT / ".local/validation" /
                 ("apple-" + args.platform + "-" + datetime.datetime.now().strftime("%Y%m%d-%H%M%S"))).resolve()
    directory.mkdir(parents=True, exist_ok=False)
    records = []
    identity = json.loads((PROJECT / "config/native-identity.json").read_text())
    environment = os.environ.copy()
    try:
        execute(["python3", str(PROJECT / "scripts/sync_product.py"), "--check"],
                records, directory, "product-check")
        if not args.skip_build:
            if args.reuse_web_export:
                if not (PROJECT / "apps/web/out/index.html").is_file():
                    raise RuntimeError("Build the static web export before reusing it")
            else:
                execute(["npm", "--prefix", "apps/web", "run", "build"], records, directory, "web-build")
            if args.platform == "macos":
                execute(["npm", "--prefix", "apps/desktop", "run", "tauri", "--", "build", "--no-bundle",
                         "--config", '{"build":{"beforeBuildCommand":""}}', "--", "--locked"],
                        records, directory, "macos-build")
                execute(["npm", "--prefix", "apps/desktop", "run", "tauri", "--", "bundle", "--ci",
                         "--bundles", "app"], records, directory, "macos-bundle")
                app = target_dir() / "release/bundle/macos" / (identity["product_name"] + ".app")
            else:
                architecture = "arm64" if args.device_build_only else ("x86_64" if platform.machine() == "x86_64" else "arm64")
                triple = "aarch64-apple-ios" if args.device_build_only else ("x86_64-apple-ios" if architecture == "x86_64" else "aarch64-apple-ios-sim")
                sdk = "iphoneos" if args.device_build_only else "iphonesimulator"
                environment["SDKROOT"] = subprocess.check_output(
                    ["xcrun", "--sdk", sdk, "--show-sdk-path"], text=True).strip()
                environment["IPHONEOS_DEPLOYMENT_TARGET"] = "15.0"
                execute(["cargo", "build", "--manifest-path", str(NATIVE / "Cargo.toml"), "--lib", "--release",
                         "--target", triple, "--features", "tauri/custom-protocol", "--locked"],
                        records, directory, "ios-rust-build", env=environment)
                spec = ios_project(directory, identity, architecture, triple)
                execute(["xcodegen", "generate", "--spec", str(spec), "--project", str(directory)],
                        records, directory, "ios-generate")
                execute(["xcodebuild", "-project", str(directory / "AppleHost.xcodeproj"), "-scheme", "AppleHost",
                         "-sdk", sdk, "-configuration", "Release", "-destination",
                         "generic/platform=iOS" if args.device_build_only else "id=" + args.simulator,
                         "-derivedDataPath", str(directory / "DerivedHost"), "build"],
                        records, directory, "ios-xcode-build")
                app = directory / ("DerivedHost/Build/Products/Release-" + sdk) / (identity["product_name"] + ".app")
        else:
            app = args.app.resolve()
        resources = inspect_resources(app, args.platform)
        with (app / ("Contents/Info.plist" if args.platform == "macos" else "Info.plist")).open("rb") as stream:
            emitted = plistlib.load(stream)
        if emitted["CFBundleIdentifier"] != identity["application_id"]:
            raise RuntimeError("Emitted identity differs from stable native identity")
        executable = app / ("Contents/MacOS" if args.platform == "macos" else "") / emitted["CFBundleExecutable"]
        architectures = subprocess.check_output(["lipo", "-archs", str(executable)], text=True).strip().split()
        executable_sha256 = hashlib.sha256(executable.read_bytes()).hexdigest()
        linkage = subprocess.check_output(["otool", "-L", str(executable)], text=True)
        dependencies = [line.strip().split(" (", 1)[0] for line in linkage.splitlines()[1:]]
        if any(not path.startswith(("/usr/lib/", "/System/Library/"))
               for path in dependencies):
            raise RuntimeError("Application imports a non-system library; validate its packaging explicitly")
        (directory / "linkage.txt").write_text(linkage)
        launch = macos_launch(app, directory, records) if args.platform == "macos" else None
        if args.platform == "ios" and not args.device_build_only:
            execute(["xcrun", "simctl", "install", args.simulator, str(app)], records, directory, "ios-install")
        with socket.socket() as reservation:
            reservation.bind(("127.0.0.1", 0))
            port = reservation.getsockname()[1]
        controls = None
        if not args.launch_only and not args.device_build_only:
            spec = ui_project(directory, args.platform, app, identity["application_id"], port)
            execute(["xcodegen", "generate", "--spec", str(spec), "--project", str(directory)],
                    records, directory, "ui-generate")
            destination = "platform=macOS" if args.platform == "macos" else "id=" + args.simulator
            execute(["xcodebuild", "-project", str(directory / "AppleControls.xcodeproj"), "-scheme", "AppleControls",
                     "-destination", destination, "-derivedDataPath", str(directory / "DerivedTests"),
                     "-resultBundlePath", str(directory / "controls.xcresult"),
                     "-parallel-testing-enabled", "NO", "test"], records, directory, "ui-tests")
            execute(["xcrun", "xcresulttool", "get", "test-results", "summary",
                     "--path", str(directory / "controls.xcresult")], records, directory, "ui-summary")
            controls = inspect_controls(directory / "ui-summary.log")
        report = {"passed": True, "platform": args.platform, "resources": resources,
                  "architectures": architectures, "dependencies": dependencies,
                  "executable_sha256": executable_sha256,
                  "launch": launch, "control_interactions_tested": controls is not None,
                  "controls": controls,
                  "unsigned_device_build_only": args.device_build_only,
                  "application_id": emitted["CFBundleIdentifier"], "app": str(app),
                  "physical_device": False, "store_clearance": False, "steps": records}
        (directory / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps(report, indent=2))
        return 0
    except (OSError, RuntimeError, subprocess.SubprocessError) as error:
        (directory / "report.json").write_text(json.dumps({"passed": False, "platform": args.platform,
                                                       "error": str(error), "steps": records}, indent=2) + "\n")
        print(str(error), flush=True)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())

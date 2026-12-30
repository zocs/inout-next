#!/usr/bin/env python3
"""Build an unsigned ARM64 native Android candidate with pinned Gradle and notices."""
import argparse
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import urllib.request

WRAPPER_URL = "https://raw.githubusercontent.com/gradle/gradle/v8.14.0/gradle/wrapper/gradle-wrapper.jar"
WRAPPER_SHA256 = "7d3a4ac4de1c32b59bc6a4eb8ecb8e612ccd0cf1ae1e99f66902da64df296172"

def main():
    root = Path(__file__).resolve().parents[1]
    clients = [name for name in ("egui", "slint") if (root / "apps" / ("native-" + name) / "android").is_dir()]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--client", choices=clients, default=clients[0] if clients else None)
    parser.add_argument("--sdk", type=Path, required=True)
    parser.add_argument("--ndk", default="28.2.13676358")
    parser.add_argument("--target-dir", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if not clients: raise SystemExit("This branch has no native Android adapter")
    app = root / "apps" / ("native-" + args.client)
    project = app / "android"
    wrapper = project / "gradle/wrapper/gradle-wrapper.jar"
    if not wrapper.exists():
        urllib.request.urlretrieve(WRAPPER_URL, wrapper)
    if hashlib.sha256(wrapper.read_bytes()).hexdigest() != WRAPPER_SHA256:
        raise SystemExit("Gradle wrapper checksum mismatch")
    ndk = args.sdk.resolve() / "ndk" / args.ndk / "toolchains/llvm/prebuilt/linux-x86_64/bin"
    env = os.environ.copy()
    env.update({"ANDROID_HOME": str(args.sdk.resolve()), "ANDROID_NDK_ROOT": str(args.sdk.resolve() / "ndk" / args.ndk),
        "CARGO_TARGET_DIR": str(args.target_dir.resolve()), "CARGO_BUILD_JOBS": "2",
        "CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER": str(ndk / "aarch64-linux-android26-clang"),
        "CC_aarch64_linux_android": str(ndk / "aarch64-linux-android26-clang"),
        "CXX_aarch64_linux_android": str(ndk / "aarch64-linux-android26-clang++"),
        "AR_aarch64_linux_android": str(ndk / "llvm-ar")})
    subprocess.run(["cargo", "rustc", "--manifest-path", str(app / "Cargo.toml"), "--target", "aarch64-linux-android", "--lib", "--crate-type", "cdylib", "--release", "--locked"], env=env, check=True)
    library = "libshare_native_" + args.client + ".so"
    jni = project / "app/src/main/jniLibs/arm64-v8a"
    jni.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(args.target_dir / "aarch64-linux-android/release" / library, jni / library)
    assets = project / "app/src/main/assets"
    licenses = assets / "LICENSES"
    licenses.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(root / "LICENSE", assets / "LICENSE")
    shutil.copyfile(app / "THIRD_PARTY.md", assets / "THIRD_PARTY.md")
    shutil.copyfile(root / "LICENSES/public-assets.md", licenses / "public-assets.md")
    for path in (app / "LICENSES").glob("*"):
        if path.is_symlink() or not path.is_file(): raise SystemExit("Native licences must be regular files")
        shutil.copyfile(path, licenses / path.name)
    subprocess.run(["bash", str(project / "gradlew"), "-p", str(project), "assembleRelease"], env=env, check=True)
    args.output.mkdir(parents=True, exist_ok=True)
    apk = args.output / ("inout-native-" + args.client + "-android-arm64-unsigned.apk")
    shutil.copyfile(project / "app/build/outputs/apk/release/app-release-unsigned.apk", apk)
    print("Built unsigned candidate: " + str(apk))

if __name__ == "__main__":
    main()

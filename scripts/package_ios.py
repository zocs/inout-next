"""Package an unsigned ARM64 iOS device app for user-controlled signing."""
import argparse
from pathlib import Path
import plistlib
import struct
import zipfile


def package_ios(app, output, notice_root=None):
    app, output = Path(app), Path(output)
    if app.is_symlink() or not app.is_dir() or app.suffix != ".app":
        raise ValueError("Expected a regular iOS application bundle")
    info = plistlib.loads((app / "Info.plist").read_bytes())
    if info.get("CFBundleSupportedPlatforms") != ["iPhoneOS"]:
        raise ValueError("An iOS device application is required; simulator apps are not IPAs")
    name = info.get("CFBundleExecutable")
    if not isinstance(name, str) or not name or Path(name).name != name:
        raise ValueError("Invalid application executable name")
    data = (app / name).read_bytes()
    if len(data) < 32 or data[:4] != bytes.fromhex("cffaedfe") or struct.unpack_from("<I", data, 4)[0] != 0x100000c:
        raise ValueError("Expected an ARM64 Mach-O device executable")
    members = sorted(app.rglob("*"))
    if any(path.is_symlink() for path in members):
        raise ValueError("Application bundle must not contain symlinks")
    if any(path.name in ("BUILD-INFO.json", "embedded.mobileprovision", "_CodeSignature") for path in members):
        raise ValueError("Expected an unsigned bundle without provisioning or private build metadata")
    if output.suffix != ".ipa" or output.exists():
        raise ValueError("Use a fresh .ipa output path")
    output.parent.mkdir(parents=True, exist_ok=True)
    notices = []
    if notice_root is not None:
        notice_root = Path(notice_root)
        for name in ("LICENSE", "THIRD_PARTY.md"):
            source = notice_root / name
            if source.is_symlink() or not source.is_file():
                raise ValueError("Missing regular application notice: " + name)
            notices.append((source, name))
        for source in sorted((notice_root / "LICENSES").rglob("*")):
            if source.is_symlink():
                raise ValueError("Application notices must not contain symlinks")
            if source.is_file(): notices.append((source, source.relative_to(notice_root).as_posix()))
    try:
        with zipfile.ZipFile(output, "x", compression=zipfile.ZIP_DEFLATED) as archive:
            for path in members:
                if path.is_file():
                    archive.write(path, "Payload/" + app.name + "/" + path.relative_to(app).as_posix())
            for source, name in notices:
                archive.write(source, "Payload/" + app.name + "/" + name)
        return output
    except Exception:
        output.unlink(missing_ok=True)
        raise


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--app", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--notice-root", type=Path, default=Path(__file__).resolve().parents[1])
    args = parser.parse_args()
    try:
        print(package_ios(args.app, args.output, args.notice_root))
    except (OSError, ValueError, plistlib.InvalidFileException) as error:
        parser.exit(1, "iOS packaging error: " + str(error) + "\n")

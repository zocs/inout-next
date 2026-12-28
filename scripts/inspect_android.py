#!/usr/bin/env python3
"""Inspect preview APK bytes; signing and target-device runtime are separate gates."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import struct
import subprocess
import sys
import zipfile

from prepare_android_assets import MAX_BYTES, MAX_FILES, MAX_INDEX_BYTES, checked_name, build_index

ABI_TARGETS = {"aarch64": "arm64-v8a", "x86_64": "x86_64"}
MACHINES = {"arm64-v8a": 183, "x86_64": 62}
PREVIEW_ID = "io.github.zocs.inoutnext.preview"
MAX_APK_BYTES = 512 * 1024 * 1024
MAX_LIBRARY_BYTES = 128 * 1024 * 1024


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def parse_index(data):
    if len(data) > MAX_INDEX_BYTES or not data.endswith(b"\n"):
        raise ValueError("The packaged resource index is oversized or incomplete")
    try:
        header, table = data.decode("ascii").split("\n", 1)
        kind, snapshot, count, total = header.split("\t")
        if (kind != "INOUTWEB1" or not re.fullmatch(r"[0-9a-f]{64}", snapshot)
                or not count.isdecimal() or not total.isdecimal()
                or not 1 <= int(count) <= MAX_FILES or int(total) > MAX_BYTES
                or sha256(table.encode("ascii")) != snapshot):
            raise ValueError("The resource index header or table checksum is invalid")
        entries = {}
        previous = ""
        summed = 0
        for row in table[:-1].split("\n"):
            digest, size, name = row.split("\t")
            checked_name(name)
            if (not re.fullmatch(r"[0-9a-f]{64}", digest) or not size.isdecimal()
                    or int(size) > MAX_BYTES or name <= previous):
                raise ValueError("Resource index entries must have valid sizes/hashes and sorted unique paths")
            entries[name] = {"bytes": int(size), "sha256": digest}
            previous = name
            summed += int(size)
        if len(entries) != int(count) or summed != int(total) or summed > MAX_BYTES:
            raise ValueError("The resource index count or total differs")
        directories = {"_next"}
        for name in entries:
            parts = name.split("/")
            directories.update("/".join(parts[:depth]) for depth in range(1, len(parts)))
        if "index.html" not in entries or directories.intersection(entries):
            raise ValueError("The entrypoint is missing or resource files conflict with directories")
        return {"snapshot": snapshot, "entries": entries, "total_bytes": summed}
    except (UnicodeError, TypeError) as error:
        raise ValueError("The resource index must be valid ASCII") from error


def inspect_elf(data, abi):
    if len(data) < 64 or data[:7] != b"\x7fELF\x02\x01\x01":
        raise ValueError("A native library is not a complete little-endian ELF64")
    fields = struct.unpack_from("<HHIQQQIHHHHHH", data, 16)
    kind, machine, version, _, phoff, _, _, ehsize, phsize, phcount, _, _, _ = fields
    if (kind != 3 or machine != MACHINES[abi] or version != 1 or ehsize != 64
            or phsize != 56 or not 1 <= phcount <= 4096 or phoff < 64
            or phoff + phsize * phcount > len(data)):
        raise ValueError("Native ELF architecture, type or program headers are invalid")
    loads = []
    relro = []
    for number in range(phcount):
        ptype, flags, offset, virtual, _, filesz, memsz, alignment = struct.unpack_from(
            "<IIQQQQQQ", data, phoff + number * phsize)
        if ptype not in (1, 0x6474e552):
            continue
        if filesz > memsz or offset + filesz > len(data):
            raise ValueError("Native ELF segment extends beyond its file or memory mapping")
        segment = {"offset": offset, "virtual_address": virtual, "file_bytes": filesz,
                   "memory_bytes": memsz, "alignment": alignment, "flags": flags}
        if ptype == 1:
            if (alignment < 16384 or alignment & (alignment - 1)
                    or offset % alignment != virtual % alignment):
                raise ValueError("A native ELF LOAD segment is insufficiently aligned for 16 KB pages")
            loads.append(segment)
        else:
            relro.append(segment)
    if not loads:
        raise ValueError("Native ELF has no LOAD segments")
    return {"machine": machine, "elf_class": 64, "load_segments": loads, "relro_segments": relro,
            "page_size_runtime_verified": False}


def checked_member(info):
    name = info.filename
    parts = name.rstrip("/").split("/")
    if (info.orig_filename != name or "\x00" in name or "\\" in name or name.startswith("/")
            or any(part in {"", ".", ".."} for part in parts) or ":" in parts[0]
            or info.flag_bits & 1 or info.file_size < 0):
        raise ValueError(f"Unsafe or encrypted APK archive member: {name!r}")
    mode = info.external_attr >> 16
    if stat.S_IFMT(mode) not in (0, stat.S_IFREG, stat.S_IFDIR):
        raise ValueError(f"APK archive contains a nonregular member: {name!r}")


def native_zip_offset(archive, info):
    archive.fp.seek(info.header_offset)
    header = archive.fp.read(30)
    if len(header) != 30 or header[:4] != b"PK\x03\x04":
        raise ValueError("A native library ZIP local header is malformed")
    name_length, extra_length = struct.unpack_from("<HH", header, 26)
    return info.header_offset + 30 + name_length + extra_length


def inspect_archive(archive, abi, index, public_asset_notice):
    indexed = parse_index(index)
    infos = archive.infolist()
    if len(infos) > 50_000 or sum(info.file_size for info in infos) > MAX_APK_BYTES:
        raise ValueError("APK archive exceeds inspection bounds")
    names = set()
    for info in infos:
        checked_member(info)
        if info.filename in names:
            raise ValueError(f"Duplicate APK archive member: {info.filename}")
        names.add(info.filename)
    if "AndroidManifest.xml" not in names or "assets/inout-web-index.tsv" not in names:
        raise ValueError("APK lacks its manifest or indexed resource contract")
    if archive.read("assets/inout-web-index.tsv") != index:
        raise ValueError("The APK resource index differs from the prepared export index")
    notice_name = "assets/LICENSES/public-assets.md"
    if notice_name not in names:
        raise ValueError("APK compression notice is missing")
    notice = archive.getinfo(notice_name)
    if notice.file_size != len(public_asset_notice) or archive.read(notice) != public_asset_notice:
        raise ValueError("APK compression notice differs from its complete source document")
    expected = {"assets/web/" + name for name in indexed["entries"]}
    actual = {info.filename for info in infos if info.filename.startswith("assets/web/") and not info.is_dir()}
    if expected != actual:
        raise ValueError("APK web resource names/count differ from the indexed export")
    for name, entry in indexed["entries"].items():
        info = archive.getinfo("assets/web/" + name)
        if info.file_size != entry["bytes"] or sha256(archive.read(info)) != entry["sha256"]:
            raise ValueError(f"APK web resource bytes/hash differ: {name}")
    abis = set()
    libraries = []
    for info in infos:
        if info.filename.startswith("lib/") and not info.is_dir():
            parts = info.filename.split("/")
            if len(parts) != 3 or not parts[2].endswith(".so"):
                raise ValueError("APK contains an unexpected native-library path")
            abis.add(parts[1])
        if not info.filename.endswith(".so") or info.is_dir():
            continue
        parts = info.filename.split("/")
        if len(parts) != 3 or parts[:2] != ["lib", abi] or info.file_size > MAX_LIBRARY_BYTES:
            raise ValueError("APK contains a missing/unexpected ABI or native-library path")
        data = archive.read(info)
        native = inspect_elf(data, abi)
        offset = native_zip_offset(archive, info)
        if info.compress_type == zipfile.ZIP_STORED and offset % 16384:
            raise ValueError("An uncompressed native library is not ZIP aligned to 16 KB")
        native.update({"path": info.filename, "sha256": sha256(data), "bytes": len(data),
                       "zip_data_offset": offset, "zip_compression": info.compress_type,
                       "zip_16kb_aligned": offset % 16384 == 0 if info.compress_type == zipfile.ZIP_STORED else None})
        libraries.append(native)
    if abis != {abi} or not libraries:
        raise ValueError("APK must contain exactly the requested ABI and at least one native library")
    return {"resource_count": len(expected), "resource_bytes": indexed["total_bytes"],
            "resource_snapshot": indexed["snapshot"], "abis": sorted(abis), "libraries": libraries,
            "public_asset_notice": {"path": notice_name, "bytes": len(public_asset_notice),
                                    "sha256": sha256(public_asset_notice)}}


def parse_badging(text, label, abi, version_name, version_code, application_id=PREVIEW_ID):
    if application_id not in (PREVIEW_ID, "io.github.zocs.inoutnext"):
        raise ValueError("Unknown Android distribution identity")
    package = re.search(r"^package: name='([^']+)' versionCode='([^']+)' versionName='([^']+)'", text, re.M)
    minimum = re.search(r"^(?:minSdkVersion|sdkVersion):'(\d+)'", text, re.M)
    target = re.search(r"^targetSdkVersion:'(\d+)'", text, re.M)
    display = re.search(r"^application-label:'([^']*)'", text, re.M)
    native = re.search(r"^native-code:(.*)$", text, re.M)
    permissions = sorted(set(re.findall(r"^uses-permission(?:-sdk-\d+)?: name='([^']+)'", text, re.M)))
    required = ["android.permission.INTERNET"]
    if version_code >= 100003:
        required += ["android.permission.FOREGROUND_SERVICE", "android.permission.FOREGROUND_SERVICE_DATA_SYNC",
                     "android.permission.POST_NOTIFICATIONS"]
    if version_code >= 100008:
        required += ["android.permission.MANAGE_EXTERNAL_STORAGE",
                     "android.permission.READ_EXTERNAL_STORAGE", "android.permission.WRITE_EXTERNAL_STORAGE"]
    allowed_permissions = [sorted(required), sorted(required + [application_id + ".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"])]
    if (not all((package, minimum, target, display, native))
            or package.groups() != (application_id, str(version_code), version_name)
            or minimum.group(1) != "24" or target.group(1) != "36"
            or display.group(1) != label or re.findall(r"'([^']+)'", native.group(1)) != [abi]
            or permissions not in allowed_permissions):
        raise ValueError("APK manifest does not match the scoped preview identity/version/SDK/label/ABI/permissions")
    return {"application_id": package.group(1), "version_code": version_code, "version_name": version_name,
            "min_sdk": 24, "target_sdk": 36, "label": label, "permissions": permissions}


def run_tool(command):
    result = subprocess.run([str(part) for part in command], capture_output=True, text=True, timeout=90)
    return {"command": [str(part) for part in command], "exit_code": result.returncode,
            "stdout": result.stdout, "stderr": result.stderr}


def inspect_sharing_service(text):
    lines = text.splitlines()
    matches = []
    for index, line in enumerate(lines):
        if not re.match(r"[ ]*E: service\b", line):
            continue
        indent = len(line) - len(line.lstrip())
        block = []
        for following in lines[index + 1:]:
            if following.strip().startswith("E:") and len(following) - len(following.lstrip()) <= indent:
                break
            block.append(following)
        value = "\n".join(block)
        if re.search(r':name[(][^)]*[)]="io[.]github[.]zocs[.]inoutnext[.]SharingService"', value):
            matches.append(value)
    if (len(matches) != 1 or not re.search(r"exported[^=]*=false", matches[0])
            or not re.search(r"foregroundServiceType[^=]*=0x0*1\b", matches[0])):
        raise ValueError("APK must contain exactly one non-exported dataSync sharing service")
    return {"class": "io.github.zocs.inoutnext.SharingService", "exported": False, "type": "dataSync"}


def inspect_apk(apk, abi, web_dir, index_path, product_path, aapt2, zipalign, apksigner=None, require_signature=False,
                version_code=None, application_id=PREVIEW_ID):
    index = index_path.read_bytes()
    if build_index(web_dir) != index:
        raise ValueError("Prepared index does not match the current static export")
    product = json.loads(product_path.read_text())
    if (product.get("application_id") != "io.github.zocs.inoutnext"
            or not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", product.get("version", ""))):
        raise ValueError("Product identity/version differs from this preview profile")
    if version_code is None:
        native = Path(__file__).resolve().parents[1] / "apps/desktop/src-tauri/tauri.android.conf.json"
        version_code = json.loads(native.read_text())["bundle"]["android"]["versionCode"]
    if type(version_code) is not int or not 1 <= version_code <= 2100000000:
        raise ValueError("Expected Android version code is invalid")
    notice = product_path.parent / "LICENSES/public-assets.md"
    if notice.is_symlink() or notice.parent.is_symlink() or not notice.is_file():
        raise ValueError("Compression notice source must be a regular file beside the product source")
    public_asset_notice = notice.read_bytes()
    if apk.stat().st_size > MAX_APK_BYTES:
        raise ValueError("APK exceeds inspection size bounds")
    with zipfile.ZipFile(apk) as archive:
        archive_result = inspect_archive(archive, abi, index, public_asset_notice)
    badging = run_tool([aapt2, "dump", "badging", apk])
    if badging["exit_code"]:
        raise ValueError("aapt2 could not inspect the actual APK manifest: " + badging["stderr"])
    manifest = parse_badging(badging["stdout"], product["name"], abi, product["version"], version_code, application_id)
    service = None
    if version_code >= 100003:
        tree = run_tool([aapt2, "dump", "xmltree", apk, "--file", "AndroidManifest.xml"])
        if tree["exit_code"]:
            raise ValueError("aapt2 could not inspect the sharing service")
        service = inspect_sharing_service(tree["stdout"])
    alignment = run_tool([zipalign, "-c", "-P", "16", "-v", "4", apk])
    if alignment["exit_code"]:
        raise ValueError("Android zipalign rejected the APK alignment: " + alignment["stderr"])
    signature = {"status": "not_checked", "verified": False}
    if require_signature and not apksigner:
        raise ValueError("--require-signature requires an apksigner executable")
    if apksigner:
        verification = run_tool([apksigner, "verify", "--verbose", "--print-certs", apk])
        signature = {"status": "verified" if verification["exit_code"] == 0 else "unverified_or_unsigned",
                     "verified": verification["exit_code"] == 0, "tool": verification}
        if require_signature and not signature["verified"]:
            raise ValueError("APK signature verification failed")
    return {"passed": True, "apk": str(apk.resolve()), "sha256": sha256(apk.read_bytes()),
            "manifest": manifest, "sharing_service": service, **archive_result, "tools": [badging, alignment],
            "signature": signature, "installable_by_signature": signature["verified"],
            "target_device_verified": False, "page_size_runtime_verified": False}


def main():
    project = Path(__file__).resolve().parents[1]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("apk", type=Path)
    parser.add_argument("--abi", choices=ABI_TARGETS, default="aarch64")
    parser.add_argument("--web-dir", type=Path, default=project / "apps/web/out")
    parser.add_argument("--index", type=Path, default=project / ".local/android-assets/web-index.tsv")
    parser.add_argument("--product", type=Path, default=project / "product.json")
    sdk = Path(os.environ.get("ANDROID_HOME", os.environ.get("ANDROID_SDK_ROOT", "/opt/android-sdk")))
    parser.add_argument("--aapt2", type=Path, default=sdk / "build-tools/36.0.0/aapt2")
    parser.add_argument("--zipalign", type=Path, default=sdk / "build-tools/36.0.0/zipalign")
    parser.add_argument("--apksigner", type=Path)
    parser.add_argument("--require-signature", action="store_true")
    parser.add_argument("--version-code", type=int, help="Expected build code; defaults to native Android configuration")
    parser.add_argument("--channel", choices=("preview", "direct"), default="preview")
    parser.add_argument("--report", type=Path, required=True)
    arguments = parser.parse_args()
    try:
        result = inspect_apk(arguments.apk, ABI_TARGETS[arguments.abi], arguments.web_dir, arguments.index,
                             arguments.product, arguments.aapt2, arguments.zipalign, arguments.apksigner,
                             arguments.require_signature, version_code=arguments.version_code,
                             application_id=PREVIEW_ID if arguments.channel == "preview" else "io.github.zocs.inoutnext")
    except (OSError, ValueError, zipfile.BadZipFile, struct.error, subprocess.SubprocessError) as error:
        result = {"passed": False, "error": str(error), "target_device_verified": False}
    arguments.report.parent.mkdir(parents=True, exist_ok=True)
    arguments.report.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"passed": result["passed"], "report": str(arguments.report),
                      "error": result.get("error")}, indent=2))
    return 0 if result["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())

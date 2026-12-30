#!/usr/bin/env python3
"""Package the Windows desktop host for extraction and launch without an installer."""
import argparse
import json
from pathlib import Path
import sys
from package_portable import runtime_inputs, write_archive
from sync_product import load_product

def desktop_inputs(root: Path, binary: Path, target: str) -> dict[str, tuple[bytes, int]]:
    if target not in {"windows-x86", "windows-x64"}:
        raise ValueError("Desktop portable packaging requires a Windows target")
    inputs = runtime_inputs(root, binary, target)
    inputs["share-desktop.exe"] = inputs.pop("share-server.exe")
    inputs["QUICKSTART.txt"] = (b"""Portable desktop application

Extract the entire ZIP into a writable user directory and run share-desktop.exe.
Keep web/ and LICENSES/ beside the executable. No installer or administrator
privileges are required to extract the package or launch the app.
Microsoft Edge WebView2 Runtime must already be installed. This archive does
not install it, bypass system policy or guarantee operation on locked-down PCs.
Choose a folder and start sharing. The firewall must allow your chosen LAN port.
Settings selects language, theme and whether closing the window keeps the app
in its tray. The default closes the app and stops sharing. The tray can show
the window, stop sharing or quit. Preferences are stored in per-user app config.
Keys are not saved. Retain the licences and notices. HTTP is not encrypted.
""", 0o644)
    return inputs

def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--target", choices=["windows-x86", "windows-x64"], required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    try:
        product = load_product(args.root)
        inputs = desktop_inputs(args.root, args.binary, args.target)
        inputs["product.json"] = ((json.dumps(product, ensure_ascii=False, indent=2) + "\n").encode(), 0o644)
        archive = args.output / f'{product["slug"]}-{product["version"]}-{args.target}-portable.zip'
        digest = write_archive(archive, inputs)
        print(f"Packaged {archive.name} (SHA-256 {digest}).")
        return 0
    except (OSError, ValueError) as error:
        print(f"Desktop packaging error: {error}", file=sys.stderr)
        return 1

if __name__ == "__main__":
    raise SystemExit(main())

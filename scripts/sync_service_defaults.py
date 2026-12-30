#!/usr/bin/env python3
"""Keep generated web port defaults aligned with the Rust service configuration."""
import argparse
import json
from pathlib import Path
import sys

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    try:
        value = json.loads((args.root / "config/service-defaults.json").read_text())
        if set(value) != {"file_port", "tools_port"} or any(type(port) is not int or not 1024 <= port <= 65535 for port in value.values()) or value["file_port"] == value["tools_port"]:
            raise ValueError("Default ports must be distinct unprivileged TCP ports")
        expected = json.dumps(value, indent=2) + "\n"
        path = args.root / "apps/web/src/generated/service-defaults.json"
        if args.check:
            if not path.is_file() or path.read_text() != expected: raise ValueError("Generated service defaults are stale")
        else:
            path.parent.mkdir(parents=True, exist_ok=True); path.write_text(expected)
        print("Service defaults verified." if args.check else "Service defaults generated.")
        return 0
    except (OSError, ValueError) as error:
        print(str(error), file=sys.stderr); return 1
if __name__ == "__main__": raise SystemExit(main())

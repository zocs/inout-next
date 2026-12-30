import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from zipfile import ZipFile

PROJECT = Path(__file__).resolve().parents[1]
class DesktopPortableTests(unittest.TestCase):
    def test_gui_archive_has_exact_assets_notices_and_runtime_requirements(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            product = json.loads((PROJECT / "product.json").read_text())
            product.update(name="Harbor", slug="harbor")
            (root / "product.json").write_text(json.dumps(product))
            for name in ["LICENSE", "README.md", "THIRD_PARTY.md", "LICENSES/public-assets.md", "apps/web/out/index.html", "apps/web/out/_next/app.js"]:
                file = root / name; file.parent.mkdir(parents=True, exist_ok=True); file.write_text(name)
            binary = root / "fixture.exe"; binary.write_bytes(b"executable fixture")
            (root / "private.key").write_text("do not ship")
            result = subprocess.run([sys.executable, str(PROJECT / "scripts/package_desktop_portable.py"), "--root", str(root), "--binary", str(binary), "--target", "windows-x64", "--output", str(root / "packages")], capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            archive = next((root / "packages").glob("*.zip"))
            self.assertIn("portable", archive.name)
            with ZipFile(archive) as bundle:
                self.assertEqual(bundle.read("share-desktop.exe"), binary.read_bytes())
                self.assertEqual(bundle.read("web/_next/app.js"), b"apps/web/out/_next/app.js")
                self.assertNotIn("share-server.exe", bundle.namelist())
                self.assertNotIn("private.key", bundle.namelist())
                self.assertIn(b"WebView2", bundle.read("QUICKSTART.txt"))
                self.assertEqual(json.loads(bundle.read("product.json"))["application_id"], product["application_id"])
            self.assertTrue(archive.with_suffix(".zip.sha256").is_file())

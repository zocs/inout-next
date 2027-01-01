from pathlib import Path
import plistlib
import struct
import sys
import tempfile
import unittest
import zipfile
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from package_ios import package_ios


class IosPackageTests(unittest.TestCase):
    def fixture(self, root, platform="iPhoneOS"):
        app = root / "Example.app"
        app.mkdir()
        (app / "Info.plist").write_bytes(plistlib.dumps({"CFBundleSupportedPlatforms": [platform], "CFBundleExecutable": "example"}))
        binary = bytearray(32)
        binary[:4] = bytes.fromhex("cffaedfe")
        struct.pack_into("<I", binary, 4, 0x100000c)
        (app / "example").write_bytes(binary)
        return app

    def test_device_app_has_payload_layout(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); app = self.fixture(root)
            output = package_ios(app, root / "example.ipa")
            with zipfile.ZipFile(output) as archive:
                self.assertEqual(set(archive.namelist()), {"Payload/Example.app/Info.plist", "Payload/Example.app/example"})

    def test_simulator_bundle_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with self.assertRaisesRegex(ValueError, "simulator"):
                package_ios(self.fixture(root, "iPhoneSimulator"), root / "example.ipa")

    def test_signature_and_build_metadata_are_rejected(self):
        for name in ("_CodeSignature", "BUILD-INFO.json", "embedded.mobileprovision"):
            with self.subTest(name=name), tempfile.TemporaryDirectory() as directory:
                root = Path(directory); app = self.fixture(root)
                (app / name).write_text("fixture")
                with self.assertRaises(ValueError): package_ios(app, root / "example.ipa")

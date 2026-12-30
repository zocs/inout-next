import sys
from pathlib import Path
import tempfile
import unittest
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'scripts'))
from package_native_egui import egui_inputs, macos_app_inputs
import json
import plistlib

PROJECT = Path(__file__).resolve().parents[1]

class EguiPackageTests(unittest.TestCase):
    def test_macos_app_preserves_stable_identity_and_gui_entry(self):
        with tempfile.TemporaryDirectory() as directory:
            binary = Path(directory) / 'fixture'
            binary.write_bytes(b'fixture')
            product = json.loads((PROJECT / 'product.json').read_text())
            identity = json.loads((PROJECT / 'config/native-identity.json').read_text())
            inputs = macos_app_inputs(PROJECT, egui_inputs(PROJECT, binary, 'macos-arm64'), product)
            prefix = identity['product_name'] + '.app/Contents/'
            plist = plistlib.loads(inputs[prefix + 'Info.plist'][0])
            self.assertEqual(plist['CFBundleIdentifier'], identity['application_id'])
            self.assertEqual(plist['CFBundleExecutable'], 'share-native-egui')
            self.assertEqual(inputs[prefix + 'MacOS/share-native-egui'], (b'fixture', 0o755))
            self.assertIn(prefix + 'Resources/LICENSES/egui-MIT.txt', inputs)

    def test_native_archive_has_licences_without_browser_engine(self):
        with tempfile.TemporaryDirectory() as directory:
            binary = Path(directory) / 'fixture'
            binary.write_bytes(b'fixture')
            inputs = egui_inputs(PROJECT, binary, 'windows-x86')
            self.assertEqual(inputs['share-native-egui.exe'], (b'fixture', 0o755))
            self.assertIn('LICENSES/emoji-icon-font-MIT.txt', inputs)
            self.assertIn('LICENSES/egui-MIT.txt', inputs)
            self.assertIn('LICENSES/public-assets.md', inputs)
            self.assertFalse(any(name.startswith(('web/', 'webview2/')) for name in inputs))

    def test_linked_binary_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            binary = Path(directory) / 'fixture'
            binary.symlink_to('/missing')
            with self.assertRaisesRegex(ValueError, 'regular file'):
                egui_inputs(PROJECT, binary, 'linux-x64')

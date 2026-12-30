import sys
from pathlib import Path
import tempfile
import unittest
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'scripts'))
from package_native_egui import egui_inputs

PROJECT = Path(__file__).resolve().parents[1]

class EguiPackageTests(unittest.TestCase):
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

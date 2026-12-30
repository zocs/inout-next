import struct
import sys
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'scripts'))
from package_native_appimage import verify_legacy_binary

class LegacyAppImageTests(unittest.TestCase):
    def test_abi_and_architecture_gate(self):
        with tempfile.TemporaryDirectory() as directory:
            binary = Path(directory) / 'app'
            header = bytearray(64)
            header[:6] = b'\x7fELF\x02\x01'
            struct.pack_into('<H', header, 18, 62)
            binary.write_bytes(header)
            with patch('package_native_appimage.subprocess.check_output', return_value='(GLIBC_2.27) (GLIBC_2.2.5)'):
                verify_legacy_binary(binary)
            with patch('package_native_appimage.subprocess.check_output', return_value='(GLIBC_2.39)'):
                with self.assertRaisesRegex(ValueError, 'GLIBC_2.27'):
                    verify_legacy_binary(binary)
            struct.pack_into('<H', header, 18, 183)
            binary.write_bytes(header)
            with self.assertRaisesRegex(ValueError, 'x86-64 ELF'):
                verify_legacy_binary(binary)

    def test_symlink_cannot_be_packaged_as_legacy_binary(self):
        with tempfile.TemporaryDirectory() as directory:
            link = Path(directory) / 'app'
            link.symlink_to('/missing')
            with self.assertRaisesRegex(ValueError, 'regular file'):
                verify_legacy_binary(link)

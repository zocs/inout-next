import struct
import sys
from pathlib import Path
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'scripts'))
from inspect_native_windows import inspect_native_windows

PROJECT = Path(__file__).resolve().parents[1]


def executable(manifest, arch='x64', resource_type=24):
    optional_size = 240 if arch == 'x64' else 224
    data = bytearray(512 + 88 + len(manifest))
    data[:2] = b'MZ'
    struct.pack_into('<I', data, 0x3c, 64)
    data[64:68] = b'PE\0\0'
    struct.pack_into('<HH', data, 68, 0x8664 if arch == 'x64' else 0x14c, 1)
    struct.pack_into('<H', data, 84, optional_size)
    struct.pack_into('<H', data, 88, 0x20b if arch == 'x64' else 0x10b)
    struct.pack_into('<H', data, 156, 2)
    directory = 88 + (112 if arch == 'x64' else 96)
    struct.pack_into('<II', data, directory + 16, 0x1000, 88 + len(manifest))
    section = 88 + optional_size
    struct.pack_into('<III', data, section + 12, 0x1000, len(data) - 512, 512)
    for offset, identifier, child in [(0, resource_type, 0x80000018),
                                       (24, 1, 0x80000030), (48, 1033, 72)]:
        struct.pack_into('<H', data, 512 + offset + 14, 1)
        struct.pack_into('<II', data, 512 + offset + 16, identifier, child)
    struct.pack_into('<II', data, 584, 0x1058, len(manifest))
    data[600:] = manifest
    return data


class WindowsManifestTests(unittest.TestCase):
    def inspect(self, data, target='windows-x64'):
        with tempfile.TemporaryDirectory() as directory:
            binary = Path(directory) / 'application.exe'
            binary.write_bytes(data)
            return inspect_native_windows(binary, target)

    def test_shared_manifest_activates_system_controls_on_both_architectures(self):
        manifest = (PROJECT / 'config/windows-native.manifest').read_bytes()
        for arch in ('x86', 'x64'):
            self.assertEqual(self.inspect(executable(manifest, arch), 'windows-' + arch)['common_controls'], '6.0.0.0')

    def test_icon_resources_do_not_substitute_for_an_application_manifest(self):
        with self.assertRaisesRegex(ValueError, 'RT_MANIFEST'):
            self.inspect(executable(b'icon bytes', resource_type=3))

    def test_a_manifest_without_version_six_is_rejected(self):
        manifest = (PROJECT / 'config/windows-native.manifest').read_bytes().replace(b'6.0.0.0', b'5.0.0.0')
        with self.assertRaisesRegex(ValueError, 'Common Controls v6'):
            self.inspect(executable(manifest))

    def test_wrong_executable_architecture_is_rejected(self):
        with self.assertRaisesRegex(ValueError, 'architecture'):
            self.inspect(executable(b'', arch='x86'))

    def test_wrong_root_or_dependency_type_is_rejected(self):
        manifest = (PROJECT / 'config/windows-native.manifest').read_bytes()
        for invalid in [manifest.replace(b'<assembly ', b'<notassembly ').replace(b'</assembly>', b'</notassembly>'),
                        manifest.replace(b'manifestVersion="1.0"', b'manifestVersion="2.0"'),
                        manifest.replace(b'type="win32"', b'type="other"')]:
            with self.assertRaises(ValueError):
                self.inspect(executable(invalid))

    def test_invalid_xml_and_truncated_resources_are_rejected(self):
        with self.assertRaisesRegex(ValueError, 'manifest XML'):
            self.inspect(executable(b'<assembly>'))
        with self.assertRaisesRegex(ValueError, 'file-backed'):
            self.inspect(executable(b'<assembly/>')[:-1])

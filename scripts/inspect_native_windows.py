"""Inspect native Windows executable identity and Common Controls activation."""
import argparse
import json
from pathlib import Path
import struct
import xml.etree.ElementTree as ET


def inspect_native_windows(binary, target):
    data = Path(binary).read_bytes()

    def number(offset, format):
        size = struct.calcsize(format)
        if offset < 0 or offset + size > len(data):
            raise ValueError('Truncated Windows executable')
        return struct.unpack_from(format, data, offset)[0]

    def u16(offset):
        return number(offset, '<H')

    def u32(offset):
        return number(offset, '<I')

    if data[:2] != b'MZ':
        raise ValueError('Expected a Windows PE executable')
    pe = u32(0x3c)
    if data[pe:pe + 4] != b'PE\0\0':
        raise ValueError('Missing Windows PE signature')
    expected = {'windows-x86': (0x14c, 0x10b), 'windows-x64': (0x8664, 0x20b)}[target]
    optional = pe + 24
    if (u16(pe + 4), u16(optional)) != expected:
        raise ValueError('Windows executable architecture does not match its package')
    if u16(optional + 68) != 2 or u16(pe + 22) & 0x2000:
        raise ValueError('Expected a Windows GUI application, not a DLL')
    sections = []
    for index in range(u16(pe + 6)):
        entry = optional + u16(pe + 20) + index * 40
        sections.append((u32(entry + 12), u32(entry + 16), u32(entry + 20)))

    def raw(rva, size):
        for address, length, pointer in sections:
            if address <= rva and rva + size <= address + length:
                offset = pointer + rva - address
                if offset + size <= len(data):
                    return offset
        raise ValueError('Windows resource is outside file-backed sections')

    directories = optional + (112 if expected[1] == 0x20b else 96)
    resource_rva, resource_size = u32(directories + 16), u32(directories + 20)
    if not resource_rva or not resource_size:
        raise ValueError('Missing Windows application resources')
    root = raw(resource_rva, resource_size)

    def entries(relative):
        if relative < 0 or relative + 16 > resource_size:
            raise ValueError('Invalid Windows resource directory')
        offset = root + relative
        count = u16(offset + 12) + u16(offset + 14)
        if relative + 16 + count * 8 > resource_size:
            raise ValueError('Truncated Windows resource directory')
        return [(u32(offset + 16 + i * 8), u32(offset + 20 + i * 8)) for i in range(count)]

    def child(parent, identifier):
        for name, value in entries(parent):
            if name == identifier and value & 0x80000000:
                return value & 0x7fffffff
        raise ValueError('Missing embedded Windows application manifest (RT_MANIFEST/1)')

    languages = entries(child(child(0, 24), 1))
    if not languages:
        raise ValueError('Windows application manifest has no language resource')
    location = languages[0][1]
    if location & 0x80000000 or location + 16 > resource_size:
        raise ValueError('Invalid Windows manifest data entry')
    length = u32(root + location + 4)
    if not 0 < length <= 16384:
        raise ValueError('Windows application manifest exceeds its inspection bound')
    offset = raw(u32(root + location), length)
    try:
        manifest = ET.fromstring(data[offset:offset + length])
    except ET.ParseError as error:
        raise ValueError('Invalid Windows application manifest XML') from error
    if manifest.tag != '{urn:schemas-microsoft-com:asm.v1}assembly' or manifest.get('manifestVersion') != '1.0':
        raise ValueError('Expected a version 1.0 Windows assembly manifest')
    identities = manifest.findall('{urn:schemas-microsoft-com:asm.v1}dependency/{urn:schemas-microsoft-com:asm.v1}dependentAssembly/{urn:schemas-microsoft-com:asm.v1}assemblyIdentity')
    architecture = 'x86' if target == 'windows-x86' else 'amd64'
    if not any(identity.get('name') == 'Microsoft.Windows.Common-Controls'
               and identity.get('type') == 'win32'
               and identity.get('version') == '6.0.0.0'
               and identity.get('publicKeyToken') == '6595b64144ccf1df'
               and identity.get('processorArchitecture') in ('*', architecture)
               for identity in identities):
        raise ValueError('Windows application manifest must activate Common Controls v6')
    return {'target': target, 'gui_subsystem': True, 'common_controls': '6.0.0.0',
            'manifest_resource_id': 1}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--target', choices=['windows-x86', 'windows-x64'], required=True)
    args = parser.parse_args()
    try:
        print(json.dumps(inspect_native_windows(args.binary, args.target)))
    except (OSError, ValueError) as error:
        parser.exit(1, 'Windows inspection error: ' + str(error) + '\n')

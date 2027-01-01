#!/usr/bin/env python3
"""Package the opt-in egui desktop comparison without a WebView engine."""
import argparse
import json
import plistlib
from pathlib import Path
import sys
from package_portable import TARGETS, public_asset_notices, write_archive
from sync_product import load_product
from inspect_native_windows import inspect_native_windows

def macos_app_inputs(root, inputs, product, client="egui"):
    executable_name = "share-native-" + client
    identity = json.loads((root / 'config/native-identity.json').read_text())
    prefix = identity['product_name'] + '.app/Contents/'
    executable = inputs.pop(executable_name)
    bundled = {prefix + 'MacOS/' + executable_name: executable}
    for name, contents in inputs.items():
        bundled[prefix + 'Resources/' + name] = contents
    icon = root / 'apps/desktop/src-tauri/icons/icon.icns'
    if icon.is_symlink() or not icon.is_file():
        raise ValueError('The native application icon is required')
    bundled[prefix + 'Resources/icon.icns'] = (icon.read_bytes(), 0o644)
    plist = {
        'CFBundleName': identity['product_name'],
        'CFBundleDisplayName': product['name'],
        'CFBundleIdentifier': identity['application_id'],
        'CFBundleExecutable': executable_name,
        'CFBundlePackageType': 'APPL',
        'CFBundleShortVersionString': product['version'],
        'CFBundleVersion': product['version'],
        'CFBundleIconFile': 'icon.icns',
        'LSMinimumSystemVersion': '11.0',
        'NSHighResolutionCapable': True,
    }
    bundled[prefix + 'Info.plist'] = (plistlib.dumps(plist, sort_keys=True), 0o644)
    bundled['QUICKSTART.txt'] = (
        ('Extract the complete ZIP and open ' + identity['product_name'] + '.app.\n'
         'This is an unsigned ' + client + ' evaluation; no notarization or Gatekeeper clearance is claimed.\n'
         'Keep this trial separate from an installed Tauri edition with the same stable identity.\n'
         'Read Contents/Resources/README.md for feature/runtime scope. No WebView engine is required.\n').encode(), 0o644)
    return bundled

def egui_inputs(root, binary, target):
    if binary.is_symlink() or not binary.is_file():
        raise ValueError('The egui binary must be a regular file')
    name = 'share-native-egui.exe' if target.startswith('windows-') else 'share-native-egui'
    inputs = {name: (binary.read_bytes(), 0o755)}
    for member, source in {
        'LICENSE': root / 'LICENSE',
        'README.md': root / 'apps/native-egui/README.md',
        'THIRD_PARTY.md': root / 'apps/native-egui/THIRD_PARTY.md',
        'LICENSES/native-support.md': root / 'apps/native-slint/THIRD_PARTY.md',
    }.items():
        if source.is_symlink() or not source.is_file():
            raise ValueError('Missing regular egui notice: ' + member)
        inputs[member] = (source.read_bytes(), 0o644)
    licenses = root / 'apps/native-egui/LICENSES'
    if licenses.is_symlink() or not licenses.is_dir():
        raise ValueError('egui dependency licences are required')
    for path in sorted(licenses.rglob('*')):
        if path.is_symlink():
            raise ValueError('egui licences must not contain symlinks')
        if path.is_dir():
            continue
        if not path.is_file():
            raise ValueError('egui licences must be regular files')
        inputs['LICENSES/' + path.relative_to(licenses).as_posix()] = (path.read_bytes(), 0o644)
    for required in ('egui-MIT.txt', 'Ubuntu-font-UFL.txt', 'Hack-font.txt', 'egui-icons.txt', 'emoji-icon-font-MIT.txt'):
        if 'LICENSES/' + required not in inputs:
            raise ValueError('Missing required egui licence: ' + required)
    inputs.update(public_asset_notices(root))
    inputs['QUICKSTART.txt'] = (
        ('egui native desktop comparison\n\nExtract the complete ZIP and run ' + name + '.\n'
         'Static browser resources are embedded; no WebView2, Edge, Node or Python is required.\n'
         'Select a folder, choose permissions and Start. Open the shown address on another device.\n'
         'The firewall must allow the actual LAN port. HTTP does not encrypt files or keys.\n'
         'Settings persist language/theme/folder/port/permissions; keys are never saved.\n'
         'Tools, selected-file sharing and access records are available. Native status menus provide Open/Stop/Quit.\n'
         'Stop/close requires confirmation when sharing. A configured key is required for deletion.\n'
         'System graphics, fonts, clipboard and file-dialog services are required.\n'
         'This is an evaluation interface, not an adopted replacement. Read README.md for scope.\n'
         'Retain all supplied licences and notices.\n').encode(), 0o644)
    return inputs

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--target', choices=sorted(TARGETS), required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        product = load_product(args.root)
        if args.target.startswith('windows-'):
            inspect_native_windows(args.binary, args.target)
        inputs = egui_inputs(args.root, args.binary, args.target)
        inputs['product.json'] = ((json.dumps(product, indent=2) + '\n').encode(), 0o644)
        if args.target.startswith('macos-'):
            inputs = macos_app_inputs(args.root, inputs, product)
        name = '{}-{}-{}-native-egui-trial.zip'.format(product['slug'], product['version'], args.target)
        digest = write_archive(args.output / name, inputs)
        print('Packaged {} (SHA256 {}).'.format(name, digest))
        return 0
    except (OSError, ValueError) as error:
        print('egui packaging error: ' + str(error), file=sys.stderr)
        return 1

if __name__ == '__main__':
    raise SystemExit(main())

#!/usr/bin/env python3
"""Package the Ubuntu 18.04-built Slint trial with a pinned static runtime."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import struct
import subprocess
import tempfile
from package_native_slint import native_inputs
from package_native_egui import egui_inputs
from sync_product import load_product

RUNTIME_SHA256 = '617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46'
RUNTIME_SOURCE = 'https://github.com/AppImage/type2-runtime/tree/fedfad51acc2860b2916a1eef32ba4a500ff31ef'

def verify_legacy_binary(binary):
    if binary.is_symlink() or not binary.is_file():
        raise ValueError('Legacy binary must be a regular file')
    with binary.open('rb') as stream:
        header = stream.read(64)
    if len(header) < 64 or header[:6] != b'\x7fELF\x02\x01' or struct.unpack_from('<H', header, 18)[0] != 62:
        raise ValueError('Legacy AppImage requires a Linux x86-64 ELF executable')
    symbols = subprocess.check_output(['objdump', '-T', str(binary)], text=True)
    versions = [tuple(map(int, version.split('.'))) for version in re.findall(r'GLIBC_([0-9.]+)', symbols)]
    if not versions or max(versions) > (2, 27):
        raise ValueError('Legacy native binary must require no newer than GLIBC_2.27')

def build_image(args, runtime, app, directory, name, product):
    shutil.copytree(args.root / 'LICENSES/appimage', app / 'LICENSES/appimage')
    (app / 'APPIMAGE-RUNTIME.txt').write_text(
        'AppImage Type 2 runtime SHA256: ' + RUNTIME_SHA256 + '\nSource: ' + RUNTIME_SOURCE + '\n'
        'Corresponding runtime/libfuse/squashfuse source is supplied with this release.\n'
        'Rebuild using the upstream Docker instructions. Replace the runtime by rebuilding\n'
        'this AppImage or extracting it with --appimage-extract and running AppRun directly.\n')
    (app / 'product.json').write_text(json.dumps(product, indent=2) + '\n')
    client = args.client
    (app / 'AppRun').write_text(
        '#!/bin/sh\nset -eu\n'
        'app_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)\n'
        'exec "$app_dir/share-native-' + client + '" "$@"\n')
    (app / 'AppRun').chmod(0o755)
    (app / 'inout.desktop').write_text(
        '[Desktop Entry]\nType=Application\nName={} ({} trial)\n'
        'Exec=AppRun\nIcon=inout\nCategories=Network;FileTransfer;\nTerminal=false\n'.format(product['name'], client))
    shutil.copyfile(args.root / 'apps/desktop/src-tauri/icons/icon.png', app / 'inout.png')
    (app / ('UBUNTU18.txt' if args.compat == 'ubuntu18' else 'LINUX.txt')).write_text(
        ('Ubuntu 18.04 / glibc 2.27 native desktop trial\n\n' if args.compat == 'ubuntu18' else 'Modern Linux / native desktop trial; see release notes for glibc requirement\n\n')
        + 'This is the ' + client + ' native trial. No WebView is required.\n'
        'Requires a desktop session, Fontconfig/FreeType, X11 or Wayland, xkbcommon and working OpenGL/Mesa.\n'
        'Folder dialogs require an XDG desktop portal and its desktop backend; manual folder entry is available.\n'
        'CJK display requires installed CJK fonts. No glibc, GPU drivers or desktop services are bundled.\n'
        'chmod +x the AppImage, then run it. Where FUSE is unavailable use --appimage-extract-and-run.\n'
        'Retain the included dependency licences and public-resource notices.\n')
    squash = Path(directory) / 'app.squashfs'
    subprocess.run(['mksquashfs', str(app), str(squash), '-noappend', '-comp', 'gzip', '-processors', '2', '-all-root'], check=True)
    artifact = args.output / name
    temporary = artifact.with_suffix('.tmp')
    with temporary.open('wb') as stream:
        stream.write(runtime)
        with squash.open('rb') as filesystem:
            shutil.copyfileobj(filesystem, stream)
    temporary.chmod(0o755)
    temporary.replace(artifact)
    with artifact.open('rb') as stream:
        digest = hashlib.sha256()
        for block in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(block)
    artifact.with_suffix('.AppImage.sha256').write_text('{}  {}\n'.format(digest.hexdigest(), name))
    print('Packaged {}: {} bytes'.format(name, artifact.stat().st_size))

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--client', choices=['slint', 'egui'], default='slint')
    parser.add_argument('--compat', choices=['ubuntu18', 'modern'], default='ubuntu18')
    parser.add_argument('--root', type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--runtime', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    runtime = args.runtime.read_bytes()
    if hashlib.sha256(runtime).hexdigest() != RUNTIME_SHA256:
        raise SystemExit('AppImage runtime checksum mismatch')
    if args.compat == 'ubuntu18': verify_legacy_binary(args.binary)
    else:
        if args.binary.is_symlink() or not args.binary.is_file(): raise SystemExit('Native binary must be a regular file')
        header = args.binary.read_bytes()[:64]
        if header[:6] != b'\x7fELF\x02\x01' or struct.unpack_from('<H', header, 18)[0] != 62: raise SystemExit('AppImage requires Linux x86-64 ELF')
    product = load_product(args.root)
    args.output.mkdir(parents=True, exist_ok=True)
    name = '{}-{}-linux-x64-{}-native-{}-trial.AppImage'.format(product['slug'], product['version'], args.compat, args.client)
    with tempfile.TemporaryDirectory() as directory:
        app = Path(directory) / 'AppDir'
        app.mkdir()
        inputs = native_inputs(args.root, args.binary, 'linux-x64') if args.client == 'slint' else egui_inputs(args.root, args.binary, 'linux-x64')
        for member, (data, mode) in inputs.items():
            path = app / member
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
            path.chmod(mode)
        build_image(args, runtime, app, directory, name, product)

if __name__ == '__main__':
    main()

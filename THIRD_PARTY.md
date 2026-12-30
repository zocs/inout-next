# Third-party components

The application source uses the repository's [MIT licence](LICENSE). Dependencies retain their own licences; the application licence does not relicense them. Rust and JavaScript manifests and lockfiles identify the dependencies for each compiled composition.

Public resource gzip uses flate2 1.1.11 and its Rust backend. The complete selected notices for flate2, crc32fast, miniz_oxide, adler2 and simd-adler32, plus the applicable locked zlib-rs desktop notice, are in [LICENSES/public-assets.md](LICENSES/public-assets.md). Newly produced CLI and native ZIPs include that document; CLI ZIPs also include this attribution document. Generated Tauri desktop/Android resource maps include the common notice outside the public web tree, and Android preflight/APK inspection requires its exact source content.

The native Slint trial's distribution terms, attribution and the complete MIT notices for qrcodegen 1.8.0, tempfile 3.27.0 and windows-sys 0.61.2 are in [apps/native-slint/THIRD_PARTY.md](apps/native-slint/THIRD_PARTY.md). Native ZIPs include that document and the unmodified Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0. The About button exposes Slint attribution. System fonts are used without redistributing font assets.

The CLI, native Slint trial and transitional Tauri desktop/Android previews have separate build/runtime compositions. Node and Python are build/verification tools, rather than delivered Rust-service runtimes. A store or F-Droid candidate still needs the complete dependency, source-build and channel review described in [store readiness](docs/distribution/store-readiness.md); these notices do not establish store acceptance.

## PDF preview

PDF.js (pdfjs-dist6.5.438), Mozilla Foundation, Apache License2.0.
The local worker and canvas renderer are bundled with the web manager.
See LICENSES/pdfjs-Apache-2.0.txt for the complete license.

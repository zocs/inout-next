# Native menu isolation

Source: muda0.20.0, crates.io, MIT/Apache-2.0. Only the macOS Objective-C class identifiers MudaMenuItem/MudaMenuDelegate are renamed to InoutTrayMenuItem/InoutTrayMenuDelegate. Slint1.18 uses muda0.19; the two versions otherwise export colliding Objective-C class symbols and share class names at runtime. Preserve upstream licenses. Other platforms and menu behavior are unchanged.

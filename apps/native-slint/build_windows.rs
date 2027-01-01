//! Windows executable resources use the stable native identity and shared icon.
pub fn embed(client: &str) {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../..");
    let product: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("product.json")).unwrap()).unwrap();
    let identity: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("config/native-identity.json")).unwrap())
            .unwrap();
    let icon = root
        .join("apps/desktop/src-tauri/icons/icon.ico")
        .canonicalize()
        .unwrap();
    let application_manifest = root
        .join("config/windows-native.manifest")
        .canonicalize()
        .unwrap();
    for path in [
        root.join("product.json"),
        root.join("config/native-identity.json"),
        icon.clone(),
        application_manifest.clone(),
    ] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let version = product["version"].as_str().unwrap();
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::copy(&icon, out.join("native.ico")).unwrap();
    std::fs::copy(&application_manifest, out.join("native.manifest")).unwrap();
    let mut parts = version
        .split('.')
        .take(3)
        .map(|part| part.parse::<u16>().unwrap())
        .collect::<Vec<_>>();
    parts.resize(4, 0);
    let numeric = parts
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let quoted = |text: &str| text.replace('\\', "\\\\").replace('"', "\\\"");
    let source = format!(
        r#"#pragma code_page(65001)
1 ICON "{}"
1 24 "{}"
1 VERSIONINFO
FILEVERSION {}
PRODUCTVERSION {}
FILEOS 0x40004L
FILETYPE 1
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904b0"
  BEGIN
   VALUE "ProductName", "{}\0"
   VALUE "FileDescription", "{}\0"
   VALUE "FileVersion", "{}\0"
   VALUE "ProductVersion", "{}\0"
   VALUE "InternalName", "share-native-{}\0"
   VALUE "OriginalFilename", "share-native-{}.exe\0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#,
        "native.ico",
        "native.manifest",
        numeric,
        numeric,
        quoted(identity["product_name"].as_str().unwrap()),
        quoted(product["name"].as_str().unwrap()),
        version,
        version,
        client,
        client
    );
    let rc = out.join("native.rc");
    let res = out.join("native.res");
    std::fs::write(&rc, source).unwrap();
    let compilers = std::env::var("RC").ok().into_iter().chain(
        [
            "llvm-rc",
            "llvm-rc-19",
            "llvm-rc-18",
            "llvm-rc-17",
            "rc.exe",
        ]
        .map(str::to_owned),
    );
    for compiler in compilers {
        match std::process::Command::new(&compiler)
            .current_dir(&out)
            .arg("/fo")
            .arg("native.res")
            .arg("native.rc")
            .status()
        {
            Ok(status) => {
                assert!(status.success(), "Windows resource compilation failed");
                println!(
                    "cargo:rustc-link-arg-bin=share-native-{client}={}",
                    res.display()
                );
                return;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => panic!("Windows resource compiler failed: {error}"),
        }
    }
    panic!("Windows application builds require llvm-rc or the Windows SDK rc.exe");
}

use share_host::SharingPermissions;
use share_native_slint::{preferences::Preferences, presentation::Access};

#[test]
fn legacy_presets_keep_their_defaults_before_key_filtering() {
    for (preset, expected) in [
        ("readonly", [false, false, false, false]),
        ("upload", [true, false, false, false]),
        ("manage", [true, true, true, true]),
    ] {
        let saved = Preferences::parse(&format!("access={preset}\n"));
        assert_eq!(saved.permissions, None);
        let flags = saved.permissions_for_key(true);
        assert_eq!(
            [flags.upload, flags.manage, flags.rename, flags.delete],
            expected
        );
        assert!(!saved.permissions_for_key(false).delete);
    }
}

#[test]
fn explicit_fields_override_independently_even_before_the_preset_line() {
    let saved = Preferences::parse(
        "upload=false\nmanage=invalid\nrename=false\ndelete=true\nunknown=true\naccess=manage\nkey=PUBLIC-DUMMY\nrevision=99\n",
    );
    assert_eq!(
        saved.permissions_for_key(true),
        SharingPermissions {
            upload: false,
            manage: true,
            rename: false,
            delete: true,
        }
    );
    assert_eq!(
        saved.permissions_for_key(false),
        SharingPermissions {
            upload: false,
            manage: true,
            rename: false,
            delete: false,
        }
    );
    assert_eq!(
        Preferences::parse("access=upload\nmanage=1\n").permissions,
        None
    );
}

#[test]
fn explicit_flags_roundtrip_without_a_key_or_live_revision() {
    let saved = Preferences {
        access: Access::Manage,
        close_to_background: true,
        permissions: Some(SharingPermissions {
            upload: false,
            manage: false,
            rename: true,
            delete: true,
        }),
        ..Default::default()
    };
    let text = saved.serialize();
    assert!(text.contains("upload=false\nmanage=false\nrename=true\ndelete=true\n"));
    assert!(!text.contains("key"));
    assert!(!text.contains("revision"));
    assert_eq!(Preferences::parse(&text), saved);
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("prefs.conf");
    saved.save(&path).unwrap();
    assert_eq!(Preferences::load(&path), saved);
    assert!(!Preferences::load(&path).permissions_for_key(false).delete);
}

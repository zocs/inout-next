fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&[
        "host_status",
        "sharing_problem",
        "common_folders",
        "select_common_folder",
        "host_activity",
        "background_mode",
        "set_native_locale",
        "tools_status",
        "publish_shared_text",
        "set_background_mode",
        "choose_folder",
        "choose_files",
        "start_service",
        "stop_service",
        "open_manager",
        "open_address",
        "copy_address",
        "create_access_key",
        "diagnostic_status",
        "set_diagnostic_mode",
        "set_download_buffer",
        "reset_diagnostic_settings",
        "run_diagnostic_test",
        "cancel_diagnostic_test",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("Native application build configuration failed");
}

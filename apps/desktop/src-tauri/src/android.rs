use tauri::{
    plugin::{Builder, PluginHandle, TauriPlugin},
    Manager, Wry,
};

pub(crate) struct AndroidSharing(pub(crate) PluginHandle<Wry>);

impl AndroidSharing {
    pub(crate) async fn start(&self) -> Result<(), String> {
        self.0
            .run_mobile_plugin_async("startSharing", ())
            .await
            .map_err(|_| "Android could not start background sharing".to_owned())
    }

    pub(crate) async fn stop(&self) -> Result<(), String> {
        self.0
            .run_mobile_plugin_async("stopSharing", ())
            .await
            .map_err(|_| "Android could not stop its sharing notification".to_owned())
    }

    pub(crate) async fn copy(&self, address: String) -> Result<(), String> {
        #[derive(serde::Serialize)]
        struct Address {
            address: String,
        }
        self.0
            .run_mobile_plugin_async("copyAddress", Address { address })
            .await
            .map_err(|_| "Android could not copy the address".to_owned())
    }
}

pub(crate) fn init() -> TauriPlugin<Wry> {
    Builder::new("sharing")
        .setup(|app, api| {
            let handle =
                api.register_android_plugin("io.github.zocs.inoutnext", "SharingPlugin")?;
            app.manage(AndroidSharing(handle));
            Ok(())
        })
        .build()
}

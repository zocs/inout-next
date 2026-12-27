use tauri::{
    plugin::{Builder, PluginHandle, TauriPlugin},
    Manager, Wry,
};

pub(crate) struct AndroidSharing(pub(crate) PluginHandle<Wry>);

impl AndroidSharing {
    pub(crate) async fn choose_folder(
        &self,
        previous: Option<String>,
    ) -> Result<Option<String>, String> {
        #[derive(serde::Serialize)]
        struct Options {
            previous: Option<String>,
        }
        #[derive(serde::Deserialize)]
        struct Selection {
            path: Option<String>,
        }
        self.0
            .run_mobile_plugin_async::<Selection>("chooseFolder", Options { previous })
            .await
            .map(|selection| selection.path)
            .map_err(|_| {
                "Allow file access in Android settings, then choose the folder again.".to_owned()
            })
    }
    pub(crate) async fn check_folder(&self, root: String) -> Result<(), String> {
        #[derive(serde::Serialize)]
        struct Options {
            root: String,
        }
        self.0.run_mobile_plugin_async("checkFolderAccess", Options { root }).await
            .map_err(|_| "File access is unavailable. Choose the folder again and allow access in Android settings.".to_owned())
    }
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

use tauri::{
    plugin::{Builder, PluginHandle, TauriPlugin},
    Manager, Wry,
};

pub(crate) struct AndroidSharing(pub(crate) PluginHandle<Wry>);

impl AndroidSharing {
    pub(crate) async fn common_folders(&self) -> Result<Vec<(String, std::path::PathBuf)>, String> {
        #[derive(serde::Deserialize)]
        struct Folder {
            id: String,
            path: String,
        }
        #[derive(serde::Deserialize)]
        struct Reply {
            folders: Vec<Folder>,
        }
        self.0
            .run_mobile_plugin_async::<Reply>("commonFolders", ())
            .await
            .map(|reply| {
                reply
                    .folders
                    .into_iter()
                    .map(|f| (f.id, f.path.into()))
                    .collect()
            })
            .map_err(|_| "Common folders are unavailable".into())
    }

    pub(crate) async fn update(
        &self,
        status: &share_host::HostStatus,
        generation: u64,
    ) -> Result<(), String> {
        #[derive(serde::Serialize)]
        struct Update {
            address: String,
            tools: bool,
            generation: u64,
        }
        let address = status
            .addresses
            .first()
            .or(status.manager_url.as_ref())
            .cloned()
            .unwrap_or_default();
        self.0
            .run_mobile_plugin_async(
                "updateSharing",
                Update {
                    address,
                    generation,
                    tools: status
                        .active_settings
                        .as_ref()
                        .is_some_and(|settings| settings.tools),
                },
            )
            .await
            .map_err(|_| "Android could not update the sharing notification".to_owned())
    }

    pub(crate) async fn choose_common_folder(
        &self,
        id: String,
    ) -> Result<std::path::PathBuf, String> {
        #[derive(serde::Serialize)]
        struct Options {
            id: String,
        }
        #[derive(serde::Deserialize)]
        struct Selection {
            path: String,
        }
        self.0
            .run_mobile_plugin_async::<Selection>("chooseCommonFolder", Options { id })
            .await
            .map(|selection| selection.path.into())
            .map_err(|_| {
                "Allow file access in Android settings, then choose the folder again.".to_owned()
            })
    }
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
    pub(crate) async fn start(&self, generation: u64) -> Result<(), String> {
        #[derive(serde::Serialize)]
        struct Options {
            generation: u64,
        }
        self.0
            .run_mobile_plugin_async("startSharing", Options { generation })
            .await
            .map_err(|_| "Android could not start background sharing".to_owned())
    }

    pub(crate) async fn set_locale(&self, locale: String) -> Result<(), String> {
        #[derive(serde::Serialize)]
        struct Options {
            locale: String,
        }
        self.0
            .run_mobile_plugin_async("setLocale", Options { locale })
            .await
            .map_err(|_| "Language could not be applied".into())
    }

    pub(crate) async fn failed(&self) -> Result<(), String> {
        self.0
            .run_mobile_plugin_async("sharingFailed", ())
            .await
            .map_err(|_| "Open the app to check sharing settings".into())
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

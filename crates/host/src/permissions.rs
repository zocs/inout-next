use serde::{Deserialize, Serialize};
use share_domain::Permissions;

/// Independent admission flags for sharing. Reading stays available; deletion
/// additionally requires the service's configured access key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct SharingPermissions {
    pub upload: bool,
    pub manage: bool,
    pub rename: bool,
    pub delete: bool,
}

impl From<SharingPermissions> for Permissions {
    fn from(permissions: SharingPermissions) -> Self {
        Self {
            list: true,
            download: true,
            upload: permissions.upload,
            manage: permissions.manage,
            rename: permissions.rename,
            delete: permissions.delete,
        }
    }
}

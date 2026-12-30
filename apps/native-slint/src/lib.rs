pub mod branding;
pub mod bridge;
pub mod diagnostics;
pub mod folders;
#[cfg(all(feature = "gui", not(target_os = "android")))]
pub mod input_clipboard;
pub mod preferences;
pub mod presentation;
pub mod qr;
pub mod updates;
pub mod web;

#[cfg(all(feature = "gui", target_os = "android"))]
mod android_client;

#[cfg(all(feature = "gui", target_os = "android"))]
mod android_platform;
#[cfg(all(feature = "gui", target_os = "android"))]
mod mobile_i18n;

#[cfg(all(feature = "desktop-status", not(target_os = "android")))]
pub mod desktop_status;

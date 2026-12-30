#[path = "../native-slint/build_windows.rs"]
mod windows_resources;
fn main() {
    windows_resources::embed("egui");
}

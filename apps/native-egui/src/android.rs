//! Android Activity bridge. Platform grants are checked before host admission.
use android_activity::AndroidApp;
use jni::{
    objects::{GlobalRef, JObject, JString, JValue},
    JavaVM,
};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
static GENERATION: AtomicU64 = AtomicU64::new(0);
static SETTINGS: OnceLock<std::path::PathBuf> = OnceLock::new();
use share_host::{HostController, SessionCommand};
use share_native_slint::bridge::{Bridge, BridgeUpdate};
use share_native_slint::updates::Latest;
use std::sync::Arc;

type Sink = (Arc<Latest<BridgeUpdate>>, eframe::egui::Context);
static SINK: OnceLock<Mutex<Option<Sink>>> = OnceLock::new();
static LAST: OnceLock<Mutex<Option<BridgeUpdate>>> = OnceLock::new();
static BRIDGE: OnceLock<Mutex<Option<Arc<Bridge>>>> = OnceLock::new();

pub fn bridge(
    host: HostController,
    sender: Arc<Latest<BridgeUpdate>>,
    context: eframe::egui::Context,
) -> Arc<Bridge> {
    *SINK.get_or_init(|| Mutex::new(None)).lock().unwrap() = Some((sender.clone(), context));
    let mut owner = BRIDGE.get_or_init(|| Mutex::new(None)).lock().unwrap();
    if LAST
        .get_or_init(|| Mutex::new(None))
        .lock()
        .unwrap()
        .as_ref()
        .is_some_and(|update| update.snapshot.exit_ready)
    {
        *owner = None;
        *LAST.get().unwrap().lock().unwrap() = None;
    }
    let bridge = owner
        .get_or_insert_with(|| {
            Arc::new(
                Bridge::spawn(host, |update| {
                    let address = if update.snapshot.host.running {
                        update
                            .snapshot
                            .endpoints
                            .first()
                            .map(|e| e.url.as_str())
                            .unwrap_or("")
                    } else {
                        ""
                    };
                    let was_running = LAST
                        .get_or_init(|| Mutex::new(None))
                        .lock()
                        .unwrap()
                        .as_ref()
                        .is_some_and(|previous| previous.snapshot.host.running);
                    if update.snapshot.host.running || was_running || update.completed_command > 0 {
                        notification(address);
                    }
                    *LAST.get_or_init(|| Mutex::new(None)).lock().unwrap() = Some(update.clone());
                    if let Some((sender, context)) =
                        &*SINK.get_or_init(|| Mutex::new(None)).lock().unwrap()
                    {
                        sender.push(update);
                        context.request_repaint();
                    }
                })
                .expect("Android host bridge"),
            )
        })
        .clone();
    if let Some(update) = LAST
        .get_or_init(|| Mutex::new(None))
        .lock()
        .unwrap()
        .clone()
    {
        sender.push(update);
    }
    bridge
}

#[no_mangle]
pub extern "system" fn Java_io_github_zocs_inoutnext_EguiSharingService_stopNative(
    _: jni::JNIEnv,
    _: jni::objects::JClass,
    generation: jni::sys::jlong,
) {
    if generation <= 0 || generation as u64 != GENERATION.load(Ordering::Acquire) {
        return;
    }
    if let Some(bridge) = BRIDGE
        .get()
        .and_then(|owner| owner.lock().ok().and_then(|owner| owner.clone()))
    {
        let _ = bridge.handle().send(SessionCommand::RequestStop);
        let _ = bridge.handle().send(SessionCommand::ConfirmInterrupt);
    }
}

struct Platform {
    vm: JavaVM,
    activity: GlobalRef,
}
static PLATFORM: OnceLock<Mutex<Option<Platform>>> = OnceLock::new();

pub fn initialize(app: &AndroidApp) {
    if let Some(path) = app.internal_data_path() {
        let _ = SETTINGS.set(path.join("native-egui-preferences.conf"));
    }
    // AndroidApp owns these VM/activity references for this native entrypoint;
    // the global reference keeps the Activity alive across worker calls.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.expect("Android Java VM");
    let activity = {
        let env = vm.attach_current_thread().expect("Attach Activity bridge");
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        env.new_global_ref(activity)
            .expect("Retain Android Activity")
    };
    *PLATFORM.get_or_init(|| Mutex::new(None)).lock().unwrap() = Some(Platform { vm, activity });
}
pub fn settings_path() -> Option<std::path::PathBuf> {
    SETTINGS.get().cloned()
}

pub fn call_text(method: &str, argument: Option<&str>) -> Result<String, String> {
    let guard = PLATFORM
        .get_or_init(|| Mutex::new(None))
        .lock()
        .map_err(|_| "Android bridge unavailable")?;
    let platform = guard.as_ref().ok_or("Android Activity unavailable")?;
    let mut env = platform
        .vm
        .attach_current_thread()
        .map_err(|_| "Android bridge unavailable")?;
    let result = if let Some(argument) = argument {
        let value = env
            .new_string(argument)
            .map_err(|_| "Android argument unavailable")?;
        env.call_method(
            platform.activity.as_obj(),
            method,
            "(Ljava/lang/String;)Ljava/lang/String;",
            &[JValue::Object(value.as_ref())],
        )
    } else {
        env.call_method(
            platform.activity.as_obj(),
            method,
            "()Ljava/lang/String;",
            &[],
        )
    };
    let result = result.and_then(|value| value.l()).map_err(|_| {
        let _ = env.exception_clear();
        "Android operation failed"
    })?;
    if result.is_null() {
        return Ok(String::new());
    }
    env.get_string(&JString::from(result))
        .map(|text| text.into())
        .map_err(|_| "Android result unavailable".into())
}

pub fn check_start(folder: &str) -> Result<(), String> {
    let error = call_text("prepareSharing", Some(folder))?;
    if error.is_empty() {
        let generation = call_text("sharingGeneration", None)?
            .parse()
            .map_err(|_| "Android sharing generation unavailable")?;
        GENERATION.store(generation, Ordering::Release);
        Ok(())
    } else {
        Err(error)
    }
}
pub fn choose_folder() -> Result<(), String> {
    call_text("chooseFolder", None)
        .and_then(|error| if error.is_empty() { Ok(()) } else { Err(error) })
}
pub fn take_folder() -> Option<String> {
    call_text("takeFolder", None)
        .ok()
        .filter(|path| !path.is_empty())
}
pub fn initial_folder() -> String {
    call_text("initialFolder", None).unwrap_or_default()
}
pub fn common_folders() -> Vec<(String, std::path::PathBuf)> {
    call_text("commonFolders", None)
        .ok()
        .and_then(|text| serde_json::from_str::<Vec<(String, String)>>(&text).ok())
        .unwrap_or_default()
        .into_iter()
        .map(|(name, path)| (name, path.into()))
        .collect()
}
pub fn notification(address: &str) {
    let _ = call_text("sharingState", Some(address));
}
pub fn edit_text(value: &str) {
    let _ = call_text("editText", Some(value));
}
pub fn edit_key(value: &str) {
    let _ = call_text("editKey", Some(value));
}
pub fn take_edit(method: &str) -> Option<String> {
    call_text(method, None)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|value| value["text"].as_str().map(str::to_owned))
}

pub fn choose_files() -> Result<(), String> {
    call_text("chooseFiles", None)
        .and_then(|error| if error.is_empty() { Ok(()) } else { Err(error) })
}
pub fn take_files() -> Option<Vec<std::path::PathBuf>> {
    call_text("takeFiles", None)
        .ok()
        .and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok())
        .map(|files| files.into_iter().map(Into::into).collect())
}

#[no_mangle]
pub extern "system" fn Java_io_github_zocs_inoutnext_EguiSharingTile_stateNative(
    _: jni::JNIEnv,
    _: jni::objects::JClass,
) -> jni::sys::jint {
    LAST.get()
        .and_then(|last| {
            last.lock().ok().map(|state| {
                state
                    .as_ref()
                    .is_some_and(|state| state.snapshot.host.running)
            })
        })
        .unwrap_or(false) as jni::sys::jint
}

#[no_mangle]
pub extern "system" fn Java_io_github_zocs_inoutnext_EguiActivity_browseNative(
    mut env: jni::JNIEnv,
    _: jni::objects::JObject,
    path: jni::objects::JString,
    files: jni::sys::jboolean,
    page: jni::sys::jint,
) -> jni::sys::jstring {
    let result = env
        .get_string(&path)
        .map(String::from)
        .ok()
        .filter(|_| page >= 0)
        .ok_or_else(|| "Invalid selection path".to_owned())
        .and_then(|path| {
            share_host::native_selection_page(
                std::path::Path::new(&path),
                files != 0,
                page as usize,
            )
            .map_err(|error| error.to_string())
        })
        .and_then(|listing| {
            serde_json::to_string(&listing).map_err(|_| "Selection unavailable".to_owned())
        });
    let response = result.unwrap_or_else(|error| serde_json::json!({"error":error}).to_string());
    env.new_string(response)
        .map(jni::objects::JString::into_raw)
        .unwrap_or(std::ptr::null_mut())
}

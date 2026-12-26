//! Android entry point. Desktop-only features (tray, companion window, global shortcuts,
//! computer control) live in the desktop shell and are deliberately not part of this one.
mod keystore;

use kira_host::bootstrap::{iso_now, Host, HostConfig};
use kira_host::credential_vault::VaultHandle;
use std::sync::{mpsc, Arc, OnceLock};
use std::time::Duration;
use tauri::{Emitter, Manager, State};

const EVENT_CHANNEL: &str = "kira-ipc-event";

/// The Host starts on its own thread once the Java VM is known, after `setup` has returned.
type HostSlot = Arc<OnceLock<Result<Arc<Host>, String>>>;

#[tauri::command]
async fn kira_host_dispatch(slot: State<'_, HostSlot>, raw_json: String) -> Result<String, String> {
    if raw_json.len() > 16 * 1024 * 1024 {
        return Err("The Host request exceeds the 16 MiB input limit.".to_owned());
    }
    let slot = Arc::clone(slot.inner());
    tauri::async_runtime::spawn_blocking(move || {
        for _ in 0..600 {
            match slot.get() {
                Some(Ok(host)) => return Ok(host.handle(&raw_json)),
                Some(Err(error)) => return Err(error.clone()),
                None => std::thread::sleep(Duration::from_millis(50)),
            }
        }
        Err("Kira Core did not start in time.".to_owned())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::mobile_entry_point]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![kira_host_dispatch])
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let slot: HostSlot = Arc::default();
            app.manage(Arc::clone(&slot));

            let (vm_sender, vm_receiver) = mpsc::channel();
            let window = app.get_webview_window("main").ok_or("main window missing")?;
            window.with_webview(move |webview| {
                webview.jni_handle().exec(move |env, _activity, _webview| {
                    if let Ok(vm) = env.get_java_vm() {
                        let _ = vm_sender.send(vm);
                    }
                });
            })?;

            let handle = app.handle().clone();
            // The Runtime is not Send: this thread owns it for the process lifetime.
            std::thread::Builder::new().name("kira-host".to_owned()).spawn(move || {
                let Ok(vm) = vm_receiver.recv_timeout(Duration::from_secs(20)) else {
                    let _ = slot.set(Err("Android did not provide the Java VM.".to_owned()));
                    return;
                };
                let mut config = HostConfig::new(data_dir.clone());
                config.credential_vault = Some(VaultHandle(Arc::new(keystore::KeystoreVault::new(
                    vm,
                    data_dir.join("vault"),
                ))));
                match Host::start(config) {
                    Ok((host, _runtime)) => {
                        let host = Arc::new(host);
                        let _ = slot.set(Ok(Arc::clone(&host)));
                        loop {
                            for envelope in host.drain_events_wait(&iso_now(), Duration::from_secs(1)) {
                                let _ = handle.emit(EVENT_CHANNEL, envelope);
                            }
                        }
                    }
                    Err(error) => {
                        let _ = slot.set(Err(error));
                    }
                }
            })?;
            Ok(())
        })
        .run(tauri::generate_context!());
    if let Err(error) = app {
        eprintln!("Kira failed to start: {error}");
    }
}

//! Android entry point. Desktop-only features (tray, companion window, global shortcuts,
//! computer control) live in the desktop shell and are deliberately not part of this one.
use kira_host::bootstrap::{iso_now, Host, HostConfig};
use std::sync::{mpsc, Arc};
use std::time::Duration;
use tauri::{Emitter, Manager, State};

const EVENT_CHANNEL: &str = "kira-ipc-event";

#[tauri::command]
async fn kira_host_dispatch(host: State<'_, Arc<Host>>, raw_json: String) -> Result<String, String> {
    if raw_json.len() > 16 * 1024 * 1024 {
        return Err("The Host request exceeds the 16 MiB input limit.".to_owned());
    }
    let host = Arc::clone(host.inner());
    tauri::async_runtime::spawn_blocking(move || host.handle(&raw_json))
        .await
        .map_err(|error| error.to_string())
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
            // The Runtime is not Send: one dedicated thread owns it for the process lifetime.
            let (sender, receiver) = mpsc::channel();
            std::thread::Builder::new().name("kira-host".to_owned()).spawn(move || {
                match Host::start(HostConfig::new(data_dir)) {
                    Ok((host, _runtime)) => {
                        let _ = sender.send(Ok(Arc::new(host)));
                        loop {
                            std::thread::park();
                        }
                    }
                    Err(error) => {
                        let _ = sender.send(Err(error));
                    }
                }
            })?;
            let host = receiver.recv()??;
            app.manage(Arc::clone(&host));
            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                for envelope in host.drain_events_wait(&iso_now(), Duration::from_secs(1)) {
                    let _ = handle.emit(EVENT_CHANNEL, envelope);
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!());
    if let Err(error) = app {
        eprintln!("Kira failed to start: {error}");
    }
}

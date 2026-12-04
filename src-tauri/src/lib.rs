#[cfg(target_os = "windows")]
fn cleanup_old_nsis_install() {
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let old_dir = std::path::PathBuf::from(local_app_data).join("JeofficeQRAbsen");
        let uninstall_exe = old_dir.join("uninstall.exe");

        if uninstall_exe.exists() {
            // Pastikan aplikasi saat ini tidak sedang berjalan dari folder NSIS lama
            if let Ok(current_exe) = std::env::current_exe() {
                if !current_exe.starts_with(&old_dir) {
                    let _ = std::process::Command::new(uninstall_exe)
                        .arg("/S")
                        .spawn();
                }
            }
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            #[cfg(target_os = "windows")]
            cleanup_old_nsis_install();

            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_devtools::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

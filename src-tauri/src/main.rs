// LocalPass 后端主程序
// 负责：加密/解密、数据库操作、系统级 API 调用

mod commands;
mod vault;
mod crypto;
mod autofill;
mod error;

use tauri::Manager;
use commands::AppState;
use crate::error::LocalPassError;

#[cfg_attr(mobile, tauri::mobile_entry)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            // 只允许一个实例运行
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"])
        ))
        .manage(AppState {
            crypto: std::sync::Arc::new(std::sync::Mutex::new(None)),
            db_path: String::new(),
        })
        .invoke_handler(tauri::generate_handler![
            // 密码库管理命令
            commands::vault_init,
            commands::vault_unlock,
            commands::vault_lock,
            commands::vault_items_list,
            commands::vault_item_create,
            commands::vault_item_update,
            commands::vault_item_delete,
            commands::vault_item_get,
            // 自动填入命令
            commands::autofill_get_matches,
            commands::autofill_fill,
            // 导入/导出命令
            commands::import_data,
            commands::export_backup,
            // 设置命令
            commands::get_settings,
            commands::set_settings,
            commands::generate_password,
            // 恢复密钥命令
            commands::create_recovery_key,
            commands::verify_recovery_key,
        ])
        .setup(|app| {
            // 创建系统托盘
            #[cfg(target_os = "macos")]
            {
                let _ = app.tray_handle().set_icon(tauri::image::Image::from_path("icons/icon.png")?);
            }
            
            // 注册全局热键（默认 Ctrl+Shift+Space）
            // 注意：这里需要在设置中读取用户配置的热键
            // 暂时使用默认热键
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

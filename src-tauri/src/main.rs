// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod crypto;
mod db;
mod models;
mod update;

use db::Database;
use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
};

pub struct AppState {
    pub db: Mutex<Database>,
}

fn main() {
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_shell::init());

    // 单实例插件 - 仅桌面平台
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // 当尝试启动第二个实例时，聚焦到现有窗口
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }));
    }

    builder
        .setup(|app| {
            // 初始化数据库
            let app_dir = app.path().app_data_dir().expect("Failed to get app data dir");
            std::fs::create_dir_all(&app_dir).expect("Failed to create app data dir");

            let db_path = app_dir.join("codeark.db");
            let db = Database::new(db_path.to_str().unwrap())
                .expect("Failed to initialize database");

            app.manage(AppState {
                db: Mutex::new(db),
            });

            // 创建托盘菜单
            let show_item = MenuItem::with_id(app, "show", "显示窗口", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出程序", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            // 创建系统托盘 - 使用应用默认图标
            let icon = app.default_window_icon().cloned().expect("Failed to get default icon");

            let _tray = TrayIconBuilder::new()
                .icon(icon)
                .menu(&menu)
                .tooltip("方舟笔记")
                .on_menu_event(|app, event| {
                    match event.id.as_ref() {
                        "show" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.unminimize();
                                let _ = window.set_focus();
                            }
                        }
                        "quit" => {
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    // 单击托盘图标时显示窗口
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.unminimize();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app)?;

            // 延迟2秒后检查更新
            let app_handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(2));
                let rt = tokio::runtime::Runtime::new().unwrap();
                rt.block_on(async {
                    update::check_update_on_startup(&app_handle).await;
                });
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // 主密码相关
            commands::check_master_password,
            commands::set_master_password,
            commands::verify_master_password,
            commands::change_master_password,
            // 设置相关
            commands::save_settings,
            commands::load_settings,
            // 记录相关
            commands::get_all_records,
            commands::create_record,
            commands::update_record,
            commands::delete_record,
            // 文件夹相关
            commands::get_all_folders,
            commands::create_folder,
            commands::update_folder,
            commands::delete_folder,
            commands::update_folders_order,
            // 标签相关
            commands::get_all_tags,
            commands::create_tag,
            commands::update_tag,
            commands::delete_tag,
            commands::update_tags_order,
            // 数据导入导出
            commands::export_data,
            commands::import_data,
            // 更新相关
            update::check_for_update,
            update::download_update,
            update::cancel_download,
            update::is_update_downloaded,
            update::get_file_info,
            update::open_installer,
            update::ignore_version,
            update::exit_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

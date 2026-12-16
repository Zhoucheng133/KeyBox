mod error;
mod vault;

use error::VaultResult;
use std::{path::Path, sync::Mutex};
use tauri::{Emitter, State};
use vault::{Fields, Summary, Vault};
use zeroize::Zeroizing;

#[derive(Default)]
struct Session(Mutex<Option<Vault>>);

impl Session {
    fn with<T>(&self, action: impl FnOnce(&Vault) -> VaultResult<T>) -> VaultResult<T> {
        let guard = self.0.lock().map_err(|_| "session")?;
        action(guard.as_ref().ok_or("locked")?)
    }

    fn with_mut<T>(&self, action: impl FnOnce(&mut Vault) -> VaultResult<T>) -> VaultResult<T> {
        let mut guard = self.0.lock().map_err(|_| "session")?;
        action(guard.as_mut().ok_or("locked")?)
    }
}

#[tauri::command(async)]
fn existing_files(paths: Vec<String>) -> Vec<String> {
    paths
        .into_iter()
        .filter(|p| Path::new(p).is_file())
        .collect()
}

#[tauri::command(async)]
fn inspect_database(path: String) -> VaultResult<()> {
    vault::inspect(Path::new(&path))
}

#[tauri::command(async)]
fn unlock_database(
    state: State<'_, Session>,
    path: String,
    password: String,
    create: bool,
) -> VaultResult<Vec<Summary>> {
    let password = Zeroizing::new(password);
    let mut guard = state.0.lock().map_err(|_| "session")?;
    let path = Path::new(&path);
    let vault = if create {
        Vault::create(path, &password)?
    } else {
        Vault::open(path, &password)?
    };
    let records = vault.list()?;
    *guard = Some(vault);
    Ok(records)
}

#[tauri::command(async)]
fn change_master_password(
    state: State<'_, Session>,
    current: String,
    new: String,
) -> VaultResult<()> {
    let current = Zeroizing::new(current);
    let new = Zeroizing::new(new);
    state.with_mut(|vault| vault.change_password(&current, &new))
}

#[tauri::command]
fn lock_database(state: State<'_, Session>) -> VaultResult<()> {
    state.0.lock().map_err(|_| "session")?.take();
    Ok(())
}

#[tauri::command(async)]
fn record_password(state: State<'_, Session>, id: String, revision: i64) -> VaultResult<String> {
    state.with(|vault| vault.password(&id, revision))
}

#[tauri::command(async)]
fn save_record(
    state: State<'_, Session>,
    fields: Fields,
    target: Option<(String, i64)>,
) -> VaultResult<Summary> {
    state.with(|vault| vault.save(fields, target))
}

#[tauri::command(async)]
fn delete_record(state: State<'_, Session>, id: String, revision: i64) -> VaultResult<()> {
    state.with(|vault| vault.delete(&id, revision))
}

fn build_app_menu<R: tauri::Runtime>(app: &tauri::AppHandle<R>, locale: &str) -> tauri::Result<()> {
    #[cfg(target_os = "macos")]
    {
        use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
        let t = |en: &'static str, sc: &'static str, tc: &'static str| -> &'static str {
            match locale {
                "zh-TW" => tc,
                "zh-CN" => sc,
                _ => en,
            }
        };
        let about = MenuItem::with_id(
            app,
            "about",
            t("About KeyBox", "关于 KeyBox", "關於 KeyBox"),
            true,
            None::<&str>,
        )?;
        let settings = MenuItem::with_id(
            app,
            "settings",
            t("Settings...", "设置...", "設定..."),
            true,
            Some("CmdOrCtrl+,"),
        )?;
        let hide =
            PredefinedMenuItem::hide(app, Some(t("Hide KeyBox", "隐藏 KeyBox", "隱藏 KeyBox")))?;
        let hide_others =
            PredefinedMenuItem::hide_others(app, Some(t("Hide Others", "隐藏其他", "隱藏其他")))?;
        let show_all =
            PredefinedMenuItem::show_all(app, Some(t("Show All", "全部显示", "顯示全部")))?;
        let quit =
            PredefinedMenuItem::quit(app, Some(t("Quit KeyBox", "退出 KeyBox", "結束 KeyBox")))?;
        let app_menu = Submenu::with_items(
            app,
            "KeyBox",
            true,
            &[
                &about,
                &PredefinedMenuItem::separator(app)?,
                &settings,
                &PredefinedMenuItem::separator(app)?,
                &hide,
                &hide_others,
                &show_all,
                &PredefinedMenuItem::separator(app)?,
                &quit,
            ],
        )?;

        let close_window =
            PredefinedMenuItem::close_window(app, Some(t("Close Window", "关闭窗口", "關閉視窗")))?;
        let file_menu =
            Submenu::with_items(app, t("File", "文件", "檔案"), true, &[&close_window])?;

        let undo = PredefinedMenuItem::undo(app, Some(t("Undo", "撤销", "復原")))?;
        let redo = PredefinedMenuItem::redo(app, Some(t("Redo", "重做", "重做")))?;
        let cut = PredefinedMenuItem::cut(app, Some(t("Cut", "剪切", "剪下")))?;
        let copy = PredefinedMenuItem::copy(app, Some(t("Copy", "复制", "複製")))?;
        let paste = PredefinedMenuItem::paste(app, Some(t("Paste", "粘贴", "貼上")))?;
        let select_all =
            PredefinedMenuItem::select_all(app, Some(t("Select All", "全选", "全選")))?;
        let edit_menu = Submenu::with_items(
            app,
            t("Edit", "编辑", "編輯"),
            true,
            &[
                &undo,
                &redo,
                &PredefinedMenuItem::separator(app)?,
                &cut,
                &copy,
                &paste,
                &select_all,
            ],
        )?;

        let minimize = PredefinedMenuItem::minimize(app, Some(t("Minimize", "最小化", "最小化")))?;
        let fullscreen = PredefinedMenuItem::fullscreen(
            app,
            Some(t("Enter Full Screen", "进入全屏幕", "進入全螢幕")),
        )?;
        let window_menu = Submenu::with_items(
            app,
            t("Window", "窗口", "視窗"),
            true,
            &[&minimize, &PredefinedMenuItem::separator(app)?, &fullscreen],
        )?;
        window_menu.set_as_windows_menu_for_nsapp()?;

        let menu = Menu::with_items(app, &[&app_menu, &file_menu, &edit_menu, &window_menu])?;
        app.set_menu(menu)?;
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (app, locale);
    }
    Ok(())
}

#[tauri::command]
fn set_app_menu(app: tauri::AppHandle, locale: String) -> Result<(), String> {
    build_app_menu(&app, &locale).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(Session::default())
        .setup(|app| {
            let _ = build_app_menu(app.handle(), "zh-CN");
            Ok(())
        })
        .on_menu_event(|app, event| {
            if event.id() == "about" || event.id() == "settings" {
                let _ = app.emit("menu", event.id().as_ref());
            }
        })
        .invoke_handler(tauri::generate_handler![
            existing_files,
            inspect_database,
            unlock_database,
            change_master_password,
            lock_database,
            record_password,
            save_record,
            delete_record,
            set_app_menu
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

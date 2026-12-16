mod vault;

use std::{path::Path, sync::Mutex};
use tauri::State;
use vault::{Fields, Summary, Vault};
use zeroize::Zeroizing;

#[derive(Default)]
struct Session(Mutex<Option<Vault>>);

impl Session {
    fn with<T>(&self, action: impl FnOnce(&Vault) -> Result<T, String>) -> Result<T, String> {
        let guard = self.0.lock().map_err(|_| "密码库会话异常。")?;
        action(guard.as_ref().ok_or("请先解锁密码库。")?)
    }

    fn with_mut<T>(
        &self,
        action: impl FnOnce(&mut Vault) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut guard = self.0.lock().map_err(|_| "密码库会话异常。")?;
        action(guard.as_mut().ok_or("请先解锁密码库。")?)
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
fn inspect_database(path: String) -> Result<(), String> {
    vault::inspect(Path::new(&path))
}

#[tauri::command(async)]
fn unlock_database(
    state: State<'_, Session>,
    path: String,
    password: String,
    create: bool,
) -> Result<Vec<Summary>, String> {
    let password = Zeroizing::new(password);
    let mut guard = state.0.lock().map_err(|_| "密码库会话异常。")?;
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
) -> Result<(), String> {
    let current = Zeroizing::new(current);
    let new = Zeroizing::new(new);
    state.with_mut(|vault| vault.change_password(&current, &new))
}

#[tauri::command]
fn lock_database(state: State<'_, Session>) -> Result<(), String> {
    state.0.lock().map_err(|_| "密码库会话异常。")?.take();
    Ok(())
}

#[tauri::command(async)]
fn record_password(state: State<'_, Session>, id: String, revision: i64) -> Result<String, String> {
    state.with(|vault| vault.password(&id, revision))
}

#[tauri::command(async)]
fn save_record(
    state: State<'_, Session>,
    fields: Fields,
    target: Option<(String, i64)>,
) -> Result<Summary, String> {
    state.with(|vault| vault.save(fields, target))
}

#[tauri::command(async)]
fn delete_record(state: State<'_, Session>, id: String, revision: i64) -> Result<(), String> {
    state.with(|vault| vault.delete(&id, revision))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_os::init())
        .manage(Session::default())
        .invoke_handler(tauri::generate_handler![
            existing_files,
            inspect_database,
            unlock_database,
            change_master_password,
            lock_database,
            record_password,
            save_record,
            delete_record
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

use crate::models::*;
use crate::AppState;
use tauri::State;

// ==================== 主密码相关 ====================

#[tauri::command]
pub async fn check_master_password(state: State<'_, AppState>) -> Result<bool, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.has_master_password().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_master_password(
    state: State<'_, AppState>,
    password: String,
) -> Result<(), String> {
    let mut db = state.db.lock().map_err(|e| e.to_string())?;
    db.set_master_password(&password).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn verify_master_password(
    state: State<'_, AppState>,
    password: String,
) -> Result<bool, String> {
    let mut db = state.db.lock().map_err(|e| e.to_string())?;
    db.verify_master_password(&password)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn change_master_password(
    state: State<'_, AppState>,
    old_password: String,
    new_password: String,
) -> Result<bool, String> {
    let mut db = state.db.lock().map_err(|e| e.to_string())?;
    db.change_master_password(&old_password, &new_password)
        .map_err(|e| e.to_string())
}

// ==================== 设置相关 ====================

#[tauri::command]
pub async fn save_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.save_settings(&settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn load_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.load_settings().map_err(|e| e.to_string())
}

// ==================== 记录相关 ====================

#[tauri::command]
pub async fn get_all_records(state: State<'_, AppState>) -> Result<Vec<Record>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_all_records().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_record(
    state: State<'_, AppState>,
    record: CreateRecordRequest,
) -> Result<Record, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_record(record).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_record(
    state: State<'_, AppState>,
    id: String,
    updates: UpdateRecordRequest,
) -> Result<Record, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_record(&id, updates).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_record(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_record(&id).map_err(|e| e.to_string())
}

// ==================== 文件夹相关 ====================

#[tauri::command]
pub async fn get_all_folders(state: State<'_, AppState>) -> Result<Vec<Folder>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_all_folders().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_folder(
    state: State<'_, AppState>,
    folder: CreateFolderRequest,
) -> Result<Folder, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_folder(folder).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_folder(
    state: State<'_, AppState>,
    id: String,
    updates: UpdateFolderRequest,
) -> Result<Folder, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_folder(&id, updates).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_folder(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_folder(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_folders_order(
    state: State<'_, AppState>,
    folder_ids: Vec<String>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_folders_order(folder_ids).map_err(|e| e.to_string())
}

// ==================== 标签相关 ====================

#[tauri::command]
pub async fn get_all_tags(state: State<'_, AppState>) -> Result<Vec<Tag>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_all_tags().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_tag(
    state: State<'_, AppState>,
    tag: CreateTagRequest,
) -> Result<Tag, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_tag(tag).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_tag(
    state: State<'_, AppState>,
    id: String,
    updates: UpdateTagRequest,
) -> Result<Tag, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_tag(&id, updates).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_tag(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_tag(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_tags_order(
    state: State<'_, AppState>,
    tag_ids: Vec<String>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_tags_order(tag_ids).map_err(|e| e.to_string())
}

// ==================== 导入导出 ====================

#[tauri::command]
pub async fn export_data(state: State<'_, AppState>) -> Result<ExportData, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.export_data().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn import_data(state: State<'_, AppState>, data: ExportData) -> Result<(), String> {
    let mut db = state.db.lock().map_err(|e| e.to_string())?;
    db.import_data(data).map_err(|e| e.to_string())
}

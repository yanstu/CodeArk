use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, Manager};

// 全局下载取消标志
static DOWNLOAD_CANCELLED: AtomicBool = AtomicBool::new(false);

// 更新配置
const UPDATE_URL: &str = "https://gitee.com/faithsx/faithsx/raw/master/codeark_update.json";

/// 更新信息（远程JSON格式）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub version: String,
    #[serde(rename = "downloadUrl")]
    pub download_url: String,
    #[serde(rename = "releaseNotes")]
    pub release_notes: Option<String>,
    #[serde(rename = "publishDate")]
    pub publish_date: Option<String>,
}

/// 更新检查结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub has_update: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publish_date: Option<String>,
}

/// 下载进度信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadProgress {
    pub downloaded: u64,
    pub total: u64,
    pub percentage: f64,
    pub speed: String,
}

/// 文件信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub size: u64,
}

/// 检查更新
#[tauri::command]
pub async fn check_for_update() -> Result<UpdateCheckResult, String> {
    let current_version = env!("CARGO_PKG_VERSION").to_string();

    let client = Client::new();
    let response = client
        .get(UPDATE_URL)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| format!("请求更新信息失败: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("请求更新信息失败，状态码: {}", response.status()));
    }

    let update_info: UpdateInfo = response
        .json()
        .await
        .map_err(|e| format!("解析更新信息失败: {}", e))?;

    // 比较版本号
    let has_update = compare_versions(&update_info.version, &current_version) > 0;

    if has_update {
        Ok(UpdateCheckResult {
            has_update: true,
            version: Some(update_info.version),
            download_url: Some(update_info.download_url),
            release_notes: update_info.release_notes,
            publish_date: update_info.publish_date,
        })
    } else {
        Ok(UpdateCheckResult {
            has_update: false,
            version: None,
            download_url: None,
            release_notes: None,
            publish_date: None,
        })
    }
}

/// 版本号比较
fn compare_versions(version1: &str, version2: &str) -> i32 {
    let v1_parts: Vec<u32> = version1
        .split('.')
        .map(|s| s.parse::<u32>().unwrap_or(0))
        .collect();

    let v2_parts: Vec<u32> = version2
        .split('.')
        .map(|s| s.parse::<u32>().unwrap_or(0))
        .collect();

    let max_len = v1_parts.len().max(v2_parts.len());
    for i in 0..max_len {
        let v1 = v1_parts.get(i).unwrap_or(&0);
        let v2 = v2_parts.get(i).unwrap_or(&0);

        if v1 > v2 {
            return 1;
        } else if v1 < v2 {
            return -1;
        }
    }

    0
}

/// 获取下载目录
fn get_download_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("获取应用数据目录失败: {}", e))?;

    let download_dir = app_data_dir.join("downloads");

    if !download_dir.exists() {
        fs::create_dir_all(&download_dir).map_err(|e| format!("创建下载目录失败: {}", e))?;
    }

    Ok(download_dir)
}

/// 从URL获取文件名
fn get_filename_from_url(url: &str) -> String {
    url.split('/')
        .last()
        .unwrap_or("update.exe")
        .split('?')
        .next()
        .unwrap_or("update.exe")
        .to_string()
}

/// 获取文件信息
#[tauri::command]
pub async fn get_file_info(url: String) -> Result<FileInfo, String> {
    let client = Client::new();
    let response = client
        .head(&url)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| format!("获取文件信息失败: {}", e))?;

    let size = response
        .headers()
        .get(reqwest::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);

    Ok(FileInfo { size })
}

/// 检查文件是否已下载
#[tauri::command]
pub async fn is_update_downloaded(app: AppHandle, url: String) -> Result<Option<String>, String> {
    let download_dir = get_download_dir(&app)?;
    let filename = get_filename_from_url(&url);
    let file_path = download_dir.join(&filename);

    if file_path.exists() {
        Ok(Some(file_path.to_string_lossy().to_string()))
    } else {
        Ok(None)
    }
}

/// 格式化文件大小
fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

/// 下载更新
#[tauri::command]
pub async fn download_update(app: AppHandle, url: String) -> Result<String, String> {
    // 重置取消标志
    DOWNLOAD_CANCELLED.store(false, Ordering::Relaxed);

    let download_dir = get_download_dir(&app)?;
    let filename = get_filename_from_url(&url);
    let file_path = download_dir.join(&filename);

    // 如果文件已存在，直接返回
    if file_path.exists() {
        return Ok(file_path.to_string_lossy().to_string());
    }

    let client = Client::new();
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("下载请求失败: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("下载失败，状态码: {}", response.status()));
    }

    let total_size = response.content_length().unwrap_or(0);
    let mut downloaded = 0u64;
    let mut stream = response.bytes_stream();

    let mut file =
        fs::File::create(&file_path).map_err(|e| format!("创建文件失败: {}", e))?;

    let start_time = std::time::Instant::now();

    while let Some(chunk) = stream.next().await {
        // 检查是否被取消
        if DOWNLOAD_CANCELLED.load(Ordering::Relaxed) {
            let _ = fs::remove_file(&file_path);
            return Err("下载已取消".to_string());
        }

        let chunk = chunk.map_err(|e| format!("下载数据失败: {}", e))?;

        file.write_all(&chunk)
            .map_err(|e| format!("写入文件失败: {}", e))?;

        downloaded += chunk.len() as u64;

        // 计算进度和速度
        let percentage = if total_size > 0 {
            (downloaded as f64 / total_size as f64) * 100.0
        } else {
            0.0
        };

        let elapsed = start_time.elapsed().as_secs_f64();
        let speed = if elapsed > 0.0 {
            let bytes_per_sec = downloaded as f64 / elapsed;
            format_size(bytes_per_sec as u64) + "/s"
        } else {
            "0 B/s".to_string()
        };

        let progress = DownloadProgress {
            downloaded,
            total: total_size,
            percentage,
            speed,
        };

        // 发送进度事件给前端
        let _ = app.emit("download-progress", &progress);
    }

    Ok(file_path.to_string_lossy().to_string())
}

/// 取消下载
#[tauri::command]
pub fn cancel_download() -> Result<(), String> {
    DOWNLOAD_CANCELLED.store(true, Ordering::Relaxed);
    Ok(())
}

/// 打开安装包
#[tauri::command]
pub fn open_installer(file_path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &file_path])
            .spawn()
            .map_err(|e| format!("打开安装包失败: {}", e))?;
    }

    #[cfg(not(target_os = "windows"))]
    {
        open::that(&file_path).map_err(|e| format!("打开安装包失败: {}", e))?;
    }

    Ok(())
}

/// 忽略版本
#[tauri::command]
pub fn ignore_version(_version: String) -> Result<(), String> {
    // 可以在这里将忽略的版本保存到配置文件
    // 目前暂时不实现持久化
    Ok(())
}

/// 退出应用
#[tauri::command]
pub fn exit_app(app: AppHandle) -> Result<(), String> {
    app.exit(0);
    Ok(())
}

/// 启动时检查更新
pub async fn check_update_on_startup(app: &AppHandle) {
    match check_for_update().await {
        Ok(result) => {
            if result.has_update {
                let _ = app.emit("update-available", result);
            }
        }
        Err(error) => {
            eprintln!("检查更新失败: {}", error);
        }
    }
}

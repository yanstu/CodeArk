use serde::{Deserialize, Deserializer, Serialize};

/// 反序列化可选的可空值
/// 用于区分 "未提供" 和 "明确设置为 null"
fn deserialize_optional_nullable<'de, D>(deserializer: D) -> Result<Option<Option<String>>, D::Error>
where
    D: Deserializer<'de>,
{
    let opt: Option<Option<String>> = Option::deserialize(deserializer)?;
    Ok(opt)
}

// 记录类型枚举
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum RecordType {
    Server,
    Database,
    ApiKey,
    WebUrl,
    CodeSnippet,
    Command,
    EnvVar,
    Software,
    GitRepo,
    Docker,
    Certificate,
    Regex,
    SqlQuery,
    Network,
    Note,
}

impl RecordType {
    pub fn as_str(&self) -> &'static str {
        match self {
            RecordType::Server => "server",
            RecordType::Database => "database",
            RecordType::ApiKey => "api_key",
            RecordType::WebUrl => "web_url",
            RecordType::CodeSnippet => "code_snippet",
            RecordType::Command => "command",
            RecordType::EnvVar => "env_var",
            RecordType::Software => "software",
            RecordType::GitRepo => "git_repo",
            RecordType::Docker => "docker",
            RecordType::Certificate => "certificate",
            RecordType::Regex => "regex",
            RecordType::SqlQuery => "sql_query",
            RecordType::Network => "network",
            RecordType::Note => "note",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "server" => Some(RecordType::Server),
            "database" => Some(RecordType::Database),
            "api_key" => Some(RecordType::ApiKey),
            "web_url" => Some(RecordType::WebUrl),
            "code_snippet" => Some(RecordType::CodeSnippet),
            "command" => Some(RecordType::Command),
            "env_var" => Some(RecordType::EnvVar),
            "software" => Some(RecordType::Software),
            "git_repo" => Some(RecordType::GitRepo),
            "docker" => Some(RecordType::Docker),
            "certificate" => Some(RecordType::Certificate),
            "regex" => Some(RecordType::Regex),
            "sql_query" => Some(RecordType::SqlQuery),
            "network" => Some(RecordType::Network),
            "note" => Some(RecordType::Note),
            _ => None,
        }
    }
}

// 基础记录结构
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    pub id: String,
    #[serde(rename = "type")]
    pub record_type: RecordType,
    pub name: String,
    pub folder_id: Option<String>,
    pub tag_ids: Vec<String>,
    pub is_favorite: bool,
    pub created_at: i64,
    pub updated_at: i64,
    pub notes: Option<String>,
    pub data: serde_json::Value,
}

// 创建记录请求
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateRecordRequest {
    #[serde(rename = "type")]
    pub record_type: RecordType,
    pub name: String,
    pub folder_id: Option<String>,
    pub tag_ids: Vec<String>,
    pub is_favorite: bool,
    pub notes: Option<String>,
    pub data: serde_json::Value,
}

// 更新记录请求
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRecordRequest {
    pub name: Option<String>,
    pub folder_id: Option<String>,
    pub tag_ids: Option<Vec<String>>,
    pub is_favorite: Option<bool>,
    pub notes: Option<String>,
    pub data: Option<serde_json::Value>,
}

// 文件夹结构
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub sort_order: i32,
    pub created_at: i64,
    pub updated_at: i64,
}

// 创建文件夹请求
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateFolderRequest {
    pub name: String,
    pub parent_id: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
}

// 更新文件夹请求
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateFolderRequest {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_nullable")]
    pub parent_id: Option<Option<String>>,
    pub icon: Option<String>,
    pub color: Option<String>,
}

// 标签结构
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub color: String,
    pub sort_order: i32,
    pub created_at: i64,
}

// 创建标签请求
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTagRequest {
    pub name: String,
    pub color: String,
}

// 更新标签请求
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTagRequest {
    pub name: Option<String>,
    pub color: Option<String>,
}

// 应用设置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub auto_lock: bool,
    pub auto_lock_time: u32,
    pub clipboard_clear_time: u32,
    pub show_password_by_default: bool,
    pub default_password_length: u32,
    pub password_chars: PasswordChars,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PasswordChars {
    pub uppercase: bool,
    pub lowercase: bool,
    pub numbers: bool,
    pub symbols: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            auto_lock: false,
            auto_lock_time: 5,
            clipboard_clear_time: 30,
            show_password_by_default: false,
            default_password_length: 16,
            password_chars: PasswordChars {
                uppercase: true,
                lowercase: true,
                numbers: true,
                symbols: true,
            },
        }
    }
}

// 导出数据结构
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportData {
    pub version: String,
    pub exported_at: i64,
    pub records: Vec<Record>,
    pub folders: Vec<Folder>,
    pub tags: Vec<Tag>,
}

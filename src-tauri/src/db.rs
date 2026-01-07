use crate::crypto::{self, decrypt_sensitive_fields, encrypt_sensitive_fields, get_sensitive_fields};
use crate::models::*;
use chrono::Utc;
use rusqlite::{params, Connection};
use std::path::Path;
use thiserror::Error;
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum DbError {
    #[error("Database error: {0}")]
    SqliteError(#[from] rusqlite::Error),
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    #[error("Crypto error: {0}")]
    CryptoError(#[from] crypto::CryptoError),
    #[error("Not found")]
    NotFound,
}

pub struct Database {
    conn: Connection,
    encryption_key: Option<[u8; 32]>,
}

impl Database {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self, DbError> {
        let conn = Connection::open(path)?;
        let mut db = Self {
            conn,
            encryption_key: None,
        };
        db.init_tables()?;
        Ok(db)
    }

    fn init_tables(&mut self) -> Result<(), DbError> {
        self.conn.execute_batch(
            r#"
            -- 主密码表
            CREATE TABLE IF NOT EXISTS master_password (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                password_hash TEXT NOT NULL,
                salt TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );

            -- 设置表
            CREATE TABLE IF NOT EXISTS settings (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                data TEXT NOT NULL
            );

            -- 记录表
            CREATE TABLE IF NOT EXISTS records (
                id TEXT PRIMARY KEY,
                type TEXT NOT NULL,
                name TEXT NOT NULL,
                folder_id TEXT,
                tag_ids TEXT NOT NULL DEFAULT '[]',
                is_favorite INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                notes TEXT,
                data TEXT NOT NULL,
                FOREIGN KEY (folder_id) REFERENCES folders(id) ON DELETE SET NULL
            );

            -- 文件夹表
            CREATE TABLE IF NOT EXISTS folders (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                parent_id TEXT,
                icon TEXT,
                color TEXT,
                sort_order INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                FOREIGN KEY (parent_id) REFERENCES folders(id) ON DELETE SET NULL
            );

            -- 标签表
            CREATE TABLE IF NOT EXISTS tags (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                color TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL
            );

            -- 索引
            CREATE INDEX IF NOT EXISTS idx_records_type ON records(type);
            CREATE INDEX IF NOT EXISTS idx_records_folder_id ON records(folder_id);
            CREATE INDEX IF NOT EXISTS idx_records_is_favorite ON records(is_favorite);
            CREATE INDEX IF NOT EXISTS idx_records_updated_at ON records(updated_at);
            "#,
        )?;

        // 数据库迁移：为旧数据库添加 sort_order 字段
        self.run_migrations()?;

        Ok(())
    }

    /// 数据库迁移
    fn run_migrations(&self) -> Result<(), DbError> {
        // 检查 folders 表是否有 sort_order 列
        let has_folder_sort_order: bool = self.conn
            .query_row(
                "SELECT COUNT(*) > 0 FROM pragma_table_info('folders') WHERE name = 'sort_order'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(false);

        if !has_folder_sort_order {
            self.conn.execute(
                "ALTER TABLE folders ADD COLUMN sort_order INTEGER NOT NULL DEFAULT 0",
                [],
            )?;
        }

        // 检查 tags 表是否有 sort_order 列
        let has_tag_sort_order: bool = self.conn
            .query_row(
                "SELECT COUNT(*) > 0 FROM pragma_table_info('tags') WHERE name = 'sort_order'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(false);

        if !has_tag_sort_order {
            self.conn.execute(
                "ALTER TABLE tags ADD COLUMN sort_order INTEGER NOT NULL DEFAULT 0",
                [],
            )?;
        }

        Ok(())
    }

    /// 设置加密密钥
    pub fn set_encryption_key(&mut self, key: [u8; 32]) {
        self.encryption_key = Some(key);
    }

    // ==================== 主密码相关 ====================

    /// 检查是否已设置主密码
    pub fn has_master_password(&self) -> Result<bool, DbError> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM master_password WHERE id = 1",
            [],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    /// 设置主密码
    pub fn set_master_password(&mut self, password: &str) -> Result<(), DbError> {
        let hash = crypto::hash_password(password)?;
        let salt = crypto::generate_salt();
        let salt_b64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &salt);
        let now = Utc::now().timestamp_millis();

        // 派生加密密钥
        let key = crypto::derive_key(password, &salt)?;
        self.encryption_key = Some(key);

        self.conn.execute(
            "INSERT OR REPLACE INTO master_password (id, password_hash, salt, created_at, updated_at) VALUES (1, ?1, ?2, ?3, ?4)",
            params![hash, salt_b64, now, now],
        )?;
        Ok(())
    }

    /// 验证主密码
    pub fn verify_master_password(&mut self, password: &str) -> Result<bool, DbError> {
        let row: Option<(String, String)> = self
            .conn
            .query_row(
                "SELECT password_hash, salt FROM master_password WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .ok();

        if let Some((hash, salt_b64)) = row {
            let valid = crypto::verify_password(password, &hash)?;
            if valid {
                // 派生加密密钥
                let salt = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, &salt_b64)
                    .map_err(|e| crypto::CryptoError::HashError(e.to_string()))?;
                let key = crypto::derive_key(password, &salt)?;
                self.encryption_key = Some(key);
            }
            Ok(valid)
        } else {
            Ok(false)
        }
    }

    /// 修改主密码
    pub fn change_master_password(
        &mut self,
        old_password: &str,
        new_password: &str,
    ) -> Result<bool, DbError> {
        // 验证旧密码
        if !self.verify_master_password(old_password)? {
            return Ok(false);
        }

        // 获取所有记录并解密
        let records = self.get_all_records()?;

        // 设置新密码
        self.set_master_password(new_password)?;

        // 重新加密所有记录
        for record in records {
            self.update_record_internal(&record.id, Some(record.data))?;
        }

        Ok(true)
    }

    // ==================== 设置相关 ====================

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), DbError> {
        let data = serde_json::to_string(settings)?;
        self.conn.execute(
            "INSERT OR REPLACE INTO settings (id, data) VALUES (1, ?1)",
            params![data],
        )?;
        Ok(())
    }

    pub fn load_settings(&self) -> Result<AppSettings, DbError> {
        let data: Option<String> = self
            .conn
            .query_row("SELECT data FROM settings WHERE id = 1", [], |row| {
                row.get(0)
            })
            .ok();

        match data {
            Some(d) => Ok(serde_json::from_str(&d)?),
            None => Ok(AppSettings::default()),
        }
    }

    // ==================== 记录相关 ====================

    pub fn get_all_records(&self) -> Result<Vec<Record>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, type, name, folder_id, tag_ids, is_favorite, created_at, updated_at, notes, data FROM records ORDER BY updated_at DESC",
        )?;

        let records = stmt.query_map([], |row| {
            Ok(Record {
                id: row.get(0)?,
                record_type: RecordType::from_str(&row.get::<_, String>(1)?).unwrap_or(RecordType::Note),
                name: row.get(2)?,
                folder_id: row.get(3)?,
                tag_ids: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                is_favorite: row.get::<_, i32>(5)? != 0,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
                notes: row.get(8)?,
                data: serde_json::from_str(&row.get::<_, String>(9)?).unwrap_or_default(),
            })
        })?;

        let mut result = Vec::new();
        for record in records {
            let mut r = record?;
            // 解密敏感字段
            if let Some(key) = &self.encryption_key {
                let sensitive_fields = get_sensitive_fields(r.record_type.as_str());
                let _ = decrypt_sensitive_fields(&mut r.data, key, &sensitive_fields);
            }
            result.push(r);
        }
        Ok(result)
    }

    pub fn create_record(&self, req: CreateRecordRequest) -> Result<Record, DbError> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().timestamp_millis();

        // 保存原始数据用于返回
        let original_data = req.data.clone();
        let mut data = req.data;

        // 加密敏感字段
        if let Some(key) = &self.encryption_key {
            let sensitive_fields = get_sensitive_fields(req.record_type.as_str());
            encrypt_sensitive_fields(&mut data, key, &sensitive_fields)?;
        }

        let tag_ids_json = serde_json::to_string(&req.tag_ids)?;
        let data_json = serde_json::to_string(&data)?;

        self.conn.execute(
            "INSERT INTO records (id, type, name, folder_id, tag_ids, is_favorite, created_at, updated_at, notes, data) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                id,
                req.record_type.as_str(),
                req.name,
                req.folder_id,
                tag_ids_json,
                req.is_favorite as i32,
                now,
                now,
                req.notes,
                data_json,
            ],
        )?;

        // 返回解密后的记录
        let record = Record {
            id,
            record_type: req.record_type,
            name: req.name,
            folder_id: req.folder_id,
            tag_ids: req.tag_ids,
            is_favorite: req.is_favorite,
            created_at: now,
            updated_at: now,
            notes: req.notes,
            data: original_data, // 返回原始未加密数据
        };

        Ok(record)
    }

    fn update_record_internal(
        &self,
        id: &str,
        data: Option<serde_json::Value>,
    ) -> Result<(), DbError> {
        if let Some(mut d) = data {
            // 获取记录类型
            let record_type: String = self.conn.query_row(
                "SELECT type FROM records WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )?;

            // 加密敏感字段
            if let Some(key) = &self.encryption_key {
                let sensitive_fields = get_sensitive_fields(&record_type);
                encrypt_sensitive_fields(&mut d, key, &sensitive_fields)?;
            }

            let data_json = serde_json::to_string(&d)?;
            let now = Utc::now().timestamp_millis();

            self.conn.execute(
                "UPDATE records SET data = ?1, updated_at = ?2 WHERE id = ?3",
                params![data_json, now, id],
            )?;
        }
        Ok(())
    }

    pub fn update_record(&self, id: &str, req: UpdateRecordRequest) -> Result<Record, DbError> {
        let now = Utc::now().timestamp_millis();

        // 获取现有记录
        let mut record: Record = self.conn.query_row(
            "SELECT id, type, name, folder_id, tag_ids, is_favorite, created_at, updated_at, notes, data FROM records WHERE id = ?1",
            params![id],
            |row| {
                Ok(Record {
                    id: row.get(0)?,
                    record_type: RecordType::from_str(&row.get::<_, String>(1)?).unwrap_or(RecordType::Note),
                    name: row.get(2)?,
                    folder_id: row.get(3)?,
                    tag_ids: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                    is_favorite: row.get::<_, i32>(5)? != 0,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                    notes: row.get(8)?,
                    data: serde_json::from_str(&row.get::<_, String>(9)?).unwrap_or_default(),
                })
            },
        )?;

        // 更新字段
        if let Some(name) = req.name {
            record.name = name;
        }
        if let Some(folder_id) = req.folder_id {
            record.folder_id = Some(folder_id);
        }
        if let Some(tag_ids) = req.tag_ids {
            record.tag_ids = tag_ids;
        }
        if let Some(is_favorite) = req.is_favorite {
            record.is_favorite = is_favorite;
        }
        if let Some(notes) = req.notes {
            record.notes = Some(notes);
        }

        let mut data = req.data.unwrap_or(record.data.clone());

        // 加密敏感字段
        if let Some(key) = &self.encryption_key {
            let sensitive_fields = get_sensitive_fields(record.record_type.as_str());
            encrypt_sensitive_fields(&mut data, key, &sensitive_fields)?;
        }

        let tag_ids_json = serde_json::to_string(&record.tag_ids)?;
        let data_json = serde_json::to_string(&data)?;

        self.conn.execute(
            "UPDATE records SET name = ?1, folder_id = ?2, tag_ids = ?3, is_favorite = ?4, updated_at = ?5, notes = ?6, data = ?7 WHERE id = ?8",
            params![
                record.name,
                record.folder_id,
                tag_ids_json,
                record.is_favorite as i32,
                now,
                record.notes,
                data_json,
                id,
            ],
        )?;

        record.updated_at = now;

        // 解密返回
        if let Some(key) = &self.encryption_key {
            let sensitive_fields = get_sensitive_fields(record.record_type.as_str());
            let _ = decrypt_sensitive_fields(&mut record.data, key, &sensitive_fields);
        }

        Ok(record)
    }

    pub fn delete_record(&self, id: &str) -> Result<(), DbError> {
        self.conn
            .execute("DELETE FROM records WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ==================== 文件夹相关 ====================

    pub fn get_all_folders(&self) -> Result<Vec<Folder>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, parent_id, icon, color, sort_order, created_at, updated_at FROM folders ORDER BY sort_order ASC, name ASC",
        )?;

        let folders = stmt.query_map([], |row| {
            Ok(Folder {
                id: row.get(0)?,
                name: row.get(1)?,
                parent_id: row.get(2)?,
                icon: row.get(3)?,
                color: row.get(4)?,
                sort_order: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })?;

        folders.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn create_folder(&self, req: CreateFolderRequest) -> Result<Folder, DbError> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().timestamp_millis();

        // 获取最大的 sort_order
        let max_sort_order: i32 = self.conn
            .query_row(
                "SELECT COALESCE(MAX(sort_order), -1) FROM folders WHERE parent_id IS ?1",
                params![req.parent_id],
                |row| row.get(0),
            )
            .unwrap_or(-1);

        let sort_order = max_sort_order + 1;

        self.conn.execute(
            "INSERT INTO folders (id, name, parent_id, icon, color, sort_order, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![id, req.name, req.parent_id, req.icon, req.color, sort_order, now, now],
        )?;

        Ok(Folder {
            id,
            name: req.name,
            parent_id: req.parent_id,
            icon: req.icon,
            color: req.color,
            sort_order,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn update_folder(&self, id: &str, req: UpdateFolderRequest) -> Result<Folder, DbError> {
        let now = Utc::now().timestamp_millis();

        let mut folder: Folder = self.conn.query_row(
            "SELECT id, name, parent_id, icon, color, sort_order, created_at, updated_at FROM folders WHERE id = ?1",
            params![id],
            |row| {
                Ok(Folder {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    parent_id: row.get(2)?,
                    icon: row.get(3)?,
                    color: row.get(4)?,
                    sort_order: row.get(5)?,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            },
        )?;

        if let Some(name) = req.name {
            folder.name = name;
        }
        // 处理 parent_id: Option<Option<String>>
        // None = 不修改, Some(None) = 设为 null, Some(Some(id)) = 设为指定值
        if let Some(parent_id_value) = req.parent_id {
            folder.parent_id = parent_id_value;
        }
        if let Some(icon) = req.icon {
            folder.icon = Some(icon);
        }
        if let Some(color) = req.color {
            folder.color = Some(color);
        }

        self.conn.execute(
            "UPDATE folders SET name = ?1, parent_id = ?2, icon = ?3, color = ?4, updated_at = ?5 WHERE id = ?6",
            params![folder.name, folder.parent_id, folder.icon, folder.color, now, id],
        )?;

        folder.updated_at = now;
        Ok(folder)
    }

    /// 更新文件夹排序
    pub fn update_folders_order(&self, folder_ids: Vec<String>) -> Result<(), DbError> {
        for (index, folder_id) in folder_ids.iter().enumerate() {
            self.conn.execute(
                "UPDATE folders SET sort_order = ?1 WHERE id = ?2",
                params![index as i32, folder_id],
            )?;
        }
        Ok(())
    }

    pub fn delete_folder(&self, id: &str) -> Result<(), DbError> {
        // 将该文件夹下的记录的 folder_id 设为 NULL
        self.conn.execute(
            "UPDATE records SET folder_id = NULL WHERE folder_id = ?1",
            params![id],
        )?;
        // 将子文件夹的 parent_id 设为 NULL
        self.conn.execute(
            "UPDATE folders SET parent_id = NULL WHERE parent_id = ?1",
            params![id],
        )?;
        // 删除文件夹
        self.conn
            .execute("DELETE FROM folders WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ==================== 标签相关 ====================

    pub fn get_all_tags(&self) -> Result<Vec<Tag>, DbError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, color, sort_order, created_at FROM tags ORDER BY sort_order ASC, name ASC")?;

        let tags = stmt.query_map([], |row| {
            Ok(Tag {
                id: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
                sort_order: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;

        tags.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn create_tag(&self, req: CreateTagRequest) -> Result<Tag, DbError> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().timestamp_millis();

        // 获取最大的 sort_order
        let max_sort_order: i32 = self.conn
            .query_row(
                "SELECT COALESCE(MAX(sort_order), -1) FROM tags",
                [],
                |row| row.get(0),
            )
            .unwrap_or(-1);

        let sort_order = max_sort_order + 1;

        self.conn.execute(
            "INSERT INTO tags (id, name, color, sort_order, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, req.name, req.color, sort_order, now],
        )?;

        Ok(Tag {
            id,
            name: req.name,
            color: req.color,
            sort_order,
            created_at: now,
        })
    }

    pub fn update_tag(&self, id: &str, req: UpdateTagRequest) -> Result<Tag, DbError> {
        let mut tag: Tag = self.conn.query_row(
            "SELECT id, name, color, sort_order, created_at FROM tags WHERE id = ?1",
            params![id],
            |row| {
                Ok(Tag {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    color: row.get(2)?,
                    sort_order: row.get(3)?,
                    created_at: row.get(4)?,
                })
            },
        )?;

        if let Some(name) = req.name {
            tag.name = name;
        }
        if let Some(color) = req.color {
            tag.color = color;
        }

        self.conn.execute(
            "UPDATE tags SET name = ?1, color = ?2 WHERE id = ?3",
            params![tag.name, tag.color, id],
        )?;

        Ok(tag)
    }

    /// 更新标签排序
    pub fn update_tags_order(&self, tag_ids: Vec<String>) -> Result<(), DbError> {
        for (index, tag_id) in tag_ids.iter().enumerate() {
            self.conn.execute(
                "UPDATE tags SET sort_order = ?1 WHERE id = ?2",
                params![index as i32, tag_id],
            )?;
        }
        Ok(())
    }

    pub fn delete_tag(&self, id: &str) -> Result<(), DbError> {
        // 从所有记录中移除该标签
        let records = self.get_all_records()?;
        for record in records {
            if record.tag_ids.contains(&id.to_string()) {
                let new_tag_ids: Vec<String> = record
                    .tag_ids
                    .into_iter()
                    .filter(|t| t != id)
                    .collect();
                let tag_ids_json = serde_json::to_string(&new_tag_ids)?;
                self.conn.execute(
                    "UPDATE records SET tag_ids = ?1 WHERE id = ?2",
                    params![tag_ids_json, record.id],
                )?;
            }
        }
        // 删除标签
        self.conn
            .execute("DELETE FROM tags WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ==================== 导入导出 ====================

    pub fn export_data(&self) -> Result<ExportData, DbError> {
        Ok(ExportData {
            version: "1.0.0".to_string(),
            exported_at: Utc::now().timestamp_millis(),
            records: self.get_all_records()?,
            folders: self.get_all_folders()?,
            tags: self.get_all_tags()?,
        })
    }

    pub fn import_data(&mut self, data: ExportData) -> Result<(), DbError> {
        // 导入标签
        for tag in data.tags {
            let _ = self.conn.execute(
                "INSERT OR REPLACE INTO tags (id, name, color, sort_order, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![tag.id, tag.name, tag.color, tag.sort_order, tag.created_at],
            );
        }

        // 导入文件夹
        for folder in data.folders {
            let _ = self.conn.execute(
                "INSERT OR REPLACE INTO folders (id, name, parent_id, icon, color, sort_order, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![folder.id, folder.name, folder.parent_id, folder.icon, folder.color, folder.sort_order, folder.created_at, folder.updated_at],
            );
        }

        // 导入记录
        for record in data.records {
            let mut data = record.data;

            // 加密敏感字段
            if let Some(key) = &self.encryption_key {
                let sensitive_fields = get_sensitive_fields(record.record_type.as_str());
                let _ = encrypt_sensitive_fields(&mut data, key, &sensitive_fields);
            }

            let tag_ids_json = serde_json::to_string(&record.tag_ids)?;
            let data_json = serde_json::to_string(&data)?;

            let _ = self.conn.execute(
                "INSERT OR REPLACE INTO records (id, type, name, folder_id, tag_ids, is_favorite, created_at, updated_at, notes, data) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    record.id,
                    record.record_type.as_str(),
                    record.name,
                    record.folder_id,
                    tag_ids_json,
                    record.is_favorite as i32,
                    record.created_at,
                    record.updated_at,
                    record.notes,
                    data_json,
                ],
            );
        }

        Ok(())
    }
}

use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use rand::RngCore;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CryptoError {
    #[error("Encryption failed: {0}")]
    EncryptionFailed(String),
    #[error("Decryption failed: {0}")]
    DecryptionFailed(String),
    #[error("Invalid key")]
    InvalidKey,
    #[error("Hash error: {0}")]
    HashError(String),
}

/// 使用 Argon2id 哈希密码
pub fn hash_password(password: &str) -> Result<String, CryptoError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| CryptoError::HashError(e.to_string()))?;

    Ok(password_hash.to_string())
}

/// 验证密码
pub fn verify_password(password: &str, hash: &str) -> Result<bool, CryptoError> {
    let parsed_hash =
        PasswordHash::new(hash).map_err(|e| CryptoError::HashError(e.to_string()))?;

    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

/// 从密码派生加密密钥 (32字节)
pub fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; 32], CryptoError> {
    let argon2 = Argon2::default();
    let mut key = [0u8; 32];

    argon2
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| CryptoError::HashError(e.to_string()))?;

    Ok(key)
}

/// 生成随机盐值
pub fn generate_salt() -> [u8; 16] {
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    salt
}

/// AES-256-GCM 加密
pub fn encrypt(plaintext: &str, key: &[u8; 32]) -> Result<String, CryptoError> {
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| CryptoError::InvalidKey)?;

    // 生成随机 nonce (12字节)
    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    // 加密
    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| CryptoError::EncryptionFailed(e.to_string()))?;

    // 组合 nonce + ciphertext 并 base64 编码
    let mut combined = Vec::with_capacity(12 + ciphertext.len());
    combined.extend_from_slice(&nonce_bytes);
    combined.extend_from_slice(&ciphertext);

    Ok(BASE64.encode(&combined))
}

/// AES-256-GCM 解密
pub fn decrypt(encrypted: &str, key: &[u8; 32]) -> Result<String, CryptoError> {
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| CryptoError::InvalidKey)?;

    // Base64 解码
    let combined = BASE64
        .decode(encrypted)
        .map_err(|e| CryptoError::DecryptionFailed(e.to_string()))?;

    if combined.len() < 12 {
        return Err(CryptoError::DecryptionFailed("Invalid ciphertext".into()));
    }

    // 分离 nonce 和 ciphertext
    let (nonce_bytes, ciphertext) = combined.split_at(12);
    let nonce = Nonce::from_slice(nonce_bytes);

    // 解密
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| CryptoError::DecryptionFailed(e.to_string()))?;

    String::from_utf8(plaintext).map_err(|e| CryptoError::DecryptionFailed(e.to_string()))
}

/// 加密 JSON 数据中的敏感字段
pub fn encrypt_sensitive_fields(
    data: &mut serde_json::Value,
    key: &[u8; 32],
    sensitive_fields: &[&str],
) -> Result<(), CryptoError> {
    if let Some(obj) = data.as_object_mut() {
        for field in sensitive_fields {
            if let Some(value) = obj.get(*field) {
                if let Some(s) = value.as_str() {
                    if !s.is_empty() {
                        let encrypted = encrypt(s, key)?;
                        obj.insert((*field).to_string(), serde_json::Value::String(encrypted));
                    }
                }
            }
        }
    }
    Ok(())
}

/// 解密 JSON 数据中的敏感字段
pub fn decrypt_sensitive_fields(
    data: &mut serde_json::Value,
    key: &[u8; 32],
    sensitive_fields: &[&str],
) -> Result<(), CryptoError> {
    if let Some(obj) = data.as_object_mut() {
        for field in sensitive_fields {
            if let Some(value) = obj.get(*field) {
                if let Some(s) = value.as_str() {
                    if !s.is_empty() {
                        let decrypted = decrypt(s, key)?;
                        obj.insert((*field).to_string(), serde_json::Value::String(decrypted));
                    }
                }
            }
        }
    }
    Ok(())
}

/// 根据记录类型获取敏感字段列表
pub fn get_sensitive_fields(record_type: &str) -> Vec<&'static str> {
    match record_type {
        "server" => vec!["password", "privateKey", "passphrase"],
        "database" => vec!["password", "connectionString"],
        "api_key" => vec!["apiKey", "secretKey", "accessToken"],
        "web_url" => vec!["password"],
        "env_var" => vec![], // 环境变量的值在 variables 数组中单独处理
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_hash_and_verify() {
        let password = "test_password_123";
        let hash = hash_password(password).unwrap();

        assert!(verify_password(password, &hash).unwrap());
        assert!(!verify_password("wrong_password", &hash).unwrap());
    }

    #[test]
    fn test_encrypt_decrypt() {
        let key = [0u8; 32]; // 测试用零密钥
        let plaintext = "Hello, World!";

        let encrypted = encrypt(plaintext, &key).unwrap();
        let decrypted = decrypt(&encrypted, &key).unwrap();

        assert_eq!(plaintext, decrypted);
    }
}

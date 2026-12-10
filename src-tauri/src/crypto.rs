//! 迁移包加密：Argon2id 派生密钥 + ChaCha20-Poly1305 AEAD。
//!
//! 文件格式（二进制）：
//! `MAGIC(8) || salt(16) || nonce(12) || ciphertext`

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::Aead;
use chacha20poly1305::{ChaCha20Poly1305, Key, KeyInit, Nonce};
use rand::RngCore;
use sha2::{Digest, Sha256};

const MAGIC: &[u8; 8] = b"ENVMIG1\0";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;

/// 判断一段字节是否为加密迁移包。
pub fn is_encrypted_blob(data: &[u8]) -> bool {
    data.len() >= MAGIC.len() && &data[..MAGIC.len()] == MAGIC
}

fn derive_key(passphrase: &str, salt: &[u8]) -> Result<[u8; 32], String> {
    // m=19MiB, t=2, p=1 —— 兼顾安全与桌面端启动速度
    let params = Params::new(19 * 1024, 2, 1, Some(32)).map_err(|e| e.to_string())?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = [0u8; 32];
    argon2
        .hash_password_into(passphrase.as_bytes(), salt, &mut key)
        .map_err(|e| e.to_string())?;
    Ok(key)
}

/// 用口令加密明文，返回带魔数的密文块。
pub fn encrypt(plain: &[u8], passphrase: &str) -> Result<Vec<u8>, String> {
    let mut rng = rand::thread_rng();
    let mut salt = [0u8; SALT_LEN];
    rng.fill_bytes(&mut salt);
    let mut nonce_bytes = [0u8; NONCE_LEN];
    rng.fill_bytes(&mut nonce_bytes);

    let key = derive_key(passphrase, &salt)?;
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plain)
        .map_err(|e| format!("加密失败: {e}"))?;

    let mut out = Vec::with_capacity(MAGIC.len() + SALT_LEN + NONCE_LEN + ciphertext.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// 用口令解密加密块。
pub fn decrypt(blob: &[u8], passphrase: &str) -> Result<Vec<u8>, String> {
    if !is_encrypted_blob(blob) {
        return Err("不是有效的加密迁移包".into());
    }
    let min = MAGIC.len() + SALT_LEN + NONCE_LEN;
    if blob.len() < min {
        return Err("迁移包已损坏".into());
    }
    let salt = &blob[MAGIC.len()..MAGIC.len() + SALT_LEN];
    let nonce_bytes = &blob[MAGIC.len() + SALT_LEN..min];
    let ciphertext = &blob[min..];

    let key = derive_key(passphrase, salt)?;
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));
    let nonce = Nonce::from_slice(nonce_bytes);
    cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| "口令错误或数据损坏".to_string())
}

/// 计算字节的 SHA256 十六进制串。
pub fn hex_sha256(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let digest = hasher.finalize();
    let mut s = String::with_capacity(64);
    for b in digest {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

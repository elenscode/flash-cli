use std::{env, fs, path::PathBuf};

use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, KeyInit},
};
use anyhow::{Context, Result, anyhow, bail};
use argon2::Argon2;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use rand::{RngCore, rngs::OsRng};
use serde::{Deserialize, Serialize};

const CREDENTIAL_PASSWORD_ENV: &str = "FLASH_CREDENTIAL_PASSWORD";

#[derive(Serialize, Deserialize)]
struct CredentialEnvelope {
    version: u8,
    kdf: String,
    cipher: String,
    salt: String,
    nonce: String,
    ciphertext: String,
}

#[derive(Serialize, Deserialize)]
pub struct StoredCredential {
    pub provider: String,
    pub auth_type: String,
    pub api_key: String,
}

pub fn save_credential(credential: &StoredCredential) -> Result<PathBuf> {
    let password = read_credential_password(true)?;
    let encrypted = encrypt_credential(credential, &password)?;
    let path = credential_path()?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| {
            format!("failed to create credential directory {}", parent.display())
        })?;
    }

    let payload = serde_json::to_vec_pretty(&encrypted)?;
    fs::write(&path, payload)
        .with_context(|| format!("failed to write credential file {}", path.display()))?;

    Ok(path)
}

pub fn load_credential() -> Result<StoredCredential> {
    let path = credential_path()?;
    let payload = fs::read_to_string(&path)
        .with_context(|| format!("credential file not found at {}", path.display()))?;
    let envelope: CredentialEnvelope = serde_json::from_str(&payload)
        .with_context(|| format!("credential file is invalid JSON: {}", path.display()))?;
    let password = read_credential_password(false)?;

    decrypt_credential(&envelope, &password)
}

pub fn credential_path() -> Result<PathBuf> {
    if cfg!(windows) {
        let appdata = env::var_os("APPDATA")
            .ok_or_else(|| anyhow!("%APPDATA% is not set; cannot locate credential path"))?;
        Ok(PathBuf::from(appdata).join("flash").join("credential"))
    } else {
        let home = env::var_os("HOME")
            .ok_or_else(|| anyhow!("$HOME is not set; cannot locate credential path"))?;
        Ok(PathBuf::from(home)
            .join(".config")
            .join("flash")
            .join("credential"))
    }
}

fn encrypt_credential(credential: &StoredCredential, password: &str) -> Result<CredentialEnvelope> {
    let mut salt = [0u8; 16];
    let mut nonce = [0u8; 12];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce);

    let key = derive_key(password, &salt)?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|_| anyhow!("failed to initialize credential cipher"))?;
    let plaintext = serde_json::to_vec(credential)?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), plaintext.as_ref())
        .map_err(|_| anyhow!("failed to encrypt credential"))?;

    Ok(CredentialEnvelope {
        version: 1,
        kdf: "argon2id".to_string(),
        cipher: "aes-256-gcm".to_string(),
        salt: BASE64.encode(salt),
        nonce: BASE64.encode(nonce),
        ciphertext: BASE64.encode(ciphertext),
    })
}

fn decrypt_credential(envelope: &CredentialEnvelope, password: &str) -> Result<StoredCredential> {
    if envelope.version != 1 {
        bail!("unsupported credential version {}", envelope.version);
    }

    if envelope.kdf != "argon2id" || envelope.cipher != "aes-256-gcm" {
        bail!("unsupported credential encryption format");
    }

    let salt = BASE64
        .decode(&envelope.salt)
        .context("credential salt is invalid base64")?;
    let nonce = BASE64
        .decode(&envelope.nonce)
        .context("credential nonce is invalid base64")?;
    let ciphertext = BASE64
        .decode(&envelope.ciphertext)
        .context("credential ciphertext is invalid base64")?;

    if nonce.len() != 12 {
        bail!("credential nonce must be 12 bytes");
    }

    let key = derive_key(password, &salt)?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|_| anyhow!("failed to initialize credential cipher"))?;
    let plaintext = cipher
        .decrypt(Nonce::from_slice(&nonce), ciphertext.as_ref())
        .map_err(|_| anyhow!("failed to decrypt credential; check the credential password"))?;

    serde_json::from_slice(&plaintext).context("decrypted credential payload is invalid")
}

fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; 32]> {
    if password.is_empty() {
        bail!("credential password cannot be empty");
    }

    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|err| anyhow!("failed to derive credential key: {err}"))?;
    Ok(key)
}

fn read_credential_password(confirm: bool) -> Result<String> {
    if let Ok(password) = env::var(CREDENTIAL_PASSWORD_ENV) {
        if !password.is_empty() {
            return Ok(password);
        }
    }

    let password = rpassword::prompt_password("Credential password: ")
        .context("failed to read credential password")?;

    if password.is_empty() {
        bail!("credential password cannot be empty");
    }

    if confirm {
        let confirmation = rpassword::prompt_password("Confirm credential password: ")
            .context("failed to read credential password confirmation")?;
        if password != confirmation {
            bail!("credential password confirmation did not match");
        }
    }

    Ok(password)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::RAGAAS_PROVIDER;

    #[test]
    fn encrypts_and_decrypts_credential() {
        let credential = StoredCredential {
            provider: RAGAAS_PROVIDER.to_string(),
            auth_type: "api_key".to_string(),
            api_key: "secret-api-key".to_string(),
        };

        let envelope = encrypt_credential(&credential, "password").unwrap();
        let decrypted = decrypt_credential(&envelope, "password").unwrap();

        assert_eq!(decrypted.provider, RAGAAS_PROVIDER);
        assert_eq!(decrypted.auth_type, "api_key");
        assert_eq!(decrypted.api_key, "secret-api-key");
        assert!(decrypt_credential(&envelope, "wrong-password").is_err());
    }
}

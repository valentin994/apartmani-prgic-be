use aes_gcm::{
    Aes256Gcm, Key, Nonce,
    aead::{Aead, Generate, KeyInit},
};

use crate::error::ApiError;

pub fn encrypt_token(key: &[u8; 32], plaintext: &str) -> Vec<u8> {
    let key = Key::<Aes256Gcm>::try_from(key.as_slice()).expect("key is always 32 bytes");
    let cipher = Aes256Gcm::new(&key);
    let nonce = Nonce::generate();
    let ciphertext = cipher
        .encrypt(&nonce, plaintext.as_bytes())
        .expect("encryption failure in aes-gcm should not be reachable");

    let mut out = Vec::with_capacity(nonce.len() + ciphertext.len());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ciphertext);
    out
}

pub fn decrypt_token(key: &[u8; 32], data: &[u8]) -> Result<String, ApiError> {
    if data.len() < 12 {
        return Err(ApiError::Crypto(
            "ciphertext too short to contain nonce".into(),
        ));
    }
    let (nonce_bytes, ciphertext) = data.split_at(12);
    let key = Key::<Aes256Gcm>::try_from(key.as_slice()).expect("key is always 32 bytes");
    let cipher = Aes256Gcm::new(&key);
    let nonce = Nonce::try_from(nonce_bytes).expect("nonce is always 12 bytes");

    let plaintext = cipher.decrypt(&nonce, ciphertext).map_err(|_| {
        ApiError::Crypto("failed to decrypt token (wrong key or corrupted data)".into())
    })?;

    String::from_utf8(plaintext)
        .map_err(|_| ApiError::Crypto("decrypted token was not valid UTF-8".into()))
}

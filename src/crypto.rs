use aes_gcm::aead::Aead;
use aes_gcm::{Aes256Gcm, KeyInit};
use color_eyre::eyre::Result;

pub fn generate_master_key() -> [u8; 32] {
    rand::random::<[u8; 32]>()
}

pub fn encrypt(plaintext: &[u8], key: &[u8; 32]) -> Result<(Vec<u8>, [u8; 12])> {
    let cipher = Aes256Gcm::new_from_slice(key)?;
    let nonce_bytes = rand::random::<[u8; 12]>();

    let encrypted_text = cipher
        .encrypt((&nonce_bytes).into(), plaintext)
        .map_err(|e| color_eyre::eyre::eyre!("Encrypt error: {e}"))?;

    Ok((encrypted_text, nonce_bytes))
}

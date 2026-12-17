//! Public key ring (app side) and key generation (vendor side).

use crate::LicenceError;
use base64::{Engine, engine::general_purpose::STANDARD};
use ed25519_dalek::{SigningKey, VerifyingKey};
use std::collections::HashMap;

/// Public keys by key id. Several ids allow key rotation.
#[derive(Debug, Clone, Default)]
pub struct KeyRing {
    keys: HashMap<String, VerifyingKey>,
}

impl KeyRing {
    /// Parse `id:base64pubkey` entries separated by commas or newlines.
    pub fn parse(spec: &str) -> Result<KeyRing, LicenceError> {
        let mut ring = KeyRing::default();
        for entry in spec
            .split([',', '\n'])
            .map(str::trim)
            .filter(|e| !e.is_empty())
        {
            let (id, b64) = entry.split_once(':').ok_or(LicenceError::BadKey)?;
            let bytes = STANDARD
                .decode(b64.trim())
                .map_err(|_| LicenceError::BadKey)?;
            let arr: [u8; 32] = bytes.try_into().map_err(|_| LicenceError::BadKey)?;
            let key = VerifyingKey::from_bytes(&arr).map_err(|_| LicenceError::BadKey)?;
            ring.keys.insert(id.trim().to_string(), key);
        }
        Ok(ring)
    }

    /// Look up a public key.
    pub fn get(&self, key_id: &str) -> Option<&VerifyingKey> {
        self.keys.get(key_id)
    }

    /// Number of keys.
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    /// True when no keys are configured.
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
}

/// Generate a new key pair as base64 `(private, public)`. Vendor side only.
pub fn generate_keypair() -> (String, String) {
    let signing = SigningKey::generate(&mut rand::rngs::OsRng);
    let public = signing.verifying_key();
    (
        STANDARD.encode(signing.to_bytes()),
        STANDARD.encode(public.to_bytes()),
    )
}

/// Parse a base64 private key. Vendor side only.
pub fn parse_signing_key(b64: &str) -> Result<SigningKey, LicenceError> {
    let bytes = STANDARD
        .decode(b64.trim())
        .map_err(|_| LicenceError::BadKey)?;
    let arr: [u8; 32] = bytes.try_into().map_err(|_| LicenceError::BadKey)?;
    Ok(SigningKey::from_bytes(&arr))
}

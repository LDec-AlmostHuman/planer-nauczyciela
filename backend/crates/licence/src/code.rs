//! Activation code format: `JS1.<base64url payload json>.<base64url signature>`.

use crate::payload::PAYLOAD_VERSION;
use crate::{KeyRing, LicenceError, LicencePayload};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier};

const PREFIX: &str = "JS1";

/// Sign a payload and return the activation code. Vendor side only.
pub fn sign_payload(payload: &LicencePayload, key: &SigningKey) -> String {
    // Serialising a plain struct of strings, dates and numbers cannot fail.
    let json = serde_json::to_vec(payload).unwrap_or_default();
    let sig = key.sign(&json);
    format!(
        "{PREFIX}.{}.{}",
        URL_SAFE_NO_PAD.encode(&json),
        URL_SAFE_NO_PAD.encode(sig.to_bytes())
    )
}

/// Decode a code and verify its signature against the key ring.
pub fn decode_and_verify(code: &str, ring: &KeyRing) -> Result<LicencePayload, LicenceError> {
    let compact: String = code.split_whitespace().collect();
    let mut parts = compact.split('.');
    let (Some(PREFIX), Some(p), Some(s), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(LicenceError::Malformed);
    };
    let json = URL_SAFE_NO_PAD
        .decode(p)
        .map_err(|_| LicenceError::Malformed)?;
    let sig_bytes = URL_SAFE_NO_PAD
        .decode(s)
        .map_err(|_| LicenceError::Malformed)?;
    let sig = Signature::from_slice(&sig_bytes).map_err(|_| LicenceError::Malformed)?;
    let payload: LicencePayload =
        serde_json::from_slice(&json).map_err(|_| LicenceError::BadPayload)?;
    if payload.v != PAYLOAD_VERSION || payload.valid_to < payload.valid_from {
        return Err(LicenceError::BadPayload);
    }
    let key = ring
        .get(&payload.key_id)
        .ok_or_else(|| LicenceError::UnknownKey(payload.key_id.clone()))?;
    key.verify(&json, &sig)
        .map_err(|_| LicenceError::BadSignature)?;
    Ok(payload)
}

#[cfg(test)]
#[path = "code_tests.rs"]
mod tests;

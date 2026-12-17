//! Licence errors.

use thiserror::Error;

/// Errors when decoding or verifying an activation code.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum LicenceError {
    /// Code does not have the `JS1.<payload>.<signature>` shape.
    #[error("malformed activation code")]
    Malformed,
    /// Signed by a key id we do not know.
    #[error("unknown signing key: {0}")]
    UnknownKey(String),
    /// Signature does not match the payload.
    #[error("invalid signature")]
    BadSignature,
    /// Payload JSON is invalid or has an unsupported version.
    #[error("invalid licence payload")]
    BadPayload,
    /// Public or private key material is invalid.
    #[error("invalid key material")]
    BadKey,
}

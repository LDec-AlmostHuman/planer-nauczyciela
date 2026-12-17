//! Licence core - pure logic, no IO.
//!
//! A licence is a JSON payload signed with Ed25519 by the vendor. The app only holds public
//! keys and verifies codes offline. Licences stack: access is granted while any installed
//! licence covers today, and warnings count down to the end of the continuous covered period.

pub mod clock;
pub mod code;
pub mod error;
pub mod keys;
pub mod payload;
pub mod status;

pub use clock::{ClockCheck, check_clock};
pub use code::{decode_and_verify, sign_payload};
pub use error::LicenceError;
pub use keys::{KeyRing, generate_keypair};
pub use payload::{LicenceHolder, LicenceKind, LicencePayload};
pub use status::{AccessState, LicenceStatus, compute_status, holder_of};

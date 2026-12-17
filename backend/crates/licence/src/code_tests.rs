use super::*;
use crate::LicenceKind;
use crate::keys::{generate_keypair, parse_signing_key};
use chrono::{NaiveDate, Utc};
use uuid::Uuid;

fn payload(key_id: &str) -> LicencePayload {
    LicencePayload {
        v: 1,
        licence_id: Uuid::new_v4(),
        key_id: key_id.into(),
        school_id: Uuid::new_v4(),
        school_name: "Technikum nr 1".into(),
        kind: LicenceKind::SchoolYear,
        valid_from: NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(),
        valid_to: NaiveDate::from_ymd_opt(2027, 6, 25).unwrap(),
        max_teachers: 0,
        holder: crate::LicenceHolder::School,
        issued_at: Utc::now(),
    }
}

fn setup() -> (SigningKey, KeyRing) {
    let (private, public) = generate_keypair();
    let ring = KeyRing::parse(&format!("k1:{public}")).unwrap();
    (parse_signing_key(&private).unwrap(), ring)
}

#[test]
fn test_signed_code_verifies_and_roundtrips() {
    let (key, ring) = setup();
    let p = payload("k1");
    let code = sign_payload(&p, &key);
    assert_eq!(decode_and_verify(&code, &ring).unwrap(), p);
}

#[test]
fn test_code_with_whitespace_and_newlines_verifies() {
    let (key, ring) = setup();
    let code = sign_payload(&payload("k1"), &key);
    let (a, b) = code.split_at(20);
    assert!(decode_and_verify(&format!(" {a}\n {b} "), &ring).is_ok());
}

#[test]
fn test_tampered_payload_is_rejected() {
    let (key, ring) = setup();
    let code = sign_payload(&payload("k1"), &key);
    let mut p = payload("k1");
    p.valid_to = NaiveDate::from_ymd_opt(2030, 1, 1).unwrap();
    let forged_json = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&p).unwrap());
    let sig = code.rsplit('.').next().unwrap();
    let forged = format!("JS1.{forged_json}.{sig}");
    assert_eq!(
        decode_and_verify(&forged, &ring),
        Err(LicenceError::BadSignature)
    );
}

#[test]
fn test_unknown_key_id_is_rejected() {
    let (key, ring) = setup();
    let code = sign_payload(&payload("k9"), &key);
    assert_eq!(
        decode_and_verify(&code, &ring),
        Err(LicenceError::UnknownKey("k9".into()))
    );
}

#[test]
fn test_code_signed_by_other_key_is_rejected() {
    let (_, ring) = setup();
    let (other, _) = setup();
    let code = sign_payload(&payload("k1"), &other);
    assert_eq!(
        decode_and_verify(&code, &ring),
        Err(LicenceError::BadSignature)
    );
}

#[test]
fn test_malformed_code_is_rejected() {
    let (_, ring) = setup();
    assert_eq!(
        decode_and_verify("hello", &ring),
        Err(LicenceError::Malformed)
    );
    assert_eq!(
        decode_and_verify("JS1.a.b.c", &ring),
        Err(LicenceError::Malformed)
    );
}

/// Phase 24 E: a code issued before the holder existed (no `holder` in its JSON) still verifies,
/// as a school licence; a teacher licence round-trips.
#[test]
fn test_codes_without_a_holder_are_school_licences() {
    let (key, ring) = setup();
    let mut json = serde_json::to_value(payload("k1")).unwrap();
    json.as_object_mut().unwrap().remove("holder");
    let bytes = serde_json::to_vec(&json).unwrap();
    let sig = key.sign(&bytes);
    let old = format!(
        "{PREFIX}.{}.{}",
        URL_SAFE_NO_PAD.encode(&bytes),
        URL_SAFE_NO_PAD.encode(sig.to_bytes())
    );
    let p = decode_and_verify(&old, &ring).unwrap();
    assert_eq!(p.holder, crate::LicenceHolder::School);
    let mut t = payload("k1");
    t.holder = crate::LicenceHolder::Teacher;
    t.max_teachers = crate::LicenceHolder::Teacher.default_max_teachers();
    let back = decode_and_verify(&sign_payload(&t, &key), &ring).unwrap();
    assert_eq!(
        (back.holder, back.max_teachers),
        (crate::LicenceHolder::Teacher, 2)
    );
}

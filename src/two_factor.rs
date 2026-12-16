//! Time-based one-time passwords (RFC 6238): 6 digit codes from a base32 secret in 30 second
//! steps, checked with one step of clock skew on either side.

use std::time::{SystemTime, UNIX_EPOCH};

use hmac::{Hmac, KeyInit, Mac};
use rand::Rng;
use sha1::Sha1;

const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
const STEP_SECONDS: u64 = 30;

fn base32_encode(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut buffer: u32 = 0;
    let mut bits = 0;
    for &byte in bytes {
        buffer = (buffer << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((buffer >> bits) & 31) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(ALPHABET[((buffer << (5 - bits)) & 31) as usize] as char);
    }

    out
}

fn base32_decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits = 0;
    for character in text.chars().filter(|character| *character != '=') {
        let value = ALPHABET
            .iter()
            .position(|byte| *byte == character.to_ascii_uppercase() as u8)? as u32;
        buffer = (buffer << 5) | value;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xff) as u8);
        }
    }

    Some(out)
}

/// A fresh 160-bit secret as base32 (32 characters), suitable for authenticator apps.
pub fn generate_secret() -> String {
    let mut bytes = [0u8; 20];
    rand::rng().fill_bytes(&mut bytes);

    base32_encode(&bytes)
}

fn step_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() / STEP_SECONDS)
        .unwrap_or(0)
}

/// The 6 digit code for `step` derived from `secret`.
pub fn code_for_step(secret: &str, step: u64) -> Option<String> {
    let key = base32_decode(secret)?;
    let mut mac = Hmac::<Sha1>::new_from_slice(&key).ok()?;
    mac.update(&step.to_be_bytes());
    let digest = mac.finalize().into_bytes();
    let offset = usize::from(digest[19] & 0x0f);
    let value = u32::from_be_bytes([
        digest[offset] & 0x7f,
        digest[offset + 1],
        digest[offset + 2],
        digest[offset + 3],
    ]) % 1_000_000;

    Some(format!("{value:06}"))
}

/// The code valid right now.
pub fn current_code(secret: &str) -> Option<String> {
    code_for_step(secret, step_now())
}

/// Checks a submitted 6 digit code against the current step and one step either side.
pub fn verify(secret: &str, code: &str) -> bool {
    let code = code.trim();
    if code.len() != 6 || !code.chars().all(|character| character.is_ascii_digit()) {
        return false;
    }
    let step = step_now();
    (-1i64..=1).any(|delta| {
        let candidate = i64::try_from(step).unwrap_or(i64::MAX).saturating_add(delta);
        u64::try_from(candidate)
            .ok()
            .and_then(|step| code_for_step(secret, step))
            .is_some_and(|expected| expected == code)
    })
}

/// The `otpauth://` URI authenticator apps read from a QR code.
pub fn otpauth_url(secret: &str, account: &str) -> String {
    format!("otpauth://totp/GitFerrum:{account}?secret={secret}&issuer=GitFerrum&algorithm=SHA1&digits=6&period=30")
}

/// Eight fresh recovery codes (16 hex characters each), to be shown once and stored hashed.
pub fn generate_recovery_codes() -> Vec<String> {
    (0..8)
        .map(|_| {
            let mut bytes = [0u8; 8];
            rand::rng().fill_bytes(&mut bytes);
            hex::encode(bytes)
        })
        .collect()
}

/// The sha256 hex of a recovery code, the only form kept in the database.
pub fn hash_recovery_code(code: &str) -> String {
    use sha2::{Digest, Sha256};

    Sha256::digest(code.trim().to_ascii_lowercase().as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

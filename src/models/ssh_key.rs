use base64::Engine;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::User;

/// A registered SSH public key. SSH transport is not wired up yet; keys are validated and
/// fingerprinted at registration so the transport slice can authenticate against them.
#[model]
pub struct SshKey {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    pub fingerprint: String,
    pub public_key: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

/// The key types accepted for registration, mapped to the shape their key material must have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyKind {
    Ed25519,
    Rsa,
    Ecdsa,
    SkEd25519,
    SkEcdsa,
}

pub struct PublicKey {
    pub key_type: String,
    pub blob: Vec<u8>,
    pub fingerprint: String,
}

impl SshKey {
    /// Parses and validates `openssh` public key text, returning the key and its SHA256
    /// fingerprint, or a human-readable reason the key can't be registered.
    pub fn parse_public_key(input: &str) -> Result<PublicKey, String> {
        let input = input.trim();
        if input.is_empty() || input.contains('\n') || input.contains('\r') {
            return Err("The SSH key must be a single line.".to_owned());
        }
        if input.starts_with("-----BEGIN") {
            return Err("That is a private key. Paste the public key instead.".to_owned());
        }

        let mut fields = input.split_whitespace();
        let key_type = fields.next().ok_or("The SSH key is empty.")?.to_owned();
        let encoded = fields.next().ok_or("The SSH key is missing its key material.")?;

        let kind = Self::kind_of(&key_type).ok_or_else(|| format!("Unsupported SSH key type `{key_type}`."))?;
        if encoded.len() > 8192 {
            return Err("The SSH key is too large.".to_owned());
        }

        let blob = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .map_err(|_| "The SSH key is not valid base64.".to_owned())?;

        Self::validate_blob(kind, &key_type, &blob)?;
        let fingerprint = format!(
            "SHA256:{}",
            base64::engine::general_purpose::STANDARD_NO_PAD.encode(Sha256::digest(&blob))
        );

        Ok(PublicKey {
            key_type,
            blob,
            fingerprint,
        })
    }

    fn kind_of(key_type: &str) -> Option<KeyKind> {
        match key_type {
            "ssh-ed25519" => Some(KeyKind::Ed25519),
            "ssh-rsa" => Some(KeyKind::Rsa),
            "ecdsa-sha2-nistp256" | "ecdsa-sha2-nistp384" | "ecdsa-sha2-nistp521" => Some(KeyKind::Ecdsa),
            "sk-ssh-ed25519@openssh.com" => Some(KeyKind::SkEd25519),
            "sk-ecdsa-sha2-nistp256@openssh.com" => Some(KeyKind::SkEcdsa),
            _ => None,
        }
    }

    fn validate_blob(kind: KeyKind, key_type: &str, blob: &[u8]) -> Result<(), String> {
        let invalid = || "The SSH key is malformed.".to_owned();
        let mut offset = 0;

        let declared = read_string(blob, &mut offset).map_err(|_| invalid())?;
        if declared != key_type.as_bytes() {
            return Err("The SSH key type does not match its key material.".to_owned());
        }

        match kind {
            KeyKind::Ed25519 => {
                let public = read_string(blob, &mut offset).map_err(|_| invalid())?;
                if public.len() != 32 || offset != blob.len() {
                    return Err(invalid());
                }
            }
            KeyKind::Rsa => {
                let exponent = read_string(blob, &mut offset).map_err(|_| invalid())?;
                let modulus = read_string(blob, &mut offset).map_err(|_| invalid())?;
                if exponent.is_empty() || modulus.len() < 256 || offset != blob.len() {
                    return Err("RSA keys must be at least 2048 bits and well-formed.".to_owned());
                }
            }
            KeyKind::Ecdsa | KeyKind::SkEcdsa => {
                let curve = read_string(blob, &mut offset).map_err(|_| invalid())?;
                let point = read_string(blob, &mut offset).map_err(|_| invalid())?;
                if point.is_empty() {
                    return Err(invalid());
                }
                if let Some(expected) = key_type
                    .strip_prefix("ecdsa-")
                    .or_else(|| key_type.strip_prefix("sk-ecdsa-"))
                    .and_then(|rest| rest.strip_suffix("@openssh.com").or(Some(rest)))
                    && curve != expected.as_bytes()
                {
                    return Err("The SSH key curve does not match its type.".to_owned());
                }
            }
            KeyKind::SkEd25519 => {
                let public = read_string(blob, &mut offset).map_err(|_| invalid())?;
                let _application = read_string(blob, &mut offset).map_err(|_| invalid())?;
                if public.len() != 32 || offset != blob.len() {
                    return Err(invalid());
                }
            }
        }

        Ok(())
    }
}

fn read_string(blob: &[u8], offset: &mut usize) -> Result<Vec<u8>, ()> {
    let length_bytes: [u8; 4] = blob.get(*offset..*offset + 4).ok_or(())?.try_into().map_err(|_| ())?;
    let length = u32::from_be_bytes(length_bytes) as usize;
    let start = *offset + 4;
    let end = start.checked_add(length).ok_or(())?;
    let value = blob.get(start..end).ok_or(())?.to_vec();
    *offset = end;

    Ok(value)
}

#[factory(SshKey)]
pub struct SshKeyFactory;

impl SshKeyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<SshKey> {
        let blob = {
            let mut blob = Vec::new();
            let key_type = b"ssh-ed25519";
            blob.extend_from_slice(&(key_type.len() as u32).to_be_bytes());
            blob.extend_from_slice(key_type);
            blob.extend_from_slice(&32u32.to_be_bytes());
            blob.extend_from_slice(&[7u8; 32]);
            blob
        };
        let encoded = base64::engine::general_purpose::STANDARD.encode(&blob);
        let fingerprint = format!(
            "SHA256:{}",
            base64::engine::general_purpose::STANDARD_NO_PAD.encode(Sha256::digest(&blob))
        );

        create!(SshKey {
            user: User::factory(),
            title: fake.sentence(),
            fingerprint,
            public_key: format!("ssh-ed25519 {encoded}"),
            last_used_at: None,
        })
    }
}

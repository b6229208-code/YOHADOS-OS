//! YOHADOS Package Manager (YPM) — Cryptographic Signing & Verification
//! Uses RFC 8032 Ed25519 (`ed25519-dalek`) and SHA-256 (`sha2`) to protect
//! repository metadata and `.ypm` package containers against tampering,
//! unauthorized keys, expired metadata, and replay/downgrade attacks.

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PublicKeyRecord {
    pub key_id: String,
    pub public_key_hex: String,
    pub role: String,
    pub created_at_epoch: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DetachedSignature {
    pub algorithm: String,
    pub key_id: String,
    pub payload_sha256: String,
    pub signature_hex: String,
    pub signed_at_epoch: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CryptoError {
    Io(String),
    InvalidHex(String),
    InvalidKey(String),
    UntrustedKeyId(String),
    DigestMismatch { expected: String, actual: String },
    SignatureVerificationFailed(String),
    ExpiredMetadata { expires_at: u64, now: u64 },
    ReplayOrRollbackSerial { previous: u64, incoming: u64 },
}

impl std::fmt::Display for CryptoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::InvalidHex(e) => write!(f, "Invalid hex encoding: {e}"),
            Self::InvalidKey(e) => write!(f, "Invalid Ed25519 key: {e}"),
            Self::UntrustedKeyId(id) => write!(f, "Untrusted signing key ID: {id}"),
            Self::DigestMismatch { expected, actual } => {
                write!(f, "SHA-256 digest mismatch (expected {expected}, got {actual})")
            }
            Self::SignatureVerificationFailed(e) => write!(f, "Ed25519 signature invalid: {e}"),
            Self::ExpiredMetadata { expires_at, now } => {
                write!(f, "Repository metadata expired at {expires_at} (current epoch {now})")
            }
            Self::ReplayOrRollbackSerial { previous, incoming } => {
                write!(
                    f,
                    "Repository serial rollback rejected (cached serial {previous}, incoming {incoming})"
                )
            }
        }
    }
}

impl std::error::Error for CryptoError {}

pub fn sha256_bytes(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

pub fn sha256_file(path: &Path) -> Result<String, CryptoError> {
    let bytes = fs::read(path).map_err(|e| CryptoError::Io(format!("{}: {e}", path.display())))?;
    Ok(sha256_bytes(&bytes))
}

pub fn compute_key_id(pub_bytes: &[u8; 32]) -> String {
    let full = sha256_bytes(pub_bytes);
    format!("ypm-ed25519-{}", &full[..16])
}

/// Generate a fresh Ed25519 keypair, returning `(secret_key_hex, PublicKeyRecord)`.
pub fn generate_keypair(role: &str, now_epoch: u64) -> (String, PublicKeyRecord) {
    let mut csprng = OsRng;
    let signing_key = SigningKey::generate(&mut csprng);
    let verifying_key = signing_key.verifying_key();
    let pub_bytes = verifying_key.to_bytes();
    let key_id = compute_key_id(&pub_bytes);
    let record = PublicKeyRecord {
        key_id,
        public_key_hex: hex::encode(pub_bytes),
        role: role.to_string(),
        created_at_epoch: now_epoch,
    };
    (hex::encode(signing_key.to_bytes()), record)
}

pub fn sign_bytes(
    secret_key_hex: &str,
    payload: &[u8],
    signed_at_epoch: u64,
) -> Result<DetachedSignature, CryptoError> {
    let raw = hex::decode(secret_key_hex.trim())
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?;
    let key_bytes: [u8; 32] = raw
        .try_into()
        .map_err(|_| CryptoError::InvalidKey("Ed25519 secret key must be 32 bytes".into()))?;
    let signing_key = SigningKey::from_bytes(&key_bytes);
    let pub_bytes = signing_key.verifying_key().to_bytes();
    let key_id = compute_key_id(&pub_bytes);
    let payload_sha256 = sha256_bytes(payload);
    let sig = signing_key.sign(payload);
    Ok(DetachedSignature {
        algorithm: "ed25519-sha256".to_string(),
        key_id,
        payload_sha256,
        signature_hex: hex::encode(sig.to_bytes()),
        signed_at_epoch,
    })
}

#[derive(Debug, Clone, Default)]
pub struct TrustedKeyring {
    keys: BTreeMap<String, PublicKeyRecord>,
}

impl TrustedKeyring {
    pub fn new() -> Self {
        Self {
            keys: BTreeMap::new(),
        }
    }

    pub fn add_key(&mut self, record: PublicKeyRecord) -> Result<(), CryptoError> {
        let raw = hex::decode(record.public_key_hex.trim())
            .map_err(|e| CryptoError::InvalidHex(e.to_string()))?;
        let pub_bytes: [u8; 32] = raw
            .try_into()
            .map_err(|_| CryptoError::InvalidKey("Ed25519 public key must be 32 bytes".into()))?;
        let _ = VerifyingKey::from_bytes(&pub_bytes)
            .map_err(|e| CryptoError::InvalidKey(e.to_string()))?;
        let expected_id = compute_key_id(&pub_bytes);
        if expected_id != record.key_id {
            return Err(CryptoError::InvalidKey(format!(
                "Key ID {} does not match public key fingerprint {}",
                record.key_id, expected_id
            )));
        }
        self.keys.insert(record.key_id.clone(), record);
        Ok(())
    }

    pub fn load_dir(dir: &Path) -> Result<Self, CryptoError> {
        let mut ring = Self::new();
        if !dir.exists() {
            return Ok(ring);
        }
        let mut entries: Vec<_> = fs::read_dir(dir)
            .map_err(|e| CryptoError::Io(e.to_string()))?
            .filter_map(Result::ok)
            .collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("pub") {
                let text = fs::read_to_string(&path)
                    .map_err(|e| CryptoError::Io(format!("{}: {e}", path.display())))?;
                let rec: PublicKeyRecord = serde_json::from_str(&text)
                    .map_err(|e| CryptoError::InvalidKey(format!("{}: {e}", path.display())))?;
                ring.add_key(rec)?;
            }
        }
        Ok(ring)
    }

    pub fn contains(&self, key_id: &str) -> bool {
        self.keys.contains_key(key_id)
    }

    pub fn verify_bytes(
        &self,
        payload: &[u8],
        sig: &DetachedSignature,
        pinned_key_id: Option<&str>,
    ) -> Result<(), CryptoError> {
        if sig.algorithm != "ed25519-sha256" {
            return Err(CryptoError::SignatureVerificationFailed(format!(
                "Unsupported signature algorithm: {}",
                sig.algorithm
            )));
        }
        if let Some(pinned) = pinned_key_id {
            if sig.key_id != pinned {
                return Err(CryptoError::UntrustedKeyId(format!(
                    "key {} does not match repository pinned key {}",
                    sig.key_id, pinned
                )));
            }
        }
        let rec = self
            .keys
            .get(&sig.key_id)
            .ok_or_else(|| CryptoError::UntrustedKeyId(sig.key_id.clone()))?;

        let actual_digest = sha256_bytes(payload);
        if actual_digest != sig.payload_sha256 {
            return Err(CryptoError::DigestMismatch {
                expected: sig.payload_sha256.clone(),
                actual: actual_digest,
            });
        }

        let pub_raw = hex::decode(rec.public_key_hex.trim())
            .map_err(|e| CryptoError::InvalidHex(e.to_string()))?;
        let pub_bytes: [u8; 32] = pub_raw
            .try_into()
            .map_err(|_| CryptoError::InvalidKey("Public key length != 32".into()))?;
        let verifying_key = VerifyingKey::from_bytes(&pub_bytes)
            .map_err(|e| CryptoError::InvalidKey(e.to_string()))?;

        let sig_raw = hex::decode(sig.signature_hex.trim())
            .map_err(|e| CryptoError::InvalidHex(e.to_string()))?;
        let sig_bytes: [u8; 64] = sig_raw
            .try_into()
            .map_err(|_| CryptoError::SignatureVerificationFailed("Signature length != 64".into()))?;
        let signature = Signature::from_bytes(&sig_bytes);

        verifying_key
            .verify(payload, &signature)
            .map_err(|e| CryptoError::SignatureVerificationFailed(e.to_string()))
    }
}

pub fn check_freshness_and_serial(
    expires_at_epoch: u64,
    now_epoch: u64,
    previous_serial: Option<u64>,
    incoming_serial: u64,
) -> Result<(), CryptoError> {
    if now_epoch > expires_at_epoch {
        return Err(CryptoError::ExpiredMetadata {
            expires_at: expires_at_epoch,
            now: now_epoch,
        });
    }
    if let Some(prev) = previous_serial {
        if incoming_serial < prev {
            return Err(CryptoError::ReplayOrRollbackSerial {
                previous: prev,
                incoming: incoming_serial,
            });
        }
    }
    Ok(())
}

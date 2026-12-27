//! The game's binary files (`saves/<mode>-<N>.dat`, `saves/profile.dat`).
//!
//! A file is:
//!
//! | bytes | what |
//! |---|---|
//! | 4 | its kind's tag (`YGSV` a save, `YGPF` the profile) |
//! | 2 | [`FORMAT_VERSION`], little-endian |
//! | n | the body: the value as CBOR |
//! | 32 | HMAC-SHA256 of everything before it |
//!
//! The HMAC key is `DUEL_SAVE_KEY` when the game was built (a fixed
//! development key without it; see `core/build.rs`). Anyone with the binary
//! can read the key back out, so this doesn't make saves tamper-proof: it
//! stops casual editing, and a file damaged on disk is seen as broken.
//!
//! There are no migrations: a file of another version is refused.

use std::path::Path;

use hmac::{Hmac, KeyInit, Mac};
use serde::Serialize;
use serde::de::DeserializeOwned;
use sha2::Sha256;

use crate::DuelError;

/// The file format's version. Bump it when the layout or the body's types
/// change in a way old files can't be read as.
pub const FORMAT_VERSION: u16 = 1;

/// A kind of file, by the tag it starts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Save,
    Profile,
}

impl Kind {
    fn tag(self) -> &'static [u8; 4] {
        match self {
            Kind::Save => b"YGSV",
            Kind::Profile => b"YGPF",
        }
    }
}

const HEADER: usize = 6;
const MAC_LEN: usize = 32;

/// Used when `DUEL_SAVE_KEY` was not set at build time.
const DEV_KEY: &str = "duel-dev-save-key-not-for-release";

fn key() -> &'static [u8] {
    option_env!("DUEL_SAVE_KEY").filter(|k| !k.trim().is_empty()).unwrap_or(DEV_KEY).as_bytes()
}

fn mac() -> Hmac<Sha256> {
    <Hmac<Sha256> as KeyInit>::new_from_slice(key()).expect("HMAC takes a key of any length")
}

/// `value` as a file of `kind`.
pub fn encode<T: Serialize>(kind: Kind, value: &T) -> Result<Vec<u8>, DuelError> {
    let mut out = Vec::with_capacity(4096);
    out.extend_from_slice(kind.tag());
    out.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    ciborium::into_writer(value, &mut out).map_err(|e| DuelError::SaveFile(e.to_string()))?;
    let mut m = mac();
    m.update(&out);
    out.extend_from_slice(&m.finalize().into_bytes());
    Ok(out)
}

/// The value in a file of `kind`: refused if it is another kind or version,
/// or its HMAC does not match.
pub fn decode<T: DeserializeOwned>(kind: Kind, bytes: &[u8]) -> Result<T, DuelError> {
    let bad = |why: &str| DuelError::SaveFile(why.to_string());
    if bytes.len() < HEADER + MAC_LEN || &bytes[..4] != kind.tag() {
        return Err(bad("not a save file of this kind"));
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    if version != FORMAT_VERSION {
        return Err(bad(&format!("format version {version}; this build reads {FORMAT_VERSION}")));
    }
    let (signed, tag) = bytes.split_at(bytes.len() - MAC_LEN);
    let mut m = mac();
    m.update(signed);
    m.verify_slice(tag).map_err(|_| bad("signature does not match (edited or damaged)"))?;
    ciborium::from_reader(&signed[HEADER..]).map_err(|e| DuelError::SaveFile(e.to_string()))
}

/// Read a file of `kind`; `Ok(None)` when there is none.
pub fn read<T: DeserializeOwned>(path: &Path, kind: Kind) -> Result<Option<T>, DuelError> {
    match crate::plat::fs::read(path) {
        Ok(bytes) => decode(kind, &bytes).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Write a file of `kind` (to a temporary file first, so a crash keeps the
/// old one).
pub fn write<T: Serialize>(path: &Path, kind: Kind, value: &T) -> Result<(), DuelError> {
    if let Some(parent) = path.parent() {
        crate::plat::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("dat.tmp");
    crate::plat::fs::write(&tmp, encode(kind, value)?)?;
    crate::plat::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_refusals() {
        let v = vec![("a".to_string(), 1u32), ("b".to_string(), 2)];
        let bytes = encode(Kind::Save, &v).unwrap();
        assert_eq!(decode::<Vec<(String, u32)>>(Kind::Save, &bytes).unwrap(), v);
        // Another kind.
        assert!(decode::<Vec<(String, u32)>>(Kind::Profile, &bytes).is_err());
        // Another version.
        let mut other = bytes.clone();
        other[4] ^= 0xff;
        assert!(decode::<Vec<(String, u32)>>(Kind::Save, &other).is_err());
        // An edited body.
        let mut edited = bytes.clone();
        edited[HEADER + 3] ^= 1;
        assert!(decode::<Vec<(String, u32)>>(Kind::Save, &edited).is_err());
        // Cut short.
        assert!(decode::<Vec<(String, u32)>>(Kind::Save, &bytes[..10]).is_err());
    }
}

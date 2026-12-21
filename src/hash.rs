use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HashDigest(pub [u8; 32]);


use std::{fs, io, path::Path};

use sha2::{Sha256, Digest};


pub struct Hasher;

impl Hasher{
    pub fn hash(path : &Path) -> Result<HashDigest, io::Error>{
        let data : Vec<u8> = fs::read(path)?;
        let mut hash = Sha256::new();
        hash.update(path.as_os_str().as_encoded_bytes());
        hash.update(b"\0");
        hash.update(data);
        Ok(HashDigest((hash.finalize().into())))
    }

    pub fn combine_hash(data1 : &HashDigest, data2 : &HashDigest) -> HashDigest{
        let mut new_hash = Sha256::new();
        new_hash.update(data1);
        new_hash.update(data2);
        HashDigest(new_hash.finalize().into())
    }

    pub fn to_hex(hash: &HashDigest) -> String{
        hex::encode(hash)
    }
}

impl AsRef<[u8]> for HashDigest {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl From<[u8; 32]> for HashDigest {
    fn from(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

impl Serialize for HashDigest{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer
    {
        let hex = Hasher::to_hex(&self);
        serializer.serialize_str(&hex)
    }
}

impl<'de> Deserialize<'de> for HashDigest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        if s.len() != 64 {
            return Err(serde::de::Error::custom("expected 64 hex chars"));
        }
        let mut bytes = [0u8; 32];
        for (i, b) in bytes.iter_mut().enumerate() {
            *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16)
                .map_err(serde::de::Error::custom)?;
        }
        Ok(HashDigest(bytes))
    }
}
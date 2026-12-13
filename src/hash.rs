pub type HashDigest = [u8; 32];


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
        Ok(hash.finalize().into())
    }

    pub fn combine_hash(data1 : impl AsRef<[u8]>, data2 : impl AsRef<[u8]>) -> HashDigest{
        let mut new_hash = Sha256::new();
        new_hash.update(data1);
        new_hash.update(data2);
        new_hash.finalize().into()
    }

    pub fn to_hex(hash: &HashDigest) -> String{
        hex::encode(hash)
    }
}
use std::path::{Path, PathBuf};

use crate::hash::HashDigest;
use serde::{Deserialize, Serialize};


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Leaf{
    filename: PathBuf,
    hash: HashDigest,
}

impl Leaf{
    pub fn new(filename: &Path, hash: HashDigest) -> Self{
        Leaf{
            filename: filename.to_path_buf(),
            hash: hash
        }
    }

    pub fn hash(&self)-> &HashDigest{
        &self.hash
    }

    pub fn filename(&self) -> &Path{
        &self.filename
    }
}
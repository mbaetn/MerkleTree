use core::fmt;
use std::{fmt::{Display, Formatter}, io, path::Path};
mod leaf;
use leaf::Leaf;
mod node;
use node::MerkleNode;
use crate::hash::{HashDigest, Hasher};

#[derive(Debug, Clone, Default)]
pub struct  MerkleTree{
    root: Option<MerkleNode>,
}

impl MerkleTree{
    pub fn new() -> Self{
        Self { root: None }
    }

    pub fn height(&self) -> usize{
        match &self.root{
            None => 0,
            Some(root) => root.height()
        }
    }


    pub fn root_hash(&self) -> Option<&HashDigest>{
        self.root.as_ref().map(|root| root.hash())
    }

    pub fn root_hash_hex(&self) -> String{
        Hasher::to_hex(self.root_hash().unwrap())
    }

    pub fn add(&mut self, filename: &Path) -> Result<(), io::Error>{
        match self.root.take() {
            // Empty tree, just create the root
            None => {
                let hash : HashDigest = Hasher::hash(filename)?;
                self.root = Some(MerkleNode::LeafNode(Leaf::new(filename, hash)))
            }
            Some(mut old_root) => {
                old_root = old_root.add(filename)?;
                self.root = Some(old_root);
            }
        }
        Ok(())
    }
}

impl Display for MerkleTree{
    fn fmt(&self, f:&mut Formatter<'_>) -> fmt::Result{
        write!(f, "Tree\n  -Height : {}\n", self.height())?;
        match &self.root{
            None => write!(f, "  -Empty tree"),
            Some(root) => write!(f, "  -{}", root.display())

        }?;
        write!(f, "\nEnd Tree")
    }
}
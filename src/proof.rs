use serde::{Deserialize, Serialize};

use crate::hash::{HashDigest, Hasher};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction{
    Left,
    Right
}

#[derive(Debug, Serialize, Deserialize)]
/// Evaluate the Merkle proof. Independent from Tree
pub struct ProofInstance{
    leaf_hash: HashDigest,
    uncles : Vec<(HashDigest, Direction)>,
}

impl ProofInstance{
    pub fn new(leaf_hash: HashDigest, uncles: Vec<(HashDigest, Direction)>) -> Self {
        Self { leaf_hash, uncles }
    }


    /// Compare the hash derived from the Leaf and the original hash
    pub fn is_valid(&self, target_root_hash: &HashDigest) -> bool{
        let mut hash = self.leaf_hash;
        for uncle in &self.uncles{
            let (hash_uncle, direction) = uncle;

            // uncle on the left, hash of the uncle comes first to calculate father
            hash = match direction {
                Direction::Left => Hasher::combine_hash(hash_uncle, &hash),
                Direction::Right => Hasher::combine_hash(&hash, hash_uncle),
            };
        };
        println!("{:?}", hash);

        hash.eq(target_root_hash)
    }

    // Go down in the tree to generate the proof with all needed hashes
    // pub fn generate_proof()
}
use std::io;
use std::path::Path;

use crate::proof::{ProofInstance, Direction};
use crate::tree::leaf::Leaf;
use crate::hash::{HashDigest, Hasher};
use serde::{Deserialize, Serialize};


#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MerkleNode{
    LeafNode(Leaf),
    Node {
        hash: HashDigest,
        left: Box<MerkleNode>,
        right: Box<MerkleNode>
    }
}

impl MerkleNode{

    pub fn height(&self) -> usize{
        match self{
            MerkleNode::LeafNode(_) => 1,
            MerkleNode::Node { hash: _, left, right } => {
                let hl = left.height();
                let hr = right.height();
                1 + hl.max(hr)
            }
        }
    }

    pub fn hash(&self) -> &HashDigest{
        match self{
            MerkleNode::LeafNode(leaf) => leaf.hash(),
            MerkleNode::Node { hash, left:_, right:_ } => hash,
        }
    }

    fn new_node(hash: HashDigest, left: Box<Self>, right: Box<Self>) -> Self{
        Self::Node{hash,left,right}
    }

    pub fn add(self, filename: &Path) -> Result<Self, io::Error>{
        match self{
            MerkleNode::LeafNode(leaf) =>{
                let left_child = Box::new(MerkleNode::LeafNode(Leaf::new(leaf.filename(), *leaf.hash())));

                let right_hash : HashDigest = Hasher::hash(filename)?;
                let right_child = Box::new(MerkleNode::LeafNode(Leaf::new(filename, right_hash)));

                let left_hash : HashDigest = *left_child.hash();


                let new_hash = Hasher::combine_hash(&left_hash, &right_hash);

                let new_node = MerkleNode::Node{
                    hash: new_hash,
                    left: left_child,
                    right: right_child
                };
                return Ok(new_node)
            }

            MerkleNode::Node { hash, left, right } => {
                let hl = left.height();
                let hr = right.height();
                // Add a new node, the tree becomes left child and create a right child with the data
                let new_node = if hl == hr {
                        let right_hash : HashDigest = Hasher::hash(filename)?;
                        let new_hash = Hasher::combine_hash(&hash, &right_hash);
                        MerkleNode::Node{
                            hash: new_hash,
                            left: Box::new(Self::new_node(hash, left, right)),
                            right: Box::new(MerkleNode::LeafNode(Leaf::new(filename, right_hash)))
                        }
                    }
                    else if hl > hr {
                        let new_right = right.add(filename)?;
                        let right_child = Box::new(new_right);
                        let right_hash : HashDigest = *right_child.hash();
                        let new_hash = Hasher::combine_hash(&hash, &right_hash);
                        MerkleNode::Node{
                            hash: new_hash,
                            left: left,
                            right: right_child
                        }
                    }
                    else {
                        let new_left = left.add(filename)?;
                        let left_child = Box::new(new_left);
                        let left_hash : HashDigest = *left_child.hash();
                        let new_hash = Hasher::combine_hash(&left_hash, &hash);
                        MerkleNode::Node{
                            hash: new_hash,
                            left: left_child,
                            right: right
                        }
                };
                return Ok(new_node)
            }

        }
    }



    pub fn generate_proof(&self,leaf: &Leaf) ->Option<ProofInstance>{
        let target_hash = leaf.hash().clone();
        let mut uncles : Vec<(HashDigest, Direction)> = Vec::new();

        if Self::collect_uncles(self, &target_hash, &mut uncles){
            Some(ProofInstance::new(target_hash, uncles ))
        }
        else {
            None
        }
    }

    fn collect_uncles(node: &MerkleNode, target_hash: &HashDigest, uncles: &mut Vec<(HashDigest, Direction)>) -> bool{
        match node{
            MerkleNode::LeafNode(leaf) => leaf.hash() == target_hash,
            MerkleNode::Node { hash: _, left, right } => {
                if Self::collect_uncles(left, target_hash, uncles) {
                    uncles.push((right.hash().clone(), Direction::Right));
                    true
                } else if Self::collect_uncles(right, target_hash, uncles) {
                    uncles.push((left.hash().clone(), Direction::Left));
                    true
                }
                else {
                    false
                }
            }
        }
    }

    pub fn display(&self) -> String{
        match self{
            MerkleNode::LeafNode(leaf) => format!("Leaf({})", leaf.filename().display()),
            MerkleNode::Node{ hash :_, left, right} => {
                format!("Node({} | {})", left.display(), right.display())
            }
        }
    }


}
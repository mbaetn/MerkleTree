mod tree;
use clap::Parser;
use tree::MerkleTree;
mod hash;
mod parser;
use parser::{Args, Directory};


fn main() {
    let args :Args = Args::parse();
    let dir = Directory::new(&args.path).unwrap_or_else(|e| panic!("Error {e}"));
    let dir_content = dir.directory_contents();
    // println!("Building tree for {:?}", dir_content);



    let mut tree : MerkleTree = MerkleTree::new();

    for file_path in dir_content{
        tree.add(&file_path)
            .unwrap_or_else(|e| panic!("Error with {}: {e}", file_path.display()));
    }


    println!("\n{}\n", tree);
    println!("Root hash {}", tree.root_hash_hex());



    println!("\nDone")
}

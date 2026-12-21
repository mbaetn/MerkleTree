mod tree;

use clap::Parser;
use tree::MerkleTree;
mod hash;
mod parser;
use parser::{Args, Directory};
mod command;
use command::Command;


mod proof;
mod tests;

use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;

use crate::hash::HashDigest;
use crate::proof::ProofInstance;


fn handle_command(command: Command) -> Result<(), Box<dyn std::error::Error>>{
    match command{
        Command::Build(path, output_path) => build_tree(path, output_path),
        // Command::Verify(path) => verify_proof(path)
        _ => Ok(())
    }
}

fn build_tree(path: PathBuf, output_path:PathBuf) -> Result<(), Box<dyn std::error::Error>>{
    let dir = Directory::new(path.as_path()).unwrap_or_else(|e| panic!("Error {e}"));
    let dir_content = dir.directory_contents();
    // println!("Building tree for {:?}", dir_content);

    let mut tree : MerkleTree = MerkleTree::new();

    for file_path in dir_content{
        tree.add(&file_path)
            .unwrap_or_else(|e| panic!("Error with {}: {e}", file_path.display()));
    }

    let string_output = output_path.into_string().unwrap();
    let file = File::create(format!("outputs/{string_output}.json")).expect("Failed to create the file");
    let mut writer = BufWriter::new(file);

    serde_json::to_writer_pretty(&mut writer, &tree)?;
    Ok(())
}

fn verify(path: PathBuf, target_root: HashDigest) -> Result<bool, Box<dyn std::error::Error>>{
    let proof_string = fs::read_to_string(path)?;
    let proof : ProofInstance = serde_json::from_str(&proof_string)?;

    Ok(proof.is_valid(&target_root))
}

fn main() -> Result<(), Box<dyn std::error::Error>>{
    let args :Args = Args::parse();
    let command : Option<Command> = args.get_command();
    handle_command(command.unwrap())?;


    Ok(())
}

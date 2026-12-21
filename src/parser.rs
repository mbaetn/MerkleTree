use clap::Parser;
use std::{fs, io, path::Component::CurDir, path::{Path, PathBuf}};
use crate::{command::Command, hash::HashDigest};

/// Simple program to construct a Merkle Tree from a directory
#[derive(Parser, Debug)]
#[command(version, about, long_about=None)]
pub struct Args{
    /// Relative directory
    #[arg(short, long)]
    pub build: Option<PathBuf>,
    #[arg(short, long)]
    pub verify: Option<PathBuf>,
    #[arg(short, long)]
    pub output: Option<PathBuf>,
    // #[arg(short, long)]
    // pub root:

}

#[derive(Debug)]
pub struct Directory{
    dir: Vec<PathBuf>,
    // root_dir: PathBuf,
}

impl Args{

    pub fn get_command(self) -> Option<Command>{
        if let Some(path) = self.build{
            let output_path = match self.output{
                Some(output_path) => output_path,
                None => {
                    path.clone()
                }
            };
            return Some(Command::Build(path, output_path))
        };
        if let Some(path) = self.verify{
            return Some(Command::Verify(path))
        };
        None
    }
}
impl Directory{
    /// Remove ./ before a path -> ./example becomes example
    fn normalize_path(path: &Path) -> PathBuf {
        path.components()
            .filter(|c| !matches!(c, CurDir))
            .collect()
    }

    pub fn new(root: &Path) -> Result<Self, io::Error> {
        let mut content_dir = Vec::new();

        let root_normalized = Self::normalize_path(root);
        Self::list_dir(root_normalized, &mut content_dir)?;
        content_dir.sort();
        Ok(Self { dir: content_dir})//, root_dir: root.to_path_buf() })
    }


    fn list_dir(path: PathBuf, content_dir: &mut Vec<PathBuf>) -> Result<(), io::Error>{
        let files = fs::read_dir(path)?;

        for res_file in files{
            let file = res_file.unwrap_or_else(|e| panic!("{}", e));
            if file.file_type().unwrap().is_dir(){
                Self::list_dir(file.path(), content_dir)?;
            }
            else{
                content_dir.push(file.path());
            }
        };
        Ok(())

    }


    pub fn directory_contents(self) -> Vec<PathBuf>{
        self.dir
    }

    // pub fn root(&self) -> &Path{
    //     self.root_dir.as_path()
    // }

}
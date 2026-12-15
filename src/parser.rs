use clap::Parser;
use std::{fs, io, path::{Component::{self, CurDir}, Path, PathBuf}};

/// Simple program to construct a Merkle Tree from a directory
#[derive(Parser, Debug)]
#[command(version, about, long_about=None)]
pub struct Args{
    /// Relative directory
    #[arg(short, long)]
    pub path: PathBuf
}

#[derive(Debug)]
pub struct Directory{
    dir: Vec<PathBuf>,
    // root_dir: PathBuf,
}

impl Directory{
    /// Remove ./ before a path -> ./example becomes example
    fn normalize_path(path: &Path) -> PathBuf {
        path.components()
            .filter(|c| !matches!(c, Component::CurDir))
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
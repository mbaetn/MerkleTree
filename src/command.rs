use std::path::{Path, PathBuf};


#[derive(Debug)]
pub enum Command{
    Build(PathBuf, PathBuf),
    Verify(PathBuf)
}
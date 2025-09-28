use regex::Regex;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub is_dir: bool,
    pub children: Vec<Node>
}

#[derive(Clone)]
pub struct Filters {
    pub substr: Option<String>,
    pub regex: Option<Regex>,
    pub exts: Vec<String>,
    pub color: bool,
}

#[derive(Copy, Clone)]
pub enum SortOrder { Asc, Desc }
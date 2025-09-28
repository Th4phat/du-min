use crate::args::Args;
use crate::models::{Node, Filters};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub fn new_visited() -> HashSet<PathBuf> { HashSet::new() }

pub fn build_dir(
    dir: &Path,
    args: &Args,
    _filters: &Filters,
    depth: usize,
    visited: &mut HashSet<PathBuf>,
) -> Option<Vec<Node>> {
    let rd = fs::read_dir(dir).ok()?;
    let mut nodes = Vec::new();
    for entry in rd.flatten() {
        let path = entry.path();
        if !args.all {
            if let Some(name) = entry.file_name().to_str() {
                if name.starts_with('.') { continue; }
            }
        }
        if let Some(n) = build_node(&path, args, _filters, depth, visited) {
            nodes.push(n);
        }
    }
    Some(nodes)
}

pub fn build_node(
    path: &Path,
    args: &Args,
    _filters: &Filters,
    depth: usize,
    visited: &mut HashSet<PathBuf>,
) -> Option<Node> {
    let md = if args.follow {
        fs::metadata(path).ok()?
    } else {
        fs::symlink_metadata(path).ok()?
    };

    let is_dir = if args.follow { md.is_dir() } else { md.file_type().is_dir() };

    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.display().to_string());

    if is_dir {
        if args.follow {
            if let Ok(canon) = fs::canonicalize(path) {
                if !visited.insert(canon) {
                    return None;
                }
            }
        }

        let children = build_dir(path, args, _filters, depth + 1, visited).unwrap_or_default();
        let total_size: u64 = children.iter().map(|c| c.size).sum();

        Some(Node {
            name,
            path: path.to_path_buf(),
            size: total_size,
            is_dir: true,
            children,
        })
    } else {
        let len = md.len();
        Some(Node {
            name,
            path: path.to_path_buf(),
            size: len,
            is_dir: false,
            children: Vec::new(),
        })
    }
}
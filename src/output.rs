use crate::models::{Node, Filters};
use std::io::{self, Write};
use std::path::Path;

const BRANCH: &str = "├── ";
const LAST: &str = "└── ";
const VSEG: &str = "│   ";
const SSEG: &str = "    ";

pub fn print_tree(
    out: &mut dyn Write,
    nodes: &[Node],
    ancestors_last: &[bool],
    size_col_width: usize,
    depth: usize,
    depth_limit: usize,
    filters: &Filters,
) -> io::Result<()> {
    if nodes.is_empty() { return Ok(()); }

    for (i, n) in nodes.iter().enumerate() {
        let is_last = i == nodes.len() - 1;

        let size_str = human_size(n.size);
        write!(out, "{:>width$} ", size_str, width = size_col_width)?;

        for (lvl, last) in ancestors_last.iter().enumerate() {
            let seg = if *last { SSEG } else { VSEG };
            write!(out, "{seg}")?;
            let _ = lvl;
        }

        let branch = if is_last { LAST } else { BRANCH };
        write!(out, "{branch}")?;

        let mut name = n.name.clone();
        if n.is_dir && !name.ends_with('/') {
            name.push('/');
        }
        let disp = highlight(&name, filters);
        writeln!(out, "{disp}")?;

        if depth < depth_limit && n.is_dir {
            let mut new_anc = ancestors_last.to_vec();
            new_anc.push(is_last);
            print_tree(out, &n.children, &new_anc, size_col_width, depth + 1, depth_limit, filters)?;
        }
    }

    Ok(())
}

pub fn max_size_width(nodes: &[Node]) -> usize {
    fn recur(ns: &[Node]) -> usize {
        let mut m = 0usize;
        for n in ns {
            let len = human_size(n.size).len();
            if len > m { m = len; }
            let child_m = recur(&n.children);
            if child_m > m { m = child_m; }
        }
        m
    }
    recur(nodes)
}

pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 7] = ["B", "K", "M", "G", "T", "P", "E"];
    let mut val = bytes as f64;
    let mut idx = 0usize;
    while val >= 1024.0 && idx + 1 < UNITS.len() {
        val /= 1024.0;
        idx += 1;
    }
    let rounded = val.round() as u64;
    format!("{}{}", rounded, UNITS[idx])
}

pub fn highlight(name: &str, filters: &Filters) -> String {
    if !filters.color { return name.to_string(); }

    let base = if name.ends_with('/') { &name[..name.len()-1] } else { name };
    if let Some(re) = &filters.regex {
        if let Some(m) = re.find(base) {
            return format!(
                "{}\x1b[1;33m{}\x1b[0m{}{}",
                &base[..m.start()],
                &base[m.start()..m.end()],
                &base[m.end()..],
                if name.ends_with('/') { "/" } else { "" }
            );
        }
    }
    if let Some(sub) = &filters.substr {
        let base_low = base.to_lowercase();
        if let Some(pos) = base_low.find(sub) {
            let end = pos + sub.len();
            return format!(
                "{}\x1b[1;33m{}\x1b[0m{}{}",
                &base[..pos],
                &base[pos..end],
                &base[end..],
                if name.ends_with('/') { "/" } else { "" }
            );
        }
    }
    if !filters.exts.is_empty() {
        if let Some(ext) = Path::new(base).extension().and_then(|s| s.to_str()) {
            let ext_low = ext.to_ascii_lowercase();
            if filters.exts.iter().any(|e| *e == ext_low) {
                let mut out = base.to_string();
                if let Some(dotpos) = base.rfind('.') {
                    if base[dotpos+1..].eq_ignore_ascii_case(&ext_low) {
                        out = format!(
                            "{}.\x1b[1;33m{}\x1b[0m",
                            &base[..dotpos],
                            &base[dotpos+1..],
                        );
                    }
                }
                if name.ends_with('/') { out.push('/'); }
                return out;
            }
        }
    }
    name.to_string()
}
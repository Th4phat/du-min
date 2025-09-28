use du_min::{args::Args, models::{Filters, SortOrder}, utils::normalize_ext, tree_builder::{build_dir, build_node, new_visited}, filters::filter_keep, sorting::sort_tree, output::{print_tree, max_size_width}};
use clap::Parser;
use regex::Regex;
use std::io::{self, Write};
use std::path::Path;

fn main() -> io::Result<()> {
    let args = Args::parse();

    let sort_order = if args.asc { SortOrder::Asc } else { SortOrder::Desc };

    let filters = Filters {
        substr: args.filter.as_ref().map(|s| s.to_lowercase()),
        regex: if let Some(p) = &args.regex {
            Some(Regex::new(&format!("(?i){}", p)).unwrap_or_else(|_| Regex::new("$^").unwrap()))
        } else { None },
        exts: args.exts.iter().map(|e| normalize_ext(e)).collect(),
        color: !args.no_color,
    };

    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    let mut roots: Vec<_> = if args.paths.is_empty() {
        build_dir(Path::new("."), &args, &filters, 0, &mut new_visited())
            .unwrap_or_default()
    } else {
        let mut v = Vec::new();
        for p in &args.paths {
            if let Some(n) = build_node(p, &args, &filters, 0, &mut new_visited()) {
                v.push(n);
            }
        }
        v
    };

    roots = filter_keep(roots, &filters);
    sort_tree(&mut roots, sort_order);
    let size_col_width = max_size_width(&roots);

    let print_depth_limit = if args.recursive || args.depth.is_some() {
        args.depth.unwrap_or(usize::MAX)
    } else {
        0
    };
    print_tree(&mut out, &roots, &[], size_col_width, 0, print_depth_limit, &filters)?;

    out.flush()?;
    Ok(())
}
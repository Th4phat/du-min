use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "du-min",
    about = "Tiny replacement for `du -sh * | sort -h` with a proper tree output"
)]
pub struct Args {
    /// Recursively print subdirectories
    #[arg(short = 'R', long)]
    pub recursive: bool,

    /// Limit recursion depth (implies --recursive). Depth 0 = only top level.
    #[arg(short = 'd', long)]
    pub depth: Option<usize>,

    /// Include dotfiles (names starting with '.')
    #[arg(short = 'A', long)]
    pub all: bool,

    /// Sort ascending (smallest first)
    #[arg(long, conflicts_with = "desc")]
    pub asc: bool,

    /// Sort descending (largest first) [default]
    #[arg(long, conflicts_with = "asc")]
    pub desc: bool,

    /// Substring filter (case-insensitive). Matches filenames.
    #[arg(short = 'f', long = "filter")]
    pub filter: Option<String>,

    /// Regex filter (case-insensitive). Matches filenames.
    #[arg(short = 'e', long = "regex")]
    pub regex: Option<String>,

    /// File extension filter (repeatable). Example: -x rs -x .jpg
    #[arg(short = 'x', long = "ext")]
    pub exts: Vec<String>,

    /// Disable ANSI color for highlighting
    #[arg(long = "no-color")]
    pub no_color: bool,

    /// Follow symlinks (to directories)
    #[arg(short = 'L', long)]
    pub follow: bool,

    /// Paths to list. If empty, list immediate children of current dir.
    #[arg(value_name = "PATH")]
    pub paths: Vec<PathBuf>,
}
# du-min

Tiny replacement for `du -sh * | sort -h` with a proper tree output, written in Rust.
![example](./res/example.png)
## Features

- Tree view with aligned connecting lines (│ ├ ─ └)
- Human-readable sizes (base-1024, K M G …)
- Sort by size: ascending (`--asc`) or descending (`--desc`, default)
- Filter by substring (`-f`), regex (`-e`), or file extension (`-x`)
- Highlight matches in colour (disable with `--no-colour`)
- Recursive walk (`-R`) with optional depth limit (`-d N`)
- Include dotfiles (`-A`)
- Follow symlinks (`-L`)
- Cross-platform: works on macOS, Linux, Windows (UTF-8, ANSI)

## Installation

```bash
cargo install --path .
```

## Usage

```bash
du-min [OPTIONS] [PATH]...
```

### Options

| Short | Long         | Description                                      |
|-------|--------------|--------------------------------------------------|
| -R    | --recursive  | recurse into subdirectories                    |
| -d    | --depth N    | limit recursion depth (implies -R)               |
| -A    | --all        | include dotfiles                                |
|       | --asc        | sort smallest → largest                         |
|       | --desc       | sort largest → smallest (default)             |
| -f    | --filter STR | substring filter (case-insensitive)              |
| -e    | --regex PAT  | regex filter (case-insensitive)                |
| -x    | --ext EXT    | file extension filter (repeatable)            |
|       | --no-color   | disable ANSI colour highlighting                |
| -L    | --follow     | follow symbolic links to directories           |
| -h    | --help       | show help                                       |

## Examples

List immediate children (default):
```bash
du-min
```

Recursive tree, largest first:
```bash
du-min -R
```

Show only .rs files, ascending size:
```bash
du-min -R -x rs --asc
```

Regex match, follow symlinks, depth 2:
```bash
du-min -R -L -d 2 -e 'lib[a-zA-Z0-9]+\.rlib'
```

Filter by substring, no colours:
```bash
du-min -R -f kitty --no-color
```

## Building

```bash
git clone https://github.com/Th4phat/du-min.git
cd du-min
cargo build --release
./target/release/du-min --help
```

## License
This project is licensed under the MIT License - see the LICENSE file for details.
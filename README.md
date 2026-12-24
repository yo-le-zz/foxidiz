# Foxidiz 🦊

**Fast filesystem searching, powered by Rust.**

Foxidiz is a Python library with a Rust-powered engine, designed to search files and directories quickly and efficiently.

## Features

- 🚀 Fast filesystem traversal powered by Rust.
- 🔎 Glob pattern matching.
- 📁 Search for files, directories, or both.
- 🔄 Recursive and non-recursive searches.
- 👀 Includes hidden files and ignored files.
- 🔗 Does not follow symbolic links.
- ⚡ Check whether a path exists.
- 🔢 Count matching entries.

## Installation

```bash
pip install foxidiz
```

## Quick start

```python
import foxidiz

# Find every entry matching a pattern.
results = foxidiz.find(".", "*.py")

# Find only files.
files = foxidiz.find_files(".", "*.rs")

# Find only directories.
directories = foxidiz.find_dirs(".", "src")

# Check whether a path exists.
if foxidiz.exists("src/lib.rs"):
    print("The file exists!")

# Count matching entries.
total = foxidiz.count(".", "*.py")
print(f"Found {total} Python files.")
```

## API reference

### `find(path, pattern, recursive=True) -> list[str]`

Search for files and directories matching a pattern.

| Parameter | Type | Default | Description |
|---|---|---|---|
| `path` | `str` | Required | Root directory to search in. |
| `pattern` | `str` | Required | Glob pattern applied to entry names. |
| `recursive` | `bool` | `True` | Whether to search subdirectories. |

Returns a list of matching paths.

### `find_files(path, pattern="*", recursive=True) -> list[str]`

Search for files only.

Parameters are identical to `find()`.

### `find_dirs(path, pattern="*", recursive=True) -> list[str]`

Search for directories only.

Parameters are identical to `find()`.

### `exists(path) -> bool`

Check whether a file or directory exists.

| Parameter | Type | Description |
|---|---|---|
| `path` | `str` | Path to check. |

Returns `True` if the path exists, otherwise `False`.

### `count(path, pattern="*", recursive=True) -> int`

Count all matching files and directories.

| Parameter | Type | Default | Description |
|---|---|---|---|
| `path` | `str` | Required | Root directory to search in. |
| `pattern` | `str` | `"*"` | Glob pattern applied to entry names. |
| `recursive` | `bool` | `True` | Whether to search subdirectories. |

Returns the number of matching entries.

## Glob patterns

Patterns are matched against the **name of each entry**, not its full path.

| Pattern | Description |
|---|---|
| `*` | Match everything. |
| `*.py` | Names ending in `.py`. |
| `test*` | Names starting with `test`. |
| `*test*` | Names containing `test`. |
| `file?.txt` | `?` matches one character. |
| `*.{py,rs}` | Match `.py` or `.rs` files. |
| `[abc].txt` | Match `a.txt`, `b.txt`, or `c.txt`. |

## Search behavior

By default, Foxidiz:

- Includes hidden entries.
- Does not apply `.gitignore` or other ignore rules.
- Searches recursively.
- Does not follow symbolic links.
- Returns paths relative to the supplied root when the root is relative.

## Errors

Invalid glob patterns raise `ValueError`.

Filesystem errors, such as a missing search directory, raise `OSError`.

`exists()` is different: it simply returns a boolean and does not raise an error for a path that does not exist.

## Development

Foxidiz uses Rust and PyO3, with Maturin to build the Python extension.

Clone the repository and create a development environment:

```bash
uv venv --python 3.13
source .venv/bin/activate
uv pip install maturin pytest
maturin develop --release
```

Run the test suite:

```bash
pytest
```

## License

See the [LICENSE](LICENSE) file.

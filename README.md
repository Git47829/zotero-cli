# zoterocli

Small Rust CLI that exports a Zotero collection to a `.bib` file via the [Better BibTeX](https://retorque.re/zotero-better-bibtex/) plugin's local JSON-RPC API.

## Requirements

- Zotero running locally with the Better BibTeX plugin installed (listens on `http://127.0.0.1:23119`).
- Rust toolchain (stable).

## Build

```sh
cargo build --release
```

Binary at `target/release/zoterocli`.

## Usage

```sh
zoterocli export <COLLECTION> [--output <FILE>] [--format bibtex|biblatex]
```

- `<COLLECTION>` — collection name. Matches exactly first, then case-insensitive. Errors on ambiguous matches.
- `--output, -o` — output path. Defaults to `<collection>.bib` in the current directory.
- `--format` — `bibtex` (default) or `biblatex`.

### Example

```sh
zoterocli export "Thesis"
# wrote 42 entries to Thesis.bib
```

## How it works

1. Calls Better BibTeX JSON-RPC `user.groups` to list libraries and collections.
2. Resolves the collection name to a `(library_id, key)`.
3. Fetches `/better-bibtex/collection?/<library_id>/<key>.<format>` and writes the response.

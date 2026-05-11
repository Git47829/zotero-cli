mod zotero;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "zoterocli", version, about = "Export Zotero collections as BibTeX via Better BibTeX")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Export a collection to a .bib file
    Export {
        /// Collection name (matched against your Zotero collections)
        collection: String,
        /// Output file (default: <collection>.bib in cwd)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Export format: bibtex or biblatex
        #[arg(long, default_value = "bibtex")]
        format: String,
    },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Export { collection, output, format } => export(&collection, output, &format),
    }
}

fn export(name: &str, output: Option<PathBuf>, format: &str) -> Result<()> {
    let client = zotero::BbtClient::new()?;
    let libs = client.libraries()?;
    let m = zotero::find_collection(&libs, name)?;
    let bib = client
        .fetch_collection_bib(m.library_id, &m.key, format)
        .with_context(|| format!("export {}/{}", m.library_name, m.name))?;

    let path = output.unwrap_or_else(|| PathBuf::from(format!("{}.bib", m.name)));
    fs::write(&path, &bib).with_context(|| format!("write {}", path.display()))?;

    let n = zotero::count_entries(&bib);
    eprintln!("wrote {n} entries to {}", path.display());
    Ok(())
}

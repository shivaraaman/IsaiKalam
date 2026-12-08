use std::path::PathBuf;
use std::process;

use clap::Parser;
use isaikalam::scan_directory;

/// IsaiKalam — Offline-first local music engine (Phase 0 CLI prototype).
#[derive(Parser, Debug)]
#[command(name = "isaikalam", version, about)]
struct Cli {
    /// Path to the local music directory to scan.
    #[arg(short, long, value_name = "DIR", default_value = ".")]
    path: PathBuf,

    /// Maximum number of tracks to show in the library preview.
    #[arg(short, long, default_value_t = 10)]
    limit: usize,

    /// Optional 1-based track number to select from the discovered library.
    #[arg(short, long)]
    select: Option<usize>,
}

fn main() {
    let cli = Cli::parse();

    println!("========================================");
    println!("          IsaiKalam Music Engine");
    println!("========================================");
    println!();
    println!("Scanning music library: {}", cli.path.display());

    let result = match scan_directory(&cli.path) {
        Ok(res) => res,
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    };

    let count = result.tracks.len();
    let file_word = if count == 1 { "file" } else { "files" };
    println!("Found {count} audio {file_word}.");

    if !result.warnings.is_empty() {
        println!();
        println!("Warnings ({}):", result.warnings.len());
        for warning in &result.warnings {
            println!("  - {warning}");
        }
    }

    if count > 0 {
        println!();
        println!("Library preview:");
        for (idx, track) in result.tracks.iter().take(cli.limit).enumerate() {
            println!("{}. {}", idx + 1, track.title);
        }

        if count > cli.limit {
            println!("... and {} more.", count - cli.limit);
        }
    }

    if let Some(choice) = cli.select {
        println!();
        if choice == 0 || choice > count {
            eprintln!("Selected track #{choice} is out of range (1..={count}).");
            process::exit(1);
        }
        let selected = &result.tracks[choice - 1];
        println!("Selected track: {}", selected.title);
    }

    println!();
    println!("Ready.");
}

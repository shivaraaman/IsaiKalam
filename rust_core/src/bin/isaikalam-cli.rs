//! `isaikalam-cli`: scans a music folder and lists the tracks IsaiKalam would show.
//!
//! ```text
//! isaikalam-cli [DIR] [-q|--search QUERY] [-l|--limit N] [-s|--select N]
//! ```
//!
//! There is no audio output yet, so `--select` only reports which track was picked.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use rust_core::library::{FsSource, MediaSource};
use rust_core::{CoreError, SearchIndex, Track};

/// IsaiKalam · இசைக்காலம் — scan a music folder and list its tracks.
#[derive(Parser, Debug)]
#[command(name = "isaikalam-cli", version, about)]
struct Cli {
    /// Music folder to scan.
    #[arg(value_name = "DIR", default_value = ".")]
    dir: PathBuf,

    /// Only list tracks matching this search, in Tamil or English letters (e.g. "mazhai").
    #[arg(short = 'q', long, value_name = "QUERY")]
    search: Option<String>,

    /// How many tracks to list.
    #[arg(short, long, value_name = "N", default_value_t = 10)]
    limit: usize,

    /// Pick the Nth track of the list (1-based).
    #[arg(short, long, value_name = "N")]
    select: Option<usize>,
}

/// Warnings printed in full; the rest are only counted.
const MAX_WARNINGS_SHOWN: usize = 3;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error ({}): {err}", err.kind().as_str());
            ExitCode::FAILURE
        }
    }
}

fn run(cli: &Cli) -> Result<(), CoreError> {
    println!("IsaiKalam · இசைக்காலம்");
    println!("Scanning {}", cli.dir.display());
    let result = FsSource::new(&cli.dir).load()?;

    let noun = if result.tracks.len() == 1 {
        "track"
    } else {
        "tracks"
    };
    println!("Found {} {noun}.", result.tracks.len());

    // The tracks being shown: all of them, or the search hits in rank order.
    // Listing and --select both work on this list.
    let tracks: Vec<&Track> = match &cli.search {
        Some(query) => {
            let tracks = search_tracks(&result.tracks, query);
            let noun = if tracks.len() == 1 {
                "match"
            } else {
                "matches"
            };
            println!("Search \"{query}\": {} {noun}.", tracks.len());
            tracks
        }
        None => result.tracks.iter().collect(),
    };
    if !tracks.is_empty() {
        println!();
        print_tracks(&tracks, cli.limit);
    }
    print_warnings(&result.warnings);

    if let Some(number) = cli.select {
        let track = select_track(&tracks, number)?;
        println!();
        println!(
            "Selected track: {} · {}",
            track.title,
            track.artist_or_unknown()
        );
    }
    Ok(())
}

/// The tracks matching `query`, best match first.
fn search_tracks<'a>(tracks: &'a [Track], query: &str) -> Vec<&'a Track> {
    let by_id: HashMap<&str, &Track> = tracks
        .iter()
        .map(|track| (track.id.as_str(), track))
        .collect();
    SearchIndex::new(tracks)
        .search(query, tracks.len())
        .iter()
        .filter_map(|hit| by_id.get(hit.track_id.as_str()).copied())
        .collect()
}

/// Prints up to `limit` numbered tracks, then how many were left out.
fn print_tracks(tracks: &[&Track], limit: usize) {
    for (index, track) in tracks.iter().take(limit).enumerate() {
        let mut line = format!(
            "{:>3}. {} · {}",
            index + 1,
            track.title,
            track.artist_or_unknown()
        );
        if let Some(ms) = track.duration_ms {
            line.push_str(" · ");
            line.push_str(&format_duration(ms));
        }
        println!("{line}");
    }
    if tracks.len() > limit {
        println!("  ... and {} more.", tracks.len() - limit);
    }
}

/// Prints the first few warnings and counts the rest.
fn print_warnings(warnings: &[String]) {
    if warnings.is_empty() {
        return;
    }
    println!();
    println!("Warnings ({}):", warnings.len());
    for warning in warnings.iter().take(MAX_WARNINGS_SHOWN) {
        println!("  - {warning}");
    }
    if warnings.len() > MAX_WARNINGS_SHOWN {
        println!("  ... and {} more.", warnings.len() - MAX_WARNINGS_SHOWN);
    }
}

/// The track for a 1-based `number`, or an error when it is out of range.
fn select_track<'a>(tracks: &[&'a Track], number: usize) -> Result<&'a Track, CoreError> {
    if tracks.is_empty() {
        return Err(CoreError::invalid_argument(format!(
            "Cannot select track {number}: no tracks were found"
        )));
    }
    number
        .checked_sub(1)
        .and_then(|index| tracks.get(index))
        .copied()
        .ok_or_else(|| {
            CoreError::invalid_argument(format!(
                "Cannot select track {number}: choose 1 to {}",
                tracks.len()
            ))
        })
}

/// `m:ss`, rounded to the nearest second.
fn format_duration(ms: u64) -> String {
    let secs = ms.saturating_add(500) / 1000;
    format!("{}:{:02}", secs / 60, secs % 60)
}

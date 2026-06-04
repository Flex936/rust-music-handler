use clap::Parser;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Parser, Debug)]
#[command(author, version, about = "Downloads YouTube Music playlists", long_about = None)]
struct Args {
    #[arg(short, long)]
    url: String,

    #[arg(short, long)]
    output: String,
}

fn main() {
    let args = Args::parse();
    let output_dir = Path::new(&args.output);

    if !output_dir.exists() {
        if let Err(e) = fs::create_dir_all(output_dir) {
            eprintln!("Error creating output directory: {}", e);
            std::process::exit(1);
        }
    }

    println!("Starting YouTube Music playlist download...");
    println!("Target: {}", args.url);

    // Using .status() instead of .output() binds the process directly to the terminal
    let status = Command::new("yt-dlp")
        // Target the playlist
        .arg("--yes-playlist")
        // Extract audio only
        .arg("-x")
        // Force MP3 conversion
        .arg("--audio-format")
        .arg("mp3")
        // 320K forces a 320kbps Constant Bit Rate (CBR)
        .arg("--audio-quality")
        .arg("320K")
        // Inject the car-stereo safe parameters (44.1kHz, Stereo)
        .arg("--postprocessor-args")
        .arg("-ar 44100 -ac 2")
        // Embed ID3 metadata (Artist, Title) so the car radio display shows track info
        .arg("--embed-metadata")
        // Older car stereos can crash if album art is embedded in the MP3
        .arg("--no-write-thumbnail")
        // The Output Template:
        // 1. %(playlist_title)s creates a folder named after the playlist
        // 2. %(playlist_index)03d pads the track number to 3 digits (e.g., 001, 002) for correct car radio sorting
        // 3. %(title)s.%(ext)s applies the track name and mp3 extension
        .arg("-o")
        .arg(format!(
            "{}/%(playlist_title)s/%(playlist_index)03d_%(title)s.%(ext)s",
            output_dir.display()
        ))
        // Pass the URL
        .arg(&args.url)
        .status()
        .expect(
            "Failed to execute yt-dlp. Make sure yt-dlp and ffmpeg are installed and in your PATH.",
        );

    if status.success() {
        println!("\nPlaylist successfully downloaded and converted!");
    } else {
        eprintln!("\nyt-dlp encountered an error. Check the URL or your internet connection.");
    }
}

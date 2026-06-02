use clap::Parser;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Parser, Debug)]
#[command(author, version, about = "Downloads YouTube Music playlists directly to car-compatible MP3s", long_about = None)]
struct Args {
    /// The YouTube Music Playlist URL
    #[arg(short, long)]
    url: String,

    /// The base folder to save the music (e.g., your Micro SD card path)
    #[arg(short, long)]
    output: String,
}

fn main() {
    let args = Args::parse();
    let output_dir = Path::new(&args.output);

    // Ensure output directory exists
    if !output_dir.exists() {
        if let Err(e) = fs::create_dir_all(output_dir) {
            eprintln!("Error creating output directory: {}", e);
            std::process::exit(1);
        }
    }

    println!("Starting YouTube Music playlist download...");
    println!("Target: {}", args.url);

    // We construct the yt-dlp command.
    // Using .status() instead of .output() binds the process directly to your terminal,
    // allowing you to see the live download progress bars and FFmpeg conversions!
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
        // Inject our car-stereo safe parameters (44.1kHz, Stereo) directly into FFmpeg
        .arg("--postprocessor-args")
        .arg("-ar 44100 -ac 2")
        // Embed ID3 metadata (Artist, Title) so the car radio display shows track info
        .arg("--embed-metadata")
        // Crucial: older car stereos can crash if album art is embedded in the MP3
        // .arg("--no-write-thumbnail")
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
        println!("\n✅ Playlist successfully downloaded and converted for your car!");
    } else {
        eprintln!("\n❌ yt-dlp encountered an error. Check the URL or your internet connection.");
    }
}

# YouTube to Car Audio Converter

A personal command-line utility written in Rust to download YouTube Music playlists to a pendrive or Micro SD card.

This tool was specifically built to handle the quirks of old aftermarket car radios. It ensures maximum hardware compatibility by forcing the audio into a strictly standard MP3 format and organizing the files so your car actually plays them in the correct order.

## Features

* **Car-Safe Conversion:** Automatically extracts audio and converts it to MP3 (320kbps Constant Bit Rate, 44.1kHz Sample Rate, Stereo) to prevent playback glitches on older hardware.
* **Smart Numbering:** Prefixes filenames with a 3-digit index (e.g., `001_TrackName.mp3`). This forces dumb car stereos—which usually sort alphabetically—to play the playlist in its original order.
* **Auto-Folder Generation:** Automatically creates a folder on your drive named after the YouTube playlist.
* **Metadata Embedded:** Injects standard ID3 tags (Artist, Title) so your car screen displays the correct song info.

## Prerequisites

Because this Rust tool acts as an orchestrator, you must have the following installed and added to your system's `PATH`:

1. [Rust / Cargo](https://rustup.rs/) (to compile the code)
2. [`yt-dlp`](https://github.com/yt-dlp/yt-dlp) (for handling the YouTube API and downloading)
3. [`FFmpeg`](https://ffmpeg.org/download.html) (for the audio extraction and MP3 encoding)

*(Note: Ensure your pendrive or Micro SD card is formatted to **FAT32**, as most car stereos cannot read exFAT or NTFS).*

## Installation

Clone the repository and compile a release build:

```bash
cargo build --release

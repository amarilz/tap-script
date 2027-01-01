use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::fs::File;

mod asr;
mod audio;

#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Start recording or stop and paste the transcription
    Toggle {
        #[arg(short, long, default_value = "it")]
        language: String,
    },
}

fn main() -> Result<()> {
    let Command::Toggle { language } = Cli::parse().command;
    let dir = dirs::cache_dir()
        .context("Missing cache directory")?
        .join("tap-script");
    std::fs::create_dir_all(&dir)?;
    let open = |name: &str| {
        File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join(name))
    };
    let gate = open("toggle.lock")?;
    gate.lock()?;
    let session = open("session.lock")?;
    let stop = open("stop")?;
    match session.try_lock() {
        Ok(()) => stop.set_len(0)?,
        Err(std::fs::TryLockError::WouldBlock) => {
            stop.set_len(1)?;
            return Ok(());
        }
        Err(error) => return Err(error.into()),
    }
    drop(gate);
    let pcm = audio::record(&stop)?;
    let text = asr::transcribe(&dir, &language, &pcm)?;
    println!("{text}");
    Ok(())
}

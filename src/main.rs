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
        #[arg(short, long, default_value = "en")]
        language: String,
        /// Stream status and microphone levels as newline-delimited JSON
        #[arg(long)]
        events: bool,
    },
}

fn main() -> Result<()> {
    let Command::Toggle { language, events } = Cli::parse().command;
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
    let report = |event: serde_json::Value| {
        if events {
            use std::io::Write;
            let _ = writeln!(std::io::stdout(), "{event}");
        }
    };
    let pcm = audio::record(&stop, &report)?;
    report(serde_json::json!({"state": "transcribing"}));
    let text = asr::transcribe(&dir, &language, &pcm, &report)?;
    if !text.trim().is_empty() {
        paste(text)?;
        report(serde_json::json!({"state": "pasted"}));
    } else {
        report(serde_json::json!({"state": "empty"}));
    }
    Ok(())
}

fn paste(text: String) -> Result<()> {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};
    let mut clipboard = arboard::Clipboard::new()?;
    let mut keyboard = Enigo::new(&Settings::default())?;
    clipboard.set_text(text)?;
    let modifier = if cfg!(target_os = "macos") {
        Key::Meta
    } else {
        Key::Control
    };
    keyboard.key(modifier, Direction::Press)?;
    let paste = keyboard.key(Key::Unicode('v'), Direction::Click);
    keyboard.key(modifier, Direction::Release)?;
    paste?;
    std::thread::sleep(std::time::Duration::from_millis(250));
    Ok(())
}

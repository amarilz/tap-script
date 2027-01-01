use anyhow::{Context, Result, anyhow};
use std::path::{Path, PathBuf};
use tinyasr::{Models, Transcription};

fn model(dir: &Path, code: &str, report: &impl Fn(serde_json::Value)) -> Result<PathBuf> {
    let catalog: Vec<serde_json::Value> = serde_json::from_str(include_str!("models.json"))?;
    let entry = catalog
        .iter()
        .find(|entry| {
            entry["languages"]
                .as_array()
                .unwrap()
                .iter()
                .any(|lang| lang == code)
        })
        .with_context(|| format!("Unsupported language: {code}"))?;
    let url = entry["model"].as_str().unwrap();
    let name = url.rsplit('/').next().unwrap().trim_end_matches(".gz");
    let path = dir.join(format!("v{}-{name}", entry["version"]));
    if !path.is_file() {
        report(serde_json::json!({"state": "downloading"}));
        eprintln!("Downloading {name}");
        let response = reqwest::blocking::get(url)?.error_for_status()?;
        let mut file = tempfile::NamedTempFile::new_in(dir)?;
        std::io::copy(&mut flate2::read::GzDecoder::new(response), &mut file)?;
        file.persist(&path)?;
    }
    Ok(path)
}

pub fn transcribe(
    dir: &Path,
    language: &str,
    pcm: &[f32],
    report: &impl Fn(serde_json::Value),
) -> Result<String> {
    let mut models = Models::load_file(
        model(dir, language, report)?,
        model(dir, "silero-vad", report)?,
    )
    .map_err(|error| anyhow!(error))?;
    report(serde_json::json!({"state": "transcribing"}));
    models.set_threads(std::thread::available_parallelism()?.get().min(4));
    let mut transcription = Transcription::new(&models, language, tinyasr::DEFAULT_BEAM)
        .map_err(|error| anyhow!(error))?;
    transcription.push(pcm);
    transcription.finish();
    let mut text = String::new();
    for word in transcription.flatten() {
        if !word.join && !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
    Ok(text)
}

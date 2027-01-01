use anyhow::{Context, Result, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};
use std::{
    fs::File,
    sync::{Arc, Mutex},
    time::Duration,
};

pub fn record(stop: &File) -> Result<Vec<f32>> {
    let device = cpal::default_host()
        .default_input_device()
        .context("No microphone")?;
    let config = device.default_input_config()?;
    let channels = config.channels() as usize;
    let samples = Arc::new(Mutex::new(Vec::new()));
    let (errors, receiver) = std::sync::mpsc::channel();
    fn capture<T: SizedSample>(
        channels: usize,
        samples: Arc<Mutex<Vec<f32>>>,
    ) -> impl FnMut(&[T], &cpal::InputCallbackInfo)
    where
        f32: FromSample<T>,
    {
        move |data, _| {
            samples
                .lock()
                .unwrap()
                .extend(data.chunks_exact(channels).map(|frame| {
                    frame.iter().map(|&s| f32::from_sample(s)).sum::<f32>() / channels as f32
                }));
        }
    }
    let error = move |e| {
        let _ = errors.send(e);
    };
    let stream = match config.sample_format() {
        SampleFormat::F32 => device.build_input_stream(
            &config.config(),
            capture::<f32>(channels, samples.clone()),
            error,
            None,
        )?,
        SampleFormat::I16 => device.build_input_stream(
            &config.config(),
            capture::<i16>(channels, samples.clone()),
            error,
            None,
        )?,
        SampleFormat::U16 => device.build_input_stream(
            &config.config(),
            capture::<u16>(channels, samples.clone()),
            error,
            None,
        )?,
        format => bail!("Unsupported microphone format: {format}"),
    };
    stream.play()?;
    while stop.metadata()?.len() == 0 {
        if let Ok(error) = receiver.recv_timeout(Duration::from_millis(25)) {
            return Err(error.into());
        }
    }
    drop(stream);
    let pcm = std::mem::take(&mut *samples.lock().unwrap());
    let ratio = config.sample_rate().0 as f64 / 16000.;
    Ok((0..(pcm.len() as f64 / ratio) as usize)
        .map(|i| {
            let start = (i as f64 * ratio) as usize;
            let end = (((i + 1) as f64 * ratio) as usize)
                .max(start + 1)
                .min(pcm.len());
            pcm[start..end].iter().sum::<f32>() / (end - start) as f32
        })
        .collect())
}

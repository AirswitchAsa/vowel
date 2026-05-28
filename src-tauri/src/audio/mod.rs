use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioInputDevice {
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct RecordingHandle {
    pub started_at: Instant,
    pub path: PathBuf,
    pub sample_rate: u32,
    pub channels: u16,
}

impl RecordingHandle {
    pub fn duration(&self) -> Duration {
        self.started_at.elapsed()
    }
}

struct WavWriteGuard {
    writer: Option<hound::WavWriter<BufWriter<File>>>,
}

impl WavWriteGuard {
    fn new(writer: hound::WavWriter<BufWriter<File>>) -> Self {
        Self {
            writer: Some(writer),
        }
    }

    fn write_i16(&mut self, sample: i16) {
        if let Some(ref mut w) = self.writer {
            let _ = w.write_sample(sample);
        }
    }
}

impl Drop for WavWriteGuard {
    fn drop(&mut self) {
        if let Some(w) = self.writer.take() {
            let _ = w.finalize();
        }
    }
}

pub struct AudioRecorder {
    pub handle: RecordingHandle,
    stream: StreamWrapper,
    /// Latest input level (0–100), written by the capture callback and polled
    /// by the overlay level meter.
    level: Arc<AtomicU32>,
}

#[allow(dead_code)]
struct StreamWrapper(cpal::Stream);

unsafe impl Send for StreamWrapper {}
unsafe impl Sync for StreamWrapper {}

impl AudioRecorder {
    pub fn start() -> Result<Self, String> {
        Self::start_with_device(None)
    }

    pub fn start_with_device(device_name: Option<&str>) -> Result<Self, String> {
        let host = cpal::default_host();
        let device = match device_name {
            Some(name) => input_device_by_name(&host, name)?
                .ok_or_else(|| format!("Selected microphone '{}' is not available", name))?,
            None => host
                .default_input_device()
                .ok_or_else(|| "No audio input device found".to_string())?,
        };

        let config = device
            .default_input_config()
            .map_err(|e| format!("Failed to get input config: {}", e))?;

        let sample_rate = config.sample_rate().0;
        let channels = config.channels();

        let tmp_dir = std::env::temp_dir();
        let path = tmp_dir.join(format!(
            "vowel_recording_{}_{}.wav",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis()
        ));

        let spec = hound::WavSpec {
            channels,
            sample_rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };

        let writer = hound::WavWriter::create(&path, spec)
            .map_err(|e| format!("Failed to create WAV file: {}", e))?;

        let writer = Arc::new(Mutex::new(WavWriteGuard::new(writer)));
        let writer_clone = writer.clone();

        let level = Arc::new(AtomicU32::new(0));
        let level_cb = level.clone();

        let err_fn = move |err| {
            eprintln!("audio capture error: {}", err);
        };

        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device
                .build_input_stream(
                    &config.into(),
                    move |data: &[f32], _: &cpal::InputCallbackInfo| {
                        level_cb.store(quantize_level(buffer_peak_f32(data)), Ordering::Relaxed);
                        let mut guard = writer_clone.lock().unwrap();
                        for &sample in data {
                            let s = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                            guard.write_i16(s);
                        }
                    },
                    err_fn,
                    None,
                )
                .map_err(|e| format!("Failed to build audio stream: {}", e))?,
            cpal::SampleFormat::I16 => device
                .build_input_stream(
                    &config.into(),
                    move |data: &[i16], _: &cpal::InputCallbackInfo| {
                        level_cb.store(quantize_level(buffer_peak_i16(data)), Ordering::Relaxed);
                        let mut guard = writer_clone.lock().unwrap();
                        for &sample in data {
                            guard.write_i16(sample);
                        }
                    },
                    err_fn,
                    None,
                )
                .map_err(|e| format!("Failed to build audio stream: {}", e))?,
            _ => {
                return Err(format!(
                    "Unsupported sample format: {:?}",
                    config.sample_format()
                ))
            }
        };

        stream
            .play()
            .map_err(|e| format!("Failed to start audio stream: {}", e))?;

        let handle = RecordingHandle {
            started_at: Instant::now(),
            path,
            sample_rate,
            channels,
        };

        Ok(Self {
            handle,
            stream: StreamWrapper(stream),
            level,
        })
    }

    /// A shared handle to the live input level (0–100) for the overlay meter.
    /// The value stops updating once this recorder is dropped.
    pub fn level_handle(&self) -> Arc<AtomicU32> {
        self.level.clone()
    }

    pub fn stop(self) -> RecordingHandle {
        drop(self.stream);
        self.handle
    }
}

/// Peak absolute amplitude of a float sample buffer, in `0.0..=1.0`.
fn buffer_peak_f32(data: &[f32]) -> f32 {
    data.iter().fold(0.0f32, |peak, &s| peak.max(s.abs()))
}

/// Peak absolute amplitude of an i16 sample buffer, normalized to `0.0..=1.0`.
fn buffer_peak_i16(data: &[i16]) -> f32 {
    let peak = data.iter().fold(0i32, |peak, &s| peak.max((s as i32).abs()));
    peak as f32 / 32768.0
}

/// Quantize a `0.0..=1.0` amplitude to a `0..=100` meter level.
fn quantize_level(peak: f32) -> u32 {
    (peak.clamp(0.0, 1.0) * 100.0).round() as u32
}

fn input_device_by_name(host: &cpal::Host, name: &str) -> Result<Option<cpal::Device>, String> {
    let devices = host
        .input_devices()
        .map_err(|e| format!("Failed to list input devices: {}", e))?;

    for device in devices {
        if device.name().ok().as_deref() == Some(name) {
            return Ok(Some(device));
        }
    }

    Ok(None)
}

pub fn input_devices() -> Result<Vec<AudioInputDevice>, String> {
    let host = cpal::default_host();
    let mut devices = Vec::new();

    for device in host
        .input_devices()
        .map_err(|e| format!("Failed to list input devices: {}", e))?
    {
        if device.default_input_config().is_ok() {
            if let Ok(name) = device.name() {
                if !devices.iter().any(|d: &AudioInputDevice| d.name == name) {
                    devices.push(AudioInputDevice { name });
                }
            }
        }
    }

    devices.sort_by_key(|d| d.name.to_lowercase());
    Ok(devices)
}

pub fn default_input_device_name() -> Option<String> {
    let host = cpal::default_host();
    host.default_input_device()?.name().ok()
}

/// Briefly open and tear down an input stream to trigger the macOS microphone
/// permission prompt when access has not yet been requested.
///
/// Building and starting a Core Audio input stream is what actually surfaces the
/// system TCC prompt, so this reuses the real capture path rather than dead-ending
/// the user into System Settings. It writes no file and keeps the stream alive
/// only long enough for the OS to register the request.
pub fn probe_input_permission() -> Result<(), String> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or_else(|| "No audio input device found".to_string())?;
    let config = device
        .default_input_config()
        .map_err(|e| format!("Failed to get input config: {}", e))?;

    let err_fn = |_err| {};
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device.build_input_stream(
            &config.into(),
            move |_: &[f32], _: &cpal::InputCallbackInfo| {},
            err_fn,
            None,
        ),
        cpal::SampleFormat::I16 => device.build_input_stream(
            &config.into(),
            move |_: &[i16], _: &cpal::InputCallbackInfo| {},
            err_fn,
            None,
        ),
        other => return Err(format!("Unsupported sample format: {:?}", other)),
    }
    .map_err(|e| format!("Failed to build audio stream: {}", e))?;

    stream
        .play()
        .map_err(|e| format!("Failed to start audio stream: {}", e))?;
    std::thread::sleep(Duration::from_millis(120));
    drop(stream);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peak_of_empty_buffer_is_zero() {
        assert_eq!(buffer_peak_f32(&[]), 0.0);
        assert_eq!(buffer_peak_i16(&[]), 0.0);
    }

    #[test]
    fn peak_f32_takes_largest_magnitude() {
        assert_eq!(buffer_peak_f32(&[0.1, -0.7, 0.3]), 0.7);
    }

    #[test]
    fn peak_i16_normalizes_to_unit_range() {
        assert_eq!(
            buffer_peak_i16(&[0, i16::MAX, -100]),
            i16::MAX as f32 / 32768.0
        );
        assert!(buffer_peak_i16(&[i16::MIN]) <= 1.0);
    }

    #[test]
    fn quantize_level_maps_unit_range_to_0_100() {
        assert_eq!(quantize_level(0.0), 0);
        assert_eq!(quantize_level(0.5), 50);
        assert_eq!(quantize_level(1.0), 100);
    }

    #[test]
    fn quantize_level_clamps_out_of_range() {
        assert_eq!(quantize_level(-0.2), 0);
        assert_eq!(quantize_level(1.7), 100);
    }
}

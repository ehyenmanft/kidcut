use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

/// Streaming WAV writer that writes a placeholder header and patches RIFF/data sizes on finalize.
pub struct WavWriter {
    writer: BufWriter<File>,
    data_bytes: u64,
    channels: u16,
    sample_rate: u32,
    bits_per_sample: u16,
    is_float: bool,
    finalized: bool,
}

impl WavWriter {
    pub fn create(
        path: &Path,
        channels: u16,
        sample_rate: u32,
        bits_per_sample: u16,
        is_float: bool,
    ) -> std::io::Result<Self> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);
        let block_align = channels * (bits_per_sample / 8);
        let byte_rate = sample_rate * block_align as u32;
        let audio_format: u16 = if is_float { 3 } else { 1 };

        // Standard 44-byte RIFF/WAVE header with zeroed sizes until finalize()
        writer.write_all(b"RIFF")?;
        writer.write_all(&0u32.to_le_bytes())?;
        writer.write_all(b"WAVE")?;
        writer.write_all(b"fmt ")?;
        writer.write_all(&16u32.to_le_bytes())?;
        writer.write_all(&audio_format.to_le_bytes())?;
        writer.write_all(&channels.to_le_bytes())?;
        writer.write_all(&sample_rate.to_le_bytes())?;
        writer.write_all(&byte_rate.to_le_bytes())?;
        writer.write_all(&block_align.to_le_bytes())?;
        writer.write_all(&bits_per_sample.to_le_bytes())?;
        writer.write_all(b"data")?;
        writer.write_all(&0u32.to_le_bytes())?;

        Ok(Self {
            writer,
            data_bytes: 0,
            channels,
            sample_rate,
            bits_per_sample,
            is_float,
            finalized: false,
        })
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.writer.write_all(bytes)?;
        self.data_bytes += bytes.len() as u64;
        Ok(())
    }

    pub fn data_bytes(&self) -> u64 {
        self.data_bytes
    }

    pub fn format_summary(&self) -> (u16, u32, u16, bool) {
        (self.channels, self.sample_rate, self.bits_per_sample, self.is_float)
    }

    pub fn finalize(&mut self) -> std::io::Result<()> {
        if self.finalized {
            return Ok(());
        }
        self.writer.flush()?;
        let data_size = self.data_bytes.min(u32::MAX as u64) as u32;
        let riff_size = data_size.saturating_add(36);
        self.writer.seek(SeekFrom::Start(4))?;
        self.writer.write_all(&riff_size.to_le_bytes())?;
        self.writer.seek(SeekFrom::Start(40))?;
        self.writer.write_all(&data_size.to_le_bytes())?;
        self.writer.flush()?;
        self.finalized = true;
        Ok(())
    }
}

impl Drop for WavWriter {
    fn drop(&mut self) {
        let _ = self.finalize();
    }
}

/// Handle to a running WASAPI capture thread (system loopback or microphone).
pub struct WasapiHandle {
    stop_flag: Arc<AtomicBool>,
    error: Arc<Mutex<Option<String>>>,
    output_path: PathBuf,
    join: Option<JoinHandle<()>>,
}

impl WasapiHandle {
    pub fn output_path(&self) -> &Path {
        &self.output_path
    }

    pub fn last_error(&self) -> Option<String> {
        self.error.lock().ok().and_then(|e| e.clone())
    }

    pub fn stop(mut self) -> (PathBuf, Option<String>) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
        let err = self.last_error();
        (self.output_path, err)
    }
}

/// Starts a background WASAPI capture session writing to `output_path`.
/// When `loopback` is true, captures the default render endpoint (system audio).
/// When `loopback` is false, captures the default capture endpoint (microphone).
pub fn start_capture(output_path: PathBuf, loopback: bool) -> WasapiHandle {
    let stop_flag = Arc::new(AtomicBool::new(false));
    let error = Arc::new(Mutex::new(None));
    let stop_c = Arc::clone(&stop_flag);
    let err_c = Arc::clone(&error);
    let out_c = output_path.clone();

    let join = thread::spawn(move || {
        let res = run_capture_loop(&out_c, loopback, &stop_c);
        if let Err(msg) = res {
            if let Ok(mut slot) = err_c.lock() {
                *slot = Some(msg);
            }
        }
    });

    WasapiHandle {
        stop_flag,
        error,
        output_path,
        join: Some(join),
    }
}

#[cfg(windows)]
fn run_capture_loop(
    output_path: &Path,
    loopback: bool,
    stop_flag: &AtomicBool,
) -> Result<(), String> {
    use windows::Win32::Media::Audio::{
        eCapture, eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
        MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
        AUDCLNT_STREAMFLAGS_LOOPBACK,
    };
    const WAVE_FORMAT_IEEE_FLOAT: u16 = 0x0003;
    const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_MULTITHREADED,
    };

    unsafe {
        let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
        let did_init = hr.is_ok();

        let result = (|| -> Result<(), String> {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .map_err(|e| format!("MMDeviceEnumerator: {e}"))?;

            let data_flow = if loopback { eRender } else { eCapture };
            let device = enumerator
                .GetDefaultAudioEndpoint(data_flow, eConsole)
                .map_err(|e| format!("GetDefaultAudioEndpoint: {e}"))?;

            let audio_client: IAudioClient = device
                .Activate(CLSCTX_ALL, None)
                .map_err(|e| format!("Activate IAudioClient: {e}"))?;

            let mix_ptr = audio_client
                .GetMixFormat()
                .map_err(|e| format!("GetMixFormat: {e}"))?;
            let fmt = &*mix_ptr;
            let channels = fmt.nChannels;
            let sample_rate = fmt.nSamplesPerSec;
            let bits_per_sample = fmt.wBitsPerSample;
            let block_align = fmt.nBlockAlign as usize;
            let is_float = fmt.wFormatTag == WAVE_FORMAT_IEEE_FLOAT as u16
                || (fmt.wFormatTag == WAVE_FORMAT_EXTENSIBLE as u16 && bits_per_sample == 32);

            let stream_flags = if loopback {
                AUDCLNT_STREAMFLAGS_LOOPBACK
            } else {
                0
            };

            // 100 ms buffer duration (in 100-ns units)
            let hns_buffer_duration: i64 = 1_000_000;
            audio_client
                .Initialize(
                    AUDCLNT_SHAREMODE_SHARED,
                    stream_flags,
                    hns_buffer_duration,
                    0,
                    mix_ptr,
                    None,
                )
                .map_err(|e| format!("IAudioClient::Initialize: {e}"))?;

            CoTaskMemFree(Some(mix_ptr as *const _));

            let capture_client: IAudioCaptureClient = audio_client
                .GetService()
                .map_err(|e| format!("GetService IAudioCaptureClient: {e}"))?;

            let mut wav = WavWriter::create(
                output_path,
                channels,
                sample_rate,
                bits_per_sample,
                is_float,
            )
            .map_err(|e| format!("WavWriter::create: {e}"))?;

            audio_client
                .Start()
                .map_err(|e| format!("IAudioClient::Start: {e}"))?;

            let mut silence_buf = vec![0u8; 4096];
            while !stop_flag.load(Ordering::Relaxed) {
                thread::sleep(std::time::Duration::from_millis(10));
                loop {
                    let packet_frames = match capture_client.GetNextPacketSize() {
                        Ok(n) => n,
                        Err(_) => break,
                    };
                    if packet_frames == 0 {
                        break;
                    }
                    let mut data_ptr = std::ptr::null_mut();
                    let mut frames_to_read = 0u32;
                    let mut flags = 0u32;
                    if capture_client
                        .GetBuffer(&mut data_ptr, &mut frames_to_read, &mut flags, None, None)
                        .is_err()
                    {
                        break;
                    }
                    let byte_count = frames_to_read as usize * block_align;
                    if byte_count > 0 {
                        if (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 || data_ptr.is_null() {
                            if silence_buf.len() < byte_count {
                                silence_buf.resize(byte_count, 0);
                            }
                            let _ = wav.write_bytes(&silence_buf[..byte_count]);
                        } else {
                            let slice = std::slice::from_raw_parts(data_ptr, byte_count);
                            let _ = wav.write_bytes(slice);
                        }
                    }
                    let _ = capture_client.ReleaseBuffer(frames_to_read);
                }
            }

            let _ = audio_client.Stop();
            wav.finalize().map_err(|e| format!("WavWriter::finalize: {e}"))?;
            Ok(())
        })();

        if did_init {
            CoUninitialize();
        }
        result
    }
}

#[cfg(not(windows))]
fn run_capture_loop(
    _output_path: &Path,
    _loopback: bool,
    _stop_flag: &AtomicBool,
) -> Result<(), String> {
    Err("Captura WASAPI disponible solo en Windows.".to_string())
}


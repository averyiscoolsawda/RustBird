const DING: &[u8] = include_bytes!("../assets/ding.wav");

#[cfg(windows)]
pub fn score_chime() -> impl Fn() {
    use winapi::um::playsoundapi::{PlaySoundA, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

    || unsafe {
        PlaySoundA(
            DING.as_ptr().cast(),
            std::ptr::null_mut(),
            SND_ASYNC | SND_MEMORY | SND_NODEFAULT,
        );
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn score_chime() -> impl Fn() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use tinyaudio::{run_output_device, OutputDeviceParameters};

    static TRIGGER: AtomicBool = AtomicBool::new(false);
    let params = OutputDeviceParameters {
        sample_rate: 22_050,
        channels_count: 1,
        channel_sample_count: 256,
    };
    let mut remaining: &[u8] = &[];
    let device = run_output_device(params, move |buffer| {
        if TRIGGER.swap(false, Ordering::Relaxed) {
            remaining = &DING[44..];
        }
        let count = buffer.len().min(remaining.len() / 2);
        let (samples, rest) = remaining.split_at(count * 2);
        remaining = rest;
        for (out, sample) in buffer.iter_mut().zip(samples.chunks_exact(2)) {
            *out = i16::from_le_bytes([sample[0], sample[1]]) as f32 / 32768.0;
        }
        buffer[count..].fill(0.0);
    });
    move || {
        if device.is_ok() {
            TRIGGER.store(true, Ordering::Relaxed);
        }
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn score_chime() -> impl Fn() {
    || {}
}

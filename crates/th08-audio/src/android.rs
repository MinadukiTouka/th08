//! Android output through miniaudio: the native device calls back into the existing mixer.

use std::ffi::c_void;
use std::sync::{Arc, Mutex};

use anyhow::{Result, bail};

use super::{Mixer, Stats, lock, render_guarded};

type FillFn = unsafe extern "C" fn(*mut c_void, *mut f32, u32, u32);

unsafe extern "C" {
    fn th08_miniaudio_start(
        sample_rate: u32,
        channels: u32,
        period_frames: u32,
        fill: FillFn,
        user: *mut c_void,
    ) -> *mut c_void;
    fn th08_miniaudio_stop(handle: *mut c_void);
}

struct Callback {
    mixer: Arc<Mutex<Mixer>>,
    stats: Arc<Stats>,
}

unsafe extern "C" fn fill(user: *mut c_void, out: *mut f32, frames: u32, channels: u32) {
    // SAFETY: the pointer is the Box<Callback> owned by Stream below, alive until th08_miniaudio_stop returns.
    let callback = unsafe { &*(user.cast::<Callback>()) };
    let len = frames as usize * channels as usize;
    // SAFETY: miniaudio hands a buffer of frames × channels f32 samples for this callback.
    let out = unsafe { std::slice::from_raw_parts_mut(out, len) };
    callback.stats.on_callback(u64::from(frames));
    render_guarded(&callback.mixer, out, channels as usize);
}

// One native miniaudio device; dropping it stops the callback thread before the Box<Callback> is freed.
pub struct Stream {
    handle: *mut c_void,
    _callback: Box<Callback>,
}

impl Stream {
    pub fn play(&self) -> Result<()> {
        Ok(())
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        // SAFETY: handle comes from th08_miniaudio_start and is stopped exactly once here.
        unsafe { th08_miniaudio_stop(self.handle) };
    }
}

pub(super) fn open_stream(
    mixer: Arc<Mutex<Mixer>>,
    _lost: Arc<std::sync::atomic::AtomicBool>,
    stats: Arc<Stats>,
    _buffer: Option<u32>,
) -> Result<Stream> {
    // Android's native mix is 48 kHz; the mixer resamples BGM and SE itself. OpenSL ES buffers 10 ms.
    let rate = 48_000;
    let channels = 2;
    let period = 480;
    lock(&mixer).out_rate = f64::from(rate);
    stats
        .rate
        .store(u64::from(rate), std::sync::atomic::Ordering::Relaxed);
    let mut callback = Box::new(Callback { mixer, stats });
    let user = (&mut *callback as *mut Callback).cast::<c_void>();
    // SAFETY: callback lives in the Box until the returned Stream is dropped.
    let handle = unsafe { th08_miniaudio_start(rate, channels, period, fill, user) };
    if handle.is_null() {
        bail!("miniaudio: no output device (OpenSL ES unavailable)");
    }
    log::info!("audio: miniaudio OpenSL ES {rate} Hz × {channels}, {period}-frame callback");
    Ok(Stream {
        handle,
        _callback: callback,
    })
}

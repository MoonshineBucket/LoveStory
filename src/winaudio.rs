//! Owns WinMM devices and their in-flight buffers. Nothing touches system volume.
use crate::score::{self, RATE};
use std::mem::{self, size_of};

#[repr(C, packed)]
struct Format {
    tag: u16,
    channels: u16,
    rate: u32,
    bytes_per_second: u32,
    block_align: u16,
    bits: u16,
    extra: u16,
}

#[repr(C)]
struct Header {
    data: *mut i16,
    length: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: *mut Header,
    reserved: usize,
}

#[link(name = "winmm")]
extern "system" {
    fn waveOutOpen(
        h: *mut usize,
        device: u32,
        format: *const Format,
        cb: usize,
        user: usize,
        flags: u32,
    ) -> u32;
    fn waveOutPrepareHeader(h: usize, p: *mut Header, size: u32) -> u32;
    fn waveOutWrite(h: usize, p: *mut Header, size: u32) -> u32;
    fn waveOutUnprepareHeader(h: usize, p: *mut Header, size: u32) -> u32;
    fn waveOutReset(h: usize) -> u32;
    fn waveOutPause(h: usize) -> u32;
    fn waveOutRestart(h: usize) -> u32;
    fn waveOutClose(h: usize) -> u32;
}

struct Buffer {
    header: Box<Header>,
    _samples: Vec<i16>,
}
struct Device {
    handle: usize,
    buffer: Option<Buffer>,
}

impl Device {
    fn open() -> Option<Self> {
        let format = Format {
            tag: 1,
            channels: 2,
            rate: RATE as u32,
            bytes_per_second: RATE as u32 * 4,
            block_align: 4,
            bits: 16,
            extra: 0,
        };
        let mut handle = 0;
        // The format descriptor is needed only during the call. A CALLBACK_NULL device
        // does not retain or call back into Rust code.
        if unsafe { waveOutOpen(&mut handle, u32::MAX, &format, 0, 0, 0) } != 0 || handle == 0 {
            return None;
        }
        Some(Self {
            handle,
            buffer: None,
        })
    }

    fn reset(&mut self) -> bool {
        if let Some(buf) = self.buffer.as_mut() {
            // Reset first returns all queued audio. The owned allocation stays pinned by
            // this Box + Vec until WinMM confirms unprepare.
            if unsafe {
                waveOutReset(self.handle) != 0
                    || waveOutUnprepareHeader(
                        self.handle,
                        &mut *buf.header,
                        size_of::<Header>() as u32,
                    ) != 0
            } {
                return false;
            }
        }
        self.buffer = None;
        true
    }

    fn submit(&mut self, mut samples: Vec<i16>, looping: bool) -> bool {
        if !self.reset() || samples.is_empty() || samples.len() % 2 != 0 {
            return false;
        }
        let Ok(length) = u32::try_from(samples.len().saturating_mul(2)) else {
            return false;
        };
        let mut header = Box::new(Header {
            data: samples.as_mut_ptr(),
            length,
            recorded: 0,
            user: 0,
            flags: 0,
            loops: 0,
            next: std::ptr::null_mut(),
            reserved: 0,
        });
        let sz = size_of::<Header>() as u32;
        // Both pointer targets are owned, distinct heap allocations. Store them on self
        // before asynchronous submission and retain them until reset/unprepare.
        unsafe {
            if waveOutPrepareHeader(self.handle, &mut *header, sz) != 0 {
                return false;
            }
            if looping {
                // Add loop flags only after preparation; retain WinMM's PREPARED bit.
                header.flags |= 4 | 8;
                header.loops = u32::MAX;
            }
            self.buffer = Some(Buffer {
                header,
                _samples: samples,
            });
            let p = &mut *self.buffer.as_mut().unwrap().header;
            if waveOutWrite(self.handle, p, sz) != 0 {
                self.reset();
                return false;
            }
        }
        true
    }

    fn pause(&self, yes: bool) {
        unsafe {
            if yes {
                waveOutPause(self.handle);
            } else {
                waveOutRestart(self.handle);
            }
        }
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        if self.reset() {
            unsafe {
                waveOutClose(self.handle);
            }
        } else if let Some(active) = self.buffer.take() {
            // Failing drivers may still hold the pointers. On process teardown it is
            // safer to leave the OS reclaim them than to free an active buffer.
            mem::forget(active);
        }
    }
}

pub struct Sound {
    music: Option<Device>,
    cue: Option<Device>,
    muted: bool,
    playing: bool,
    quiet_test: bool,
    recent_cue: Option<(u8, std::time::Instant)>,
}

impl Sound {
    pub fn new(quiet_test: bool) -> Self {
        Self {
            music: Device::open(),
            cue: if quiet_test { None } else { Device::open() },
            muted: false,
            playing: false,
            quiet_test,
            recent_cue: None,
        }
    }

    pub fn available(&self) -> bool {
        self.music.is_some()
    }

    pub fn start(&mut self) -> bool {
        if let Some(d) = &mut self.music {
            self.playing = d.submit(
                if self.quiet_test {
                    vec![0; RATE as usize * 2]
                } else {
                    score::music()
                },
                true,
            );
        }
        self.playing
    }

    pub fn mute(&mut self, yes: bool) {
        if yes == self.muted {
            return;
        }
        self.muted = yes;
        if let Some(d) = &self.music {
            if self.playing {
                d.pause(yes);
            }
        }
        if yes {
            if let Some(d) = &mut self.cue {
                d.reset();
            }
            self.recent_cue = None;
        }
    }

    pub fn cue(&mut self, n: u8) {
        if self.muted || self.quiet_test {
            return;
        }
        // Avoid restarting a still-fresh note if the game supplies the same cue in
        // several successive updates. Replaying a note deliberately is still possible.
        let now = std::time::Instant::now();
        if self
            .recent_cue
            .is_some_and(|(note, at)| note == n && now.duration_since(at).as_millis() < 55)
        {
            return;
        }
        if let Some(d) = &mut self.cue {
            d.submit(score::cue(n), false);
            self.recent_cue = Some((n, now));
        }
    }
}

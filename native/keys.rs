//! Built-in keyboard, non-grabbing kernel mask restricted to configured trigger keys and Escape.
use std::{
    fs::{File, OpenOptions},
    io::{self, Read},
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    time::Instant,
};
extern "C" {
    fn ioctl(fd: i32, op: u64, ...) -> i32;
    pub fn fcntl(fd: i32, op: i32, ...) -> i32;
}
#[repr(C)]
struct Mask {
    kind: u32,
    size: u32,
    ptr: *const u8,
}
pub struct Keys {
    file: Option<File>,
    mask: u128,
    pub down: Option<(u16, Instant)>,
    last: Option<(u16, Instant)>,
    retry: Instant,
}
#[derive(Debug, PartialEq)]
pub enum Action {
    Hold(u16),
    Lock(u16),
    Finish,
    Cancel,
    Escape,
    None,
}
impl Keys {
    pub fn new(mask: u128) -> Self {
        Self {
            file: Self::open(mask).ok(),
            mask,
            down: None,
            last: None,
            retry: Instant::now(),
        }
    }
    fn open(bits_mask: u128) -> io::Result<File> {
        let mut file = OpenOptions::new()
            .read(true)
            .custom_flags(2048)
            .open("/dev/input/by-path/platform-i8042-serio-0-event-kbd")?;
        for (kind, bits) in [(0, 2u128), (1, bits_mask), (4, 0)] {
            let mut buf = [0u8; 96];
            buf[..16].copy_from_slice(&bits.to_le_bytes());
            let mask = Mask {
                kind,
                size: 96,
                ptr: buf.as_ptr(),
            };
            if unsafe { ioctl(file.as_raw_fd(), 0x40104593u64, &mask) } < 0 {
                return Err(io::Error::last_os_error());
            }
        }
        let mut buf = [0; 24 * 32];
        while let Ok(n) = file.read(&mut buf) {
            if n == 0 {
                break;
            }
        }
        Ok(file)
    }
    pub fn fd(&self) -> Option<i32> {
        self.file.as_ref().map(AsRawFd::as_raw_fd)
    }
    pub fn ready(&self) -> bool {
        self.file.is_some()
    }
    fn state(&self, except: u16) -> (bool, bool) {
        let mut bits = [0u8; 96];
        if let Some(f) = &self.file {
            if unsafe { ioctl(f.as_raw_fd(), 0x80604518u64, bits.as_mut_ptr()) } < 0 {
                return (false, true);
            }
        }
        let i = except as usize / 8;
        let mask = 1 << (except % 8);
        let pressed = bits[i] & mask != 0;
        bits[i] &= !mask;
        if except != 0 {
            bits[0] &= !2;
        }
        (pressed, bits.iter().any(|&v| v != 0))
    }
    pub fn clear(&self) -> bool {
        !self.state(0).1 && self.down.is_none()
    }
    pub fn reset(&mut self) {
        self.last = None;
        self.down = None
    }
    fn release(&mut self, k: u16, mode: u8) -> Action {
        let Some((key, start)) = self.down else {
            return Action::None;
        };
        if key != k {
            return Action::None;
        }
        self.down = None;
        if mode == 1 || mode == 2 {
            self.last = None;
            return Action::Finish;
        }
        if mode == 0 && start.elapsed().as_millis() < 270 {
            if let Some((prev, t)) = self.last {
                if prev == k && t.elapsed().as_millis() < 450 {
                    self.last = None;
                    return Action::Lock(k);
                }
            }
            self.last = Some((k, Instant::now()))
        }
        Action::None
    }
    pub fn poll(&mut self, mode: u8, locked: bool) -> Action {
        if self.file.is_none() {
            if self.retry.elapsed().as_secs() >= 4 {
                self.file = Self::open(self.mask).ok();
                self.retry = Instant::now()
            }
            return Action::None;
        }
        let mut a = [0; 24 * 32];
        loop {
            let n = match self.file.as_mut().unwrap().read(&mut a) {
                Ok(n) if n > 0 => n,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                _ => {
                    self.file = None;
                    self.reset();
                    return Action::Cancel;
                }
            };
            if locked {
                self.reset();
                continue;
            }
            for e in a[..n].chunks_exact(24) {
                if u16::from_ne_bytes([e[16], e[17]]) != 1 {
                    continue;
                }
                let k = u16::from_ne_bytes([e[18], e[19]]);
                let v = e[20];
                if k == 1 && v == 1 {
                    return Action::Escape;
                }
                if k >= 128 || k <= 1 || self.mask & (1u128 << k) == 0 || mode >= 3 {
                    continue;
                }
                if v == 1 && self.down.is_none() {
                    self.down = Some((k, Instant::now()))
                }
                if v == 0 {
                    let r = self.release(k, mode);
                    if r != Action::None {
                        return r;
                    }
                }
            }
        }
        if !locked {
            if let Some((k, t)) = self.down {
                let (pressed, other) = self.state(k);
                if other {
                    self.reset();
                    if mode == 1 {
                        return Action::Cancel;
                    }
                } else if !pressed {
                    return self.release(k, mode);
                } else if mode == 0
                    && t.elapsed().as_millis() >= 160
                    && !self
                        .last
                        .is_some_and(|(p, start)| p == k && start.elapsed().as_millis() < 450)
                {
                    return Action::Hold(k);
                }
            }
        }
        Action::None
    }
}
#[cfg(test)]
impl Keys {
    pub fn dummy() -> Self {
        Self {
            file: None,
            mask: crate::preferences::Bindings::default().mask(),
            down: None,
            last: None,
            retry: Instant::now() + std::time::Duration::from_secs(180),
        }
    }
}
#[test]
fn keys_test() {
    let mut x = Keys::dummy();
    x.down = Some((56, Instant::now()));
    assert_eq!(x.release(56, 0), Action::None);
    x.down = Some((56, Instant::now()));
    assert_eq!(x.release(56, 0), Action::Lock(56));
    x.down = Some((100, Instant::now()));
    assert_eq!(x.release(100, 2), Action::Finish);
    x.down = Some((56, Instant::now()));
    assert_eq!(x.release(56, 1), Action::Finish);
}

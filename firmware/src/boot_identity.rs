//! Read-only boot proof and legacy-inert request decoder; no allocator or I/O.
//! Capture facts once at boot, before PSRAM or any temporary flash mapping.
use core::fmt;

pub const CONTRACT: &str = "mapped-partition+mapped-elf+nonce/v1";
pub const FRAME_BYTES: usize = 192;
pub const TIMEOUT_MS: u32 = 1_000;
const SYNC_BYTES: u8 = 16;
const BODY_BYTES: usize = (FRAME_BYTES - SYNC_BYTES as usize) / 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ProbeError {
    Table = 1,
    NoMappedApp = 2,
    NonApp = 3,
    EmptyElfHash = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    pub offset: Option<u32>,
    pub subtype: Option<u8>,
    pub elf_sha256: Option<[u8; 32]>,
    pub table_sha256: Option<[u8; 32]>,
    /// Some(false) only for the audited ordinary flash-XiP startup caller.
    pub xip_psram: Option<bool>,
    pub probe_error: Option<ProbeError>,
}

impl Facts {
    pub const fn failed(error: ProbeError) -> Self {
        Self {
            offset: None,
            subtype: None,
            elf_sha256: None,
            table_sha256: None,
            xip_psram: None,
            probe_error: Some(error),
        }
    }
    pub fn capability(&self) -> Record<'_> {
        Record {
            facts: self,
            nonce: None,
        }
    }
    pub fn proof<'a>(&'a self, nonce: &'a [u8; 16]) -> Record<'a> {
        Record {
            facts: self,
            nonce: Some(nonce),
        }
    }
}

pub struct Record<'a> {
    facts: &'a Facts,
    nonce: Option<&'a [u8; 16]>,
}

fn hex(f: &mut fmt::Formatter<'_>, bytes: &[u8]) -> fmt::Result {
    f.write_str("\"")?;
    for byte in bytes {
        write!(f, "{byte:02x}")?;
    }
    f.write_str("\"")
}

impl fmt::Display for Record<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let p = self.facts;
        write!(f, "{{\"contract\":\"{CONTRACT}\",\"offset\":")?;
        match p.offset {
            Some(n) => write!(f, "{n}")?,
            None => f.write_str("null")?,
        }
        f.write_str(",\"subtype\":")?;
        match p.subtype {
            Some(n) => write!(f, "{n}")?,
            None => f.write_str("null")?,
        }
        f.write_str(",\"elf_sha256\":")?;
        match p.elf_sha256 {
            Some(bytes) => hex(f, &bytes)?,
            None => f.write_str("null")?,
        }
        f.write_str(",\"table_sha256\":")?;
        match p.table_sha256 {
            Some(bytes) => hex(f, &bytes)?,
            None => f.write_str("null")?,
        }
        f.write_str(",\"xip_psram\":")?;
        match p.xip_psram {
            Some(v) => write!(f, "{v}")?,
            None => f.write_str("null")?,
        }
        f.write_str(",\"probe_error\":")?;
        match p.probe_error {
            Some(e) => write!(f, "{}", e as u8)?,
            None => f.write_str("null")?,
        }
        if let Some(nonce) = self.nonce {
            f.write_str(",\"nonce\":")?;
            hex(f, nonce)?;
        }
        f.write_str("}")
    }
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// Only a nonbinary byte outside any request/quarantine reaches controls.
    Control(u8),
    Consumed,
    Nonce([u8; 16]),
}

/// Single USB receiver; bounded32B of state on Xtensa. All zero/one bytes are
/// consumed even when idle. Malformed traffic is quarantined until a quiet
/// interval, never replayed as legacy commands. One request has no side effects
/// other than delivering its nonce to the caller's read-only response printer.
pub struct Receiver {
    body: [u8; BODY_BYTES],
    last_ms: u32,
    bits: u16,
    sync: u8,
    quarantine: bool,
}

const _: () = assert!(core::mem::size_of::<Receiver>() == 32);

impl Receiver {
    pub const fn new() -> Self {
        Self {
            body: [0; BODY_BYTES],
            last_ms: 0,
            bits: 0,
            sync: 0,
            quarantine: false,
        }
    }
    fn active(&self) -> bool {
        self.sync != 0 || self.quarantine
    }
    fn reset(&mut self) {
        self.sync = 0;
        self.bits = 0;
        self.quarantine = false;
    }
    /// Call once per outer loop even when USB is idle. Wrap-safe for ordinary
    /// millisecond intervals; the caller must poll at least once per2^31ms.
    pub fn expire(&mut self, now: u32) {
        if self.active() && now.wrapping_sub(self.last_ms) >= TIMEOUT_MS {
            self.reset();
        }
    }
    pub fn feed(&mut self, byte: u8, now: u32) -> Input {
        // If the caller omitted its idle poll, consume the first late byte as
        // part of the expired fragment rather than forwarding it to controls.
        if self.active() && now.wrapping_sub(self.last_ms) >= TIMEOUT_MS {
            self.reset();
            return Input::Consumed;
        }
        if self.quarantine {
            self.last_ms = now;
            return Input::Consumed;
        }
        if byte > 1 {
            if !self.active() {
                return Input::Control(byte);
            }
            self.quarantine = true;
            self.last_ms = now;
            return Input::Consumed;
        }
        self.last_ms = now;
        if self.sync < SYNC_BYTES {
            if byte == self.sync % 2 {
                self.sync += 1;
            } else {
                self.sync = u8::from(byte == 0);
            }
            if self.sync == SYNC_BYTES {
                self.body.fill(0);
                self.bits = 0;
            }
            return Input::Consumed;
        }
        let at = usize::from(self.bits / 8);
        self.body[at] = (self.body[at] << 1) | byte;
        self.bits += 1;
        if usize::from(self.bits) != BODY_BYTES * 8 {
            return Input::Consumed;
        }
        let expected = u32::from_le_bytes(self.body[18..22].try_into().unwrap());
        if self.body[..2] != [1, 1] || crc32(&self.body[..18]) != expected {
            self.quarantine = true;
            return Input::Consumed;
        }
        let mut nonce = [0; 16];
        nonce.copy_from_slice(&self.body[2..18]);
        self.reset();
        Input::Nonce(nonce)
    }
}

/// Post-link tooling populates the descriptor AFTER the Rust initializer was
/// compiled. Read every mapped byte volatile so LLVM cannot fold its zeros.
///
/// # Safety
/// `source` must remain readable for32bytes. Native capture supplies the real
/// mapped `ESP_APP_DESC.app_elf_sha256()` accessor, never a physical bank guess.
#[inline(never)]
pub unsafe fn read_mapped_elf(source: *const u8) -> [u8; 32] {
    let mut out = [0; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = unsafe { core::ptr::read_volatile(source.add(i)) };
    }
    out
}

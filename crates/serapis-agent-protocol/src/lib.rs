//! Bingkai untuk kanal kontrol `hvc3`.
//!
//! Virtio-console adalah aliran byte, bukan aliran pesan. Tanpa bingkai, dua pesan yang
//! dikirim berdekatan akan terbaca sebagai satu pesan rusak — dan itu terjadi tepat pada
//! saat yang paling sulit didiagnosis, yaitu ketika guest sedang sibuk.
//!
//! Format: `[panjang: u32 LE][jenis: u8][payload]`, dengan `panjang` mencakup jenis dan
//! payload. Panjang maksimum adalah batas keras, bukan saran: satu frame besar tidak boleh
//! bisa menghabiskan memori host.

use std::fmt;

/// Batas keras satu frame, termasuk byte jenis.
pub const MAX_FRAME_BYTES: usize = 1024 * 1024;

/// Batas payload saja.
pub const MAX_PAYLOAD_BYTES: usize = MAX_FRAME_BYTES - 1;

/// Jenis frame. Nilainya adalah kontrak: jangan pernah dipakai ulang untuk arti lain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Kind {
    RpcRequest = 1,
    RpcResponse = 2,
    Event = 3,
    Log = 4,
    Heartbeat = 5,
}

impl Kind {
    pub fn to_u8(self) -> u8 {
        self as u8
    }

    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Kind::RpcRequest),
            2 => Some(Kind::RpcResponse),
            3 => Some(Kind::Event),
            4 => Some(Kind::Log),
            5 => Some(Kind::Heartbeat),
            _ => None,
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Kind::RpcRequest => "rpc-request",
            Kind::RpcResponse => "rpc-response",
            Kind::Event => "event",
            Kind::Log => "log",
            Kind::Heartbeat => "heartbeat",
        };
        f.write_str(name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub kind: Kind,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn new(kind: Kind, payload: impl Into<Vec<u8>>) -> Self {
        Self {
            kind,
            payload: payload.into(),
        }
    }

    pub fn heartbeat() -> Self {
        Self::new(Kind::Heartbeat, Vec::new())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EncodeError {
    PayloadTooLarge(usize),
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EncodeError::PayloadTooLarge(size) => {
                write!(f, "payload {size} byte melebihi batas {MAX_PAYLOAD_BYTES}")
            }
        }
    }
}

impl std::error::Error for EncodeError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// Buffer belum memuat satu frame penuh. Bukan kesalahan; tunggu byte berikutnya.
    Incomplete,
    /// Panjang yang dideklarasikan melebihi batas. Ini serangan atau bug, bukan kebetulan.
    Oversized { declared: u32 },
    /// Frame kosong: panjang 0 tidak mungkin berasal dari pengirim yang benar.
    Empty,
    /// Jenis tidak dikenal. Kemungkinan versi agent tidak cocok.
    UnknownKind(u8),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::Incomplete => f.write_str("frame belum lengkap"),
            DecodeError::Oversized { declared } => {
                write!(f, "panjang {declared} melebihi batas {MAX_FRAME_BYTES}")
            }
            DecodeError::Empty => f.write_str("frame kosong"),
            DecodeError::UnknownKind(value) => write!(f, "jenis frame {value} tidak dikenal"),
        }
    }
}

impl std::error::Error for DecodeError {}

pub fn encode(frame: &Frame) -> Result<Vec<u8>, EncodeError> {
    if frame.payload.len() > MAX_PAYLOAD_BYTES {
        return Err(EncodeError::PayloadTooLarge(frame.payload.len()));
    }
    let length = 1 + frame.payload.len();
    let mut out = Vec::with_capacity(4 + length);
    // Aman: `length` ≤ 1 MiB, jauh di bawah u32::MAX.
    out.extend_from_slice(&(length as u32).to_le_bytes());
    out.push(frame.kind.to_u8());
    out.extend_from_slice(&frame.payload);
    Ok(out)
}

/// Mengurai satu frame dari awal `buffer`.
///
/// Mengembalikan frame dan jumlah byte yang terpakai, sehingga sisa buffer bisa dipakai
/// untuk frame berikutnya tanpa menyalin.
pub fn decode(buffer: &[u8]) -> Result<(Frame, usize), DecodeError> {
    let Some(header) = buffer.get(0..4) else {
        return Err(DecodeError::Incomplete);
    };
    let declared = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);

    if declared == 0 {
        return Err(DecodeError::Empty);
    }
    if declared as usize > MAX_FRAME_BYTES {
        return Err(DecodeError::Oversized { declared });
    }

    let total = 4 + declared as usize;
    if buffer.len() < total {
        return Err(DecodeError::Incomplete);
    }

    let kind = Kind::from_u8(buffer[4]).ok_or(DecodeError::UnknownKind(buffer[4]))?;
    let payload = buffer[5..total].to_vec();
    Ok((Frame { kind, payload }, total))
}

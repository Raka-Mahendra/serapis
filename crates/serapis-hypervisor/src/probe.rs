//! Klasifikasi kegagalan jalur GPU.
//!
//! "gfxstream tidak jalan" adalah diagnosis yang tidak bisa ditindaklanjuti. Empat
//! kegagalan di bawah punya biaya perbaikan yang berbeda dan harus dibedakan sebelum
//! keputusan M0 diambil (riset penutupan pertanyaan terbuka §1).
//!
//! Modul ini hanya membaca bukti yang sudah dikumpulkan; ia tidak menjalankan apa pun.

use std::fmt;

/// Hasil yang mungkin dari satu percobaan peluncuran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hypothesis {
    /// A — konteks rutabaga/gfxstream gagal dibuat sebelum guest boot.
    ContextInit,
    /// B — konteks dibuat, tetapi pemetaan memori bersama gagal.
    SharedMemory,
    /// C — guest render normal dan `screencap` benar, tetapi jendela host kosong.
    Present,
    /// D — semuanya jalan, fps terlalu rendah untuk dipakai.
    Performance,
    /// Tidak ada kegagalan GPU yang terdeteksi.
    Ok,
    /// Guest gagal boot tanpa jejak GPU. Bukan urusan modul ini.
    NotGpu,
}

impl Hypothesis {
    pub fn as_str(self) -> &'static str {
        match self {
            Hypothesis::ContextInit => "A-konteks",
            Hypothesis::SharedMemory => "B-memori-bersama",
            Hypothesis::Present => "C-present",
            Hypothesis::Performance => "D-performa",
            Hypothesis::Ok => "lulus",
            Hypothesis::NotGpu => "bukan-gpu",
        }
    }

    /// Tindakan berikutnya. Sengaja berupa satu kalimat, bukan daftar.
    pub fn advice(self) -> &'static str {
        match self {
            Hypothesis::ContextInit => {
                "Periksa fitur rutabaga di build crosvm; bila konteks tidak bisa dibuat di WHPX, jalankan kriteria mati M0."
            }
            Hypothesis::SharedMemory => {
                "Kegagalan ada di pemetaan memori, bukan di grafis. Uji dengan --shared-dir dimatikan dan memori lebih kecil."
            }
            Hypothesis::Present => {
                "Guest sudah benar. Perbaiki jalur present ke jendela host; jangan menyentuh guest."
            }
            Hypothesis::Performance => {
                "Fungsional lulus. Catat p50/p95 fps lalu putuskan apakah Windows tetap target v1."
            }
            Hypothesis::Ok => "Lanjut ke pengukuran latensi input-ke-frame.",
            Hypothesis::NotGpu => {
                "Baca serial.log: kegagalan sebelum GPU. Perbaiki boot dulu, jangan menyimpulkan apa pun soal gfxstream."
            }
        }
    }
}

impl fmt::Display for Hypothesis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Bukti satu percobaan. Semua bidang wajib diisi; nilai default berarti "belum diukur"
/// dan harus dibedakan dari "diukur, hasilnya nol".
#[derive(Debug, Clone, Default)]
pub struct Evidence<'a> {
    /// Isi log crosvm, apa adanya.
    pub log: &'a str,
    /// `sys.boot_completed` terlihat di kanal event.
    pub guest_booted: bool,
    /// `screencap` menghasilkan gambar yang tidak seluruhnya hitam.
    pub screenshot_nonblank: bool,
    /// Jumlah frame yang benar-benar sampai ke jendela host.
    pub window_frames: u32,
    /// fps terukur pada app GLES referensi, bila ada.
    pub fps: Option<f32>,
}

impl Evidence<'_> {
    /// Ambang D. Satu angka, di satu tempat, supaya tidak bisa disesuaikan setelah
    /// angkanya terlihat.
    pub const MIN_USABLE_FPS: f32 = 15.0;
}

/// Putusan beserta baris log yang mendasarinya. Baris disimpan agar putusan bisa
/// diperiksa ulang tanpa menjalankan VM lagi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub hypothesis: Hypothesis,
    pub evidence: Vec<String>,
}

impl Verdict {
    pub fn is_pass(&self) -> bool {
        self.hypothesis == Hypothesis::Ok
    }
}

/// Urutan pemeriksaan adalah bagian dari kontrak: kegagalan yang lebih awal menutupi
/// yang lebih akhir. Konteks yang gagal tidak boleh dilaporkan sebagai masalah present.
pub fn assess(evidence: &Evidence<'_>) -> Verdict {
    if !evidence.guest_booted {
        if let Some(line) = first_error_line(evidence.log, &CONTEXT_MARKERS) {
            return Verdict {
                hypothesis: Hypothesis::ContextInit,
                evidence: vec![line],
            };
        }
        if let Some(line) = first_error_line(evidence.log, &MAPPING_MARKERS) {
            return Verdict {
                hypothesis: Hypothesis::SharedMemory,
                evidence: vec![line],
            };
        }
        return Verdict {
            hypothesis: Hypothesis::NotGpu,
            evidence: vec!["guest tidak boot dan tidak ada jejak kegagalan GPU".to_owned()],
        };
    }

    if !evidence.screenshot_nonblank {
        return Verdict {
            hypothesis: Hypothesis::NotGpu,
            evidence: vec!["guest boot tetapi layar guest kosong".to_owned()],
        };
    }

    if evidence.window_frames == 0 {
        return Verdict {
            hypothesis: Hypothesis::Present,
            evidence: vec!["screencap berisi, jendela host menerima 0 frame".to_owned()],
        };
    }

    match evidence.fps {
        Some(fps) if fps < Evidence::MIN_USABLE_FPS => Verdict {
            hypothesis: Hypothesis::Performance,
            evidence: vec![format!("fps {fps:.1} < {:.1}", Evidence::MIN_USABLE_FPS)],
        },
        _ => Verdict {
            hypothesis: Hypothesis::Ok,
            evidence: vec![format!("{} frame diterima jendela", evidence.window_frames)],
        },
    }
}

/// Apakah log guest benar-benar menunjukkan Android selesai boot.
///
/// Dipakai `serapis-m0 assess` untuk menolak klaim `--booted` yang tidak didukung
/// berkas yang diberikan. Polos "boot" tidak cukup: log gagal pun menyebut booting.
pub fn log_shows_boot(log: &str) -> bool {
    let lower = log.to_ascii_lowercase();
    const MARKERS: [&str; 3] = ["sys.boot_completed", "boot_completed=1", "surfaceflinger"];
    MARKERS.iter().any(|marker| lower.contains(marker))
}

/// Kata yang menandai konteks GPU dibuat atau gagal dibuat.
const CONTEXT_MARKERS: [&str; 4] = ["rutabaga", "gfxstream", "gpu context", "virglrenderer"];
/// Kata yang menandai pemetaan memori, bukan pembuatan konteks.
const MAPPING_MARKERS: [&str; 5] = [
    "failed to map",
    "mmap",
    "shared memory",
    "dma-buf",
    "dmabuf",
];

/// Baris pertama yang memuat penanda **dan** kata kegagalan. Penanda saja tidak cukup:
/// log sukses juga menyebut rutabaga.
fn first_error_line(log: &str, markers: &[&str]) -> Option<String> {
    log.lines()
        .map(str::trim)
        .find(|line| {
            let lower = line.to_ascii_lowercase();
            let flagged = markers.iter().any(|marker| lower.contains(marker));
            let failed = ["fail", "error", "panic", "unable", "denied"]
                .iter()
                .any(|word| lower.contains(word));
            flagged && failed
        })
        .map(str::to_owned)
}

//! WAV files of 16-bit mono samples, written as they come. The header's sizes are written again
//! every few seconds, so a file cut off by a crash or a power cut plays to near its end; [repair]
//! sets them from the file's length when a recording didn't end cleanly.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

const HEADER: u64 = 44;

fn header(rate: u32, channels: u16, data_len: u32) -> [u8; 44] {
    let block = 2 * channels as u32;
    let mut h = [0u8; 44];
    h[0..4].copy_from_slice(b"RIFF");
    h[4..8].copy_from_slice(&(36u32.saturating_add(data_len)).to_le_bytes());
    h[8..16].copy_from_slice(b"WAVEfmt ");
    h[16..20].copy_from_slice(&16u32.to_le_bytes());
    h[20..22].copy_from_slice(&1u16.to_le_bytes());
    h[22..24].copy_from_slice(&channels.to_le_bytes());
    h[24..28].copy_from_slice(&rate.to_le_bytes());
    h[28..32].copy_from_slice(&(rate * block).to_le_bytes());
    h[32..34].copy_from_slice(&(block as u16).to_le_bytes());
    h[34..36].copy_from_slice(&16u16.to_le_bytes());
    h[36..40].copy_from_slice(b"data");
    h[40..44].copy_from_slice(&data_len.to_le_bytes());
    h
}

/// A WAV file being written.
pub struct Writer {
    file: File,
    rate: u32,
    channels: u16,
    bytes: u64,
}

impl Writer {
    pub fn create(path: &Path, rate: u32) -> std::io::Result<Writer> {
        Writer::create_with(path, rate, 1)
    }

    /// The same with `channels` samples to a frame, interleaved.
    pub fn create_with(path: &Path, rate: u32, channels: u16) -> std::io::Result<Writer> {
        let mut file = File::create(path)?;
        file.write_all(&header(rate, channels, 0))?;
        Ok(Writer { file, rate, channels, bytes: 0 })
    }

    /// Little-endian 16-bit samples, as `pw-record` gives them.
    pub fn write(&mut self, pcm: &[u8]) -> std::io::Result<()> {
        self.file.write_all(pcm)?;
        self.bytes += pcm.len() as u64;
        Ok(())
    }

    /// Write the header's sizes for what's written so far, and hand the data to the disk.
    pub fn sync(&mut self) -> std::io::Result<()> {
        let len = self.bytes.min(u32::MAX as u64 - 36) as u32;
        self.file.seek(SeekFrom::Start(0))?;
        self.file.write_all(&header(self.rate, self.channels, len & !1))?;
        self.file.seek(SeekFrom::End(0))?;
        self.file.sync_data()
    }

    /// How long the file is, in seconds.
    pub fn seconds(&self) -> f64 {
        self.bytes as f64 / (self.rate as f64 * 2.0 * self.channels as f64)
    }

    pub fn finish(mut self) -> std::io::Result<()> {
        self.sync()
    }
}

/// Set a WAV file's sizes from its length. True when they were wrong and were fixed.
pub fn repair(path: &Path) -> std::io::Result<bool> {
    let mut f = std::fs::OpenOptions::new().read(true).write(true).open(path)?;
    let len = f.metadata()?.len();
    if len < HEADER {
        return Ok(false);
    }
    let mut h = [0u8; 44];
    f.read_exact(&mut h)?;
    if &h[0..4] != b"RIFF" || &h[36..40] != b"data" {
        return Ok(false);
    }
    let rate = u32::from_le_bytes([h[24], h[25], h[26], h[27]]);
    let channels = u16::from_le_bytes([h[22], h[23]]).max(1);
    let data = ((len - HEADER).min(u32::MAX as u64 - 36) as u32) & !1;
    if u32::from_le_bytes([h[40], h[41], h[42], h[43]]) == data {
        return Ok(false);
    }
    f.seek(SeekFrom::Start(0))?;
    f.write_all(&header(rate, channels, data))?;
    Ok(true)
}

/// A WAV file's length in seconds, from its header.
pub fn seconds(path: &Path) -> Option<f64> {
    let mut h = [0u8; 44];
    File::open(path).ok()?.read_exact(&mut h).ok()?;
    let rate = u32::from_le_bytes([h[24], h[25], h[26], h[27]]);
    let data = u32::from_le_bytes([h[40], h[41], h[42], h[43]]);
    let channels = u16::from_le_bytes([h[22], h[23]]).max(1);
    (rate > 0).then_some(data as f64 / (rate as f64 * 2.0 * channels as f64))
}

/// Copy `from_ms`..`to_ms` of a 16 kHz 16-bit mono file into a new WAV, for sending one stretch
/// of a recording to a transcriber. False when the stretch is empty.
pub fn slice(src: &Path, from_ms: u64, to_ms: u64, dest: &Path) -> std::io::Result<bool> {
    let (rate, pcm) = read_span(src, from_ms, to_ms)?;
    if pcm.is_empty() {
        return Ok(false);
    }
    let mut out = File::create(dest)?;
    out.write_all(&header(rate, 1, pcm.len() as u32))?;
    out.write_all(&pcm)?;
    Ok(true)
}

/// Loudness of a stretch, from 0 to 1. None when it's empty or the file isn't a WAV.
pub fn rms(src: &Path, from_ms: u64, to_ms: u64) -> Option<f32> {
    let (_, pcm) = read_span(src, from_ms, to_ms).ok()?;
    (!pcm.is_empty()).then(|| crate::record::level(&pcm).rms)
}

fn read_span(src: &Path, from_ms: u64, to_ms: u64) -> std::io::Result<(u32, Vec<u8>)> {
    let mut f = File::open(src)?;
    let mut h = [0u8; 44];
    f.read_exact(&mut h)?;
    let rate = u32::from_le_bytes([h[24], h[25], h[26], h[27]]);
    if &h[0..4] != b"RIFF" || rate == 0 {
        return Ok((rate, Vec::new()));
    }
    let data = u32::from_le_bytes([h[40], h[41], h[42], h[43]]) as u64;
    let start = (from_ms * rate as u64 / 1000) * 2;
    let end = ((to_ms * rate as u64 / 1000) * 2).min(data) & !1;
    if end <= start || start >= data {
        return Ok((rate, Vec::new()));
    }
    f.seek(SeekFrom::Start(HEADER + start))?;
    let mut pcm = vec![0u8; (end - start) as usize];
    f.read_exact(&mut pcm)?;
    Ok((rate, pcm))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("rivet-capture-wav-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d.join(name)
    }

    #[test]
    fn writes_a_whole_file() {
        let p = temp("a.wav");
        let mut w = Writer::create(&p, 16_000).unwrap();
        w.write(&[0u8; 32_000]).unwrap();
        assert!((w.seconds() - 1.0).abs() < 1e-9);
        w.finish().unwrap();
        let bytes = std::fs::read(&p).unwrap();
        assert_eq!(bytes.len(), 44 + 32_000);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(bytes[40..44].try_into().unwrap()), 32_000);
        assert_eq!(seconds(&p), Some(1.0));
        assert!(!repair(&p).unwrap());
    }

    #[test]
    fn repairs_a_file_cut_off() {
        let p = temp("b.wav");
        let mut w = Writer::create(&p, 16_000).unwrap();
        w.write(&[1u8; 3_200]).unwrap();
        w.sync().unwrap();
        w.write(&[1u8; 16_001]).unwrap();
        drop(w);
        assert_eq!(seconds(&p), Some(0.1));
        assert!(repair(&p).unwrap());
        assert_eq!(seconds(&p), Some(19_200.0 / 32_000.0));
    }

    #[test]
    fn slices_a_stretch() {
        let p = temp("c.wav");
        let mut w = Writer::create(&p, 16_000).unwrap();
        w.write(&[0u8; 32_000]).unwrap();
        w.write(&[255u8; 32_000]).unwrap();
        w.finish().unwrap();
        let dest = temp("c-slice.wav");
        assert!(slice(&p, 1000, 2000, &dest).unwrap());
        assert_eq!(seconds(&dest), Some(1.0));
        assert!(rms(&p, 0, 1000).unwrap() < 0.01);
    }
}

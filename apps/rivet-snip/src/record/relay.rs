//! Frames from one program to another at a steady rate. A shared screen sends a picture when
//! something changes, with times that can't be relied on (Softcore's all reach GStreamer the
//! same), so this program keeps the latest one and hands the encoder [FPS] a second.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::plan::FPS;

#[derive(Default)]
struct Latest {
    /// Shared with the writer, so handing it a frame copies nothing.
    frame: Arc<Vec<u8>>,
    /// The reading program has stopped sending.
    ended: bool,
}

pub struct Relay {
    reader: Child,
    pub encoder: Child,
    stop: Arc<AtomicBool>,
    writer: Option<JoinHandle<()>>,
}

/// The bytes in an NV12 picture of even size, with GStreamer's rows of a multiple of four.
pub fn nv12_len(w: u32, h: u32) -> usize {
    let row = (w as usize + 3) & !3;
    row * h as usize * 3 / 2
}

impl Relay {
    /// Start both, with `reader`'s output being frames of `len` bytes. Waits for the first one;
    /// the error is why none came.
    pub fn start(mut reader: Command, mut encoder: Command, len: usize, log: &Path) -> Result<Relay, String> {
        let file = std::fs::File::create(log).map_err(|e| e.to_string())?;
        let copy = || file.try_clone().map_err(|e| e.to_string());
        // Groups of their own: Ctrl+C in a terminal reaches this program only.
        use std::os::unix::process::CommandExt;
        let mut encoder = encoder.stdin(Stdio::piped()).stdout(copy()?).stderr(copy()?).process_group(0).spawn().map_err(|e| e.to_string())?;
        let mut reader = match reader.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(copy()?).process_group(0).spawn() {
            Ok(r) => r,
            Err(e) => {
                let _ = encoder.kill();
                let _ = encoder.wait();
                return Err(e.to_string());
            }
        };
        let latest = Arc::new(Mutex::new(Latest::default()));
        let mut frames = reader.stdout.take().ok_or("no picture pipe")?;
        let kept = latest.clone();
        std::thread::spawn(move || {
            let mut next = vec![0u8; len];
            while frames.read_exact(&mut next).is_ok() {
                let Ok(mut l) = kept.lock() else { break };
                let old = std::mem::replace(&mut l.frame, Arc::new(next));
                drop(l);
                // The last frame's memory, unless the writer still has it.
                next = Arc::try_unwrap(old).unwrap_or_default();
                next.resize(len, 0);
            }
            if let Ok(mut l) = kept.lock() {
                l.ended = true;
            }
        });
        let stop = Arc::new(AtomicBool::new(false));
        let pipe = encoder.stdin.take().ok_or("no encoder pipe")?;
        let (shared, halt) = (latest.clone(), stop.clone());
        let writer = std::thread::spawn(move || write(pipe, &shared, &halt));
        let mut relay = Relay { reader, encoder, stop, writer: Some(writer) };
        let limit = Instant::now() + Duration::from_secs(8);
        loop {
            let (have, ended) = latest.lock().map(|l| (!l.frame.is_empty(), l.ended)).unwrap_or((false, true));
            let gone = !matches!(relay.encoder.try_wait(), Ok(None));
            if have && !ended && !gone {
                break;
            }
            if ended || gone || Instant::now() > limit {
                relay.kill();
                return Err(last_line(log));
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        // An encoder that can't run says so as soon as it has a picture.
        let settle = Instant::now() + Duration::from_millis(1200);
        while Instant::now() < settle {
            if !matches!(relay.encoder.try_wait(), Ok(None)) {
                relay.kill();
                return Err(last_line(log));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Ok(relay)
    }

    /// Stop sending pictures, which lets the encoder finish its file.
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    /// After [Relay::stop]: wait for the file, and stop what's left.
    pub fn finish(&mut self) {
        self.stop();
        if let Some(w) = self.writer.take() {
            let _ = w.join();
        }
        let limit = Instant::now() + Duration::from_secs(30);
        while matches!(self.encoder.try_wait(), Ok(None)) && Instant::now() < limit {
            std::thread::sleep(Duration::from_millis(20));
        }
        self.kill();
    }

    fn kill(&mut self) {
        self.stop();
        for child in [&mut self.reader, &mut self.encoder] {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for Relay {
    fn drop(&mut self) {
        self.kill();
    }
}

/// Hand the encoder the latest frame [FPS] times a second, by the clock: one that falls behind
/// gets the frame again until it has caught up, so the video is as long as the recording.
fn write(mut pipe: impl Write, latest: &Mutex<Latest>, stop: &AtomicBool) {
    let mut started = None;
    let mut sent = 0u64;
    while !stop.load(Ordering::SeqCst) {
        let (frame, ended) = match latest.lock() {
            Ok(l) => (l.frame.clone(), l.ended),
            Err(_) => break,
        };
        if ended {
            break;
        }
        if !frame.is_empty() {
            let from = *started.get_or_insert_with(Instant::now);
            let due = (from.elapsed().as_secs_f64() * FPS as f64) as u64 + 1;
            while sent < due && !stop.load(Ordering::SeqCst) {
                if pipe.write_all(&frame).is_err() {
                    return;
                }
                sent += 1;
            }
        }
        std::thread::sleep(Duration::from_millis(1000 / FPS as u64 / 2));
    }
}

/// The last thing either program said.
fn last_line(log: &Path) -> String {
    let text = std::fs::read_to_string(log).unwrap_or_default();
    text.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or("GStreamer").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_a_multiple_of_four() {
        assert_eq!(nv12_len(1280, 800), 1_536_000);
        assert_eq!(nv12_len(1366, 768), 1368 * 768 * 3 / 2);
    }

    /// A reader that sends one still picture makes a second's worth of frames in a second.
    #[test]
    fn a_still_picture_keeps_coming() {
        let dir = std::env::temp_dir().join(format!("rivet-snip-relay-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.join("out");
        let mut reader = Command::new("sh");
        reader.args(["-c", "printf abcdef; exec sleep 30"]);
        let mut encoder = Command::new("sh");
        encoder.args(["-c", "cat > \"$0\""]).arg(&out);
        // The encoder's output is the log, so it writes its file by the path given.
        let mut relay = Relay::start(reader, encoder, 6, &dir.join("log")).unwrap();
        relay.finish();
        let bytes = std::fs::read(&out).unwrap();
        // It settled for 1.2 seconds: about 36 frames.
        assert!(bytes.len() % 6 == 0 && bytes.len() >= 6 * 30, "{}", bytes.len());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

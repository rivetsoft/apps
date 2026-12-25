//! Rivet Reader reads documents in a second copy of itself: this runs the program built here
//! as that helper and talks to it as the window does.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rivet_doc::OpenError;
use rivet_doc::worker::{Job, Reply, Request, Worker};

/// A picture `w` by `h`, every pixel red, in the plainest format there is.
fn bmp(w: u32, h: u32) -> Vec<u8> {
    let row = (w * 3).div_ceil(4) * 4;
    let size = 54 + row * h;
    let mut out = b"BM".to_vec();
    out.extend(size.to_le_bytes());
    out.extend([0; 4]);
    out.extend(54u32.to_le_bytes());
    out.extend(40u32.to_le_bytes());
    out.extend(w.to_le_bytes());
    out.extend(h.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(24u16.to_le_bytes());
    out.extend([0; 24]);
    for _ in 0..h {
        let mut line = [0u8, 0, 255].repeat(w as usize);
        line.resize(row as usize, 0);
        out.extend(line);
    }
    out
}

fn next(w: &Worker) -> Reply {
    let began = Instant::now();
    loop {
        if let Some(r) = w.try_recv() {
            return r;
        }
        assert!(began.elapsed() < Duration::from_secs(60), "the helper never answered");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn open(doc: u64, path: &Path) -> Request {
    Request::Open { doc, path: path.to_path_buf(), password: None, past_limit: false }
}

#[test]
fn documents_are_read_in_a_helper() {
    let dir = std::env::temp_dir().join(format!("rivet-reader-helper-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("red.bmp"), bmp(4, 2)).unwrap();
    std::fs::write(dir.join("noise.bmp"), b"not a picture at all").unwrap();
    let w = Worker::start_apart_as(PathBuf::from(env!("CARGO_BIN_EXE_rivet-reader")), || {});

    w.send(open(1, &dir.join("red.bmp")));
    let Reply::Opened { doc: 1, result: Ok(opened) } = next(&w) else { panic!("the picture opens") };
    assert_eq!(opened.sizes, [[4.0, 2.0]]);
    let job = Job { doc: 1, page: 0, width: 8, height: 4, clip: None, dark: None, thumb: false };
    w.send(Request::Render(job.clone()));
    let Reply::Rendered { job: drawn, bitmap: Ok(b) } = next(&w) else { panic!("the page is drawn") };
    assert_eq!((drawn, b.width, b.height, b.rgba.len()), (job, 8, 4, 8 * 4 * 4));
    assert_eq!(b.rgba[..4], [255, 0, 0, 255]);

    // One that can't be read fails in words; the helper goes on to the next.
    w.send(Request::Close { doc: 1 });
    w.send(open(2, &dir.join("noise.bmp")));
    assert!(matches!(next(&w), Reply::Opened { doc: 2, result: Err(OpenError::Failed(_)) }));
    w.send(open(3, &dir.join("red.bmp")));
    assert!(matches!(next(&w), Reply::Opened { doc: 3, result: Ok(_) }));
    let _ = std::fs::remove_dir_all(&dir);
}

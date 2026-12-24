//! The stop control while recording: a tray item with the time, or a small window where no
//! panel takes a tray item.

use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use rivet_i18n::t;
use rivet_xdg::tray::{Event, Look, Pixmaps, Row, Spec, Tray};

use super::{Video, clock, stop, stopping, windows};

const STOP_ROW: i32 = 1;
const TIME_ROW: i32 = 2;

/// A red disc with a white square: stop.
fn icon() -> Pixmaps {
    [24u32, 48]
        .into_iter()
        .map(|size| {
            let c = (size as f32 - 1.0) / 2.0;
            let pixels: Vec<[u8; 4]> = (0..size * size)
                .map(|i| {
                    let (x, y) = ((i % size) as f32 - c, (i / size) as f32 - c);
                    let edge = (size as f32 / 2.0 - (x * x + y * y).sqrt()).clamp(0.0, 1.0);
                    if x.abs().max(y.abs()) < size as f32 * 0.18 { [0xff, 0xff, 0xff, 0xff] } else { [0xd9, 0x2d, 0x20, (edge * 255.0) as u8] }
                })
                .collect();
            rivet_xdg::tray::pixmap(size, &pixels)
        })
        .collect()
}

fn look(elapsed: Duration) -> Look {
    let time = t!("record-tray-time", time = clock(elapsed.as_secs_f64()));
    Look { tooltip: time.clone(), attention: false, rows: vec![Row::disabled(TIME_ROW, time), Row::Separator, Row::item(STOP_ROW, t!("record-stop"))], icon: None }
}

/// Wait until the recording is stopped. True when the video program ended by itself.
pub(super) fn wait(started: Instant, video: &mut Video) -> bool {
    let (tx, rx) = channel();
    let spec = Spec { bus_name: "io.github.ulinaaron.RivetSnip.Recording", id: "rivet-snip", title: "Rivet Snip", category: "ApplicationStatus", icon: icon(), attention_icon: icon() };
    let tray = Tray::start(spec, look(Duration::ZERO), move |e| {
        let _ = tx.send(e);
    })
    .ok()
    .filter(|t| {
        std::thread::sleep(Duration::from_millis(300));
        t.shown()
    });
    let Some(tray) = tray else {
        windows::controls(started);
        stop();
        return video.ended();
    };
    loop {
        if stopping() {
            return false;
        }
        if video.ended() {
            return true;
        }
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(Event::Activate | Event::Clicked(STOP_ROW)) => stop(),
            Ok(_) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => std::thread::sleep(Duration::from_millis(200)),
        }
        tray.show(look(started.elapsed()));
    }
}

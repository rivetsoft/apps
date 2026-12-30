//! Something a page reads and changes through the system, off the window's thread: a change
//! may wait on the password prompt for as long as the person takes.

use std::sync::mpsc::{Receiver, channel};

use eframe::egui;

type Change = Box<dyn FnOnce() -> Result<(), String> + Send>;
/// What was read, and why the change before it didn't happen.
type Got<T> = (Result<T, String>, Option<String>);

pub(super) struct Remote<T> {
    pub value: Option<T>,
    /// What the last change or reading said went wrong.
    pub error: Option<String>,
    waiting: Option<Receiver<Got<T>>>,
    read_at: f64,
}

impl<T> Default for Remote<T> {
    fn default() -> Self {
        Remote { value: None, error: None, waiting: None, read_at: f64::NEG_INFINITY }
    }
}

impl<T: Send + 'static> Remote<T> {
    /// Screenshots: a made-up reading, never replaced.
    pub fn sample(value: T) -> Self {
        Remote { value: Some(value), read_at: f64::INFINITY, ..Default::default() }
    }

    pub fn busy(&self) -> bool {
        self.waiting.is_some()
    }

    /// Each frame the page shows: take in what came back, and read again every few seconds.
    pub fn tend(&mut self, ctx: &egui::Context, read: fn() -> Result<T, String>) {
        if let Some(got) = self.waiting.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.waiting = None;
            let (read, refused) = got;
            match read {
                Ok(v) => {
                    self.value = Some(v);
                    self.error = refused;
                }
                Err(e) => self.error = refused.or(Some(e)),
            }
        }
        let now = ctx.input(|i| i.time);
        if self.waiting.is_none() && now - self.read_at > 5.0 {
            self.start(ctx, None, read);
        }
    }

    /// Make a change, then read again. A screenshot's sample is left alone.
    pub fn change(&mut self, ctx: &egui::Context, read: fn() -> Result<T, String>, change: impl FnOnce() -> Result<(), String> + Send + 'static) {
        if self.read_at.is_finite() && self.waiting.is_none() {
            self.error = None;
            self.start(ctx, Some(Box::new(change)), read);
        }
    }

    fn start(&mut self, ctx: &egui::Context, change: Option<Change>, read: fn() -> Result<T, String>) {
        let (tx, rx) = channel();
        self.waiting = Some(rx);
        self.read_at = ctx.input(|i| i.time);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let refused = change.and_then(|c| c().err());
            let _ = tx.send((read(), refused));
            ctx.request_repaint();
        });
    }
}

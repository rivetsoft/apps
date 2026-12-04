//! Clicks, scrolls, drags and keys, sent through the compositor's virtual pointer and virtual
//! keyboard, the same protocols a remote desktop uses. A place is in the screen's pixels, as in a
//! picture of it.

use std::io::Write;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_output, wl_pointer, wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, WEnum, delegate_noop};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1, zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1};
use wayland_protocols_wlr::virtual_pointer::v1::client::{zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1, zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1};

use crate::keys::{self, Press};

const BTN_LEFT: u32 = 0x110;
const BTN_RIGHT: u32 = 0x111;
const BTN_MIDDLE: u32 = 0x112;
/// A pause between steps, long enough for an app to draw a frame in between.
const STEP: Duration = Duration::from_millis(30);

#[derive(Default)]
struct Seen {
    size: Option<(u32, u32)>,
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Seen {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<wl_output::WlOutput, ()> for Seen {
    fn event(state: &mut Self, _: &wl_output::WlOutput, event: wl_output::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wl_output::Event::Mode { flags: WEnum::Value(flags), width, height, .. } = event
            && flags.contains(wl_output::Mode::Current)
        {
            state.size = Some((width.max(1) as u32, height.max(1) as u32));
        }
    }
}

delegate_noop!(Seen: ignore wl_seat::WlSeat);
delegate_noop!(Seen: ZwlrVirtualPointerManagerV1);
delegate_noop!(Seen: ZwlrVirtualPointerV1);
delegate_noop!(Seen: ZwpVirtualKeyboardManagerV1);
delegate_noop!(Seen: ZwpVirtualKeyboardV1);

/// A connection to the session, with the seat and the screen's size.
pub struct Input {
    conn: Connection,
    queue: EventQueue<Seen>,
    seen: Seen,
    seat: wl_seat::WlSeat,
    pointers: Option<ZwlrVirtualPointerManagerV1>,
    keyboards: Option<ZwpVirtualKeyboardManagerV1>,
    start: Instant,
}

impl Input {
    /// Connects to the compositor's socket.
    pub fn connect(socket: &Path) -> Result<Input, String> {
        let stream = UnixStream::connect(socket).map_err(|e| format!("The screen didn't answer ({e}). Try again; it starts once more on the next call."))?;
        let conn = Connection::from_socket(stream).map_err(|e| e.to_string())?;
        let (globals, mut queue) = registry_queue_init::<Seen>(&conn).map_err(|e| e.to_string())?;
        let qh = queue.handle();
        let seat = globals.bind::<wl_seat::WlSeat, _, _>(&qh, 1..=7, ()).map_err(|_| "The screen has no seat to send input to.".to_string())?;
        let _output = globals.bind::<wl_output::WlOutput, _, _>(&qh, 1..=4, ()).map_err(|_| "The screen has no display.".to_string())?;
        let pointers = globals.bind::<ZwlrVirtualPointerManagerV1, _, _>(&qh, 1..=2, ()).ok();
        let keyboards = globals.bind::<ZwpVirtualKeyboardManagerV1, _, _>(&qh, 1..=1, ()).ok();
        let mut seen = Seen::default();
        queue.roundtrip(&mut seen).map_err(|e| e.to_string())?;
        Ok(Input { conn, queue, seen, seat, pointers, keyboards, start: Instant::now() })
    }

    /// The screen's size in pixels.
    pub fn size(&self) -> (u32, u32) {
        self.seen.size.unwrap_or((1280, 800))
    }

    fn time(&self) -> u32 {
        self.start.elapsed().as_millis() as u32
    }

    /// Checks that a place is on the screen.
    pub fn on_screen(&self, x: i64, y: i64) -> Result<(u32, u32), String> {
        let (w, h) = self.size();
        if x < 0 || y < 0 || x >= i64::from(w) || y >= i64::from(h) {
            return Err(format!("{x},{y} is off the screen, which is {w}×{h}. Use a place in the screen picture."));
        }
        Ok((x as u32, y as u32))
    }

    fn send(&mut self) -> Result<(), String> {
        self.conn.flush().map_err(|e| e.to_string())?;
        std::thread::sleep(STEP);
        Ok(())
    }

    fn finish(&mut self) -> Result<(), String> {
        self.queue.roundtrip(&mut self.seen).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn pointer(&self) -> Result<ZwlrVirtualPointerV1, String> {
        let m = self.pointers.as_ref().ok_or("This screen takes no clicks from programs.")?;
        Ok(m.create_virtual_pointer(Some(&self.seat), &self.queue.handle(), ()))
    }

    fn move_to(&self, p: &ZwlrVirtualPointerV1, (x, y): (u32, u32)) {
        let (w, h) = self.size();
        p.motion_absolute(self.time(), x, y, w, h);
        p.frame();
    }

    fn button(&self, p: &ZwlrVirtualPointerV1, button: u32, down: bool) {
        p.button(self.time(), button, if down { wl_pointer::ButtonState::Pressed } else { wl_pointer::ButtonState::Released });
        p.frame();
    }

    /// Moves to a place and clicks `count` times.
    pub fn click(&mut self, at: (u32, u32), button: &str, count: u32) -> Result<(), String> {
        let button = button_code(button)?;
        let p = self.pointer()?;
        self.move_to(&p, at);
        self.send()?;
        for _ in 0..count.clamp(1, 3) {
            self.button(&p, button, true);
            self.conn.flush().map_err(|e| e.to_string())?;
            std::thread::sleep(Duration::from_millis(15));
            self.button(&p, button, false);
            self.send()?;
        }
        self.finish()?;
        p.destroy();
        self.finish()
    }

    /// Moves the pointer to a place, without a click: what hovering shows.
    pub fn hover(&mut self, at: (u32, u32)) -> Result<(), String> {
        let p = self.pointer()?;
        self.move_to(&p, at);
        self.send()?;
        self.finish()?;
        p.destroy();
        self.finish()
    }

    /// Scrolls at a place, in steps of a mouse wheel: `down` and `right` are positive.
    pub fn scroll(&mut self, at: (u32, u32), down: i32, right: i32) -> Result<(), String> {
        let p = self.pointer()?;
        self.move_to(&p, at);
        self.send()?;
        for (axis, steps) in [(wl_pointer::Axis::VerticalScroll, down), (wl_pointer::Axis::HorizontalScroll, right)] {
            for _ in 0..steps.unsigned_abs().min(50) {
                let one = steps.signum();
                p.axis_source(wl_pointer::AxisSource::Wheel);
                p.axis_discrete(self.time(), axis, f64::from(15 * one), one);
                p.frame();
                self.send()?;
            }
        }
        self.finish()?;
        p.destroy();
        self.finish()
    }

    /// Presses the left button at one place, moves to another in small steps, and lets go.
    pub fn drag(&mut self, from: (u32, u32), to: (u32, u32)) -> Result<(), String> {
        let p = self.pointer()?;
        self.move_to(&p, from);
        self.send()?;
        self.button(&p, BTN_LEFT, true);
        self.send()?;
        let steps = 12;
        for i in 1..=steps {
            let along = |a: u32, b: u32| (f64::from(a) + (f64::from(b) - f64::from(a)) * f64::from(i) / f64::from(steps)).round() as u32;
            self.move_to(&p, (along(from.0, to.0), along(from.1, to.1)));
            self.send()?;
        }
        self.button(&p, BTN_LEFT, false);
        self.send()?;
        self.finish()?;
        p.destroy();
        self.finish()
    }

    /// Presses keys: each press holds its modifiers, presses its key and lets go of all of them.
    pub fn keys(&mut self, presses: &[Press]) -> Result<(), String> {
        let m = self.keyboards.as_ref().ok_or("This screen takes no keys from programs.")?;
        let k = m.create_virtual_keyboard(&self.seat, &self.queue.handle(), ());
        let (text, codes) = keys::keymap(presses);
        let file = keymap_file(&text)?;
        k.keymap(1, file.as_fd(), text.len() as u32);
        self.finish()?;
        std::thread::sleep(STEP);
        let code = |sym: u32| codes.iter().find(|(s, _)| *s == sym).map(|(_, c)| *c).unwrap_or(0);
        for p in presses {
            for m in &p.mods {
                k.key(self.time(), code(*m), 1);
            }
            k.key(self.time(), code(p.key), 1);
            self.conn.flush().map_err(|e| e.to_string())?;
            std::thread::sleep(Duration::from_millis(8));
            k.key(self.time(), code(p.key), 0);
            for m in p.mods.iter().rev() {
                k.key(self.time(), code(*m), 0);
            }
            self.conn.flush().map_err(|e| e.to_string())?;
            std::thread::sleep(Duration::from_millis(8));
        }
        self.finish()?;
        std::thread::sleep(STEP);
        k.destroy();
        self.finish()
    }
}

fn button_code(name: &str) -> Result<u32, String> {
    match name {
        "left" => Ok(BTN_LEFT),
        "right" => Ok(BTN_RIGHT),
        "middle" => Ok(BTN_MIDDLE),
        other => Err(format!("{other} isn't a mouse button. Use left, right or middle.")),
    }
}

/// A person's input from the live view: one virtual pointer kept for the whole view, so a
/// button pressed in one event is let go in a later one, as dragging needs, and no pause between
/// events, since the person's own timing is already in them.
///
/// The virtual keyboard is kept too, with a keymap that already has the keys a person types
/// most and grows only when a new character comes. A new keymap makes the compositor and every
/// app compile it again, which cost two processors' worth when each typed letter brought one.
pub struct Live {
    input: Input,
    pointer: ZwlrVirtualPointerV1,
    keyboard: Option<ZwpVirtualKeyboardV1>,
    /// The keysyms in the keyboard's keymap, and each one's key.
    syms: Vec<u32>,
    codes: Vec<(u32, u32)>,
}

/// The most keys a keymap holds: key numbers stop at 255, 8 above the keymap's own.
const KEYS_MAX: usize = 240;

/// The keys a live keyboard starts with: the printable ASCII characters, the keys that edit and
/// move, and the modifiers.
fn first_keys() -> Vec<u32> {
    let mut syms: Vec<u32> = (0x20..=0x7e).collect();
    syms.extend([0xff0d, 0xff09, 0xff08, 0xff1b, 0xffff, 0xff63, 0xff50, 0xff57, 0xff55, 0xff56, 0xff51, 0xff52, 0xff53, 0xff54, 0xffe1, 0xffe3, 0xffe9, 0xffeb]);
    syms.extend(0xffbe..=0xffc9);
    syms
}

impl Live {
    pub fn connect(socket: &Path) -> Result<Live, String> {
        let input = Input::connect(socket)?;
        let pointer = input.pointer()?;
        Ok(Live { input, pointer, keyboard: None, syms: first_keys(), codes: Vec::new() })
    }

    fn sent(&mut self) -> Result<(), String> {
        self.input.conn.flush().map_err(|e| e.to_string())?;
        self.input.queue.dispatch_pending(&mut self.input.seen).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn move_to(&mut self, x: i64, y: i64) -> Result<(), String> {
        let at = self.input.on_screen(x, y)?;
        self.input.move_to(&self.pointer, at);
        self.sent()
    }

    pub fn button(&mut self, x: i64, y: i64, button: &str, down: bool) -> Result<(), String> {
        let code = button_code(button)?;
        let at = self.input.on_screen(x, y)?;
        self.input.move_to(&self.pointer, at);
        self.input.button(&self.pointer, code, down);
        self.sent()
    }

    /// Wheel steps at a place: `down` and `right` are positive.
    pub fn scroll(&mut self, x: i64, y: i64, down: i32, right: i32) -> Result<(), String> {
        let at = self.input.on_screen(x, y)?;
        self.input.move_to(&self.pointer, at);
        for (axis, steps) in [(wl_pointer::Axis::VerticalScroll, down), (wl_pointer::Axis::HorizontalScroll, right)] {
            for _ in 0..steps.unsigned_abs().min(20) {
                let one = steps.signum();
                self.pointer.axis_source(wl_pointer::AxisSource::Wheel);
                self.pointer.axis_discrete(self.input.time(), axis, f64::from(15 * one), one);
                self.pointer.frame();
            }
        }
        self.sent()
    }

    pub fn keys(&mut self, presses: &[Press]) -> Result<(), String> {
        let wanted: Vec<u32> = presses.iter().flat_map(|p| p.mods.iter().copied().chain([p.key])).collect();
        let new: Vec<u32> = wanted.iter().copied().filter(|s| !self.syms.contains(s)).collect();
        if self.keyboard.is_none() || !new.is_empty() {
            if self.syms.len() + new.len() > KEYS_MAX {
                self.syms = first_keys();
            }
            for s in new {
                if !self.syms.contains(&s) {
                    self.syms.push(s);
                }
            }
            let m = self.input.keyboards.as_ref().ok_or("This screen takes no keys from programs.")?;
            let k = self.keyboard.take().unwrap_or_else(|| m.create_virtual_keyboard(&self.input.seat, &self.input.queue.handle(), ()));
            let all: Vec<Press> = self.syms.iter().map(|s| Press { mods: Vec::new(), key: *s }).collect();
            let (text, codes) = keys::keymap(&all);
            let file = keymap_file(&text)?;
            k.keymap(1, file.as_fd(), text.len() as u32);
            self.input.finish()?;
            self.keyboard = Some(k);
            self.codes = codes;
        }
        let k = self.keyboard.as_ref().expect("made above");
        let code = |sym: u32| self.codes.iter().find(|(s, _)| *s == sym).map(|(_, c)| *c).unwrap_or(0);
        for p in presses {
            for m in &p.mods {
                k.key(self.input.time(), code(*m), 1);
            }
            k.key(self.input.time(), code(p.key), 1);
            k.key(self.input.time(), code(p.key), 0);
            for m in p.mods.iter().rev() {
                k.key(self.input.time(), code(*m), 0);
            }
            self.input.conn.flush().map_err(|e| e.to_string())?;
            std::thread::sleep(Duration::from_millis(4));
        }
        self.sent()
    }
}

/// The keymap in a file the compositor can map: written, and unlinked so only the open file is
/// left. No nul at the end: the compositor reads exactly the size it's told, and some keymap
/// readers take a nul as text and refuse the keymap.
fn keymap_file(text: &str) -> Result<std::fs::File, String> {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("rivet-computer-keymap-{}", std::process::id()));
    let mut f = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&path);
    f.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    Ok(f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_live_keyboards_first_keymap_compiles_and_fits() {
        let all: Vec<Press> = first_keys().into_iter().map(|key| Press { mods: Vec::new(), key }).collect();
        assert!(all.len() < KEYS_MAX);
        let (text, _) = crate::keys::keymap(&all);
        let context = xkbcommon::xkb::Context::new(xkbcommon::xkb::CONTEXT_NO_FLAGS);
        assert!(xkbcommon::xkb::Keymap::new_from_string(&context, text, xkbcommon::xkb::KEYMAP_FORMAT_TEXT_V1, xkbcommon::xkb::KEYMAP_COMPILE_NO_FLAGS).is_some());
    }

    #[test]
    fn a_keymap_file_holds_the_text_and_has_no_name() {
        let f = keymap_file("xkb_keymap {};").unwrap();
        let mut back = Vec::new();
        use std::io::{Read, Seek};
        let mut f = f;
        f.rewind().unwrap();
        f.read_to_end(&mut back).unwrap();
        assert_eq!(back, b"xkb_keymap {};");
        assert!(!std::env::temp_dir().join(format!("rivet-computer-keymap-{}", std::process::id())).exists());
    }
}

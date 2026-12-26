//! Talking to a running Softcore: `softcore msg …` and anything else that opens its socket
//! (`$SOFTCORE_SOCKET`).
//!
//! A request is one line, a JSON array of words (`["action","focus-workspace","2"]`); the
//! answer is one line, `{"ok": …}` or `{"error": "…"}`. `["event-stream"]` keeps the
//! connection open and sends a line whenever workspaces, windows or the focus change. What is
//! sent for workspaces, windows and outputs has the same fields as niri's, so a shell that
//! reads one reads the other.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use smithay::reexports::calloop::generic::Generic;
use smithay::reexports::calloop::{Interest, LoopHandle, Mode, PostAction};
use smithay::reexports::wayland_server::Resource;

use crate::config::Action;
use crate::state::State;

pub struct Ipc {
    path: PathBuf,
    subscribers: Vec<UnixStream>,
    /// What listeners were last told, to say only what changed.
    last: (String, String, Option<u32>),
    overview: bool,
}

impl Ipc {
    pub fn start(handle: &LoopHandle<'static, State>, wayland_socket: &str) -> Ipc {
        let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let path = dir.join(format!("softcore.{wayland_socket}.{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        match UnixListener::bind(&path) {
            Ok(listener) => {
                // The person's own programs only, wherever the socket had to go.
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
                let _ = listener.set_nonblocking(true);
                let added = handle.insert_source(Generic::new(listener, Interest::READ, Mode::Level), |_, listener, state: &mut State| {
                    while let Ok((stream, _)) = listener.accept() {
                        serve(state, stream);
                    }
                    Ok(PostAction::Continue)
                });
                if let Err(e) = added {
                    tracing::warn!("softcore msg won't work: {e}");
                }
            }
            Err(e) => tracing::warn!("softcore msg won't work: couldn't open {}: {e}", path.display()),
        }
        Ipc { path, subscribers: Vec::new(), last: Default::default(), overview: false }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Ipc {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// The longest request taken, and how long a client has to send all of it. Softcore reads a
/// request between frames, so one that never ends, or comes a byte at a time, would hold up
/// the whole screen: past either limit the client is dropped.
const MAX_REQUEST: usize = 64 * 1024;
const REQUEST_WAIT: Duration = Duration::from_millis(250);

/// A request's line, without its end, or None when it isn't all here within `wait`, is longer
/// than [MAX_REQUEST] or isn't text.
fn read_request(mut stream: &UnixStream, wait: Duration) -> Option<String> {
    let deadline = Instant::now() + wait;
    let (mut line, mut chunk) = (Vec::new(), [0u8; 4096]);
    loop {
        let left = deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
        stream.set_read_timeout(Some(left)).ok()?;
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                line.extend_from_slice(&chunk[..n]);
                if let Some(end) = line.iter().position(|b| *b == b'\n') {
                    line.truncate(end);
                    break;
                }
                if line.len() > MAX_REQUEST {
                    return None;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
    String::from_utf8(line).ok()
}

fn serve(state: &mut State, stream: UnixStream) {
    let _ = stream.set_nonblocking(false);
    let Some(line) = read_request(&stream, REQUEST_WAIT) else { return };
    let mut stream = stream;
    let args: Vec<String> = match serde_json::from_str(line.trim()) {
        Ok(a) => a,
        Err(_) => {
            let _ = writeln!(stream, "{}", json!({"error": "a request is a JSON array of words"}));
            return;
        }
    };
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    // These keep their connection: the answer comes later (when PipeWire has made the stream,
    // when the person has chosen, when the picture is saved), and the connection closing
    // means "never mind".
    match words.as_slice() {
        ["cast", "start", kind @ ("output" | "window"), target, rest @ ..] => {
            let source = match *kind {
                "output" => Some(crate::capture::Source::Output(target.to_string())),
                _ => target.parse().ok().map(crate::capture::Source::Window),
            };
            let started = match source {
                Some(s) => crate::cast::start(state, s, rest.contains(&"--cursor"), stream),
                None => Err((format!("{target:?} isn't a window's number"), stream)),
            };
            if let Err((e, mut stream)) = started {
                let _ = writeln!(stream, "{}", json!({"error": e}));
            }
            return;
        }
        ["pick-cast", rest @ ..] => {
            let value = |flag: &str| rest.iter().position(|w| *w == flag).and_then(|i| rest.get(i + 1)).copied();
            let types = value("--types").unwrap_or("output,window");
            crate::picker::open(state, types.contains("output"), types.contains("window"), value("--app").unwrap_or("").to_string(), stream);
            return;
        }
        ["pick-screenshot", "--now", file] => {
            crate::shot::take_for(state, file.into(), stream);
            return;
        }
        ["pick-screenshot", file] => {
            crate::shot::open_for(state, Some(file.into()), stream);
            return;
        }
        ["pick-color"] => {
            crate::shot::open_for(state, None, stream);
            return;
        }
        ["inhibit-idle"] => {
            crate::idle_hold::hold(state, stream);
            return;
        }
        ["app-shortcuts", app, wanted @ ..] => {
            crate::app_shortcuts::listen(state, app, wanted, stream);
            return;
        }
        _ => {}
    }
    if args.first().map(String::as_str) == Some("event-stream") {
        // What there is now, then the changes as they come.
        let first = [json!({"WorkspacesChanged": {"workspaces": workspaces(state)}}), json!({"WindowsChanged": {"windows": windows(state)}})];
        if first.iter().all(|e| writeln!(stream, "{e}").is_ok()) && stream.set_nonblocking(true).is_ok() {
            state.ipc.subscribers.push(stream);
        }
        return;
    }
    let reply = match request(state, &args) {
        Ok(v) => json!({"ok": v}),
        Err(e) => json!({"error": e}),
    };
    let _ = writeln!(stream, "{reply}");
}

fn request(state: &mut State, args: &[String]) -> Result<Value, String> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["version"] => Ok(json!(env!("CARGO_PKG_VERSION"))),
        ["outputs"] => Ok(outputs(state)),
        // The shell's surfaces, by the names `layer.NAME=` lines go by.
        ["layers"] => {
            let mut out = Vec::new();
            for o in &state.outputs {
                let map = smithay::desktop::layer_map_for_output(o);
                for l in map.layers() {
                    let g = map.layer_geometry(l).unwrap_or_default();
                    out.push(json!({"namespace": l.namespace(), "output": o.name(), "layer": format!("{:?}", l.layer()).to_lowercase(), "x": g.loc.x, "y": g.loc.y, "width": g.size.w, "height": g.size.h}));
                }
            }
            Ok(Value::Array(out))
        }
        ["workspaces"] => Ok(workspaces(state)),
        ["workspace-homes"] => Ok(workspace_homes(state)),
        ["keyboard-layouts"] => keyboard_layouts(state, None),
        ["keyboard-layout", which] => keyboard_layouts(state, Some(which)),
        ["lid"] => {
            let panels: Vec<Value> = state.outputs.iter().map(|o| o.name()).chain(state.off_outputs.iter().map(|o| o.name.clone())).filter(|n| crate::lid::is_panel(n)).map(|n| json!({"name": n, "on": state.output_named(&n).is_some()})).collect();
            Ok(json!({"closed": state.lid_closed, "off_when_docked": state.config.lid_off_when_docked, "panels": panels}))
        }
        // Displays in memory plugged in and out, and the lid, for trying what they do: only
        // with --headless, which has no real ones.
        ["debug", rest @ ..] => {
            let Some(crate::backend::Backend::Headless(mut h)) = state.backend.take() else {
                return Err("debug works only in a headless Softcore (--headless)".into());
            };
            let done = match rest {
                ["plug", name, size, about @ ..] => {
                    let word = |i: usize, or: &str| about.get(i).map_or(or.to_string(), |s| s.to_string());
                    match size.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))) {
                        Some(wh) => h.plug(state, name, wh, [word(0, "Softcore"), word(1, "Memory"), word(2, "Unknown")]),
                        None => Err(format!("{size:?} isn't WIDTHxHEIGHT")),
                    }
                }
                ["unplug", name] => h.unplug(state, name),
                ["pointer", x, y] => match (x.parse::<f64>(), y.parse::<f64>()) {
                    (Ok(x), Ok(y)) => {
                        state.backend = Some(crate::backend::Backend::Headless(h));
                        let time = smithay::backend::input::InputTime::from_millis(state.start.elapsed().as_millis() as u32);
                        state.pointer_moved((x, y).into(), time);
                        return Ok(Value::Null);
                    }
                    _ => Err(format!("{x} {y} isn't a place")),
                },
                // A key from a keyboard, by its evdev code, as sticky, slow and bounce keys see it.
                ["key", code, how @ ("press" | "release")] => match code.parse::<u32>() {
                    Ok(code) => {
                        state.backend = Some(crate::backend::Backend::Headless(h));
                        let time = smithay::backend::input::InputTime::from_millis(state.start.elapsed().as_millis() as u32);
                        state.key_from_keyboard((code + 8).into(), *how == "press", time);
                        return Ok(Value::Null);
                    }
                    Err(_) => Err(format!("{code:?} isn't a key's code")),
                },
                // A pointer's button, by its evdev code (272 is the left one).
                ["button", code, how @ ("press" | "release")] => match code.parse::<u32>() {
                    Ok(code) => {
                        state.backend = Some(crate::backend::Backend::Headless(h));
                        let time = smithay::backend::input::InputTime::from_millis(state.start.elapsed().as_millis() as u32);
                        state.pointer_button(code, if *how == "press" { smithay::backend::input::ButtonState::Pressed } else { smithay::backend::input::ButtonState::Released }, time);
                        return Ok(Value::Null);
                    }
                    Err(_) => Err(format!("{code:?} isn't a button's code")),
                },
                // Fingers on a touchscreen called NAME, and a pen on a tablet called NAME, as
                // real ones are heard: each place from 0 to 1 across and down the device, on
                // the display the settings give it.
                ["touch", name, verb @ ("down" | "move"), slot, x, y] => match (slot.parse::<u32>(), x.parse::<f64>(), y.parse::<f64>()) {
                    (Ok(slot), Ok(x), Ok(y)) => {
                        state.backend = Some(crate::backend::Backend::Headless(h));
                        let time = smithay::backend::input::InputTime::from_millis(state.start.elapsed().as_millis() as u32);
                        if state.seat.get_touch().is_none() {
                            state.seat.add_touch();
                        }
                        let Some(pos) = state.device_point(name, false, (x, y)) else { return Err("no display".into()) };
                        let slot = smithay::backend::input::TouchSlot::from(Some(slot));
                        if *verb == "down" {
                            state.touch_down(slot, pos, time);
                        } else {
                            state.touch_motion(slot, pos, time);
                        }
                        state.touch_frame();
                        return Ok(json!({"x": pos.x, "y": pos.y, "to": state.touches.going_to()}));
                    }
                    _ => Err(format!("{slot} {x} {y} isn't a finger and a place")),
                },
                ["touch", _, verb @ ("up" | "cancel"), slot @ ..] => {
                    state.backend = Some(crate::backend::Backend::Headless(h));
                    if state.seat.get_touch().is_none() {
                        state.seat.add_touch();
                    }
                    let time = smithay::backend::input::InputTime::from_millis(state.start.elapsed().as_millis() as u32);
                    match (*verb, slot.first().and_then(|s| s.parse::<u32>().ok())) {
                        ("up", Some(slot)) => state.touch_up(smithay::backend::input::TouchSlot::from(Some(slot)), time),
                        ("cancel", _) => state.touch_cancel(time),
                        _ => return Err("debug touch NAME up SLOT".into()),
                    }
                    state.touch_frame();
                    return Ok(Value::Null);
                }
                ["pen", name, rest @ ..] => {
                    state.backend = Some(crate::backend::Backend::Headless(h));
                    return debug_pen(state, name, rest);
                }
                ["pad", name, rest @ ..] => {
                    state.backend = Some(crate::backend::Backend::Headless(h));
                    return debug_pad(state, name, rest);
                }
                ["lid", "closed"] => {
                    state.backend = Some(crate::backend::Backend::Headless(h));
                    state.set_lid(true);
                    return Ok(Value::Null);
                }
                ["lid", "open"] => {
                    state.backend = Some(crate::backend::Backend::Headless(h));
                    state.set_lid(false);
                    return Ok(Value::Null);
                }
                _ => Err("debug: plug NAME WIDTHxHEIGHT [MAKE MODEL SERIAL], unplug NAME, pointer X Y, key CODE press|release, button CODE press|release, touch NAME down|move SLOT X Y, touch NAME up SLOT, touch NAME cancel, pen NAME in|eraser|move X Y [PRESSURE], pen NAME down|up|out, pen NAME button 1|2 press|release, pad NAME button N press|release, pad NAME ring|strip N VALUE|stop, pad NAME mode GROUP MODE, or lid closed|open".into()),
            };
            state.backend = Some(crate::backend::Backend::Headless(h));
            done.map(|()| Value::Null)
        }
        ["windows"] => Ok(windows(state)),
        ["session"] => Ok(crate::session::status(state)),
        ["session", what] => crate::session::ask_ipc(state, what),
        ["overview-state"] => Ok(json!({"is_open": state.overview.on})),
        ["switcher"] => {
            let sw = state.switcher.as_ref();
            Ok(json!({
                "open": sw.is_some(),
                "app": sw.is_some_and(|s| s.app),
                "selected": sw.and_then(|s| s.cards.get(s.selected).map(|c| c.id)),
                "ids": sw.map(|s| s.cards.iter().map(|c| c.id).collect::<Vec<_>>()).unwrap_or_default(),
            }))
        }
        ["focused-window"] => {
            let id = state.layout.active_window();
            Ok(windows(state).as_array().and_then(|a| a.iter().find(|w| w["id"].as_u64() == id.map(u64::from)).cloned()).unwrap_or(Value::Null))
        }
        ["focused-output"] => {
            let name = state.active_output().map(|o| o.name());
            Ok(name.and_then(|n| outputs(state).get(&n).cloned()).unwrap_or(Value::Null))
        }
        ["casts"] => Ok(crate::cast::list(state)),
        ["lock-state"] => Ok(json!({"locked": state.lock.locked, "lock_screen": state.lock.locked && state.lock_screen_alive()})),
        ["zoom"] => Ok(crate::zoom::status(state)),
        ["zoom", rest @ ..] => {
            state.do_action(Action::Zoom(crate::config::ZoomChange::parse(rest)?));
            Ok(crate::zoom::status(state))
        }
        ["cast", "stop", id] => {
            let id: u32 = id.parse().map_err(|_| format!("{id:?} isn't a cast's number"))?;
            if crate::cast::stop(state, id) { Ok(Value::Null) } else { Err(format!("no cast {id}")) }
        }
        ["screenshot", rest @ ..] => {
            state.do_action(Action::ScreenshotScreen(rest.first().map(|s| s.to_string())));
            Ok(Value::Null)
        }
        // niri's way of naming a window, which shells use to close or raise one.
        ["action", name @ ("close-window" | "focus-window"), "--id", id] => {
            let id: u32 = id.parse().map_err(|_| format!("{id:?} isn't a window's number"))?;
            let win = state.wins.get(&id).ok_or(format!("no window {id}"))?;
            if *name == "close-window" {
                if let Some(t) = win.window.toplevel() {
                    t.send_close();
                }
            } else {
                state.layout.focus_window(id);
                state.layer_focus = None;
                state.queue_redraw();
            }
            Ok(Value::Null)
        }
        ["action", rest @ ..] if !rest.is_empty() => {
            state.do_action(Action::parse(&rest.join(" "))?);
            Ok(Value::Null)
        }
        _ => Err(format!("softcore doesn't know {:?}", args.join(" "))),
    }
}

pub fn workspaces(state: &State) -> Value {
    workspaces_of(&state.layout, &|id| state.is_urgent(id))
}

/// Each workspace as niri gives it, with how it scrolls and places its windows now, and
/// what it was told itself (`own_scroll`, `own_layout`: null while it does as its display
/// does), so a panel can show both and offer the display's way back.
fn workspaces_of(layout: &crate::layout::Layout, urgent: &dyn Fn(crate::layout::WinId) -> bool) -> Value {
    let mut out = Vec::new();
    for (mi, m) in layout.mons.iter().enumerate() {
        for (wi, ws) in m.wss.iter().enumerate() {
            out.push(json!({
                "id": ws.id,
                "idx": wi + 1,
                "name": ws.name,
                "output": m.name,
                "is_urgent": ws.windows().any(urgent),
                "is_active": wi == m.active,
                "is_focused": wi == m.active && mi == layout.active_mon,
                "active_window_id": ws.active_window(),
                "scroll": if m.ws_vertical(ws, &layout.opts) { "vertical" } else { "horizontal" },
                "layout": if m.ws_floats(ws, &layout.opts) { "floating" } else { "scrolling" },
                "own_scroll": ws.scroll.map(|s| s.name()),
                "own_layout": ws.layout.map(|l| l.name()),
            }));
        }
    }
    Value::Array(out)
}

/// The keyboard's layouts (`xkb_layout=us,de`) by name and which is in use, after switching to
/// another when asked: the next, the one before, or one by its number from 0.
fn keyboard_layouts(state: &mut State, switch: Option<&str>) -> Result<Value, String> {
    use smithay::input::keyboard::Layout;
    let Some(keyboard) = state.seat.get_keyboard() else { return Err("there is no keyboard".into()) };
    if let Some(which) = switch {
        let count = keyboard.with_xkb_state(state, |context| context.xkb().lock().unwrap().layouts().count() as u32);
        let to = match which {
            "next" | "prev" => None,
            n => Some(n.parse::<u32>().ok().filter(|n| *n < count).ok_or_else(|| format!("{n:?} isn't next, prev or a layout's number below {count}"))?),
        };
        keyboard.with_xkb_state(state, |mut context| match (which, to) {
            (_, Some(n)) => context.set_layout(Layout(n)),
            ("prev", _) => context.cycle_prev_layout(),
            _ => context.cycle_next_layout(),
        });
    }
    Ok(keyboard.with_xkb_state(state, |context| {
        let xkb = context.xkb().lock().unwrap();
        let names: Vec<&str> = xkb.layouts().map(|l| xkb.layout_name(l)).collect();
        json!({"names": names, "current": xkb.active_layout().0})
    }))
}

/// Each workspace, the display it is on and the one it belongs on (by that display's make,
/// model and serial number, or its connector's name), and whether that one is connected.
pub fn workspace_homes(state: &State) -> Value {
    let mut out = Vec::new();
    for m in &state.layout.mons {
        for (wi, ws) in m.wss.iter().enumerate() {
            let home = state.layout.mons.iter().find(|h| !h.orphan && (h.ident == ws.home || h.name == ws.home));
            out.push(json!({
                "id": ws.id,
                "idx": wi + 1,
                "name": ws.name,
                "output": m.name,
                "output_identity": m.ident,
                "home": ws.home,
                "home_output": home.map(|h| h.name.clone()),
                "at_home": home.is_some_and(|h| h.name == m.name),
                "windows": ws.windows().collect::<Vec<_>>(),
            }));
        }
    }
    Value::Array(out)
}

pub fn windows(state: &State) -> Value {
    let focused = state.layout.active_window();
    // Where each window shown now is, in its display's pixels (as in a picture of that
    // display), so a program can turn a window into a place to click.
    let mut on_screen = std::collections::HashMap::new();
    for o in &state.outputs {
        let scale = o.current_scale().fractional_scale();
        for t in state.tiles(o).iter().filter(|t| !t.hidden) {
            let [x, y, width, height] = in_pixels(t.rect, scale);
            on_screen.insert(t.id, json!({"output": o.name(), "x": x, "y": y, "width": width, "height": height}));
        }
    }
    let mut ids: Vec<u32> = state.wins.keys().copied().collect();
    ids.sort_unstable();
    let mut out = Vec::new();
    for id in ids {
        let win = &state.wins[&id];
        let (title, app_id) = State::title_and_app_id(&win.window);
        let client = win.window.toplevel().and_then(|t| state.dh.get_client(t.wl_surface().id()).ok());
        let pid = client.as_ref().and_then(|c| c.get_credentials(&state.dh).ok()).map(|c| c.pid);
        let sandbox = client.as_ref().and_then(crate::sandbox::sandbox_of).map(|s| json!({"engine": s.sandbox_engine, "app_id": s.app_id, "instance_id": s.instance_id}));
        let frozen = client.as_ref().is_some_and(|c| state.freezer.frozen(&c.id()));
        let ws = state.layout.find(id).map(|(mi, wi)| state.layout.mons[mi].wss[wi].id);
        let size = win.window.geometry().size;
        let surface = win.window.toplevel().map(|t| t.wl_surface().clone());
        let content = surface.as_ref().map(|s| {
            use smithay::reexports::wayland_protocols::wp::content_type::v1::server::wp_content_type_v1::Type as ContentType;
            use smithay::wayland::content_type::ContentTypeSurfaceCachedState;
            match smithay::wayland::compositor::with_states(s, |d| *d.cached_state.get::<ContentTypeSurfaceCachedState>().current().content_type()) {
                ContentType::Photo => "photo",
                ContentType::Video => "video",
                ContentType::Game => "game",
                _ => "none",
            }
        });
        out.push(json!({
            "id": id,
            "title": title,
            "app_id": app_id,
            "pid": pid,
            "workspace_id": ws,
            "is_focused": focused == Some(id),
            "is_floating": state.layout.is_floating(id),
            "is_urgent": state.is_urgent(id),
            "layout": {
                "pos_in_scrolling_layout": state.layout.position(id).map(|(c, r)| json!([c, r])),
                "window_size": [size.w, size.h],
            },
            "on_screen": on_screen.remove(&id),
            "focus_timestamp": {"secs": win.focused_at.as_secs(), "nanos": win.focused_at.subsec_nanos()},
            "is_fullscreen": state.outputs.iter().any(|o| state.fullscreen_window(o) == Some(id)),
            "content_type": content,
            "tag": surface.as_ref().and_then(crate::window_hints::tag),
            "parent_id": win.window.toplevel().and_then(|t| t.parent()).and_then(|p| state.win_for_surface(&p)).filter(|p| *p != id),
            "wants_tearing": surface.as_ref().is_some_and(crate::tearing::wants_tearing),
            "image_description": surface.as_ref().and_then(crate::color::protocol::surface_description).map(|d| crate::color::protocol::json(&d)),
            "is_frozen": frozen,
            "sandbox": sandbox,
        }));
    }
    Value::Array(out)
}

/// A place on a display, from the layout's units to the display's pixels.
fn in_pixels(rect: crate::layout::Rect, scale: f64) -> [i32; 4] {
    let px = |v: i32| (v as f64 * scale).round() as i32;
    [px(rect.x), px(rect.y), px(rect.x + rect.w) - px(rect.x), px(rect.y + rect.h) - px(rect.y)]
}

pub fn outputs(state: &State) -> Value {
    let mut out = serde_json::Map::new();
    for o in &state.outputs {
        let props = o.physical_properties();
        use smithay::utils::Transform as T;
        let transform = match o.current_transform() {
            T::Normal => "Normal",
            T::_90 => "90",
            T::_180 => "180",
            T::_270 => "270",
            T::Flipped => "Flipped",
            T::Flipped90 => "Flipped90",
            T::Flipped180 => "Flipped180",
            T::Flipped270 => "Flipped270",
        };
        // A window on another desktop is upside down to the renderer, not to anyone else.
        let transform = if o.name() == "winit" { "Normal" } else { transform };
        let modes = o.modes();
        let geo = State::output_geometry(o);
        let (vrr, scanout, color) = match &state.backend {
            Some(crate::backend::Backend::Udev(u)) => (u.vrr(&o.name()), u.scanout(&o.name()), u.color(&o.name())),
            Some(crate::backend::Backend::Headless(h)) => (None, None, h.color(&o.name())),
            _ => (None, None, None),
        };
        out.insert(
            o.name(),
            json!({
                "name": o.name(),
                "make": props.make,
                "model": props.model,
                "serial": props.serial_number,
                "physical_size": [props.size.w, props.size.h],
                "modes": modes.iter().map(|m| json!({"width": m.size.w, "height": m.size.h, "refresh_rate": m.refresh, "is_preferred": Some(*m) == o.preferred_mode()})).collect::<Vec<_>>(),
                "current_mode": o.current_mode().and_then(|c| modes.iter().position(|m| *m == c)),
                "vrr_supported": vrr.is_some_and(|v| v.0),
                "vrr_enabled": vrr.is_some_and(|v| v.1),
                "vrr_needs_modeset": vrr.is_some_and(|v| v.2),
                "vrr_setting": state.config.outputs.iter().find(|r| r.name == o.name()).and_then(|r| r.vrr).unwrap_or_default().name(),
                "direct_scanout": scanout.is_some_and(|s| s.0),
                "drawn_late": scanout.is_some_and(|s| s.1),
                "missed_frames": scanout.map_or(0, |s| s.2),
                "tearing": scanout.is_some_and(|s| s.3),
                "torn_frames": scanout.map_or(0, |s| s.4),
                "frames": state.backend.as_ref().and_then(|b| b.frames(&o.name())).unwrap_or(0),
                "tearing_allowed": state.config.outputs.iter().find(|r| r.name == o.name()).is_some_and(|r| r.tearing),
                "sdr_white_setting": state.config.outputs.iter().find(|r| r.name == o.name()).and_then(|r| r.sdr_white).unwrap_or(state.config.sdr_white),
                "color": color,
                "power": if state.display_on(o) { "on" } else { "off" },
                "gamma": crate::gamma::json(state, &o.name()),
                "image_description": crate::color::protocol::json(&crate::color::protocol::output_description(state, o)),
                "logical": {"x": geo.loc.x, "y": geo.loc.y, "width": geo.size.w, "height": geo.size.h, "scale": o.current_scale().fractional_scale(), "transform": transform},
            }),
        );
    }
    // Plugged in and turned off: no mode in use, no place.
    for o in &state.off_outputs {
        out.insert(
            o.name.clone(),
            json!({
                "name": o.name, "make": o.make, "model": o.model, "serial": "Unknown", "physical_size": [0, 0],
                "modes": o.modes.iter().map(|(w, h, hz, own)| json!({"width": w, "height": h, "refresh_rate": hz, "is_preferred": own})).collect::<Vec<_>>(),
                "current_mode": null, "vrr_supported": false, "vrr_enabled": false, "vrr_needs_modeset": false, "logical": null,
                // Its settings, so a display turned on again keeps them.
                "vrr_setting": state.config.outputs.iter().find(|r| r.name == o.name).and_then(|r| r.vrr).unwrap_or_default().name(),
                "sdr_white_setting": state.config.outputs.iter().find(|r| r.name == o.name).and_then(|r| r.sdr_white).unwrap_or(state.config.sdr_white),
            }),
        );
    }
    Value::Object(out)
}

/// Tell whoever is listening what changed since they were last told.
pub fn notify(state: &mut State) {
    if state.ipc.subscribers.is_empty() {
        return;
    }
    let ws = workspaces(state);
    let wins = windows(state);
    let focus = state.layout.active_window();
    let (ws_text, wins_text) = (ws.to_string(), wins.to_string());
    let mut events = Vec::new();
    if ws_text != state.ipc.last.0 {
        events.push(json!({"WorkspacesChanged": {"workspaces": ws}}));
    }
    if wins_text != state.ipc.last.1 {
        events.push(json!({"WindowsChanged": {"windows": wins}}));
    }
    if focus != state.ipc.last.2 {
        events.push(json!({"WindowFocusChanged": {"id": focus}}));
    }
    if state.overview.on != state.ipc.overview {
        state.ipc.overview = state.overview.on;
        events.push(json!({"OverviewOpenedOrClosed": {"is_open": state.overview.on}}));
    }
    state.ipc.last = (ws_text, wins_text, focus);
    if events.is_empty() {
        return;
    }
    state.ipc.subscribers.retain_mut(|s| events.iter().all(|e| writeln!(s, "{e}").is_ok()));
}

/// `softcore msg [-j] WORDS…`: ask the running Softcore, print what it says.
pub fn client(args: &[String]) -> i32 {
    let json_out = args.iter().any(|a| a == "-j" || a == "--json");
    let words: Vec<&String> = args.iter().filter(|a| *a != "-j" && *a != "--json").collect();
    if words.is_empty() {
        eprintln!(
            "softcore msg: say what to ask: outputs, workspaces, workspace-homes, keyboard-layouts, keyboard-layout next|prev|NUMBER, lid, windows, session [save|restore|forget], focused-window, focused-output, action NAME, screenshot [FILE], switcher, casts, lock-state, cast start output NAME|window ID [--cursor], cast stop ID, zoom [in|out|off|toggle|set N], pick-cast [--types output,window] [--app NAME], pick-screenshot [--now] FILE, pick-color, inhibit-idle, app-shortcuts APP ID=KEYS..., event-stream, version"
        );
        return 2;
    }
    let Some(path) = std::env::var_os("SOFTCORE_SOCKET") else {
        eprintln!("softcore msg: SOFTCORE_SOCKET isn't set. Is this running under Softcore?");
        return 1;
    };
    let mut stream = match UnixStream::connect(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("softcore msg: couldn't reach Softcore at {}: {e}", Path::new(&path).display());
            return 1;
        }
    };
    if writeln!(stream, "{}", json!(words)).is_err() {
        eprintln!("softcore msg: couldn't send the request");
        return 1;
    }
    let stream_events = words[0] == "event-stream";
    // A cast, and keeping the screen awake, last as long as this connection: say the answer,
    // then stay until stopped.
    let hold = (words.len() > 1 && words[0] == "cast" && words[1] == "start") || words[0] == "inhibit-idle";
    for line in BufReader::new(stream).lines().map_while(Result::ok) {
        if stream_events {
            println!("{line}");
            continue;
        }
        let v: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        if let Some(e) = v.get("error").and_then(Value::as_str) {
            eprintln!("softcore msg: {e}");
            return 1;
        }
        match &v["ok"] {
            Value::Null => {}
            ok if json_out => println!("{ok}"),
            ok => println!("{}", serde_json::to_string_pretty(ok).unwrap_or_default()),
        }
        if !hold {
            return 0;
        }
    }
    0
}

/// A pen on a tablet called `name`, for a headless Softcore: `in X Y` brings a pen near and
/// `eraser X Y` its other end, `move X Y [PRESSURE]` moves it, `down` and `up` are its tip,
/// `button 1|2 press|release` its buttons, and `out` takes it away. Places and pressure are
/// from 0 to 1.
fn debug_pen(state: &mut State, name: &str, words: &[&str]) -> Result<Value, String> {
    use smithay::backend::input::{ButtonState, InputTime, TabletToolCapabilities, TabletToolDescriptor, TabletToolType};
    use smithay::input::tablet::{TabletDescriptor, TabletSeatTrait, tool::AxisFrame};
    let time = InputTime::from_millis(state.start.elapsed().as_millis() as u32);
    let tablet = TabletDescriptor { name: name.to_string(), usb_id: None, syspath: None };
    let tool = |tool_type| TabletToolDescriptor { tool_type, hardware_serial: 1, hardware_id_wacom: 0, capabilities: TabletToolCapabilities::PRESSURE };
    let place = |state: &State, x: &str, y: &str| match (x.parse::<f64>(), y.parse::<f64>()) {
        (Ok(x), Ok(y)) => state.device_point(name, true, (x, y)).ok_or_else(|| "no display".to_string()),
        _ => Err(format!("{x} {y} isn't a place")),
    };
    let near = state.debug_pens.iter().find(|(n, _)| n == name).map(|(_, t)| t.clone());
    match (words, near) {
        ([kind @ ("in" | "eraser"), x, y], _) => {
            let pos = place(state, x, y)?;
            let desc = tool(if *kind == "eraser" { TabletToolType::Eraser } else { TabletToolType::Pen });
            let tablets = state.seat.tablet_seat();
            if tablets.get_tablet(&tablet).is_none() {
                tablets.add_wp_tablet(&state.dh.clone(), &tablet);
            }
            state.debug_pens.retain(|(n, _)| n != name);
            state.debug_pens.push((name.to_string(), desc.clone()));
            state.pen_proximity(&tablet, &desc, pos, true, AxisFrame::default(), time);
            Ok(json!({"x": pos.x, "y": pos.y}))
        }
        ([_, ..], None) => Err(format!("no pen is near {name}: debug pen {name} in X Y first")),
        (["move", x, y, pressure @ ..], Some(desc)) => {
            let pos = place(state, x, y)?;
            let pressure = match pressure {
                [] => None,
                [p] => Some(p.parse::<f64>().map_err(|_| format!("{p} isn't a pressure"))?),
                _ => return Err("debug pen NAME move X Y [PRESSURE]".into()),
            };
            state.pen_axis(&desc, pos, AxisFrame { pressure, ..Default::default() }, time);
            Ok(json!({"x": pos.x, "y": pos.y}))
        }
        ([tip @ ("down" | "up")], Some(desc)) => {
            state.pen_tip(&desc, *tip == "down", time);
            Ok(Value::Null)
        }
        (["button", n @ ("1" | "2"), how @ ("press" | "release")], Some(desc)) => {
            let button = crate::devices::PEN_BUTTONS[(*n == "2") as usize];
            state.pen_button(&desc, button, if *how == "press" { ButtonState::Pressed } else { ButtonState::Released }, time);
            Ok(Value::Null)
        }
        (["out"], Some(desc)) => {
            let pos = state.pointer_pos;
            state.pen_proximity(&tablet, &desc, pos, false, AxisFrame::default(), time);
            state.debug_pens.retain(|(n, _)| n != name);
            Ok(Value::Null)
        }
        _ => Err("debug pen NAME in|eraser|move X Y [PRESSURE], down|up|out, or button 1|2 press|release".into()),
    }
}

/// The pad on the tablet called `name` (pads.rs): four buttons, then a ring (with three
/// modes) and a strip, each in a group of its own with two of the buttons. A ring's VALUE is
/// its angle in degrees, a strip's its place from 0 to 1; `stop` is the finger lifting.
fn debug_pad(state: &mut State, name: &str, words: &[&str]) -> Result<Value, String> {
    use crate::pads::PadInput;
    use smithay::wayland::tablet_manager::PadAxisSource;
    let time = smithay::backend::input::InputTime::from_millis(state.start.elapsed().as_millis() as u32);
    let number = |n: &str| n.parse::<u32>().map_err(|_| format!("{n} isn't a number"));
    let value = |v: &str| if v == "stop" { Ok(None) } else { v.parse::<f64>().map(Some).map_err(|_| format!("{v} isn't a value or stop")) };
    let input = match words {
        ["button", n, how @ ("press" | "release")] => PadInput::Button(number(n)?, *how == "press"),
        ["ring", n, v] => PadInput::Ring(number(n)?, value(v)?, PadAxisSource::Finger),
        ["strip", n, v] => PadInput::Strip(number(n)?, value(v)?, PadAxisSource::Finger),
        ["mode", group, mode] => {
            let handle = state.debug_pad(name);
            state.pads_follow_keyboard();
            handle.mode_switch(time.millis(), smithay::utils::SERIAL_COUNTER.next_serial(), number(group)? as usize, number(mode)?);
            return Ok(Value::Null);
        }
        _ => return Err("debug pad NAME button N press|release, ring|strip N VALUE|stop, or mode GROUP MODE".into()),
    };
    let handle = state.debug_pad(name);
    state.pad_input(&handle, input, None, time);
    Ok(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Rect;

    #[test]
    fn a_window_s_place_is_in_the_display_s_pixels() {
        assert_eq!(in_pixels(Rect::new(16, 40, 600, 720), 1.0), [16, 40, 600, 720]);
        assert_eq!(in_pixels(Rect::new(16, 40, 600, 720), 2.0), [32, 80, 1200, 1440]);
        // At 1.25 the edges land on whole pixels, and the size is between them.
        assert_eq!(in_pixels(Rect::new(3, 0, 5, 1), 1.25), [4, 0, 6, 1]);
        assert_eq!(in_pixels(Rect::new(-300, 0, 600, 400), 1.5), [-450, 0, 900, 600]);
    }

    #[test]
    fn a_workspace_says_what_it_was_told_and_what_it_does() {
        use softcore_settings::{Options, Scroll, WindowLayout};
        let mut l = crate::layout::Layout::new(Options::default());
        l.add_monitor("A", (1000, 600));
        l.add_window(1, false, None);
        let focused = |l: &crate::layout::Layout| workspaces_of(l, &|_| false).as_array().unwrap().iter().find(|w| w["is_focused"] == true).cloned().unwrap();
        let w = focused(&l);
        assert_eq!((&w["scroll"], &w["layout"], &w["own_scroll"], &w["own_layout"]), (&json!("horizontal"), &json!("scrolling"), &Value::Null, &Value::Null));
        l.set_workspace_scroll(Some(Some(Scroll::Vertical)));
        l.set_workspace_layout(Some(Some(WindowLayout::Floating)));
        let w = focused(&l);
        assert_eq!((&w["scroll"], &w["layout"], &w["own_scroll"], &w["own_layout"]), (&json!("vertical"), &json!("floating"), &json!("vertical"), &json!("floating")));
        // Back to the display's way: nothing of its own.
        l.set_workspace_scroll(Some(None));
        l.set_workspace_layout(Some(None));
        let w = focused(&l);
        assert_eq!((&w["own_scroll"], &w["own_layout"], &w["layout"]), (&Value::Null, &Value::Null, &json!("scrolling")));
        // auto is told as auto, and done the display's shape's way.
        l.set_workspace_scroll(Some(Some(Scroll::Auto)));
        let w = focused(&l);
        assert_eq!((&w["own_scroll"], &w["scroll"]), (&json!("auto"), &json!("horizontal")));
    }

    /// A client can't hold Softcore up: one that says nothing, one that sends a byte now and
    /// then, and one that never ends its line are each dropped within the wait.
    #[test]
    fn a_request_is_read_within_its_limits() {
        let wait = Duration::from_millis(200);
        let (mut theirs, ours) = UnixStream::pair().unwrap();
        writeln!(theirs, r#"["version"]"#).unwrap();
        assert_eq!(read_request(&ours, wait).as_deref(), Some(r#"["version"]"#));

        let (_silent, ours) = UnixStream::pair().unwrap();
        let start = Instant::now();
        assert_eq!(read_request(&ours, wait), None);
        assert!(start.elapsed() < Duration::from_millis(900), "{:?}", start.elapsed());

        let (mut slow, ours) = UnixStream::pair().unwrap();
        let dripping = std::thread::spawn(move || {
            for _ in 0..40 {
                if slow.write_all(b"x").is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        });
        let start = Instant::now();
        assert_eq!(read_request(&ours, wait), None);
        assert!(start.elapsed() < Duration::from_millis(900), "a slow client held the read for {:?}", start.elapsed());
        drop(ours);
        dripping.join().unwrap();

        let (mut long, ours) = UnixStream::pair().unwrap();
        let flooding = std::thread::spawn(move || {
            let block = [b'x'; 8192];
            while long.write_all(&block).is_ok() {}
        });
        assert_eq!(read_request(&ours, Duration::from_secs(5)), None);
        drop(ours);
        flooding.join().unwrap();
    }
}

//! What can record on this computer, and the command each way of recording is started with.
//! Snip links none of it: it runs GStreamer, wf-recorder or gpu-screen-recorder.

use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::capture::has;

/// Frames a second.
pub const FPS: u32 = 30;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Target {
    #[default]
    Screen,
    Window,
    Region,
}

impl Target {
    pub const ALL: [Target; 3] = [Target::Screen, Target::Window, Target::Region];

    pub fn name(self) -> &'static str {
        match self {
            Target::Screen => "screen",
            Target::Window => "window",
            Target::Region => "region",
        }
    }

    pub fn from_name(n: &str) -> Target {
        Target::ALL.into_iter().find(|t| t.name() == n).unwrap_or_default()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// H.264 and AAC.
    #[default]
    Mp4,
    /// VP9 or VP8 and Opus.
    Webm,
}

impl Kind {
    pub fn ext(self) -> &'static str {
        match self {
            Kind::Mp4 => "mp4",
            Kind::Webm => "webm",
        }
    }

    pub fn of(path: &Path) -> Kind {
        if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("webm")) { Kind::Webm } else { Kind::Mp4 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    /// GStreamer reading the screen the desktop's portal shares.
    Gst,
    /// wf-recorder, on compositors with wlr-screencopy.
    Wf,
    /// gpu-screen-recorder, which asks the portal itself.
    Gsr,
}

/// One thing to try: a program and the video encoder it is told to use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attempt {
    pub backend: Backend,
    pub encoder: &'static str,
}

/// What is installed here.
#[derive(Clone, Debug, Default)]
pub struct Tools {
    /// GStreamer's elements that are here; empty without `gst-launch-1.0`.
    pub gst: HashSet<String>,
    /// ffmpeg's encoders; empty without `ffmpeg`.
    pub ffmpeg: HashSet<String>,
    pub wf: bool,
    pub gsr: bool,
    pub slurp: bool,
    /// The desktop can share its screen (xdg-desktop-portal's ScreenCast).
    pub portal: bool,
    /// The compositor offers wlr-screencopy, which wf-recorder reads the screen with.
    pub screencopy: bool,
    /// The graphics card VA-API encodes on.
    pub render_node: Option<PathBuf>,
}

const GST_ELEMENTS: &[&str] = &[
    "pipewiresrc",
    "videoconvert",
    "videoscale",
    "videocrop",
    "rawvideoparse",
    "pngenc",
    "h264parse",
    "mp4mux",
    "webmmux",
    "qtdemux",
    "matroskademux",
    "wavparse",
    "audioconvert",
    "audioresample",
    "aacparse",
    "vah264enc",
    "vah264lpenc",
    "x264enc",
    "openh264enc",
    "vavp8enc",
    "vp8enc",
    "vp9enc",
    "fdkaacenc",
    "avenc_aac",
    "voaacenc",
    "opusenc",
];

/// What wf-recorder reads the screen with. Asked of the compositor before anything else, so a
/// compositor without it goes straight to the desktop's screen sharing.
const SCREENCOPY: &str = "zwlr_screencopy_manager_v1";

/// The elements Snip uses, from `gst-inspect-1.0`'s list (`plugin:  element: what it is`).
fn gst_elements(list: &str) -> HashSet<String> {
    list.lines().filter_map(|l| l.split(": ").nth(1)).map(str::trim).filter(|e| GST_ELEMENTS.contains(e)).map(String::from).collect()
}

/// The interfaces the Wayland compositor offers; empty off Wayland.
fn wayland_globals() -> Vec<String> {
    use wayland_client::globals::{GlobalListContents, registry_queue_init};
    use wayland_client::protocol::wl_registry::{self, WlRegistry};
    use wayland_client::{Connection, Dispatch, QueueHandle};
    struct Globals;
    impl Dispatch<WlRegistry, GlobalListContents> for Globals {
        fn event(_: &mut Self, _: &WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
    }
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        return Vec::new();
    }
    let Ok(conn) = Connection::connect_to_env() else { return Vec::new() };
    let Ok((globals, _queue)) = registry_queue_init::<Globals>(&conn) else { return Vec::new() };
    globals.contents().with_list(|list| list.iter().map(|g| g.interface.clone()).collect())
}

fn output(program: &str, args: &[&str]) -> Option<std::process::Output> {
    Command::new(program).args(args).stdin(Stdio::null()).output().ok()
}

impl Tools {
    /// Looks around. Runs a few programs, so call it off the frame.
    pub fn detect() -> Tools {
        let mut t = Tools { wf: has("wf-recorder"), gsr: has("gpu-screen-recorder"), slurp: has("slurp"), ..Tools::default() };
        if has("gst-launch-1.0")
            && has("gst-inspect-1.0")
            && let Some(o) = output("gst-inspect-1.0", &[])
        {
            t.gst = gst_elements(&String::from_utf8_lossy(&o.stdout));
        }
        if has("ffmpeg")
            && let Some(o) = output("ffmpeg", &["-hide_banner", "-encoders"])
        {
            t.ffmpeg = String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| l.split_whitespace().nth(1)).map(String::from).collect();
        }
        t.portal = rivet_xdg::portal::can_screencast();
        t.screencopy = wayland_globals().iter().any(|g| g == SCREENCOPY);
        t.render_node = (128..132).map(|n| PathBuf::from(format!("/dev/dri/renderD{n}"))).find(|p| p.exists());
        t
    }

    fn gst_has(&self, e: &str) -> bool {
        self.gst.contains(e)
    }

    /// GStreamer can read a shared screen.
    fn gst_reads(&self) -> bool {
        ["pipewiresrc", "videoconvert", "videoscale", "rawvideoparse"].iter().all(|e| self.gst_has(e))
    }

    fn gst_encoders(&self, kind: Kind) -> Vec<&'static str> {
        let (mux, list): (&str, &[&str]) = match kind {
            Kind::Mp4 => ("mp4mux", &["vah264enc", "vah264lpenc", "x264enc", "openh264enc"]),
            Kind::Webm => ("webmmux", &["vavp8enc", "vp8enc", "vp9enc"]),
        };
        if !self.gst_reads() || !self.gst_has(mux) || (kind == Kind::Mp4 && !self.gst_has("h264parse")) {
            return Vec::new();
        }
        list.iter().copied().filter(|e| self.gst_has(e) && (!e.starts_with("va") || self.render_node.is_some())).collect()
    }

    /// wf-recorder links ffmpeg's libraries, so ffmpeg's list says which encoders it has.
    /// Without the program there is no list, and each is tried.
    fn wf_encoders(&self, kind: Kind) -> Vec<&'static str> {
        let list: &[&str] = match kind {
            Kind::Mp4 => &["h264_vaapi", "libx264", "libopenh264"],
            Kind::Webm => &["vp9_vaapi", "vp8_vaapi", "libvpx", "libvpx-vp9"],
        };
        list.iter().copied().filter(|e| (self.ffmpeg.is_empty() || self.ffmpeg.contains(*e)) && (!e.ends_with("_vaapi") || self.render_node.is_some())).collect()
    }

    /// The ways to record `target`, best first. Each is tried until one starts.
    pub fn attempts(&self, target: Target, kind: Kind) -> Vec<Attempt> {
        let gst = || if self.portal { self.gst_encoders(kind) } else { Vec::new() }.into_iter().map(|encoder| Attempt { backend: Backend::Gst, encoder });
        let wf_runs = self.wf && self.screencopy && (target != Target::Region || self.slurp);
        let wf = || if wf_runs { self.wf_encoders(kind) } else { Vec::new() }.into_iter().map(|encoder| Attempt { backend: Backend::Wf, encoder });
        let gsr = (self.gsr && self.portal).then_some(Attempt {
            backend: Backend::Gsr,
            encoder: match kind {
                Kind::Mp4 => "h264",
                Kind::Webm => "vp8",
            },
        });
        match target {
            // wf-recorder takes a region straight from the compositor, without a picker.
            Target::Region => wf().chain(gst()).collect(),
            Target::Screen => gst().chain(wf()).chain(gsr).collect(),
            // Only the desktop knows where a window is.
            Target::Window => gst().chain(gsr).collect(),
        }
    }

    /// Sound can be put into a recording: something here writes the audio.
    pub fn can_add_sound(&self, kind: Kind) -> bool {
        match kind {
            Kind::Mp4 => self.ffmpeg.contains("aac") || (self.gst_has("qtdemux") && self.gst_has("wavparse") && self.gst_aac().is_some()),
            Kind::Webm => self.ffmpeg.contains("libopus") || (self.gst_has("matroskademux") && self.gst_has("wavparse") && self.gst_has("opusenc")),
        }
    }

    fn gst_aac(&self) -> Option<&'static str> {
        ["fdkaacenc", "avenc_aac", "voaacenc"].into_iter().find(|e| self.gst_has(e))
    }

    /// Put `sound` (a WAV) beside `video`'s picture in `out`, without encoding the picture again.
    pub fn mux(&self, kind: Kind, video: &Path, sound: &Path, out: &Path) -> Option<Command> {
        let audio = match kind {
            Kind::Mp4 => "aac",
            Kind::Webm => "libopus",
        };
        if self.ffmpeg.contains(audio) {
            let mut c = Command::new("ffmpeg");
            c.args(["-hide_banner", "-loglevel", "error", "-y", "-i"]).arg(video).arg("-i").arg(sound);
            c.args(["-map", "0:v:0", "-map", "1:a:0", "-c:v", "copy", "-c:a", audio, "-b:a", "160k", "-shortest"]).arg(out);
            return Some(c);
        }
        if !self.can_add_sound(kind) {
            return None;
        }
        let (demux, mux): (&str, &str) = match kind {
            Kind::Mp4 => ("qtdemux", "mp4mux"),
            Kind::Webm => ("matroskademux", "webmmux"),
        };
        let encoder = match kind {
            Kind::Mp4 => self.gst_aac()?,
            Kind::Webm => "opusenc",
        };
        let mut c = Command::new("gst-launch-1.0");
        c.args(["-q", mux, "name=mux", "!", "filesink"]).arg(prop("location", out));
        c.arg("filesrc").arg(prop("location", video)).args(["!", demux, "!"]);
        if kind == Kind::Mp4 {
            c.args(["h264parse", "!"]);
        }
        c.args(["queue", "!", "mux."]);
        c.arg("filesrc").arg(prop("location", sound)).args(["!", "wavparse", "!", "audioconvert", "!", "audioresample", "!", encoder, "!"]);
        if kind == Kind::Mp4 {
            c.args(["aacparse", "!"]);
        }
        c.args(["queue", "!", "mux."]);
        Some(c)
    }
}

/// A GStreamer property set to a path, quoted as gst-launch reads it.
fn prop(name: &str, path: &Path) -> OsString {
    let quoted = path.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"");
    format!("{name}=\"{quoted}\"").into()
}

/// A part of a picture, in its pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Area {
    /// With an even width and height, which 4:2:0 video needs.
    pub fn even(self) -> Area {
        Area { w: (self.w & !1).max(2), h: (self.h & !1).max(2), ..self }
    }
}

/// The picture GStreamer takes from the portal: the node, the connection's file descriptor,
/// the stream's size, and the part of it wanted (with the size it was picked on).
#[derive(Clone, Copy, Debug, Default)]
pub struct Shared {
    pub node: u32,
    pub fd: i32,
    pub size: Option<(u32, u32)>,
    pub crop: Option<(Area, (u32, u32))>,
}

fn source(s: &Shared) -> Vec<String> {
    vec!["pipewiresrc".into(), format!("fd={}", s.fd), format!("path={}", s.node), "do-timestamp=true".into()]
}

/// GStreamer writing a shared screen to its output as NV12 frames of `size`, for [super::relay].
/// The size is kept for the whole file: a window made bigger is scaled into it.
pub fn gst_read(s: &Shared, (w, h): (u32, u32)) -> Command {
    let mut c = Command::new("gst-launch-1.0");
    c.args(["-q"]).args(source(s)).args(["!", "video/x-raw", "!"]);
    if let Some((a, (fw, fh))) = s.crop {
        c.args(["videocrop".to_string(), format!("left={}", a.x), format!("top={}", a.y), format!("right={}", fw.saturating_sub(a.x + a.w)), format!("bottom={}", fh.saturating_sub(a.y + a.h)), "!".into()]);
    }
    c.args(["videoconvert", "!", "videoscale", "add-borders=true", "!"]);
    c.arg(format!("video/x-raw,format=NV12,width={w},height={h},pixel-aspect-ratio=1/1")).args(["!", "fdsink", "fd=1", "sync=false"]);
    c
}

/// The size a recording of `s` has: its region, else the whole of what's shared, with even sides.
pub fn frame_size(s: &Shared) -> Option<(u32, u32)> {
    s.crop.map(|(a, _)| (a.w, a.h)).or(s.size).map(|(w, h)| ((w & !1).max(2), (h & !1).max(2)))
}

/// GStreamer encoding the frames on its input into `out`, finishing when the input ends.
pub fn gst_encode((w, h): (u32, u32), encoder: &str, kind: Kind, out: &Path) -> Command {
    let mut c = Command::new("gst-launch-1.0");
    c.args(["-q", "fdsrc", "fd=0", "!", "rawvideoparse", "format=nv12"]);
    c.args([format!("width={w}"), format!("height={h}"), format!("framerate={FPS}/1"), "!".into(), "videoconvert".into(), "!".into()]);
    let encode: &[&str] = match encoder {
        "vah264enc" => &["video/x-raw,format=NV12", "!", "vah264enc", "rate-control=cqp", "qpi=23", "qpp=25", "key-int-max=60"],
        "vah264lpenc" => &["video/x-raw,format=NV12", "!", "vah264lpenc", "rate-control=cqp", "qpi=23", "qpp=25", "key-int-max=60"],
        "x264enc" => &["video/x-raw,format=I420", "!", "x264enc", "speed-preset=veryfast", "pass=qual", "quantizer=21", "key-int-max=60"],
        "openh264enc" => &["video/x-raw,format=I420", "!", "openh264enc", "bitrate=8000000"],
        "vavp8enc" => &["video/x-raw,format=NV12", "!", "vavp8enc", "key-int-max=60"],
        "vp8enc" => &["video/x-raw,format=I420", "!", "vp8enc", "deadline=1", "cpu-used=8", "threads=4", "target-bitrate=8000000", "keyframe-max-dist=60"],
        _ => &["video/x-raw,format=I420", "!", "vp9enc", "deadline=1", "cpu-used=8", "row-mt=true", "threads=4", "target-bitrate=6000000", "keyframe-max-dist=60"],
    };
    c.args(encode);
    match kind {
        Kind::Mp4 => c.args(["!", "h264parse", "!", "mp4mux", "!", "filesink"]),
        Kind::Webm => c.args(["!", "webmmux", "!", "filesink"]),
    };
    c.arg(prop("location", out));
    c
}

/// GStreamer writing one frame of a shared screen as a PNG, to drag a region on.
pub fn gst_frame(s: &Shared, out: &Path) -> Command {
    let mut c = Command::new("gst-launch-1.0");
    c.args(["-q"]).args(source(s)).args(["num-buffers=1", "!", "videoconvert", "!", "pngenc", "snapshot=true", "!", "filesink"]).arg(prop("location", out));
    c
}

/// What wf-recorder records.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub output: Option<String>,
    /// In the compositor's coordinates.
    pub region: Option<(i32, i32, u32, u32)>,
}

pub fn wf(place: &Place, encoder: &str, render_node: Option<&Path>, out: &Path) -> Command {
    let mut c = Command::new("wf-recorder");
    c.arg("-f").arg(out).args(["-r", &FPS.to_string(), "-c", encoder]);
    if let Some(o) = &place.output {
        c.args(["-o", o]);
    }
    if let Some((x, y, w, h)) = place.region {
        c.arg("-g").arg(format!("{x},{y} {}x{}", w & !1, h & !1));
    }
    if encoder.ends_with("_vaapi") {
        if let Some(d) = render_node {
            c.arg("-d").arg(d);
        }
    } else {
        c.args(["-x", "yuv420p"]);
    }
    match encoder {
        "libx264" => c.args(["-p", "preset=veryfast", "-p", "crf=21"]),
        "libvpx" | "libvpx-vp9" => c.args(["-p", "deadline=realtime", "-p", "cpu-used=8", "-p", "b=8M"]),
        _ => &mut c,
    };
    c
}

pub fn gsr(codec: &str, kind: Kind, out: &Path) -> Command {
    let mut c = Command::new("gpu-screen-recorder");
    c.args(["-w", "portal", "-f", &FPS.to_string(), "-c", kind.ext(), "-k", codec, "-fallback-cpu-encoding", "yes", "-o"]).arg(out);
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tools() -> Tools {
        Tools { gst: GST_ELEMENTS.iter().map(|e| e.to_string()).collect(), wf: true, gsr: true, slurp: true, portal: true, screencopy: true, render_node: Some("/dev/dri/renderD128".into()), ..Tools::default() }
    }

    fn first(t: &Tools, target: Target) -> Option<(Backend, &'static str)> {
        t.attempts(target, Kind::Mp4).first().map(|a| (a.backend, a.encoder))
    }

    #[test]
    fn the_screen_is_shared_by_the_desktop_and_a_region_read_from_the_compositor() {
        let t = tools();
        assert_eq!(first(&t, Target::Screen), Some((Backend::Gst, "vah264enc")));
        assert_eq!(first(&t, Target::Window), Some((Backend::Gst, "vah264enc")));
        assert_eq!(first(&t, Target::Region), Some((Backend::Wf, "h264_vaapi")));
        assert!(t.attempts(Target::Window, Kind::Mp4).iter().all(|a| a.backend != Backend::Wf));
    }

    #[test]
    fn software_follows_hardware() {
        let t = tools();
        let names: Vec<&str> = t.attempts(Target::Screen, Kind::Mp4).iter().filter(|a| a.backend == Backend::Gst).map(|a| a.encoder).collect();
        assert_eq!(names, ["vah264enc", "vah264lpenc", "x264enc", "openh264enc"]);
        let no_card = Tools { render_node: None, ..tools() };
        assert_eq!(first(&no_card, Target::Screen), Some((Backend::Gst, "x264enc")));
        assert_eq!(first(&no_card, Target::Region), Some((Backend::Wf, "libx264")));
    }

    #[test]
    fn without_a_portal_or_on_gnome() {
        let bare = Tools { portal: false, ..tools() };
        assert_eq!(first(&bare, Target::Screen), Some((Backend::Wf, "h264_vaapi")));
        assert_eq!(first(&bare, Target::Window), None);
        let gnome = Tools { screencopy: false, ..tools() };
        assert_eq!(first(&gnome, Target::Region), Some((Backend::Gst, "vah264enc")));
        let nothing = Tools { gst: HashSet::new(), wf: false, gsr: false, ..tools() };
        assert!(Target::ALL.iter().all(|t| nothing.attempts(*t, Kind::Mp4).is_empty()));
    }

    fn line(c: Command) -> String {
        c.get_args().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn a_region_is_cropped_out_of_the_shared_screen() {
        let s = Shared { node: 42, fd: 7, size: Some((1280, 800)), crop: Some((Area { x: 10, y: 20, w: 301, h: 200 }, (1280, 800))) };
        assert_eq!(frame_size(&s), Some((300, 200)));
        let read = line(gst_read(&s, (300, 200)));
        assert!(read.contains("videocrop left=10 top=20 right=969 bottom=580") && read.contains("width=300,height=200") && read.contains("path=42"), "{read}");
        let write = line(gst_encode((300, 200), "x264enc", Kind::Mp4, Path::new("/tmp/a b.mp4")));
        assert!(write.contains("width=300 height=200 framerate=30/1") && write.contains("location=\"/tmp/a b.mp4\""), "{write}");
    }

    #[test]
    fn gstreamers_list_is_read() {
        let list = "pipewire:  pipewiresrc: PipeWire source\nx264:  x264enc: x264 H.264 Encoder\nvideo4linux2:  v4l2src: Video (video4linux2) Source\n\nTotal count: 3 plugins\n";
        let mut got: Vec<String> = gst_elements(list).into_iter().collect();
        got.sort();
        assert_eq!(got, ["pipewiresrc", "x264enc"]);
    }

    #[test]
    fn a_region_for_wf_recorder_has_even_sides() {
        let c = wf(&Place { output: None, region: Some((-5, 10, 301, 201)) }, "libx264", None, Path::new("/tmp/x.mp4"));
        let args: Vec<String> = c.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert!(args.contains(&"-5,10 300x200".to_string()), "{args:?}");
    }
}

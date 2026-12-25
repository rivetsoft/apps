//! Made-up readings for screenshots and checks (`GAUGECTL_SAMPLE=1`): a laptop doing ordinary things,
//! nothing of anyone's own. The same afternoon Rivet Gauge's screenshots show.

use rivet_meter::{Battery, Device, Disk, Flow, Gpu, Memory, Reading, Sensor, SensorKind, State, Task};

use crate::tui::Graphs;

const GB: u64 = 1_000_000_000;
const MB: u64 = 1_000_000;

/// The uid the sample's own processes have.
pub const ME: u32 = 1000;

pub fn reading() -> Reading {
    let task = |pid: u32, ppid: u32, name: &str, command: &str, cpu: f32, memory: u64, user: &str| Task {
        pid,
        ppid,
        name: name.into(),
        command: command.into(),
        uid: if user == "me" { ME } else { 0 },
        user: user.into(),
        state: if cpu > 5.0 { State::Running } else { State::Sleeping },
        cpu,
        memory,
        io: Flow::default(),
        threads: 1 + (memory / (40 * MB)) as u32,
        nice: 0,
        started: 600,
        app: String::new(),
        flatpak: false,
    };
    let mut tasks = vec![
        task(1402, 1, "softcore", "softcore", 1.7, 212 * MB, "me"),
        task(1530, 1402, "rivet-shell", "rivet-shell", 1.2, 168 * MB, "me"),
        task(2210, 1402, "firefox", "/app/lib/firefox/firefox", 4.6, 1_240 * MB, "me"),
        task(2312, 2210, "Isolated Web Co", "/app/lib/firefox/firefox -contentproc -isForBrowser", 2.9, 486 * MB, "me"),
        task(2340, 2210, "Isolated Web Co", "/app/lib/firefox/firefox -contentproc -isForBrowser", 0.8, 214 * MB, "me"),
        task(2671, 1402, "rivet-terminal", "rivet-terminal", 0.2, 96 * MB, "me"),
        task(2698, 2671, "fish", "/usr/bin/fish", 0.0, 9 * MB, "me"),
        task(2790, 2698, "cargo", "cargo build --release", 0.4, 140 * MB, "me"),
        task(2841, 2790, "rustc", "rustc --crate-name garden_planner --edition=2024 src/main.rs", 9.8, 812 * MB, "me"),
        task(2950, 1402, "rivet-files", "rivet-files", 0.4, 141 * MB, "me"),
        task(3117, 1402, "rivet-cinema", "rivet-cinema Low Tide.mkv", 1.1, 233 * MB, "me"),
        task(3204, 2671, "gaugectl", "gaugectl", 0.3, 6 * MB, "me"),
        task(2477, 1402, "rivet-notes", "rivet-notes", 0.0, 104 * MB, "me"),
        task(1188, 1, "pipewire", "/usr/bin/pipewire", 0.6, 22 * MB, "me"),
        task(1191, 1, "wireplumber", "/usr/bin/wireplumber", 0.1, 18 * MB, "me"),
        task(1566, 1, "syncthing", "/usr/bin/syncthing serve --no-browser", 0.1, 61 * MB, "me"),
        task(612, 1, "NetworkManager", "/usr/bin/NetworkManager --no-daemon", 0.0, 17 * MB, "root"),
        task(402, 1, "systemd-journal", "/usr/lib/systemd/systemd-journald", 0.0, 24 * MB, "root"),
    ];
    for t in &mut tasks {
        match t.name.as_str() {
            "firefox" | "Isolated Web Co" => (t.app, t.flatpak) = ("org.mozilla.firefox".into(), true),
            "rustc" => t.io = Flow { inward: 2_100_000, outward: 9_800_000 },
            "rivet-cinema" => t.io = Flow { inward: 1_400_000, outward: 0 },
            "syncthing" => (t.io, t.nice) = (Flow { inward: 310_000, outward: 120_000 }, 10),
            _ => {}
        }
        if t.name.starts_with("rivet-") {
            t.app = t.name.clone();
        }
    }
    Reading {
        cpu: 23.4,
        cores: vec![41.0, 18.0, 63.0, 12.0, 27.0, 9.0, 22.0, 5.0, 33.0, 14.0, 48.0, 7.0, 19.0, 11.0, 26.0, 4.0],
        mhz: vec![3_800, 2_900, 4_700, 1_600, 3_300, 1_400, 2_700, 1_400, 3_600, 2_100, 4_200, 1_400, 2_500, 1_900, 3_100, 1_400],
        load: [1.84, 1.52, 1.21],
        memory: Some(Memory { total: 16 * GB, available: 6_600 * MB, swap_total: 4 * GB, swap_free: 3_700 * MB }),
        disk: Flow { inward: 14_200_000, outward: 3_100_000 },
        disk_devices: vec![Device { name: "nvme0n1".into(), flow: Flow { inward: 14_200_000, outward: 3_100_000 }, wireless: false }],
        net: Flow { inward: 2_400_000, outward: 180_000 },
        interfaces: vec![Device { name: "wlan0".into(), flow: Flow { inward: 2_400_000, outward: 180_000 }, wireless: true }],
        battery: Some(Battery { percent: 76, charging: false, watts: Some(11.4) }),
        tasks,
        disks: vec![
            Disk { device: "/dev/nvme0n1p2".into(), mount: "/".into(), kind: "btrfs".into(), total: 952 * GB, free: 611 * GB },
            Disk { device: "/dev/nvme0n1p1".into(), mount: "/boot".into(), kind: "vfat".into(), total: GB, free: 742 * MB },
            Disk { device: "/dev/sda1".into(), mount: "/run/media/me/Backups".into(), kind: "ext4".into(), total: 2_000 * GB, free: 1_180 * GB },
        ],
        sensors: vec![
            Sensor { chip: "k10temp".into(), label: "Tctl".into(), kind: SensorKind::Temperature, value: 61.0 },
            Sensor { chip: "amdgpu".into(), label: "edge".into(), kind: SensorKind::Temperature, value: 54.0 },
            Sensor { chip: "nvme".into(), label: "Composite".into(), kind: SensorKind::Temperature, value: 42.0 },
            Sensor { chip: "thinkpad".into(), label: "fan1".into(), kind: SensorKind::Fan, value: 2_350.0 },
        ],
        gpus: vec![Gpu { name: "AMD graphics".into(), busy: Some(18.0), vram_used: Some(1_100 * MB), vram_total: Some(4 * GB), temperature: Some(54.0) }],
        uptime: 3 * 3600 + 25 * 60,
    }
}

/// Readings that rise and fall the way a busy afternoon does, ending at [reading]'s numbers.
pub fn graphs(g: &mut Graphs) {
    let r = reading();
    let wave = |i: usize, period: f32, phase: f32| ((i as f32 / period + phase).sin() + 1.0) / 2.0;
    let n = 150;
    for i in 0..n {
        let burst = if (n - 46..n - 32).contains(&i) { 0.55 } else { 0.0 };
        g.cpu.push(12.0 + 18.0 * wave(i, 5.0, 0.0) + 60.0 * burst);
        for (c, h) in g.cores(r.cores.len()).iter_mut().enumerate() {
            let now = r.cores[c];
            h.push((now * (0.35 + 0.9 * wave(i + c * 7, 3.0 + c as f32 * 0.4, c as f32)) + 70.0 * burst * wave(i, 2.0, c as f32)).min(100.0));
        }
        g.memory.push(53.0 + 3.0 * wave(i, 14.0, 1.0) + if i > n - 44 { 2.5 } else { 0.0 });
        g.swap.push(7.5);
        g.disk_in.push(2.0e6 + 1.4e7 * wave(i, 3.0, 2.0) * if (n - 46..n - 30).contains(&i) { 1.0 } else { 0.2 });
        g.disk_out.push(0.6e6 + 3.0e6 * wave(i, 4.0, 0.5) * if i % 9 < 3 { 1.0 } else { 0.3 });
        g.net_in.push(0.2e6 + 2.6e6 * wave(i, 6.0, 1.5) * if (40..90).contains(&i) { 1.0 } else { 0.25 });
        g.net_out.push(0.05e6 + 0.25e6 * wave(i, 2.5, 0.2));
        g.gpu.push(8.0 + 14.0 * wave(i, 7.0, 0.8) + if (60..80).contains(&i) { 30.0 } else { 0.0 });
    }
}

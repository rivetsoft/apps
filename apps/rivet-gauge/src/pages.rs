//! The pages: Processes (a list or a tree to sort, search and act on), Resources (the
//! processor, memory, disks, network and graphics over the last minute, and the temperatures),
//! File Systems (each mounted file system's space) and Startup Apps (what starts when you log in).

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_i18n::{fmt, t};
use rivet_look::a11y::{self, Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::list::{self, Column, INDENT, ROW};
use rivet_look::palette::mix;
use rivet_look::prefs::card;
use rivet_look::search::SearchBox;
use rivet_look::sidebar;
use rivet_look::theme::r_sm;
use rivet_meter::{History, SensorKind, State, Task};

use crate::app::{App, Col, KEPT};

/// A share as the sidebar shows it: "23%".
pub fn percent(v: f32) -> String {
    t!("percent", n = fmt::decimal(v.round() as f64, 0))
}

/// A share to a tenth: "9.8%".
pub fn percent1(v: f32) -> String {
    t!("percent", n = fmt::decimal(v as f64, 1))
}

/// Bytes a second: "2.4 MB/s".
pub fn per_second(n: u64) -> String {
    t!("per-second", size = fmt::size(n))
}

/// The processes the person is shown, before they're ordered: this user's (or everyone's),
/// matching the search.
pub fn filtered(app: &App) -> Vec<Task> {
    let q = app.query.trim().to_lowercase();
    app.reading.tasks.iter().filter(|t| app.s.everyone || t.uid == app.me).filter(|t| q.is_empty() || t.name.to_lowercase().contains(&q) || t.command.to_lowercase().contains(&q) || t.app.to_lowercase().contains(&q) || t.pid.to_string() == q).cloned().collect()
}

/// The processes in the order the list shows them, each with its depth in the tree (0 in a
/// plain list).
pub fn shown(app: &App) -> Vec<(Task, usize)> {
    let mut out = filtered(app);
    let s = app.sort;
    out.sort_by(|a, b| {
        let o = match s.key {
            Col::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            Col::Cpu => a.cpu.total_cmp(&b.cpu),
            Col::Memory => a.memory.cmp(&b.memory),
            Col::Disk => (a.io.inward + a.io.outward).cmp(&(b.io.inward + b.io.outward)),
            Col::Pid => a.pid.cmp(&b.pid),
            Col::User => a.user.cmp(&b.user),
        };
        let o = if s.descending { o.reverse() } else { o };
        o.then(a.pid.cmp(&b.pid))
    });
    if !app.s.tree {
        return out.into_iter().map(|t| (t, 0)).collect();
    }
    rivet_meter::tree(&out).into_iter().map(|(i, d)| (out[i].clone(), d)).collect()
}

/// A graph of the last minute: each series a line, the first filled under. top is the value
/// at the top edge.
fn graph(ui: &mut egui::Ui, series: &[(&History, Color32)], top: f32, h: f32, label: &str) {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    let _ = resp.role(Role::Image, label);
    let v = ui.visuals().clone();
    let retro = rivet_look::style::retro(ui.ctx());
    let p = ui.painter();
    let well = mix(v.extreme_bg_color, v.text_color(), 0.03);
    p.rect_filled(r, r_sm(), well);
    if retro {
        p.rect_stroke(r, r_sm(), Stroke::new(1.5, v.strong_text_color()), egui::StrokeKind::Inside);
    }
    let grid = Stroke::new(1.0, mix(well, v.text_color(), 0.08));
    for i in 1..4 {
        let y = (r.top() + r.height() * i as f32 / 4.0).round() + 0.5;
        p.line_segment([Pos2::new(r.left() + 4.0, y), Pos2::new(r.right() - 4.0, y)], grid);
    }
    let inner = r.shrink2(Vec2::new(2.0, 3.0));
    let step = inner.width() / (KEPT - 1) as f32;
    let top = top.max(f32::EPSILON);
    for (k, (h, color)) in series.iter().enumerate() {
        let n = h.values().len();
        let pts: Vec<Pos2> = h.values().enumerate().map(|(i, val)| Pos2::new(inner.right() - (n - 1 - i) as f32 * step, inner.bottom() - (val / top).clamp(0.0, 1.0) * inner.height())).collect();
        if pts.len() < 2 {
            continue;
        }
        if k == 0 {
            let mut mesh = egui::Mesh::default();
            let fill = color.gamma_multiply(if retro { 0.35 } else { 0.22 });
            for w in pts.windows(2) {
                let base = mesh.vertices.len() as u32;
                for q in [w[0], w[1], Pos2::new(w[1].x, inner.bottom()), Pos2::new(w[0].x, inner.bottom())] {
                    mesh.colored_vertex(q, fill);
                }
                mesh.add_triangle(base, base + 1, base + 2);
                mesh.add_triangle(base, base + 2, base + 3);
            }
            p.add(egui::Shape::mesh(mesh));
        }
        p.add(egui::Shape::line(pts, Stroke::new(if retro { 2.25 } else { 1.75 }, *color)));
    }
}

/// A scale for rates: 1, 2 or 5 times a power of ten above the peak, at least 1 MB/s, so the
/// graph doesn't jump with every reading.
fn scale(peak: f32) -> f32 {
    let peak = peak.max(1.0e6);
    let unit = 10f32.powf(peak.log10().floor());
    [1.0, 2.0, 5.0, 10.0].into_iter().map(|m| unit * m).find(|v| *v >= peak).unwrap_or(unit * 10.0)
}

/// A big reading with a line under it.
fn figure(ui: &mut egui::Ui, big: &str, under: &str) {
    ui.label(egui::RichText::new(big).font(ui_font(24.0)).color(ui.visuals().strong_text_color()));
    if !under.is_empty() {
        ui.add(egui::Label::new(egui::RichText::new(under).font(ui_font(13.0)).color(ui.visuals().weak_text_color())).truncate());
    }
    ui.add_space(8.0);
}

/// Two readings side by side, each with its color: read and written, received and sent.
fn pair(ui: &mut egui::Ui, a: (&str, String, Color32), b: (&str, String, Color32)) {
    ui.horizontal(|ui| {
        for (i, (name, val, color)) in [a, b].into_iter().enumerate() {
            if i > 0 {
                ui.add_space(20.0);
            }
            let (dot, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 4.0, color);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(egui::RichText::new(val).font(ui_font(20.0)).color(ui.visuals().strong_text_color()));
                ui.label(egui::RichText::new(name).font(ui_font(13.0)).color(ui.visuals().weak_text_color()));
            });
        }
    });
    ui.add_space(8.0);
}

/// Each core's share, as a row of small bars.
fn cores(ui: &mut egui::Ui, cores: &[f32], mhz: &[u32], color: Color32) {
    if cores.is_empty() {
        return;
    }
    ui.add_space(10.0);
    let rows = cores.len().div_ceil(16);
    let per = cores.len().div_ceil(rows);
    let (gap, h) = (4.0, 26.0);
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, rows as f32 * (h + gap) - gap), Sense::hover());
    let bw = (w - gap * (per - 1) as f32) / per as f32;
    let v = ui.visuals().clone();
    for (i, c) in cores.iter().enumerate() {
        let (row, col) = (i / per, i % per);
        let cell = Rect::from_min_size(Pos2::new(r.left() + col as f32 * (bw + gap), r.top() + row as f32 * (h + gap)), Vec2::new(bw, h));
        ui.painter().rect_filled(cell, rivet_look::theme::r_xs(), mix(v.extreme_bg_color, v.text_color(), 0.08));
        let fill = (c / 100.0).clamp(0.0, 1.0);
        if fill > 0.0 {
            let filled = Rect::from_min_max(Pos2::new(cell.left(), cell.bottom() - (cell.height() * fill).max(2.0)), cell.max);
            ui.painter().rect_filled(filled, rivet_look::theme::r_xs(), color);
        }
        let tip = match mhz.get(i).copied().filter(|m| *m > 0) {
            Some(m) => t!("core-tip-mhz", core = i + 1, share = percent(*c), mhz = fmt::decimal(m as f64 / 1000.0, 2)),
            None => t!("core-tip", core = i + 1, share = percent(*c)),
        };
        let _ = ui.interact(cell, ui.scope_id().with(("core", i)), Sense::hover()).tip(tip);
    }
}

pub fn resources(app: &mut App, ui: &mut egui::Ui) {
    let r = app.reading.clone();
    let drawn = rivet_look::style::drawn(ui.ctx());
    let (one, two) = (drawn.bold(0), drawn.bold(1));
    let g = &app.graphs;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.columns(2, |cols| {
            card(&mut cols[0], t!("card-processor"), |ui| {
                let model = app.cpu_model.clone();
                let under = match (r.cores.len(), model.is_empty()) {
                    (0, _) => model,
                    (n, true) => t!("cores", count = n),
                    (n, false) => t!("cores-model", count = n, model = model.as_str()),
                };
                figure(ui, &percent1(r.cpu), &under);
                graph(ui, &[(&g.cpu, one)], 100.0, 110.0, t!("graph-processor"));
                cores(ui, &r.cores, &r.mhz, one);
                ui.add_space(8.0);
                let load = r.load.iter().map(|l| fmt::decimal(*l as f64, 2)).collect::<Vec<_>>();
                ui.label(egui::RichText::new(t!("load", one = load[0].as_str(), five = load[1].as_str(), fifteen = load[2].as_str())).font(ui_font(13.0)).color(ui.visuals().weak_text_color()));
            });
            card(&mut cols[1], t!("card-memory"), |ui| match r.memory {
                Some(m) => {
                    let swap = if m.swap_total > 0 { t!("swap-of", used = fmt::size(m.swap_total.saturating_sub(m.swap_free)), total = fmt::size(m.swap_total)) } else { t!("no-swap").to_string() };
                    figure(ui, &t!("size-of", used = fmt::size(m.used()), total = fmt::size(m.total)), &swap);
                    graph(ui, &[(&g.memory, one), (&g.swap, two)], 100.0, 110.0, t!("graph-memory"));
                }
                None => {
                    ui.label(egui::RichText::new(t!("cant-read")).color(ui.visuals().weak_text_color()));
                }
            });
        });
        ui.add_space(12.0);
        ui.columns(2, |cols| {
            card(&mut cols[0], t!("card-disk"), |ui| {
                pair(ui, (t!("read"), per_second(r.disk.inward), one), (t!("written"), per_second(r.disk.outward), two));
                let top = scale(g.disk_in.peak().max(g.disk_out.peak()));
                graph(ui, &[(&g.disk_in, one), (&g.disk_out, two)], top, 90.0, t!("graph-disk"));
                devices(ui, &r.disk_devices);
            });
            card(&mut cols[1], t!("card-network"), |ui| {
                pair(ui, (t!("received"), per_second(r.net.inward), one), (t!("sent"), per_second(r.net.outward), two));
                let top = scale(g.net_in.peak().max(g.net_out.peak()));
                graph(ui, &[(&g.net_in, one), (&g.net_out, two)], top, 90.0, t!("graph-network"));
                devices(ui, &r.interfaces);
            });
        });
        let temps: Vec<&rivet_meter::Sensor> = r.sensors.iter().filter(|s| s.kind == SensorKind::Temperature && s.value > 0.0).collect();
        let fans: Vec<&rivet_meter::Sensor> = r.sensors.iter().filter(|s| s.kind == SensorKind::Fan).collect();
        if !r.gpus.is_empty() || !temps.is_empty() || r.battery.is_some() {
            ui.add_space(12.0);
            ui.columns(2, |cols| {
                if let Some(gpu) = r.gpus.first() {
                    card(&mut cols[0], t!("card-graphics"), |ui| {
                        let vram = match (gpu.vram_used, gpu.vram_total) {
                            (Some(u), Some(t)) => t!("vram-of", name = gpu.name.as_str(), used = fmt::size(u), total = fmt::size(t)),
                            _ => gpu.name.clone(),
                        };
                        figure(ui, &gpu.busy.map(percent1).unwrap_or_else(|| t!("not-known").into()), &vram);
                        if gpu.busy.is_some() {
                            graph(ui, &[(&g.gpu, one)], 100.0, 90.0, t!("graph-graphics"));
                        }
                    });
                } else if let Some(b) = r.battery {
                    battery(&mut cols[0], b);
                }
                let right = &mut cols[1];
                if !temps.is_empty() {
                    card(right, t!("card-temperatures"), |ui| {
                        egui::Grid::new("gauge-temps").num_columns(2).spacing([24.0, 6.0]).show(ui, |ui| {
                            for s in temps.iter().take(8) {
                                ui.label(egui::RichText::new(format!("{} {}", s.chip, s.label)).color(ui.visuals().weak_text_color()));
                                ui.label(t!("celsius", n = fmt::decimal(s.value as f64, 0)));
                                ui.end_row();
                            }
                            for s in fans.iter().take(4) {
                                ui.label(egui::RichText::new(format!("{} {}", s.chip, s.label)).color(ui.visuals().weak_text_color()));
                                ui.label(t!("rpm", n = fmt::decimal(s.value as f64, 0)));
                                ui.end_row();
                            }
                        });
                    });
                } else if let (Some(b), false) = (r.battery, r.gpus.is_empty()) {
                    battery(right, b);
                }
            });
            if let (Some(b), false, false) = (r.battery, r.gpus.is_empty(), temps.is_empty()) {
                ui.add_space(12.0);
                battery(ui, b);
            }
        }
        if r.uptime > 0 {
            ui.add_space(10.0);
            let (h, m) = (r.uptime / 3600, r.uptime / 60 % 60);
            let up = if h > 0 { t!("up-hours", hours = h, minutes = m) } else { t!("up-minutes", minutes = m) };
            ui.label(egui::RichText::new(up).font(ui_font(13.0)).color(ui.visuals().weak_text_color()));
        }
    });
}

fn battery(ui: &mut egui::Ui, b: rivet_meter::Battery) {
    card(ui, t!("card-battery"), |ui| {
        let under = match (b.charging, b.watts) {
            (true, Some(w)) => t!("battery-charging-watts", watts = fmt::decimal(w as f64, 1)),
            (true, None) => t!("battery-charging").into(),
            (false, Some(w)) => t!("battery-using-watts", watts = fmt::decimal(w as f64, 1)),
            (false, None) => String::new(),
        };
        figure(ui, &percent(b.percent as f32), &under);
        rivet_look::widgets::progress_bar(ui, b.percent as f32 / 100.0, 8.0, t!("card-battery"));
    });
}

/// Each disk's or interface's own rate, under a card's graph, when there's more than one.
fn devices(ui: &mut egui::Ui, list: &[rivet_meter::Device]) {
    if list.len() < 2 {
        return;
    }
    ui.add_space(8.0);
    egui::Grid::new(ui.scope_id().with("devices")).num_columns(3).spacing([18.0, 4.0]).show(ui, |ui| {
        for d in list {
            ui.label(egui::RichText::new(&d.name).font(ui_font(13.0)).color(ui.visuals().weak_text_color()));
            ui.label(egui::RichText::new(format!("↓ {}", per_second(d.flow.inward))).font(ui_font(13.0)));
            ui.label(egui::RichText::new(format!("↑ {}", per_second(d.flow.outward))).font(ui_font(13.0)));
            ui.end_row();
        }
    });
}

pub fn processes(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    ui.horizontal(|ui| {
        let focus = std::mem::take(&mut app.find_focus);
        SearchBox::new(&mut app.query, "gauge-find", t!("find-a-process")).width(260.0).focus(focus).show(ui);
        ui.add_space(12.0);
        let before = app.s.everyone;
        rivet_look::widgets::segmented(ui, &mut app.s.everyone, &[(false, t!("mine")), (true, t!("every-users"))]);
        if app.s.everyone != before {
            app.s.save();
        }
    });
    ui.add_space(10.0);
    let rows = shown(app);
    let w = ui.available_width();
    let (cpu_w, mem_w, disk_w, pid_w) = (76.0, 96.0, if w > 720.0 { 104.0 } else { 0.0 }, 72.0);
    let user_w = if w > 620.0 { 100.0 } else { 0.0 };
    let name_w = (w - cpu_w - mem_w - disk_w - pid_w - user_w).max(120.0);
    let columns = [
        Column { title: t!("col-name"), width: name_w, sort: Some(Col::Name) },
        Column { title: t!("col-cpu"), width: cpu_w, sort: Some(Col::Cpu) },
        Column { title: t!("col-memory"), width: mem_w, sort: Some(Col::Memory) },
        Column { title: t!("col-disk"), width: disk_w, sort: Some(Col::Disk) },
        Column { title: t!("col-pid"), width: pid_w, sort: Some(Col::Pid) },
        Column { title: t!("col-user"), width: user_w, sort: Some(Col::User) },
    ];
    let was = app.sort;
    if list::header(ui, &columns, &mut app.sort) && app.sort.key != was.key {
        // Numbers start with the largest, names from A.
        app.sort.descending = matches!(app.sort.key, Col::Cpu | Col::Memory | Col::Disk);
    }
    if rows.is_empty() {
        let q = app.query.trim();
        if q.is_empty() {
            sidebar::empty(ui, t!("no-processes"), "");
        } else {
            sidebar::empty(ui, &t!("no-match", query = q), "");
        }
        return;
    }
    let v = ui.visuals().clone();
    let bg = v.extreme_bg_color;
    ui.scope_builder(a11y::area(Role::ListBox, t!("section-processes")), |ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, ROW, rows.len(), |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for k in range {
                let (t, depth) = &rows[k];
                let (row, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), Sense::click());
                let on = app.picked == Some(t.pid);
                let resp = resp.role(Role::ListBoxOption, &t.name).selected(on).described(t!("row-described", cpu = percent1(t.cpu), memory = fmt::size(t.memory)));
                let pill = row.shrink2(Vec2::new(4.0, 0.0));
                let ink = list::paint(ui.painter(), pill, &v, bg, on, resp.hovered(), Some(k));
                let painter = ui.painter().with_clip_rect(row.intersect(ui.clip_rect()));
                let cell = |x: f32, w: f32, text: String, color: Color32, right: bool| {
                    if w <= 0.0 {
                        return;
                    }
                    let mut job = egui::text::LayoutJob::simple_singleline(text, ui_font(13.0), color);
                    job.wrap = egui::text::TextWrapping::truncate_at_width((w - 16.0).max(10.0));
                    let g = painter.layout_job(job);
                    let at = if right { x + w - 12.0 - g.size().x } else { x + 8.0 };
                    painter.galley(Pos2::new(at, row.center().y - g.size().y / 2.0), g, color);
                };
                let indent = *depth as f32 * INDENT;
                if *depth > 0 {
                    let x = row.left() + 4.0 + indent - INDENT / 2.0 + 2.0;
                    painter.line_segment([Pos2::new(x, row.top()), Pos2::new(x, row.center().y)], Stroke::new(1.0, ink.weak.gamma_multiply(0.6)));
                    painter.line_segment([Pos2::new(x, row.center().y), Pos2::new(x + INDENT / 2.0 - 1.0, row.center().y)], Stroke::new(1.0, ink.weak.gamma_multiply(0.6)));
                }
                let name = if t.state == State::Stopped { t!("name-paused", name = t.name.as_str()) } else { t.name.clone() };
                let mut x = row.left() + 4.0;
                cell(x + indent, name_w - indent, name, ink.text, false);
                x += name_w;
                cell(x, cpu_w, percent1(t.cpu), if t.cpu >= 0.05 { ink.text } else { ink.weak }, true);
                x += cpu_w;
                cell(x, mem_w, fmt::size(t.memory), ink.text, true);
                x += mem_w;
                let io = t.io.inward + t.io.outward;
                cell(x, disk_w, if io > 0 { per_second(io) } else { "–".into() }, if io > 0 { ink.text } else { ink.weak }, true);
                x += disk_w;
                cell(x, pid_w, t.pid.to_string(), ink.weak, true);
                x += pid_w;
                cell(x, user_w, t.user.clone(), ink.weak, false);
                if resp.clicked() || resp.secondary_clicked() {
                    app.picked = Some(t.pid);
                }
                if resp.double_clicked() {
                    app.picked = Some(t.pid);
                    app.props = Some(crate::props::Props::new(t.clone(), app.live()));
                }
                let resp = if t.command.is_empty() { resp } else { resp.on_hover_text(&t.command) };
                app.row_menu(ctx, &resp);
            }
        });
    });
}

pub fn file_systems(app: &mut App, ui: &mut egui::Ui) {
    let r = app.reading.clone();
    if r.disks.is_empty() {
        sidebar::empty(ui, t!("no-file-systems"), "");
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for d in &r.disks {
            let title = d.mount.to_string_lossy();
            card(ui, &title, |ui| {
                let frac = if d.total > 0 { d.used() as f32 / d.total as f32 } else { 0.0 };
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(t!("free-of", free = fmt::size(d.free), total = fmt::size(d.total))).font(ui_font(15.0)).color(ui.visuals().strong_text_color()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(t!("used-share", share = percent(frac * 100.0))).color(ui.visuals().weak_text_color()));
                    });
                });
                ui.add_space(6.0);
                rivet_look::widgets::progress_bar(ui, frac, 8.0, &title);
                ui.add_space(6.0);
                ui.label(egui::RichText::new(format!("{} · {}", d.kind, d.device)).font(ui_font(13.0)).color(ui.visuals().weak_text_color()));
            });
            ui.add_space(12.0);
        }
    });
}

pub fn startup(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    if app.startup.entries.is_empty() {
        sidebar::empty(ui, t!("no-startup"), t!("no-startup-line"));
        return;
    }
    let mut flip = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        card(ui, t!("card-startup"), |ui| {
            for (i, e) in app.startup.entries.iter().enumerate() {
                if i > 0 {
                    ui.add_space(6.0);
                }
                let mut on = e.on;
                let line = if e.comment.is_empty() { e.exec.as_str() } else { e.comment.as_str() };
                rivet_look::widgets::switch_row(ui, &mut on, true, &e.name, line);
                if on != e.on {
                    flip = Some((i, on));
                }
            }
        });
    });
    if let Some((i, on)) = flip {
        let live = app.live();
        let name = app.startup.entries[i].name.clone();
        match app.startup.set(i, on, live) {
            Ok(()) => {}
            Err(e) => app.lines.say(ctx, rivet_look::status::Line::problem(t!("problem-startup", name = name.as_str()), e.to_string(), "")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_are_round() {
        assert_eq!(scale(0.0), 1.0e6);
        assert_eq!(scale(1.3e6), 2.0e6);
        assert_eq!(scale(3.1e7), 5.0e7);
        assert_eq!(scale(5.0e7), 5.0e7);
    }
}

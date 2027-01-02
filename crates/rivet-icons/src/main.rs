//! `rivet-icons`: Rivet's dynamic icon theme for any freedesktop desktop. It draws the theme
//! into ~/.local/share/icons/Rivet-Dynamic in the desktop's colors, and can keep it in step with
//! them. See docs/dynamic-icons.md.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use rivet_icons::colors::{self, Colors};
use rivet_icons::follow::{self, Inputs};
use rivet_icons::{AppStyle, FOLDER, Finish, Folders, Options, Shape, Tiles, theme};
use rivet_look::style::Style;
use rivet_xdg::settings::Settings;

const USAGE: &str = "Rivet's dynamic icons: your apps on matching tiles, in your desktop's colors.

Usage:
  rivet-icons install [OPTIONS]   Draw the theme once, in ~/.local/share/icons/Rivet-Dynamic
  rivet-icons follow [OPTIONS]    Draw it again whenever the colors, style or apps change
  rivet-icons remove              Take the theme away
  rivet-icons --version           Print the version

Options (each one follows the desktop's style unless it's given):
  --shape NAME     squircle, circle, rounded, square or block
  --finish NAME    flat, shaded, rim, raised, ink or bevel
  --strength N     How strong the finish is, from 0 to 100
  --tiles NAME     theme (the accent), logo (each app's own color) or ring
  --apps NAME      color or tinted
  --folders NAME   standard (on the tile) or color
  --style NAME     modern, retro, glass or beige (default: the desktop's)
  --accent RRGGBB  Paint it in this color instead of the desktop's accent
  --dark, --light  Draw for a dark or a light desktop
  --inherits LIST  Themes for the icons it doesn't draw, such as Papirus,Adwaita
  --config FILE    Read the choices from FILE (default ~/.config/rivet-icons/settings)
  --to DIR         Write into DIR instead of ~/.local/share/icons
  --use            Make it the desktop's icon theme

Then pick Rivet Dynamic in your desktop's settings, or run it with --use.";

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-icons: {e}");
            ExitCode::FAILURE
        }
    }
}

#[derive(Debug, Default, PartialEq)]
struct Args {
    command: String,
    /// The choices given as options, laid over the file's.
    given: Settings,
    config: Option<PathBuf>,
    style: Option<Style>,
    accent: Option<colors::Rgb>,
    dark: Option<bool>,
    icons: Option<PathBuf>,
    use_it: bool,
}

fn parse(args: Vec<String>) -> Result<Args, String> {
    let mut it = args.into_iter();
    let mut a = Args { command: it.next().unwrap_or_default(), ..Args::default() };
    if matches!(a.command.as_str(), "--version" | "-V") {
        a.command = "version".into();
    }
    let value = |it: &mut std::vec::IntoIter<String>, flag: &str| it.next().ok_or(format!("{flag} needs a value. See rivet-icons --help."));
    while let Some(arg) = it.next() {
        let one_of = |v: &str, ok: bool, list: &str| if ok { Ok(v.to_string()) } else { Err(format!("{v} isn't one of {list}.")) };
        match arg.as_str() {
            "--shape" => {
                let v = value(&mut it, &arg)?;
                a.given.set("shape", one_of(&v, Shape::parse(&v).is_some(), "squircle, circle, rounded, square, block")?);
            }
            "--finish" => {
                let v = value(&mut it, &arg)?;
                a.given.set("finish", one_of(&v, Finish::parse(&v).is_some(), "flat, shaded, rim, raised, ink, bevel")?);
            }
            "--strength" => {
                let v = value(&mut it, &arg)?;
                let n: f32 = v.parse().ok().filter(|n: &f32| (0.0..=100.0).contains(n)).ok_or("--strength takes a number from 0 to 100")?;
                a.given.set("strength", format!("{:.2}", n / 100.0));
            }
            "--tiles" => {
                let v = value(&mut it, &arg)?;
                a.given.set("tiles", one_of(&v, Tiles::parse(&v).is_some(), "theme, logo, ring")?);
            }
            "--apps" => {
                let v = value(&mut it, &arg)?;
                a.given.set("apps", one_of(&v, AppStyle::parse(&v).is_some(), "color, tinted")?);
            }
            "--folders" => {
                let v = value(&mut it, &arg)?;
                a.given.set("folders", one_of(&v, Folders::parse(&v).is_some(), "standard, color")?);
            }
            "--inherits" => a.given.set("inherits", value(&mut it, &arg)?),
            "--style" => {
                let v = value(&mut it, &arg)?;
                a.style = Some(Style::parse(&v).ok_or(format!("{v} isn't one of modern, retro, glass, beige."))?);
            }
            "--accent" => a.accent = Some(colors::parse_hex(&value(&mut it, &arg)?).ok_or("--accent needs a color, such as 3584e4")?),
            "--dark" => a.dark = Some(true),
            "--light" => a.dark = Some(false),
            "--config" => a.config = Some(PathBuf::from(value(&mut it, &arg)?)),
            "--to" => a.icons = Some(PathBuf::from(value(&mut it, &arg)?)),
            "--use" => a.use_it = true,
            "-h" | "--help" => a.command = "help".into(),
            s => return Err(format!("{s} isn't an option. See rivet-icons --help.")),
        }
    }
    Ok(a)
}

impl Args {
    fn inputs(&self) -> Inputs {
        let file = self.config.clone().unwrap_or_else(rivet_icons::settings_path);
        let mut s = Settings::read(&file);
        for (k, v) in self.given.lines() {
            s.set(k, v);
        }
        let mut options = Options::from_settings(&s);
        options.on = true;
        let mut colors = Colors::desktop();
        if let Some(dark) = self.dark
            && dark != colors.dark
        {
            let [r, g, b] = rivet_look::theme::SURFACES[if dark { 0 } else { 1 }];
            colors = Colors { surface: [r, g, b], on_surface: if dark { [0xd6; 3] } else { [0x2a; 3] }, dark, ..colors };
        }
        if let Some(accent) = self.accent {
            colors = Colors { accent, on_accent: colors::on(accent), ..colors };
        }
        Inputs { options, colors, style: self.style.unwrap_or_else(rivet_look::style::desktop) }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let a = parse(args)?;
    let icons = a.icons.clone().unwrap_or_else(follow::icons_home);
    match a.command.as_str() {
        "install" => {
            let Inputs { options, colors, style } = a.inputs();
            let before = follow::current();
            let inherits = theme::inherits(&options.inherits, if before == FOLDER { &options.before } else { &before });
            let rep = theme::write(&icons, &colors, &options.resolve(style), &inherits, &theme::app_icons()).map_err(|e| e.to_string())?;
            println!("Drew {} apps ({} from their own artwork) and {} folders and files in {} ms, in {}", rep.framed + rep.unframed, rep.framed, rep.drawn, rep.millis, rep.dir.display());
            if a.use_it {
                follow::set_desktop(FOLDER);
                println!("It's now the desktop's icon theme.");
            }
            // Windows already open take up what was drawn, if GNOME's setting names the theme.
            follow::reload(&icons);
            Ok(())
        }
        "follow" => {
            println!("Following the desktop's colors into {}. Stop with Ctrl+C.", icons.join(FOLDER).display());
            follow::run(&icons, || a.inputs(), a.use_it, |rep| println!("Drew the theme in {} ms", rep.millis), None);
            Ok(())
        }
        "remove" => match theme::remove(&icons).map_err(|e| e.to_string())? {
            Some(dir) => {
                if follow::current() == FOLDER {
                    let before = Options::load().before;
                    follow::set_desktop(if before.is_empty() { "Adwaita" } else { &before });
                }
                println!("Removed {}", dir.display());
                Ok(())
            }
            None => {
                println!("It isn't installed in {}", icons.display());
                Ok(())
            }
        },
        "version" => {
            println!("rivet-icons {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "help" | "" | "-h" | "--help" => {
            println!("{USAGE}");
            Ok(())
        }
        other => Err(format!("{other} isn't a command. See rivet-icons --help.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_its_arguments() {
        let a = parse(["install", "--shape", "circle", "--strength", "25", "--apps", "tinted", "--style", "retro", "--accent", "#c01c28", "--dark", "--to", "/tmp/i", "--use"].map(String::from).to_vec()).unwrap();
        assert_eq!((a.command.as_str(), a.style, a.accent, a.dark, a.icons.as_deref(), a.use_it), ("install", Some(Style::Retro), Some([0xc0, 0x1c, 0x28]), Some(true), Some(std::path::Path::new("/tmp/i")), true));
        let o = Options::from_settings(&a.given);
        assert_eq!((o.shape, o.strength, o.apps, o.finish), (Some(Shape::Circle), Some(0.25), Some(AppStyle::Tinted), None));
        assert!(parse(["install", "--shape", "blob"].map(String::from).to_vec()).is_err());
        assert!(parse(["install", "--strength", "300"].map(String::from).to_vec()).is_err());
        assert!(parse(["install", "--bogus"].map(String::from).to_vec()).is_err());
    }
}

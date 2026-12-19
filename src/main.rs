#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
mod game;
mod paint;
mod raster;
mod score;
mod spatial;
mod story;
mod ui;
#[cfg(windows)]
mod winaudio;
#[cfg(windows)]
mod windows;
mod world;

pub use game::App;
use std::{
    io::{self, BufWriter, Write},
    path::Path,
};
pub const W: usize = 960;
pub const H: usize = 540;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Key {
    Enter,
    Space,
    Back,
    Interact,
    Hint,
    Journal,
    Mute,
    Left,
    Right,
    Up,
    Down,
    Num(u8),
    Replay,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    pub forward: f32,
    pub right: f32,
    pub turn: f32,
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub fast: bool,
}
fn frame_buf(buf: &[u32], path: &Path) -> io::Result<()> {
    let mut f = BufWriter::new(std::fs::File::create(path)?);
    write!(f, "P6\n{W} {H}\n255\n")?;
    for &p in buf {
        f.write_all(&[(p >> 16) as u8, (p >> 8) as u8, p as u8])?;
    }
    f.flush()
}
fn frame(path: &Path) -> io::Result<()> {
    let mut g = App::new();
    let mut b = vec![0; W * H];
    g.draw(&mut b);
    frame_buf(&b, path)
}
fn wave(path: &Path) -> io::Result<()> {
    let audio = score::music();
    let n = (audio.len() * 2) as u32;
    let rate = score::RATE as u32;
    let mut f = BufWriter::new(std::fs::File::create(path)?);
    f.write_all(b"RIFF")?;
    f.write_all(&(36 + n).to_le_bytes())?;
    f.write_all(b"WAVEfmt ")?;
    f.write_all(&16u32.to_le_bytes())?;
    f.write_all(&1u16.to_le_bytes())?;
    f.write_all(&2u16.to_le_bytes())?;
    f.write_all(&rate.to_le_bytes())?;
    f.write_all(&(rate * 4).to_le_bytes())?;
    f.write_all(&4u16.to_le_bytes())?;
    f.write_all(&16u16.to_le_bytes())?;
    f.write_all(b"data")?;
    f.write_all(&n.to_le_bytes())?;
    for a in audio {
        f.write_all(&a.to_le_bytes())?;
    }
    f.flush()
}
fn diagnostic(report: &Path, frames: Option<&Path>) -> bool {
    let mut g = App::new();
    let mut p = vec![0; W * H];
    let mut failures = Vec::new();
    let run = game::journey(&mut g, |a, s| {
        if let Some(dir) = frames {
            a.draw(&mut p);
            if let Err(e) = frame_buf(&p, &dir.join(format!("{s}.ppm"))) {
                failures.push(e.to_string());
            }
        }
    });
    match run {
        Ok(r) if failures.is_empty() => std::fs::write(report, r).is_ok(),
        Ok(_) => {
            let _ = std::fs::write(report, failures.join("\n"));
            false
        }
        Err(e) => {
            let _ = std::fs::write(report, e);
            false
        }
    }
}
fn preview(fps: u32) -> io::Result<()> {
    use spatial::v;
    let mut g = App::new();
    let mut b = vec![0; W * H];
    let mut bytes = vec![0; W * H * 4];
    let stdout = std::io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    for i in 0..13 * fps {
        let t = i as f32 / fps as f32;
        g.time = t;
        if t > 3.1 {
            g.panel = game::Panel::Walk;
            g.intro = true;
            if t < 6.35 {
                g.pos = v(-51.5 - (t - 3.1) * 0.46, 1.79, 61.8 - (t - 3.1) * 0.64);
                g.yaw = -0.69;
                g.pitch = 0.016;
            } else if t < 9.5 {
                g.pos = v(48.4 + (t - 6.35) * 0.18, 1.79, 62.9 - (t - 6.35) * 0.68);
                g.yaw = 0.61;
                g.pitch = 0.023;
            } else {
                g.pos = v(-11.1 + (t - 9.5) * 0.78, 1.79, 16.3 - (t - 9.5) * 0.29);
                g.yaw = 0.58;
                g.pitch = 0.036;
            }
        }
        g.draw(&mut b);
        for (j, p) in b.iter().enumerate() {
            bytes[j * 4..j * 4 + 4].copy_from_slice(&p.to_le_bytes());
        }
        out.write_all(&bytes)?;
    }
    out.flush()
}
fn main() {
    let a: Vec<_> = std::env::args_os().skip(1).collect();
    let worked = match a.as_slice() {
        [cmd, p] if cmd == "--frame" => frame(Path::new(p)).is_ok(),
        [cmd, p] if cmd == "--wav" => wave(Path::new(p)).is_ok(),
        [cmd, p] if cmd == "--journey" => diagnostic(Path::new(p), None),
        [cmd, p, d] if cmd == "--journey" => {
            let dir = Path::new(d);
            std::fs::create_dir_all(dir).is_ok() && diagnostic(Path::new(p), Some(dir))
        }
        [cmd, v] if cmd == "--preview" => v
            .to_string_lossy()
            .parse::<u32>()
            .ok()
            .filter(|f| (12..=60).contains(f))
            .is_some_and(|f| preview(f).is_ok()),
        #[cfg(windows)]
        [cmd, p] if cmd == "--smoke" => windows::run(Some(p.clone().into())),
        #[cfg(windows)]
        [] => windows::run(None),
        _ => false,
    };
    if !worked {
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn end_to_end() {
        let mut g = App::new();
        let out = game::journey(&mut g, |_, _| {});
        assert!(out.is_ok(), "{out:?}");
        assert_eq!(g.chapter(), 6);
    }
    #[test]
    fn movement_and_bridge_boundary() {
        let mut g = App::new();
        g.press(Key::Enter);
        let p = g.pos;
        g.tick(
            0.08,
            Motion {
                forward: 1.,
                ..Motion::default()
            },
        );
        assert!(g.pos.z < p.z);
        g.press(Key::Back);
        let p = g.pos;
        g.tick(
            0.08,
            Motion {
                forward: 1.,
                ..Motion::default()
            },
        );
        assert_eq!(g.pos.z, p.z);
        assert!(!g.world.allowed(0., 0., false));
        assert!(g.world.allowed(0., 0., true));
        assert!(!g.world.allowed(8., 0., true));
    }
    #[test]
    fn depth_world_has_view_dependent_details() {
        let mut g = App::new();
        let mut a = vec![0; W * H];
        let mut b = a.clone();
        g.press(Key::Enter);
        g.draw(&mut a);
        g.yaw += 0.41;
        g.draw(&mut b);
        assert_ne!(a[W * 190..W * 385], b[W * 190..W * 385]);
        assert!(a[W * 190..W * 385].iter().any(|&p| p != a[W * 190]));
    }
    #[test]
    fn hint_and_mute_do_not_progress_story() {
        let mut g = App::new();
        g.press(Key::Mute);
        assert!(g.muted());
        assert_eq!(g.chapter(), 0);
        g.press(Key::Enter);
        g.press(Key::Hint);
        assert!(g.hint);
        assert_eq!(g.panel, game::Panel::Walk);
        assert_eq!(g.chapter(), 0);
    }
    #[test]
    fn both_flower_routes_and_all_final_answers() {
        for i in 0..3 {
            let mut g = App::new();
            g.panel = game::Panel::Flower(i);
            g.press(Key::Enter);
            assert!(g.flowers[i]);
            g.panel = game::Panel::Gift;
            g.press(Key::Num(i as u8 + 1));
            g.press(Key::Enter);
            assert_eq!(g.end, Some(i));
            assert_eq!(g.panel, game::Panel::End(0));
        }
    }
}

//! Game and narrative state. Real-time motion never advances a quest by itself.
use crate::{
    raster::Raster,
    spatial::{v, Camera, V},
    story::{BRIDGE, GAZEBO, MELODIES, MUSIC, SITES, SPAWN, START},
    world::World,
    Key, Motion, H, W,
};
use std::collections::VecDeque;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Title,
    Walk,
    Note(usize, u8),
    Lantern,
    Flower(usize),
    Melody,
    Gift,
    End(u8),
    Journal,
    Pause,
    Restart,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feedback {
    None,
    Locked,
    Planted,
    Wrong,
    SequenceOk,
}
#[derive(Clone, Copy)]
pub struct Song {
    pub round: usize,
    pub index: usize,
    pub demo: Option<f32>,
    pub lit: Option<u8>,
    pub flash: f32,
    pub tries: u8,
    pub next: u8,
}
impl Default for Song {
    fn default() -> Self {
        Self {
            round: 0,
            index: 0,
            demo: Some(-0.49),
            lit: None,
            flash: 0.,
            tries: 0,
            next: 0,
        }
    }
}

pub struct App {
    pub world: World,
    pub raster: Raster,
    pub pos: V,
    pub yaw: f32,
    pub pitch: f32,
    pub time: f32,
    pub walking_time: f32,
    pub distance: f32,
    pub panel: Panel,
    pub intro: bool,
    pub notes: [bool; 3],
    pub lights: [usize; 4],
    pub selected: usize,
    pub bridge: bool,
    pub flowers: [bool; 3],
    pub song: Song,
    pub music_done: bool,
    pub end: Option<usize>,
    pub reply: usize,
    pub muted: bool,
    pub hint: bool,
    pub feedback: Feedback,
    pub feedback_time: f32,
    tones: VecDeque<u8>,
}
impl App {
    pub fn new() -> Self {
        Self {
            world: World::new(),
            raster: Raster::new(),
            pos: SPAWN,
            yaw: 0.0,
            pitch: 0.023,
            time: 0.,
            walking_time: 0.,
            distance: 0.,
            panel: Panel::Title,
            intro: false,
            notes: [false; 3],
            lights: [1, 3, 0, 2],
            selected: 0,
            bridge: false,
            flowers: [false; 3],
            song: Song::default(),
            music_done: false,
            end: None,
            reply: 0,
            muted: false,
            hint: false,
            feedback: Feedback::None,
            feedback_time: 0.,
            tones: VecDeque::with_capacity(8),
        }
    }
    pub fn chapter(&self) -> u8 {
        if !self.intro {
            0
        } else if self.notes.iter().any(|a| !*a) {
            1
        } else if !self.bridge {
            2
        } else if self.bloom_count() < 2 {
            3
        } else if !self.music_done {
            4
        } else if self.end.is_none() {
            5
        } else {
            6
        }
    }
    pub fn bloom_count(&self) -> usize {
        self.flowers.iter().filter(|x| **x).count()
    }
    pub fn step_title(&self) -> &'static str {
        match self.chapter() {
            0 => "Прочитай письмо у ворот",
            1 => "Собери три воспоминания",
            2 => "Зажги фонари на мосту",
            3 => "Выбери два цветка для букета",
            4 => "Повтори мелодию огней",
            5 => "Дойди до беседки под луной",
            _ => "Сад останется вашим",
        }
    }
    pub fn step_sub(&self) -> String {
        match self.chapter() {
            0 => "Первый огонёк прямо перед тобой.".into(),
            1 => format!(
                "Найдено записок: {} из 3. На оборотах подсказки.",
                self.notes.iter().filter(|a| **a).count()
            ),
            2 => "Вспомни подсказки или открой дневник клавишей Tab.".into(),
            3 => format!(
                "В букете {} из 2. Можно брать любые цветы.",
                self.bloom_count()
            ),
            4 => "Звуки продублированы цветом и цифрами.".into(),
            5 => "Пусть ответ будет таким, каким хочется тебе.".into(),
            _ => "Можешь гулять по саду сколько захочешь.".into(),
        }
    }
    pub fn targets(&self) -> Vec<usize> {
        match self.chapter() {
            0 => vec![START],
            1 => (1..=3).filter(|i| !self.notes[i - 1]).collect(),
            2 => vec![BRIDGE],
            3 => (5..=7).filter(|i| !self.flowers[i - 5]).collect(),
            4 => vec![MUSIC],
            5 => vec![GAZEBO],
            _ => vec![],
        }
    }
    pub fn nearest(&self) -> Option<usize> {
        SITES
            .iter()
            .enumerate()
            .filter(|(i, _)| self.intro || *i == START)
            .map(|(i, s)| (i, s.pos().flat(self.pos)))
            .filter(|(_, r)| *r < 4.2)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|d| d.0)
    }
    pub fn camera(&self) -> Camera {
        if self.panel == Panel::Title {
            Camera::new(
                v(1.7 + (self.time * 0.25).sin() * 0.44, 2.52, 84.6),
                -0.037 + 0.033 * (self.time * 0.14).sin(),
                0.098,
            )
        } else {
            Camera::new(self.pos, self.yaw, self.pitch)
        }
    }
    pub fn muted(&self) -> bool {
        self.muted
    }
    pub fn take_tone(&mut self) -> Option<u8> {
        self.tones.pop_front()
    }
    fn tone(&mut self, k: u8) {
        if !self.muted && self.tones.len() < 8 {
            self.tones.push_back(k);
        }
    }
    fn set_feedback(&mut self, x: Feedback) {
        self.feedback = x;
        self.feedback_time = 3.0;
    }
    pub fn tick(&mut self, dt: f32, m: Motion) {
        let dt = if dt.is_finite() {
            dt.clamp(0., 0.09)
        } else {
            0.
        };
        if !matches!(self.panel, Panel::Pause | Panel::Restart) {
            self.time += dt;
        }
        self.feedback_time = (self.feedback_time - dt).max(0.);
        if self.panel == Panel::Walk {
            self.yaw = (self.yaw + m.turn * dt * 1.77 + m.mouse_x * 0.0053).rem_euclid(TAU);
            self.pitch = (self.pitch + m.mouse_y * 0.0040).clamp(-0.42, 0.38);
            let (s, c) = self.yaw.sin_cos();
            let l = (m.forward * m.forward + m.right * m.right).sqrt().max(1.);
            let speed = (if m.fast { 5.4 } else { 3.05 }) * dt / l;
            let dx = (s * m.forward + c * m.right) * speed;
            let dz = (-c * m.forward + s * m.right) * speed;
            if dx.abs() + dz.abs() > 0.00001 {
                let a = self.pos;
                if self.world.allowed(self.pos.x + dx, self.pos.z, self.bridge) {
                    self.pos.x += dx;
                }
                if self.world.allowed(self.pos.x, self.pos.z + dz, self.bridge) {
                    self.pos.z += dz;
                }
                let moved = self.pos.flat(a);
                if moved > 0.00001 {
                    self.walking_time += dt;
                    self.distance += moved;
                }
            }
        }
        if self.panel == Panel::Melody {
            self.song.flash = (self.song.flash - dt).max(0.);
            if let Some(t) = self.song.demo {
                let next = t + dt;
                let seq = MELODIES[self.song.round];
                let span = 0.66;
                if next >= 0.0
                    && self.song.next < seq.len() as u8
                    && next + 0.0001 >= self.song.next as f32 * span
                {
                    let n = seq[self.song.next as usize];
                    self.song.lit = Some(n);
                    self.song.flash = 0.44;
                    self.song.next += 1;
                    self.tone(n);
                }
                if next >= seq.len() as f32 * span + 0.13 {
                    self.song.demo = None;
                    self.song.lit = None;
                    self.song.index = 0;
                } else {
                    self.song.demo = Some(next);
                }
            }
        }
    }
    pub fn press(&mut self, k: Key) {
        if k == Key::Mute {
            self.muted = !self.muted;
            self.tones.clear();
            return;
        }
        if k == Key::Hint
            && !matches!(
                self.panel,
                Panel::Title | Panel::Pause | Panel::Restart | Panel::End(_)
            )
        {
            self.hint = !self.hint;
            return;
        }
        match self.panel {
            Panel::Title => {
                if matches!(k, Key::Enter | Key::Space | Key::Interact) {
                    self.panel = Panel::Walk;
                }
            }
            Panel::Walk => match k {
                Key::Interact | Key::Enter => {
                    if let Some(i) = self.nearest() {
                        self.interact(i);
                    }
                }
                Key::Journal => {
                    self.panel = Panel::Journal;
                }
                Key::Back => {
                    self.panel = Panel::Pause;
                }
                _ => {}
            },
            Panel::Note(i, page) => match k {
                Key::Enter | Key::Interact | Key::Space | Key::Right => {
                    if page == 0 {
                        self.panel = Panel::Note(i, 1);
                    } else {
                        if i == START {
                            self.intro = true;
                        } else {
                            self.notes[i - 1] = true;
                        }
                        self.panel = Panel::Walk;
                        self.hint = false;
                        self.tone(4);
                    }
                }
                Key::Left if page > 0 => self.panel = Panel::Note(i, page - 1),
                Key::Back => self.panel = Panel::Walk,
                _ => {}
            },
            Panel::Lantern => match k {
                Key::Left => self.selected = (self.selected + 3) % 4,
                Key::Right => self.selected = (self.selected + 1) % 4,
                Key::Num(n) if (1..=4).contains(&n) => self.selected = (n - 1) as usize,
                Key::Up | Key::Interact | Key::Space => self.cycle_lantern(1),
                Key::Down => self.cycle_lantern(3),
                Key::Enter => {
                    if self.lights == [0, 1, 2, 3] {
                        self.bridge = true;
                        self.hint = false;
                        self.feedback_time = 0.;
                        self.panel = Panel::Walk;
                        self.tone(4);
                    } else {
                        self.set_feedback(Feedback::Wrong);
                    }
                }
                Key::Back => self.panel = Panel::Walk,
                _ => {}
            },
            Panel::Flower(i) => match k {
                Key::Enter | Key::Space | Key::Interact => {
                    self.flowers[i] = true;
                    self.panel = Panel::Walk;
                    self.set_feedback(Feedback::Planted);
                    self.tone(5);
                    if self.bloom_count() >= 2 {
                        self.hint = false;
                    }
                }
                Key::Back => self.panel = Panel::Walk,
                _ => {}
            },
            Panel::Melody => match k {
                Key::Back => self.panel = Panel::Walk,
                Key::Replay => {
                    self.begin_round(-0.27);
                    self.tones.clear();
                }
                Key::Num(i) if (1..=4).contains(&i) => self.tap(i - 1),
                _ => {}
            },
            Panel::Gift => match k {
                Key::Left | Key::Up => self.reply = (self.reply + 2) % 3,
                Key::Right | Key::Down => self.reply = (self.reply + 1) % 3,
                Key::Num(n) if (1..=3).contains(&n) => self.reply = (n - 1) as usize,
                Key::Enter | Key::Interact | Key::Space => {
                    self.end = Some(self.reply);
                    self.panel = Panel::End(0);
                    self.hint = false;
                    self.tone(4);
                }
                Key::Back => self.panel = Panel::Walk,
                _ => {}
            },
            Panel::End(page) => match k {
                Key::Enter | Key::Interact | Key::Space | Key::Right => {
                    if page == 0 {
                        self.panel = Panel::End(1);
                    } else {
                        self.panel = Panel::Walk;
                    }
                }
                Key::Left if page == 1 => self.panel = Panel::End(0),
                Key::Back => self.panel = Panel::Walk,
                _ => {}
            },
            Panel::Journal => {
                if matches!(k, Key::Journal | Key::Back | Key::Enter | Key::Interact) {
                    self.panel = Panel::Walk;
                }
            }
            Panel::Pause => match k {
                Key::Enter | Key::Back | Key::Space => self.panel = Panel::Walk,
                Key::Replay => self.panel = Panel::Restart,
                _ => {}
            },
            Panel::Restart => match k {
                Key::Back => self.panel = Panel::Pause,
                Key::Enter => {
                    self.reset();
                }
                _ => {}
            },
        }
    }
    fn reset(&mut self) {
        self.pos = SPAWN;
        self.yaw = 0.;
        self.pitch = 0.023;
        self.time = 0.;
        self.distance = 0.;
        self.walking_time = 0.;
        self.panel = Panel::Title;
        self.intro = false;
        self.notes = [false; 3];
        self.lights = [1, 3, 0, 2];
        self.selected = 0;
        self.bridge = false;
        self.flowers = [false; 3];
        self.song = Song::default();
        self.music_done = false;
        self.end = None;
        self.reply = 0;
        self.hint = false;
        self.feedback = Feedback::None;
        self.feedback_time = 0.;
        self.tones.clear();
    }
    fn interact(&mut self, i: usize) {
        let phase = self.chapter();
        match i {
            0..=3 => {
                if i == 0 || self.intro {
                    self.panel = Panel::Note(i, 0);
                }
            }
            BRIDGE if phase == 2 => {
                self.panel = Panel::Lantern;
                self.feedback_time = 0.;
            }
            BRIDGE if !self.bridge => self.set_feedback(Feedback::Locked),
            5..=7 if phase == 3 && !self.flowers[i - 5] => {
                self.panel = Panel::Flower(i - 5);
            }
            5..=7 if phase < 3 => self.set_feedback(Feedback::Locked),
            MUSIC if phase == 4 => {
                self.panel = Panel::Melody;
                self.begin_round(-0.49);
            }
            MUSIC if phase < 4 => self.set_feedback(Feedback::Locked),
            GAZEBO if phase == 5 => self.panel = Panel::Gift,
            GAZEBO if phase == 6 => self.panel = Panel::End(0),
            GAZEBO if phase < 5 => self.set_feedback(Feedback::Locked),
            _ => {}
        }
    }
    fn cycle_lantern(&mut self, n: usize) {
        self.lights[self.selected] = (self.lights[self.selected] + n) % 4;
        self.feedback_time = 0.;
        self.tone(self.lights[self.selected] as u8);
    }
    fn begin_round(&mut self, delay: f32) {
        self.song.demo = Some(delay);
        self.song.index = 0;
        self.song.next = 0;
        self.song.lit = None;
        self.song.flash = 0.;
    }
    fn tap(&mut self, n: u8) {
        if self.song.demo.is_some() {
            return;
        }
        let seq = MELODIES[self.song.round];
        if seq[self.song.index] != n {
            self.song.tries = self.song.tries.saturating_add(1);
            self.set_feedback(Feedback::Wrong);
            self.begin_round(-0.52);
            return;
        }
        self.tone(n);
        self.song.index += 1;
        self.song.lit = Some(n);
        self.song.flash = 0.37;
        if self.song.index == seq.len() {
            self.set_feedback(Feedback::SequenceOk);
            if self.song.round + 1 == MELODIES.len() {
                self.music_done = true;
                self.panel = Panel::Walk;
                self.hint = false;
                self.tone(4);
            } else {
                self.song.round += 1;
                self.begin_round(-0.76);
            }
        }
    }
    pub fn draw(&mut self, pix: &mut [u32]) {
        debug_assert_eq!(pix.len(), W * H);
        let cam = self.camera();
        let phase = self.chapter();
        self.raster
            .view(pix, &self.world, cam, self.time, phase, self.bridge);
        crate::ui::draw(self, pix, cam);
    }
}
// Used by the release diagnostics: drive the same movement, collision, keys and puzzle state.
pub fn walk_to(g: &mut App, x: f32, z: f32, range: f32) -> Result<(), String> {
    for _ in 0..34_000 {
        let dx = x - g.pos.x;
        let dz = z - g.pos.z;
        if dx.hypot(dz) <= range {
            return Ok(());
        }
        let yaw = dx.atan2(-dz);
        let off = (yaw - g.yaw + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
        g.tick(
            0.055,
            Motion {
                forward: 1.,
                mouse_x: off / 0.0053,
                ..Motion::default()
            },
        );
    }
    Err(format!(
        "blocked route to ({x},{z}) at ({:.1},{:.1})",
        g.pos.x, g.pos.z
    ))
}
pub fn journey<F: FnMut(&mut App, &str)>(g: &mut App, mut capture: F) -> Result<String, String> {
    fn near(g: &mut App, i: usize) -> Result<(), String> {
        let s = &SITES[i];
        walk_to(g, s.x, s.z, 3.7)?;
        if g.nearest() != Some(i) {
            return Err(format!("expected landmark {i} near {:?}", g.pos));
        }
        g.press(Key::Interact);
        Ok(())
    }
    use Key::{Down, Enter, Num, Right, Up};
    capture(g, "title");
    g.press(Enter);
    g.press(Key::Hint);
    capture(g, "arrival");
    g.press(Key::Hint);
    near(g, 0)?;
    capture(g, "letter");
    g.press(Enter);
    g.press(Enter);
    for i in [1, 2, 3] {
        near(g, i)?;
        g.press(Enter);
        g.press(Enter);
    }
    g.press(Key::Journal);
    capture(g, "journal");
    g.press(Key::Journal);
    near(g, BRIDGE)?;
    capture(g, "lanterns");
    g.press(Enter);
    if g.bridge || g.feedback != Feedback::Wrong {
        return Err("wrong lantern arrangement accepted".into());
    }
    for i in 0..4 {
        g.press(Num((i + 1) as u8));
        while g.lights[i] != i {
            g.press(Up);
        }
    }
    g.press(Enter);
    if !g.bridge {
        return Err("bridge did not open".into());
    }
    walk_to(g, 0., 0., 0.30)?;
    walk_to(g, 0., -9., 0.30)?;
    for i in [5, 6] {
        near(g, i)?;
        capture(g, if i == 5 { "bouquet" } else { "jasmine" });
        g.press(Enter);
    }
    near(g, MUSIC)?;
    capture(g, "music");
    for k in 0..3 {
        for _ in 0..120 {
            if g.song.demo.is_none() {
                break;
            }
            g.tick(0.06, Motion::default());
            g.take_tone();
        }
        if k == 0 {
            let wrong = (MELODIES[k][0] + 1) % 4;
            g.press(Num(wrong + 1));
            if g.song.tries == 0 || g.song.round != 0 {
                return Err("melody error path not handled".into());
            }
            g.press(Key::Replay);
            for _ in 0..120 {
                if g.song.demo.is_none() {
                    break;
                }
                g.tick(0.06, Motion::default());
                g.take_tone();
            }
        }
        for n in MELODIES[k] {
            g.press(Num(n + 1));
        }
    }
    if !g.music_done {
        return Err("melody did not complete".into());
    }
    near(g, GAZEBO)?;
    capture(g, "reply");
    g.press(Down);
    g.press(Num(3));
    g.press(Enter);
    capture(g, "finale");
    g.press(Right);
    g.press(Enter);
    if g.end != Some(2) || g.chapter() != 6 || g.panel != Panel::Walk {
        return Err("missing ending".into());
    }
    Ok(format!("completed=true\nnotes=3\nbridge=open\nflowers={}\nmusic_rounds=3\nending=3\nmovement_distance_m={:.1}\nmovement_simulated_seconds={:.1}\n",g.bloom_count(),g.distance,g.walking_time))
}

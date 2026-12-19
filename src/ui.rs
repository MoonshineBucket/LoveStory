//! Readable Russian HUD, dialogue cards and puzzle panels rendered at game resolution.
use crate::{
    game::{App, Feedback, Panel},
    paint::{measure, Canvas, BODY, HEADING, HERO, LABEL, SMALL, TINY},
    spatial::{mix, v, Camera, Rgb},
    story::{
        AMBER, CLUES, ENDINGS, FLOWERS, FLOWER_TEXT, MELODIES, MINT, MOON, MUSIC_NAMES, NOTES,
        NOTE_TITLES, REPLIES, ROSE, SITES, SYMBOLS, TONES,
    },
    H, W,
};

const INK: Rgb = [255, 244, 238];
const SILVER: Rgb = [181, 188, 216];
const MID: Rgb = [213, 215, 229];
const NIGHT: Rgb = [18, 21, 41];
const PAPER: Rgb = [251, 235, 216];
const PRINT: Rgb = [58, 47, 63];
const SOFT: Rgb = [122, 88, 103];
const FAINT: Rgb = [130, 139, 174];

pub fn draw(g: &App, pix: &mut [u32], cam: Camera) {
    let mut c = Canvas { p: pix };
    match g.panel {
        Panel::Title => title(&mut c, g),
        Panel::Walk => hud(&mut c, g, cam),
        Panel::Note(i, p) => note(&mut c, i, p),
        Panel::Lantern => lantern(&mut c, g),
        Panel::Flower(i) => flower(&mut c, i),
        Panel::Melody => melody(&mut c, g),
        Panel::Gift => reply(&mut c, g),
        Panel::End(p) => end(&mut c, g, p),
        Panel::Journal => journal(&mut c, g),
        Panel::Pause | Panel::Restart => pause(&mut c, g),
    }
}
fn letters(c: &mut Canvas, x: i32, y: i32, s: &str, tone: Rgb) {
    let mut x = x;
    for ch in s.chars() {
        let mut b = [0; 4];
        let p = ch.encode_utf8(&mut b);
        c.text(TINY, x, y, p, tone);
        x += measure(TINY, p) + 1;
    }
}
fn key(c: &mut Canvas, x: i32, y: i32, s: &str, tone: Rgb) -> i32 {
    let w = measure(LABEL, s) + 19;
    c.round(x, y, w, 28, 8, mix(tone, NIGHT, 0.77), 0.94);
    c.center(LABEL, x + w / 2, y + 2, s, tone);
    w
}
fn action(c: &mut Canvas, x: i32, y: i32, k: &str, label: &str, tone: Rgb) {
    let w = key(c, x, y, k, tone);
    c.text(SMALL, x + w + 9, y + 3, label, INK);
}
fn heading(c: &mut Canvas, x: i32, y: i32, tag: &str, title: &str, tone: Rgb) {
    letters(c, x, y, tag, tone);
    c.text(HEADING, x, y + 18, title, INK);
}
fn title(c: &mut Canvas, g: &App) {
    for x in 0..550 {
        let t = 1. - x as f32 / 551.;
        c.rect(x, 0, 1, H as i32, [10, 13, 28], 0.89 * t.powf(0.75));
    }
    c.rect(0, H as i32 - 58, W as i32, 58, [13, 15, 32], 0.78);
    c.rect(52, 104, 34, 2, ROSE, 1.);
    letters(c, 96, 98, "ИГРА-ПИСЬМО  •  ВЕЧЕР В САДУ", ROSE);
    c.text(HERO, 50, 123, "Love Story", INK);
    c.text(HEADING, 55, 218, "Сад наших огней", AMBER);
    c.wrap(
        BODY,
        57,
        283,
        343,
        "Одна прогулка, несколько тихих признаний и целый сад, в котором сегодня никто не спешит.",
        MID,
    );
    let pulse = 0.1 + 0.08 * (g.time * 1.7).sin();
    c.round(53, 408, 250, 51, 13, ROSE, 0.12 + pulse);
    action(c, 67, 420, "Enter", "Начать прогулку", AMBER);
    letters(
        c,
        53,
        497,
        "РУССКИЙ ТЕКСТ  •  ОФЛАЙН  •  БЕЗ СПЕШКИ",
        SILVER,
    );
    c.text(
        SMALL,
        716,
        491,
        if g.muted {
            "M  Звук выключен"
        } else {
            "M  Звук включён"
        },
        SILVER,
    );
}
fn hud(c: &mut Canvas, g: &App, cam: Camera) {
    let tg = g.targets();
    let goal = tg
        .iter()
        .min_by(|a, b| {
            SITES[**a]
                .pos()
                .flat(g.pos)
                .total_cmp(&SITES[**b].pos().flat(g.pos))
        })
        .copied();
    for &i in &tg {
        let s = &SITES[i];
        let d = s.pos().flat(g.pos);
        if d > 90. || d < 3.7 {
            continue;
        }
        if let Some((x, y, _)) = cam.project(v(s.x, 2.77, s.z)) {
            if (53.0..907.0).contains(&x) && (110.0..449.0).contains(&y) {
                let (x, y) = (x as i32, y as i32);
                let pulse = (g.time * 2.7).sin();
                let wide = if d < 14. || g.hint {
                    measure(TINY, s.title) + 26
                } else {
                    0
                };
                c.circle(x, y, 7, [17, 23, 43], 0.78);
                c.circle(x, y, 4, s.tone, 0.86);
                if wide > 0 {
                    c.round(x - wide / 2, y + 15, wide, 24, 8, NIGHT, 0.85);
                    c.center(TINY, x, y + 18, s.title, s.tone);
                }
                if g.hint {
                    c.circle(x, y, 9 + ((pulse + 1.) * 2.) as i32, s.tone, 0.17);
                }
            }
        }
    }
    c.round(20, 20, 391, 83, 15, NIGHT, 0.89);
    letters(
        c,
        35,
        29,
        &format!("САД НАШИХ ОГНЕЙ   /   {:02}", 1 + g.chapter().min(5)),
        ROSE,
    );
    c.text(LABEL, 35, 49, g.step_title(), INK);
    c.text(TINY, 35, 75, &g.step_sub(), SILVER);
    let n = g.chapter().min(6);
    c.round(778, 20, 162, 63, 15, NIGHT, 0.82);
    letters(c, 792, 29, "ГЛАВЫ", SILVER);
    for k in 0..6 {
        let done = k < n;
        c.circle(
            800 + k as i32 * 23,
            62,
            5,
            if done {
                AMBER
            } else if n == k {
                ROSE
            } else {
                [93, 100, 132]
            },
            if n == k || done { 0.95 } else { 0.79 },
        );
        if n == k {
            c.circle(800 + k as i32 * 23, 62, 8, ROSE, 0.10);
        }
    }
    if let Some(i) = goal {
        let s = &SITES[i];
        let d = s.pos().flat(g.pos);
        let bearing = (s.x - g.pos.x).atan2(g.pos.z - s.z);
        let dir = (bearing - g.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        let arrow = if dir.abs() < 0.17 {
            "↑"
        } else if dir < 0. {
            "←"
        } else {
            "→"
        };
        if d > 4.0 {
            let msg = format!("{arrow}   {}  •  {:.0} м", s.title, d);
            let w = measure(SMALL, &msg) + 25;
            c.round(480 - w / 2, 104, w, 27, 9, NIGHT, 0.84);
            c.center(SMALL, 480, 108, &msg, s.tone);
        }
        if g.hint {
            let m = match g.chapter() {
                0 => "Иди к золотому свету у ворот.",
                1 => "На карте Tab отмечены все три места. Можно начать с любого.",
                2 => "Мост в центре сада. Выбери четыре знака, затем нажми Enter.",
                3 => "Выбери любые два отмеченных цветника.",
                4 => "R повторяет показ. Цвет и цифра не меняются.",
                _ => "Продолжай к розовым огням на северной дорожке.",
            };
            let w = measure(SMALL, m) + 33;
            c.round(480 - w / 2, 388, w, 34, 10, NIGHT, 0.92);
            c.center(SMALL, 480, 395, m, AMBER);
        }
    }
    if let Some(i) = g.nearest() {
        let text = match i {
            0..=3 => "Прочитать",
            4 if !g.bridge => "Осмотреть фонари",
            4 => "Осмотреть мост",
            5..=7 if g.chapter() == 3 && !g.flowers[i - 5] => "Выбрать цветок",
            5..=7 => "Осмотреть цветник",
            8 if g.chapter() == 4 => "Начать мелодию",
            8 => "Осмотреть павильон",
            9 if g.chapter() == 6 => "Перечитать финал",
            _ => "Подойти к письму",
        };
        let label = format!("{} · {text}", SITES[i].title);
        let w = measure(SMALL, &label) + 83;
        c.round(480 - w / 2, 432, w, 42, 12, NIGHT, 0.93);
        action(c, 480 - w / 2 + 9, 439, "E", &label, SITES[i].tone);
    } else {
        c.rect(478, 269, 5, 1, INK, 0.65);
        c.rect(480, 267, 1, 5, INK, 0.65);
    }
    if g.feedback_time > 0. {
        let s = match g.feedback {
            Feedback::Locked => "Здесь ещё тихо. Сначала загляни к текущей цели.",
            Feedback::Planted => "Цветок в букете.",
            Feedback::SequenceOk => "Мелодия собрана.",
            _ => "",
        };
        if !s.is_empty() {
            let w = measure(SMALL, s) + 24;
            c.round(480 - w / 2, 342, w, 30, 9, NIGHT, 0.87);
            c.center(SMALL, 480, 348, s, AMBER);
        }
    }
    c.round(20, 497, 920, 27, 9, NIGHT, 0.77);
    c.text(TINY,32,501,"WASD  идти    ← →  смотреть / ПКМ    Shift  быстрее    E  действие    Tab  карта    H  подсказка",MID);
    c.text(
        TINY,
        778,
        501,
        if g.muted {
            "M  без звука"
        } else {
            "M  звук"
        },
        SILVER,
    );
    c.text(TINY, 871, 501, "Esc  пауза", SILVER);
}
fn note(c: &mut Canvas, i: usize, p: u8) {
    c.shade(NIGHT, 0.48);
    c.round(147, 92, 666, 374, 19, [5, 9, 21], 0.62);
    c.round(151, 86, 658, 370, 17, [228, 190, 166], 1.);
    c.round(153, 88, 654, 366, 15, PAPER, 1.);
    c.rect(184, 123, 30, 2, SOFT, 1.);
    letters(
        c,
        223,
        115,
        if i == 0 {
            "КОНВЕРТ У ВОРОТ"
        } else {
            "ИЗ ДНЕВНИКА САДА"
        },
        SOFT,
    );
    c.text(HEADING, 184, 147, NOTE_TITLES[i], PRINT);
    c.wrap(BODY, 184, 220, 590, NOTES[i][p as usize], PRINT);
    c.rect(184, 379, 592, 1, [209, 183, 170], 0.90);
    c.text(
        SMALL,
        183,
        403,
        if p == 0 {
            "Enter  перевернуть  ·  Esc  отложить"
        } else {
            "Enter  дочитать  ·  ←  назад"
        },
        SOFT,
    );
    c.text(
        LABEL,
        730,
        398,
        if p == 0 { "1 / 2" } else { "2 / 2" },
        SOFT,
    );
}
fn symbol(c: &mut Canvas, s: usize, x: i32, y: i32, color: Rgb) {
    let faint = mix(NIGHT, color, 0.5);
    match s {
        0 => {
            c.rect(x - 13, y - 1, 26, 17, color, 1.);
            for j in 0..14 {
                c.rect(x - j, y - 15 + j, 2 * j + 1, 1, color, 1.);
            }
            c.rect(x - 3, y + 4, 7, 12, faint, 1.);
        }
        1 => {
            c.circle(x, y, 15, color, 1.);
            c.circle(x + 6, y - 5, 13, [35, 31, 53], 1.);
        }
        2 => {
            for i in -12i32..=12 {
                let k = 12 - i.abs();
                c.rect(x + i, y - i / 2 - k / 2, 1, k + 1, color, 1.);
            }
            c.line(x - 13, y + 10, x + 12, y - 7, faint, 1.);
        }
        _ => {
            for j in 0..12 {
                c.rect(x - 16 + j, y - 6 + j, 13 - j / 2, 2, color, 0.95);
                c.rect(x + 2 + j, y + 4 - j, 13 - j / 2, 2, color, 0.95);
            }
            c.circle(x + 2, y + 5, 4, color, 1.);
        }
    }
}
fn lantern(c: &mut Canvas, g: &App) {
    c.shade(NIGHT, 0.43);
    c.card(92, 56, 776, 430);
    heading(c, 124, 80, "02  /  МОСТ", "Четыре фонаря", AMBER);
    c.text(
        SMALL,
        124,
        139,
        "Поверни пластины, чтобы на мосту зажёгся правильный ряд.",
        MID,
    );
    for i in 0..4 {
        let x = 124 + i as i32 * 180;
        let s = g.lights[i];
        let col = TONES[s];
        let is = g.selected == i;
        c.round(
            x,
            179,
            164,
            103,
            13,
            if is { col } else { [107, 104, 143] },
            if is { 0.97 } else { 0.55 },
        );
        c.round(x + 1, 180, 162, 101, 12, [35, 31, 53], 1.);
        c.text(TINY, x + 13, 186, &format!("{:02}", i + 1), SILVER);
        symbol(c, s, x + 82, 218, col);
        c.center(SMALL, x + 82, 252, SYMBOLS[s], col);
    }
    for (i, s) in CLUES.iter().enumerate() {
        c.text(SMALL, 126, 298 + i as i32 * 22, s, MID);
    }
    if g.feedback == Feedback::Wrong && g.feedback_time > 0. {
        c.text(
            SMALL,
            126,
            366,
            "Не тот порядок. Можно менять знаки сколько угодно.",
            ROSE,
        );
    } else if g.hint {
        c.text(
            SMALL,
            126,
            366,
            "Подсказка: начни с Дома. Луна должна стоять прямо за ним.",
            AMBER,
        );
    }
    c.rect(125, 404, 710, 1, [109, 103, 132], 0.65);
    c.text(
        SMALL,
        125,
        428,
        "← →  фонарь    ↑ ↓  вращать знак    Enter  проверить    H  подсказка    Esc  вернуться",
        INK,
    );
}
fn flower(c: &mut Canvas, i: usize) {
    c.shade(NIGHT, 0.43);
    c.card(187, 103, 586, 337);
    let color = SITES[5 + i].tone;
    heading(c, 222, 128, "03  /  В ТВОЙ БУКЕТ", FLOWERS[i], color);
    let (x, y) = (667, 203);
    for j in 0..8 {
        let a = j as f32 * std::f32::consts::TAU / 8.;
        c.circle(
            x + (a.cos() * 24.) as i32,
            y + (a.sin() * 24.) as i32,
            14,
            color,
            0.74,
        );
    }
    c.circle(x, y, 13, AMBER, 1.);
    c.line(x, y + 24, x - 5, y + 69, MINT, 1.);
    c.wrap(BODY, 222, 235, 391, FLOWER_TEXT[i], MID);
    action(c, 222, 373, "Enter", "Положить в букет", color);
    c.text(SMALL, 478, 377, "Esc  оставить", SILVER);
}
fn melody(c: &mut Canvas, g: &App) {
    c.shade(NIGHT, 0.46);
    c.card(92, 53, 776, 432);
    heading(c, 123, 79, "04  /  ПАВИЛЬОН", "Мелодия огней", MOON);
    c.text(
        SMALL,
        124,
        140,
        &format!(
            "Часть {} из 3. Смотри, какие огни вспыхивают, затем повтори.",
            g.song.round + 1
        ),
        MID,
    );
    let seq = MELODIES[g.song.round];
    let watching = g.song.demo.is_some();
    let done = if watching {
        g.song.next as usize
    } else {
        g.song.index
    };
    for i in 0..seq.len() {
        c.circle(
            133 + i as i32 * 24,
            190,
            5,
            if i < done { MOON } else { FAINT },
            if i < done { 1. } else { 0.44 },
        );
    }
    c.text(
        LABEL,
        277,
        174,
        if watching {
            "Смотри и слушай…"
        } else {
            "Твоя очередь"
        },
        if watching { MOON } else { AMBER },
    );
    for i in 0..4 {
        let x = 124 + i as i32 * 180;
        let tone = TONES[i];
        let lit = g.song.lit == Some(i as u8) && g.song.flash > 0.01;
        let help = g.hint && !watching && seq.get(g.song.index) == Some(&(i as u8));
        let color = if lit {
            tone
        } else if help {
            MINT
        } else {
            [100, 103, 145]
        };
        c.round(x, 219, 164, 103, 15, color, if lit { 1. } else { 0.66 });
        c.round(
            x + 1,
            220,
            162,
            101,
            14,
            if lit {
                mix(NIGHT, tone, 0.53)
            } else {
                [36, 39, 68]
            },
            1.,
        );
        c.center(
            HEADING,
            x + 82,
            226,
            &(i + 1).to_string(),
            if lit { INK } else { tone },
        );
        c.center(SMALL, x + 82, 282, MUSIC_NAMES[i], INK);
    }
    let line = if g.feedback_time > 0. && g.feedback == Feedback::Wrong {
        "Ничего страшного. Мелодия повторится сначала."
    } else if g.feedback_time > 0. && g.feedback == Feedback::SequenceOk {
        "Получилось. Дальше ещё несколько огней."
    } else if g.hint {
        "Следующий нужный огонь отмечен мятной рамкой."
    } else {
        "Можно пройти без звука: вспышки, цвета и цифры показывают всё то же."
    };
    c.text(SMALL, 125, 352, line, MID);
    c.rect(125, 403, 710, 1, [109, 103, 132], 0.65);
    c.text(
        SMALL,
        125,
        428,
        "1–4  нажать светящуюся клавишу    R  повторить    H  помощь    Esc  вернуться",
        INK,
    );
}
fn reply(c: &mut Canvas, g: &App) {
    c.shade(NIGHT, 0.40);
    c.card(133, 55, 694, 427);
    heading(
        c,
        167,
        81,
        "05  /  БЕСЕДКА",
        "Что ты напишешь в ответ?",
        ROSE,
    );
    c.wrap(SMALL,168,144,618,"На столе два стакана чая, место для твоего букета и пустая карточка. Не ищи правильных слов: подходит любой из ответов.",MID);
    for (i, s) in REPLIES.iter().enumerate() {
        let y = 212 + i as i32 * 53;
        let on = g.reply == i;
        c.round(
            169,
            y,
            621,
            44,
            10,
            if on { ROSE } else { FAINT },
            if on { 0.88 } else { 0.25 },
        );
        c.round(
            170,
            y + 1,
            619,
            42,
            9,
            if on { [62, 39, 65] } else { [32, 33, 55] },
            1.,
        );
        c.text(
            LABEL,
            185,
            y + 10,
            &format!("{}   {s}", i + 1),
            if on { INK } else { MID },
        );
    }
    c.text(
        SMALL,
        169,
        405,
        "↑ ↓ / 1–3  выбрать       Enter  оставить записку       Esc  вернуться",
        INK,
    );
}
fn end(c: &mut Canvas, g: &App, p: u8) {
    c.shade(NIGHT, 0.43);
    c.card(149, 100, 662, 347);
    let i = g.end.unwrap_or(0);
    let msg = if p == 0 { REPLIES[i] } else { ENDINGS[i] };
    c.center(
        HEADING,
        480,
        119,
        if p == 0 {
            "Твоё письмо"
        } else {
            "Теплее, когда вдвоём"
        },
        INK,
    );
    c.center(SMALL, 480, 180, "♥   •   ♥", ROSE);
    if p == 0 {
        c.center(BODY, 480, 217, msg, AMBER);
    } else {
        c.wrap(BODY, 192, 218, 573, msg, INK);
    }
    if p == 0 {
        let s = g
            .flowers
            .iter()
            .enumerate()
            .filter(|(_, r)| **r)
            .map(|(i, _)| FLOWERS[i])
            .collect::<Vec<_>>()
            .join(" и ");
        c.center(
            SMALL,
            480,
            281,
            &format!("Букет остался на столе: {s}."),
            MID,
        );
    } else {
        c.center(
            SMALL,
            480,
            311,
            "Спасибо, что провела этот вечер в нашем саду.",
            ROSE,
        );
    }
    c.rect(190, 358, 580, 1, [108, 99, 138], 0.64);
    action(
        c,
        191,
        385,
        "Enter",
        if p == 0 {
            "Увидеть ответ"
        } else {
            "Остаться в саду"
        },
        AMBER,
    );
    c.text(
        SMALL,
        677,
        391,
        if p == 0 { "1 / 2" } else { "2 / 2" },
        SILVER,
    );
}
fn journal(c: &mut Canvas, g: &App) {
    c.shade(NIGHT, 0.50);
    c.card(56, 44, 848, 453);
    heading(c, 88, 65, "КАРТА И ДНЕВНИК", "Сад с высоты", MOON);
    let mx = 87;
    let my = 137;
    c.round(mx, my, 385, 307, 13, [39, 55, 75], 1.);
    c.rect(mx + 1, my + 133, 383, 27, [42, 93, 123], 0.87);
    for i in 0..25 {
        let x = mx + 5 + 15 * i;
        let y = my + 136 + (i * 11) % 16;
        c.rect(x, y, 8, 1, [143, 185, 203], 0.44);
    }
    c.rect(
        mx + 186,
        my + 133,
        13,
        27,
        if g.bridge { AMBER } else { [105, 97, 128] },
        0.92,
    );
    let proj = |x: f32, z: f32| (mx + 193 + (x * 2.14) as i32, my + 147 + (z * 1.27) as i32);
    let links = [
        (0, 1),
        (0, 2),
        (1, 3),
        (3, 4),
        (2, 4),
        (4, 5),
        (4, 6),
        (5, 8),
        (6, 7),
        (7, 9),
        (8, 9),
    ];
    for (a, b) in links {
        let (x, y) = proj(SITES[a].x, SITES[a].z);
        let (u, w) = proj(SITES[b].x, SITES[b].z);
        c.line(x, y, u, w, [138, 137, 156], 0.46);
    }
    let targets = g.targets();
    for (i, s) in SITES.iter().enumerate() {
        let (x, y) = proj(s.x, s.z);
        let active = targets.contains(&i);
        c.circle(
            x,
            y,
            if active { 7 } else { 5 },
            s.tone,
            if active { 1. } else { 0.60 },
        );
        if active {
            c.circle(x, y, 11, s.tone, 0.23);
        }
        let n = i + 1;
        c.text(TINY, x + 8, y - 10, &n.to_string(), INK);
    }
    let (x, y) = proj(g.pos.x, g.pos.z);
    c.circle(x, y, 7, INK, 0.94);
    c.circle(x, y, 3, ROSE, 1.);
    let x2 = x + (g.yaw.sin() * 13.) as i32;
    let y2 = y - (g.yaw.cos() * 13.) as i32;
    c.line(x, y, x2, y2, INK, 0.88);
    c.text(TINY, 99, 145, "СЕВЕР ↑", MID);
    c.text(TINY, 98, 418, "● Ты   • Яркие точки: текущая цель", INK);
    letters(c, 505, 140, "ТЕКУЩАЯ ЦЕЛЬ", AMBER);
    c.text(LABEL, 505, 158, g.step_title(), INK);
    let short = g
        .targets()
        .iter()
        .map(|&i| format!("{}  {}", i + 1, SITES[i].title))
        .collect::<Vec<_>>();
    for (i, k) in short.iter().enumerate() {
        c.text(SMALL, 505, 191 + i as i32 * 22, k, SITES[targets[i]].tone);
    }
    letters(c, 505, 274, "ПОДСКАЗКИ ИЗ ЗАПИСОК", MOON);
    for (i, s) in CLUES.iter().enumerate() {
        c.text(
            TINY,
            505,
            300 + i as i32 * 33,
            if g.notes[i] {
                s
            } else {
                "Ещё не найдена."
            },
            if g.notes[i] { INK } else { FAINT },
        );
    }
    c.text(SMALL, 87, 460, "Tab / Esc  закрыть карту", MID);
}
fn pause(c: &mut Canvas, g: &App) {
    c.shade(NIGHT, 0.58);
    c.card(229, 105, 502, 330);
    let confirm = g.panel == Panel::Restart;
    heading(
        c,
        264,
        139,
        "САД НАШИХ ОГНЕЙ",
        if confirm {
            "Начать сначала?"
        } else {
            "Пауза"
        },
        ROSE,
    );
    if confirm {
        c.wrap(
            BODY,
            265,
            215,
            412,
            "Текущая прогулка и собранные записки сбросятся.",
            MID,
        );
        action(c, 266, 326, "Enter", "Начать заново", AMBER);
        c.text(SMALL, 266, 384, "Esc  не сбрасывать", SILVER);
    } else {
        c.text(
            SMALL,
            266,
            226,
            if g.muted {
                "M  Музыка выключена"
            } else {
                "M  Музыка включена"
            },
            MID,
        );
        c.text(SMALL, 266, 257, "F11  Оконный или полный экран", MID);
        action(c, 266, 319, "Enter", "Продолжить прогулку", AMBER);
        c.text(
            SMALL,
            266,
            383,
            "R  Начать заново  ·  Крестик окна  выйти",
            SILVER,
        );
    }
}

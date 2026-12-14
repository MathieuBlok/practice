//! Practice aim trainer: native window (macroquad) around the aim-core game logic.
//!
//! Raw input: while a round is running the OS cursor is grabbed and hidden. macroquad then reports the raw mouse
//! movement (no Windows pointer acceleration) through `mouse_position()`; we integrate it into our own cursor.

#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

mod storage;
mod ui;

use aim_core::config::{ALLOWED_SECONDS, ALLOWED_TARGETS};
use aim_core::{ClickResult, EndCondition, ModeKind, Point, RoundResult, Rng, Session, FIELD_SIZE, TARGET_RADIUS};
use macroquad::prelude::*;
use storage::Settings;

const COUNTDOWN_SECS: f64 = 3.0;
const HUD_HEIGHT: f32 = 70.0;

fn window_conf() -> Conf {
    let vsync = storage::load_settings().vsync;
    Conf {
        window_title: "Practice - Aim trainer".to_owned(),
        window_width: 1280,
        window_height: 960,
        window_resizable: true,
        high_dpi: true,
        sample_count: 4,
        platform: macroquad::miniquad::conf::Platform {
            // Some(0) asks the driver for no vsync (uncapped fps). It is a hint: a driver setting can override it.
            swap_interval: Some(if vsync { 1 } else { 0 }),
            ..Default::default()
        },
        ..Default::default()
    }
}

enum Screen {
    Menu,
    Countdown { started: f64 },
    Playing,
    Results { result: RoundResult, previous_best: Option<u32> },
}

enum ResultsAction {
    Again,
    Menu,
}

struct App {
    settings: Settings,
    screen: Screen,
    session: Option<Session>,
    cursor: Vec2,
    last_mouse: Vec2,
    live_hits: u32,
    live_misses: u32,
    miss_marks: Vec<(Vec2, f64)>,
    best: Option<u32>,
    best_key: Option<(ModeKind, EndCondition)>,
    pending_start: bool,
    fullscreen: bool,
}

/// The square play field (1000 x 1000 units) is scaled to fit under the HUD.
fn field_rect() -> (Vec2, f32) {
    let side = (screen_height() - HUD_HEIGHT - 10.0).min(screen_width() - 20.0).max(100.0);
    let origin = vec2((screen_width() - side) / 2.0, HUD_HEIGHT);
    (origin, side)
}

fn seconds_label(seconds: u32) -> String {
    if seconds >= 60 && seconds % 60 == 0 {
        format!("{} min", seconds / 60)
    } else {
        format!("{seconds} s")
    }
}

fn mode_label(mode: ModeKind) -> &'static str {
    match mode {
        ModeKind::Grid => "Grid",
        ModeKind::Twitch => "Twitch",
    }
}

fn end_label(end: EndCondition) -> String {
    match end {
        EndCondition::Time { seconds } => seconds_label(seconds),
        EndCondition::Count { targets } => format!("{targets} doelen"),
    }
}

fn draw_cursor(c: Vec2) {
    draw_circle_lines(c.x, c.y, 9.0, 2.0, Color::new(0.0, 0.0, 0.0, 0.8));
    draw_circle_lines(c.x, c.y, 8.0, 2.0, WHITE);
    draw_circle(c.x, c.y, 2.0, WHITE);
}

/// Average seconds per ring for the way out (centre -> target) and the average way back (target -> centre).
fn twitch_averages(result: &RoundResult) -> ([f64; 3], f64) {
    let mut sum = [0.0f64; 3];
    let mut count = [0u32; 3];
    let mut back_sum = 0.0;
    let mut back_count = 0u32;
    for (i, record) in result.records.iter().enumerate() {
        if record.counted {
            if let Some(ring) = record.ring {
                sum[(ring - 1) as usize] += record.since_prev;
                count[(ring - 1) as usize] += 1;
            }
        } else if i > 0 && result.records[i - 1].counted {
            back_sum += record.since_prev;
            back_count += 1;
        }
    }
    let mut out = [0.0f64; 3];
    for r in 0..3 {
        if count[r] > 0 {
            out[r] = sum[r] / count[r] as f64;
        }
    }
    let back = if back_count > 0 { back_sum / back_count as f64 } else { 0.0 };
    (out, back)
}

/// Optional command line for the launcher: --mode grid|twitch  --time 30|60|120  --count 25|50|100  --start
fn apply_args(settings: &mut Settings) -> bool {
    let args: Vec<String> = std::env::args().collect();
    let mut start = false;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--mode" => {
                if let Some(value) = args.get(i + 1) {
                    match value.as_str() {
                        "grid" => settings.mode = ModeKind::Grid,
                        "twitch" => settings.mode = ModeKind::Twitch,
                        _ => {}
                    }
                    i += 1;
                }
            }
            "--time" => {
                if let Some(Ok(n)) = args.get(i + 1).map(|v| v.parse::<u32>()) {
                    if let Ok(end) = EndCondition::time(n) {
                        settings.end = end;
                    }
                    i += 1;
                }
            }
            "--count" => {
                if let Some(Ok(n)) = args.get(i + 1).map(|v| v.parse::<u32>()) {
                    if let Ok(end) = EndCondition::count(n) {
                        settings.end = end;
                    }
                    i += 1;
                }
            }
            "--start" => start = true,
            _ => {}
        }
        i += 1;
    }
    start
}

impl App {
    fn new() -> App {
        let mut settings = storage::load_settings();
        let pending_start = apply_args(&mut settings);
        App {
            settings,
            screen: Screen::Menu,
            session: None,
            cursor: vec2(0.0, 0.0),
            last_mouse: vec2(0.0, 0.0),
            live_hits: 0,
            live_misses: 0,
            miss_marks: Vec::new(),
            best: None,
            best_key: None,
            pending_start,
            fullscreen: false,
        }
    }

    fn frame(&mut self, now: f64) {
        if is_key_pressed(KeyCode::F11) {
            self.fullscreen = !self.fullscreen;
            set_fullscreen(self.fullscreen);
        }
        if self.pending_start {
            self.pending_start = false;
            self.begin_round(now);
        }
        if matches!(self.screen, Screen::Menu) {
            self.menu_frame(now);
        } else if matches!(self.screen, Screen::Results { .. }) {
            self.results_frame(now);
        } else {
            self.play_frame(now);
        }
    }

    /// Grab (and hide) the cursor during a round. Without raw input only the Windows cursor is hidden.
    fn grab(&mut self, on: bool) {
        show_mouse(!on);
        if self.settings.raw_input {
            set_cursor_grab(on);
        }
        let (mx, my) = mouse_position();
        self.last_mouse = vec2(mx, my);
    }

    fn to_menu(&mut self) {
        self.session = None;
        self.screen = Screen::Menu;
        self.grab(false);
        self.best_key = None;
    }

    fn begin_round(&mut self, now: f64) {
        storage::save_settings(&self.settings);
        let seed = Rng::from_entropy().next_u64();
        self.session = Some(Session::new(self.settings.mode, self.settings.end, seed));
        self.live_hits = 0;
        self.live_misses = 0;
        self.miss_marks.clear();
        self.grab(true);
        self.cursor = vec2(screen_width() / 2.0, screen_height() / 2.0);
        self.screen = match self.settings.mode {
            ModeKind::Grid => Screen::Countdown { started: now },
            ModeKind::Twitch => Screen::Playing,
        };
    }

    fn finish_round(&mut self) {
        if let Some(session) = self.session.take() {
            if let Some(result) = session.result() {
                let previous_best = storage::best_score(result.mode, result.end);
                storage::append_result(&result);
                self.grab(false);
                self.best_key = None;
                self.screen = Screen::Results { result, previous_best };
            } else {
                self.to_menu();
            }
        }
    }

    fn update_cursor(&mut self) {
        let (mx, my) = mouse_position();
        let now = vec2(mx, my);
        if self.settings.raw_input {
            self.cursor += (now - self.last_mouse) * self.settings.cursor_speed;
            self.cursor.x = self.cursor.x.clamp(0.0, screen_width());
            self.cursor.y = self.cursor.y.clamp(0.0, screen_height());
        } else {
            self.cursor = now;
        }
        self.last_mouse = now;
    }

    fn menu_frame(&mut self, now: f64) {
        let sw = screen_width();
        let x0 = ((sw - 640.0) / 2.0).max(10.0);
        ui::text_centered("Aim trainer", sw / 2.0, 70.0, 56.0, ui::TEXT);

        let mut y = 120.0;
        ui::label("Modus", x0, y + 30.0);
        if ui::button(Rect::new(x0 + 200.0, y, 200.0, 44.0), "Grid", self.settings.mode == ModeKind::Grid) {
            self.settings.mode = ModeKind::Grid;
        }
        if ui::button(Rect::new(x0 + 420.0, y, 200.0, 44.0), "Twitch", self.settings.mode == ModeKind::Twitch) {
            self.settings.mode = ModeKind::Twitch;
        }

        y += 64.0;
        let end = self.settings.end;
        let is_time = matches!(end, EndCondition::Time { .. });
        ui::label("Einde", x0, y + 30.0);
        if ui::button(Rect::new(x0 + 200.0, y, 200.0, 44.0), "Tijd", is_time) && !is_time {
            self.settings.end = EndCondition::Time { seconds: 60 };
        }
        if ui::button(Rect::new(x0 + 420.0, y, 200.0, 44.0), "Aantal doelen", !is_time) && is_time {
            self.settings.end = EndCondition::Count { targets: 25 };
        }

        y += 64.0;
        match end {
            EndCondition::Time { seconds } => {
                ui::label("Duur", x0, y + 30.0);
                for (i, option) in ALLOWED_SECONDS.iter().enumerate() {
                    let rect = Rect::new(x0 + 200.0 + i as f32 * 140.0, y, 130.0, 44.0);
                    if ui::button(rect, &seconds_label(*option), seconds == *option) {
                        self.settings.end = EndCondition::Time { seconds: *option };
                    }
                }
            }
            EndCondition::Count { targets } => {
                ui::label("Aantal", x0, y + 30.0);
                for (i, option) in ALLOWED_TARGETS.iter().enumerate() {
                    let rect = Rect::new(x0 + 200.0 + i as f32 * 140.0, y, 130.0, 44.0);
                    if ui::button(rect, &option.to_string(), targets == *option) {
                        self.settings.end = EndCondition::Count { targets: *option };
                    }
                }
            }
        }

        y += 64.0;
        ui::label("Cursorsnelheid", x0, y + 30.0);
        if ui::button(Rect::new(x0 + 200.0, y, 60.0, 44.0), "-", false) {
            self.settings.cursor_speed = (((self.settings.cursor_speed - 0.1) * 10.0).round() / 10.0).max(0.2);
        }
        ui::text_centered(&format!("{:.1}", self.settings.cursor_speed), x0 + 340.0, y + 32.0, 30.0, ui::TEXT);
        if ui::button(Rect::new(x0 + 420.0, y, 60.0, 44.0), "+", false) {
            self.settings.cursor_speed = (((self.settings.cursor_speed + 0.1) * 10.0).round() / 10.0).min(5.0);
        }

        y += 64.0;
        ui::label("Raw input", x0, y + 30.0);
        if ui::button(Rect::new(x0 + 200.0, y, 200.0, 44.0), "Aan", self.settings.raw_input) {
            self.settings.raw_input = true;
        }
        if ui::button(Rect::new(x0 + 420.0, y, 200.0, 44.0), "Uit", !self.settings.raw_input) {
            self.settings.raw_input = false;
        }

        y += 64.0;
        ui::label("VSync (herstart)", x0, y + 30.0);
        if ui::button(Rect::new(x0 + 200.0, y, 200.0, 44.0), "Aan", self.settings.vsync) {
            self.settings.vsync = true;
        }
        if ui::button(Rect::new(x0 + 420.0, y, 200.0, 44.0), "Uit", !self.settings.vsync) {
            self.settings.vsync = false;
        }

        let key = (self.settings.mode, self.settings.end);
        if self.best_key != Some(key) {
            self.best = storage::best_score(key.0, key.1);
            self.best_key = Some(key);
        }
        y += 74.0;
        let best_text = match self.best {
            Some(score) => format!("Beste score: {score}"),
            None => "Beste score: -".to_owned(),
        };
        ui::text_centered(&best_text, sw / 2.0, y, 30.0, ui::MUTED);

        y += 24.0;
        let start = ui::button(Rect::new(sw / 2.0 - 160.0, y, 320.0, 70.0), "START", true);
        if start || is_key_pressed(KeyCode::Enter) {
            self.begin_round(now);
        }
        ui::text_centered(
            "Tijdens een ronde: Esc = terug naar het menu. F11 = volledig scherm.",
            sw / 2.0,
            y + 110.0,
            20.0,
            ui::MUTED,
        );
        if is_key_pressed(KeyCode::Escape) {
            std::process::exit(0);
        }
    }

    fn play_frame(&mut self, now: f64) {
        self.update_cursor();
        if is_key_pressed(KeyCode::Escape) || self.session.is_none() {
            self.to_menu();
            return;
        }

        let (origin, side) = field_rect();
        let scale = side / FIELD_SIZE as f32;
        draw_rectangle(origin.x, origin.y, side, side, ui::FIELD_BG);
        draw_rectangle_lines(origin.x, origin.y, side, side, 2.0, ui::BORDER);

        if let Screen::Countdown { started } = self.screen {
            let left = COUNTDOWN_SECS - (now - started);
            if left > 0.0 {
                let number = format!("{}", left.ceil() as i32);
                ui::text_centered(&number, origin.x + side / 2.0, origin.y + side / 2.0 + 45.0, 140.0, ui::TEXT);
                draw_cursor(self.cursor);
                return;
            }
            if let Some(session) = self.session.as_mut() {
                session.start(now);
            }
            self.screen = Screen::Playing;
        }

        let clicked = is_mouse_button_pressed(MouseButton::Left);
        let field_pos = Point::new(
            ((self.cursor.x - origin.x) / scale) as f64,
            ((self.cursor.y - origin.y) / scale) as f64,
        );
        let finished;
        {
            let session = self.session.as_mut().unwrap();
            session.update(now);
            if clicked {
                match session.click(field_pos, now) {
                    ClickResult::Hit { .. } => self.live_hits += 1,
                    ClickResult::Miss => {
                        self.live_misses += 1;
                        self.miss_marks.push((self.cursor, now));
                    }
                    ClickResult::Ignored => {}
                }
            }

            for target in session.targets() {
                let center = origin + vec2(target.pos.x as f32, target.pos.y as f32) * scale;
                let color = if target.id == 0 && self.settings.mode == ModeKind::Twitch { ui::CENTER_TARGET } else { ui::TARGET };
                draw_poly(center.x, center.y, 48, TARGET_RADIUS as f32 * scale, 0.0, color);
            }

            // HUD
            let clicks = self.live_hits + self.live_misses;
            let accuracy = if clicks > 0 { 100.0 * self.live_hits as f32 / clicks as f32 } else { 100.0 };
            let left_text = format!(
                "{}   Treffers {}   Missers {}   {:.0}%",
                mode_label(self.settings.mode),
                session.targets_hit(),
                self.live_misses,
                accuracy
            );
            draw_text(&left_text, 20.0, 42.0, 30.0, ui::TEXT);
            let right_text = match self.settings.end {
                EndCondition::Time { seconds } => match session.time_left(now) {
                    Some(left) if session.is_started() => format!("{left:.1} s"),
                    _ => seconds_label(seconds),
                },
                EndCondition::Count { targets } => format!("{} / {}", session.targets_hit(), targets),
            };
            let dims = measure_text(&right_text, None, 36, 1.0);
            draw_text(&right_text, screen_width() - dims.width - 20.0, 44.0, 36.0, ui::TEXT);
            if !session.is_started() {
                ui::text_centered("Klik op het gele middendoel om te starten", screen_width() / 2.0, 64.0, 24.0, ui::MUTED);
            }
            finished = session.is_finished();
        }

        self.miss_marks.retain(|(_, t)| now - *t < 0.25);
        for (pos, t) in &self.miss_marks {
            let age = (now - *t) as f32;
            draw_circle_lines(pos.x, pos.y, 10.0 + age * 60.0, 2.0, Color::new(1.0, 0.3, 0.3, 1.0 - age / 0.25));
        }
        draw_text(&format!("{} fps", get_fps()), 20.0, screen_height() - 14.0, 20.0, ui::MUTED);
        draw_cursor(self.cursor);

        if finished {
            self.finish_round();
        }
    }

    fn results_frame(&mut self, now: f64) {
        let sw = screen_width();
        let mut action: Option<ResultsAction> = None;
        if let Screen::Results { result, previous_best } = &self.screen {
            ui::text_centered(
                &format!("{} - {}", mode_label(result.mode), end_label(result.end)),
                sw / 2.0,
                60.0,
                34.0,
                ui::MUTED,
            );
            ui::text_centered(&format!("{}", result.score), sw / 2.0, 170.0, 110.0, ui::TEXT);
            let record_text = match previous_best {
                Some(best) if result.score > *best => format!("Nieuw record! (vorige beste: {best})"),
                Some(best) => format!("Beste score: {best}"),
                None => "Eerste score voor deze instelling".to_owned(),
            };
            ui::text_centered(&record_text, sw / 2.0, 215.0, 28.0, ui::ACCENT);

            let mut lines: Vec<(String, String)> = vec![
                ("Treffers".to_owned(), format!("{}", result.targets_hit)),
                ("Missers".to_owned(), format!("{}", result.misses)),
                ("Nauwkeurigheid".to_owned(), format!("{:.1}%", result.accuracy * 100.0)),
                ("Tijd".to_owned(), format!("{:.1} s", result.duration)),
                ("Gem. per doel".to_owned(), format!("{:.2} s", result.avg_seconds_per_target)),
            ];
            if result.mode == ModeKind::Twitch {
                let (rings, back) = twitch_averages(result);
                for (i, secs) in rings.iter().enumerate() {
                    lines.push((format!("Heen ring {}", i + 1), format!("{secs:.2} s")));
                }
                lines.push(("Terug naar midden".to_owned(), format!("{back:.2} s")));
            }
            let x0 = ((sw - 480.0) / 2.0).max(10.0);
            let mut y = 275.0;
            for (name, value) in &lines {
                ui::label(name, x0, y);
                let dims = measure_text(value, None, 28, 1.0);
                draw_text(value, x0 + 480.0 - dims.width, y, 28.0, ui::TEXT);
                y += 36.0;
            }

            y += 20.0;
            if ui::button(Rect::new(sw / 2.0 - 250.0, y, 240.0, 56.0), "Opnieuw", true) || is_key_pressed(KeyCode::Enter) {
                action = Some(ResultsAction::Again);
            }
            if ui::button(Rect::new(sw / 2.0 + 10.0, y, 240.0, 56.0), "Menu", false) || is_key_pressed(KeyCode::Escape) {
                action = Some(ResultsAction::Menu);
            }
        }
        match action {
            Some(ResultsAction::Again) => self.begin_round(now),
            Some(ResultsAction::Menu) => self.to_menu(),
            None => {}
        }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = App::new();
    loop {
        clear_background(ui::BG);
        app.frame(get_time());
        next_frame().await;
    }
}

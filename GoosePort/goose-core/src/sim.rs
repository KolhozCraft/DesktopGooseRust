//! Faithful port of the original `TheGoose.cs` / `MainGame.cs`:
//! fixed 120 Hz physics, the same rig, feet stepping, tasks, deck-based task picker,
//! mud footprints, mouse nabbing with cursor clipping and window-dragging tasks.
//!
//! The simulation never touches the OS. It consumes `InputState` and produces
//! draw commands + events (sounds, cursor clip, popup windows...).

use crate::{config::Config, log, modloader::{ModHost, Sink}, rng::Rng};
use goose_sdk::*;
use std::path::Path;

const DT: f32 = 0.008333334; // Time.deltaTime (1/120)
const DEG2RAD: f32 = 0.0174532924;
const RAD2DEG: f32 = 57.2957764;

// colours (System.Drawing named colours)
const WHITE: u32 = 0xFFFFFFFF;
const LIGHT_GRAY: u32 = 0xFFD3D3D3;
const ORANGE: u32 = 0xFFFFA500;
const BLACK: u32 = 0xFF000000;
const SADDLE_BROWN: u32 = 0xFF8B4513;

// popup window outer sizes (see host/popups.cpp)
const IMG_SIZE: (i32, i32) = (400, 400);
const NOTEPAD_SIZE: (i32, i32) = (200, 150);
const DONATE_SIZE: (i32, i32) = (318, 404);

// ------------------------------------------------------------- math ----

fn v(x: f32, y: f32) -> Vec2 { Vec2::new(x, y) }
fn mag(a: Vec2) -> f32 { ((a.x * a.x + a.y * a.y) as f64).sqrt() as f32 }
fn dist(a: Vec2, b: Vec2) -> f32 { mag(a - b) }
fn norm(a: Vec2) -> Vec2 {
    if a.x == 0.0 && a.y == 0.0 { return Vec2::ZERO; }
    let n = mag(a);
    v(a.x / n, a.y / n)
}
fn from_angle(deg: f32) -> Vec2 {
    let r = (deg * DEG2RAD) as f64;
    v(r.cos() as f32, r.sin() as f32)
}
fn lerp(a: f32, b: f32, p: f32) -> f32 { a * (1.0 - p) + b * p }
fn vlerp(a: Vec2, b: Vec2, p: f32) -> Vec2 { v(lerp(a.x, b.x, p), lerp(a.y, b.y, p)) }
fn clamp(a: f32, lo: f32, hi: f32) -> f32 { a.max(lo).min(hi) }
fn cubic_in_out(p: f32) -> f32 {
    if p < 0.5 { 4.0 * p * p * p } else { let n = 2.0 * p - 2.0; 0.5 * n * n * n + 1.0 }
}
fn exp_ease_out(p: f32) -> f32 { if p != 1.0 { 1.0 - 2f64.powf((-10.0 * p) as f64) as f32 } else { p } }
/// `(int)` cast then back, as `ToIntPoint` does.
fn ip(a: Vec2) -> Vec2 { v(a.x as i32 as f32, a.y as i32 as f32) }

// ------------------------------------------------------------- deck ----

/// SamEngine.Deck: shuffled cycle (Sattolo-style shuffle, exactly as the original).
struct Deck { indices: Vec<usize>, i: usize }
impl Deck {
    fn new(len: usize, rng: &mut Rng) -> Deck {
        let mut d = Deck { indices: vec![0; len], i: 0 };
        d.reshuffle(rng);
        d
    }
    fn reshuffle(&mut self, rng: &mut Rng) {
        for i in 0..self.indices.len() {
            self.indices[i] = i;
            let n = rng.range(0.0, i as f32) as usize;
            self.indices.swap(i, n);
        }
    }
    fn next(&mut self, rng: &mut Rng) -> usize {
        let r = self.indices[self.i];
        self.i += 1;
        if self.i >= self.indices.len() { self.reshuffle(rng); self.i = 0; }
        r
    }
}

// ----------------------------------------------------------- state ----

#[derive(Clone, Copy, PartialEq)]
enum Tier { Walk, Run, Charge }

#[derive(Clone, Copy, Default)]
struct Wander { start: f32, duration: f32, pause_start: f32, pause_duration: f32 }

#[derive(Clone, Copy, PartialEq)]
enum NabStage { Seeking, Dragging, Decelerating }
#[derive(Clone, Copy)]
struct Nab { stage: NabStage, drag_to: Vec2, grabbed_time: f32, chase_start: f32, orig_vec: Vec2 }

#[derive(Clone, Copy, PartialEq)]
enum CollStage { WalkingOffscreen, Waiting, Dragging }
#[derive(Clone, Copy, PartialEq)]
enum ScreenDir { Left, Top, Right }
#[derive(Clone, Copy)]
struct Collect { stage: CollStage, secs_to_wait: f32, wait_start: f32, dir: ScreenDir, offset: Vec2, kind: i32, w: i32, h: i32 }

#[derive(Clone, Copy, PartialEq)]
enum MudStage { DecideToRun, RunningOffscreen, RunningWandering }
#[derive(Clone, Copy)]
struct Mud { next_dir_change: f32, stop_running: f32, stage: MudStage }

#[derive(Clone, Copy, Default)]
struct Rig {
    underbody_center: Vec2, body_center: Vec2, neck_lerp: f32,
    neck_base: Vec2, neck_head: Vec2, head1_end: Vec2, head2_end: Vec2,
}

#[derive(Clone, Copy, Default)]
struct FootMark { pos: Vec2, time: f32 }

const TASK_LIST: [i32; 8] = [
    task::TRACK_MUD, task::TRACK_MUD,
    task::COLLECT_MEME, task::COLLECT_MEME,
    task::COLLECT_NOTEPAD,
    task::NAB_MOUSE, task::NAB_MOUSE, task::NAB_MOUSE,
];

pub struct Goose {
    cfg: Config,
    rng: Rng,
    mods: ModHost,
    // frame inputs
    time: f32,
    acc: f32,
    screen: Vec2,
    cursor: Vec2,
    lmb: bool,
    esc: bool,
    // goose
    position: Vec2,
    velocity: Vec2,
    direction: f32,
    target_direction: Vec2,
    override_extend_neck: bool,
    target_pos: Vec2,
    cur_speed: f32,
    cur_accel: f32,
    step_time: f32,
    speed_mul: f32,
    track_mud_end: f32,
    foot_marks: [FootMark; 64],
    foot_mark_idx: usize,
    last_lmb: bool,
    task: i32,
    wander: Wander,
    nab: Nab,
    collect: Collect,
    mud: Mud,
    asked_donation: bool,
    deck: Deck,
    l_foot: Vec2, r_foot: Vec2,
    l_start: f32, r_start: f32,
    l_origin: Vec2, r_origin: Vec2,
    l_dir: Vec2, r_dir: Vec2,
    rig: Rig,
    quit_alpha: f32,
    clip: Option<(Vec2, Vec2)>,
    keep_init_events: bool,
    pub draws: Vec<DrawCmd>,
    pub events: Vec<Event>,
}

impl Goose {
    pub fn new(base_dir: &Path) -> Goose {
        log::init(base_dir);
        let cfg = Config::load(&base_dir.join("config.goos"));
        let mods = ModHost::load_dir(&base_dir.join("mods"));
        log::write(0, &format!("goose started, {} mod(s) loaded", mods.count()));
        let mut rng = Rng::from_clock();
        let deck = Deck::new(TASK_LIST.len(), &mut rng);
        let mut g = Goose {
            cfg, mods, rng, time: 0.0, acc: 0.0,
            screen: v(1920.0, 1080.0), cursor: Vec2::ZERO, lmb: false, esc: false,
            position: v(-20.0, 120.0), velocity: Vec2::ZERO, direction: 90.0,
            target_direction: Vec2::ZERO, override_extend_neck: false,
            target_pos: v(100.0, 150.0),
            cur_speed: 80.0, cur_accel: 1300.0, step_time: 0.2, speed_mul: 1.0,
            track_mud_end: -1.0,
            foot_marks: [FootMark::default(); 64], foot_mark_idx: 0,
            last_lmb: false, task: task::WANDER,
            wander: Wander::default(),
            nab: Nab { stage: NabStage::Seeking, drag_to: Vec2::ZERO, grabbed_time: 0.0, chase_start: 0.0, orig_vec: Vec2::ZERO },
            collect: Collect { stage: CollStage::WalkingOffscreen, secs_to_wait: 0.0, wait_start: 0.0, dir: ScreenDir::Left, offset: Vec2::ZERO, kind: win::IMAGE, w: 0, h: 0 },
            mud: Mud { next_dir_change: 0.0, stop_running: 0.0, stage: MudStage::DecideToRun },
            asked_donation: false, deck,
            l_foot: Vec2::ZERO, r_foot: Vec2::ZERO, l_start: -1.0, r_start: -1.0,
            l_origin: Vec2::ZERO, r_origin: Vec2::ZERO, l_dir: Vec2::ZERO, r_dir: Vec2::ZERO,
            rig: Rig::default(), quit_alpha: 0.0, clip: None, keep_init_events: true,
            draws: Vec::with_capacity(64), events: Vec::with_capacity(16),
        };
        // Init(): when random attacks are off, the first deck pick is a meme window.
        if !g.cfg.can_attack_at_random {
            let meme_idx = TASK_LIST.iter().position(|&t| t == task::COLLECT_MEME).unwrap();
            if let Some(num) = g.deck.indices.iter().position(|&i| i == meme_idx) {
                g.deck.indices.swap(0, num);
            }
        }
        g.l_foot = g.foot_home(false);
        g.r_foot = g.foot_home(true);
        g.set_task(task::WANDER, true);
        g
    }

    // ------------------------------------------------------ frame ----

    pub fn tick(&mut self, inp: &InputState) {
        if self.keep_init_events { self.keep_init_events = false } else { self.events.clear() }
        self.draws.clear();

        self.time = inp.time;
        self.cursor = inp.cursor;
        self.lmb = inp.lmb_down != 0;
        self.esc = inp.esc_down != 0;
        self.screen = v(inp.screen_w as f32, inp.screen_h as f32);

        // the user closing a goose window makes the goose angry (CollectMemeTask_CancelEarly)
        if inp.window_closed != 0 { self.set_task(task::NAB_MOUSE, true); }

        // original: one Tick() per paint, always 1/120 s of physics
        self.acc = (self.acc + inp.dt.clamp(0.0, 0.1)).min(0.1);
        while self.acc >= DT {
            self.acc -= DT;
            self.step();
        }

        if let Some((p, s)) = self.clip { self.events.push(Event::clip_cursor(p, s)); }
        self.render();
        self.run_mods(inp);
    }

    /// MainGame.Update (quit handling) + TheGoose.Tick
    fn step(&mut self) {
        if self.esc { self.quit_alpha += 0.00216666679 } else { self.quit_alpha -= 0.0166666675 }
        self.quit_alpha = clamp(self.quit_alpha, 0.0, 1.0);
        if self.quit_alpha > 0.99 { self.events.push(Event::quit()); }
        self.goose_tick();
    }

    fn goose_tick(&mut self) {
        self.clip = None; // Cursor.Clip = Rectangle.Empty
        if self.task != task::NAB_MOUSE && self.lmb && !self.last_lmb
            && dist(self.position + v(0.0, 14.0), self.cursor) < 30.0
        {
            self.set_task(task::NAB_MOUSE, true);
        }
        self.last_lmb = self.lmb;
        self.target_direction = norm(self.target_pos - self.position);
        self.override_extend_neck = false;
        self.run_ai();

        let vec = vlerp(from_angle(self.direction), self.target_direction, 0.25);
        self.direction = (vec.y as f64).atan2(vec.x as f64) as f32 * RAD2DEG;

        let cap = self.cur_speed * self.speed_mul;
        if mag(self.velocity) > cap { self.velocity = norm(self.velocity) * cap; }
        self.velocity = self.velocity + norm(self.target_pos - self.position) * (self.cur_accel * self.speed_mul) * DT;
        self.position = self.position + self.velocity * DT;
        self.solve_feet();
        let ext = if self.override_extend_neck || self.cur_speed >= 200.0 { 1.0 } else { 0.0 };
        self.rig.neck_lerp = lerp(self.rig.neck_lerp, ext, 0.075);
    }

    fn set_speed(&mut self, t: Tier) {
        match t {
            Tier::Walk => { self.cur_speed = 80.0; self.cur_accel = 1300.0; self.step_time = 0.2; }
            Tier::Run => { self.cur_speed = 200.0; self.cur_accel = 1300.0; self.step_time = 0.2; }
            Tier::Charge => { self.cur_speed = 400.0; self.cur_accel = 2300.0; self.step_time = 0.1; }
        }
    }

    // -------------------------------------------------------- tasks ----

    fn random_screen_point(&mut self) -> Vec2 {
        v(self.rng.range(0.0, self.screen.x), self.rng.range(0.0, self.screen.y))
    }

    fn run_ai(&mut self) {
        match self.task {
            task::WANDER => self.run_wander(),
            task::NAB_MOUSE => self.run_nab_mouse(),
            task::COLLECT_ACTIVE => self.run_collect_window(),
            task::TRACK_MUD => self.run_track_mud(),
            _ => {}
        }
    }

    fn run_wander(&mut self) {
        if self.time - self.wander.start > self.wander.duration {
            self.choose_next_task();
            return;
        }
        if self.wander.pause_start > 0.0 {
            if self.time - self.wander.pause_start > self.wander.pause_duration {
                self.wander.pause_start = -1.0;
                let num = self.rng.range(1.0, 6.0) * self.cur_speed;
                self.target_pos = self.random_screen_point();
                if dist(self.position, self.target_pos) > num {
                    self.target_pos = self.position + norm(self.target_pos - self.position) * num;
                }
                return;
            }
            self.velocity = Vec2::ZERO;
        } else if dist(self.position, self.target_pos) < 20.0 {
            self.wander.pause_start = self.time;
            self.wander.pause_duration = 1.0 + self.rng.f32();
        }
    }

    fn run_nab_mouse(&mut self) {
        let cursor = self.cursor;
        let head = self.rig.head2_end;
        if self.nab.stage == NabStage::Seeking {
            self.set_speed(Tier::Charge);
            self.target_pos = cursor - (self.rig.head2_end - self.position);
            if dist(head, cursor) < 15.0 {
                self.nab.orig_vec = cursor - head;
                self.nab.grabbed_time = self.time;
                self.nab.drag_to = self.position;
                let mut guard = 0;
                while dist(self.nab.drag_to, self.position) / 400.0 < 1.2 && guard < 1000 {
                    self.nab.drag_to = v(self.rng.f32() * self.screen.x, self.rng.f32() * self.screen.y);
                    guard += 1;
                }
                self.target_pos = self.nab.drag_to;
                self.events.push(Event::focus());
                self.events.push(Event::sound(snd::BITE));
                self.nab.stage = NabStage::Dragging;
            }
            if self.time > self.nab.chase_start + 9.0 { self.nab.stage = NabStage::Decelerating; }
        }
        if self.nab.stage == NabStage::Dragging {
            if dist(self.position, self.target_pos) < 30.0 {
                self.clip = None;
                self.nab.stage = NabStage::Decelerating;
            } else {
                let p = ((self.time - self.nab.grabbed_time) / 0.06).min(1.0);
                let v2 = vlerp(self.nab.orig_vec, v(3.0, 3.0), p);
                let loc = ip(v(
                    if v2.x < 0.0 { head.x + v2.x } else { head.x },
                    if v2.y < 0.0 { head.y + v2.y } else { head.y },
                ));
                let size = v((v2.x as i32).abs() as f32, (v2.y as i32).abs() as f32);
                self.clip = Some((loc, size));
            }
        }
        if self.nab.stage == NabStage::Decelerating {
            self.target_pos = self.position + norm(self.velocity) * 5.0;
            self.velocity = self.velocity - norm(self.velocity) * self.cur_accel * 2.0 * DT;
            if mag(self.velocity) < 80.0 { self.set_task(task::WANDER, true); }
        }
    }

    fn run_collect_window(&mut self) {
        let (cw, ch) = (self.collect.w as f32, self.collect.h as f32);
        let (sw, sh) = (self.screen.x, self.screen.y);
        match self.collect.stage {
            CollStage::WalkingOffscreen => {
                if dist(self.position, self.target_pos) < 5.0 {
                    self.collect.secs_to_wait = self.rng.range(2.0, 3.5);
                    self.collect.wait_start = self.time;
                    self.collect.stage = CollStage::Waiting;
                }
            }
            CollStage::Waiting => {
                if self.time - self.collect.wait_start > self.collect.secs_to_wait {
                    self.events.push(Event::window_show(self.collect.kind));
                    match self.collect.dir {
                        ScreenDir::Left => {
                            self.target_pos.y = lerp(self.position.y, ((self.screen.y as i32) / 2) as f32, self.rng.range(0.2, 0.3));
                            self.target_pos.x = cw + self.rng.range(15.0, 20.0);
                        }
                        ScreenDir::Top => {
                            self.target_pos.y = ch + self.rng.range(80.0, 100.0);
                            self.target_pos.x = lerp(self.position.x, ((self.screen.x as i32) / 2) as f32, self.rng.range(0.2, 0.3));
                        }
                        ScreenDir::Right => {
                            self.target_pos.y = lerp(self.position.y, ((self.screen.y as i32) / 2) as f32, self.rng.range(0.2, 0.3));
                            self.target_pos.x = sw - (cw + self.rng.range(20.0, 30.0));
                        }
                    }
                    self.target_pos.x = clamp(self.target_pos.x, cw + 55.0, sw - (cw + 55.0));
                    self.target_pos.y = clamp(self.target_pos.y, ch + 80.0, sh);
                    self.collect.stage = CollStage::Dragging;
                }
            }
            CollStage::Dragging => {
                if dist(self.position, self.target_pos) < 5.0 {
                    self.target_pos = self.position + from_angle(self.direction + 180.0) * 40.0;
                    self.set_task(task::WANDER, true);
                    return;
                }
                self.override_extend_neck = true;
                self.target_direction = self.position - self.target_pos;
                let p = ip(self.rig.head2_end - self.collect.offset);
                self.events.push(Event::window_move(p));
            }
        }
    }

    fn run_track_mud(&mut self) {
        match self.mud.stage {
            MudStage::DecideToRun => {
                self.set_target_offscreen(false);
                self.set_speed(Tier::Run);
                self.mud.stage = MudStage::RunningOffscreen;
            }
            MudStage::RunningOffscreen => {
                if dist(self.position, self.target_pos) < 5.0 {
                    self.target_pos = self.random_screen_point();
                    self.mud.next_dir_change = self.time + 100.0;
                    self.mud.stop_running = self.time + 2.0;
                    self.track_mud_end = self.time + 15.0;
                    self.mud.stage = MudStage::RunningWandering;
                    self.events.push(Event::sound(snd::MUD));
                }
            }
            MudStage::RunningWandering => {
                if dist(self.position, self.target_pos) < 5.0 || self.time > self.mud.next_dir_change {
                    self.target_pos = self.random_screen_point();
                    self.mud.next_dir_change = self.time + 100.0;
                }
                if self.time > self.mud.stop_running {
                    self.target_pos = self.position + v(30.0, 3.0);
                    self.target_pos.x = clamp(self.target_pos.x, 55.0, self.screen.x - 55.0);
                    self.target_pos.y = clamp(self.target_pos.y, 80.0, self.screen.y - 80.0);
                    self.set_task(task::WANDER, false);
                }
            }
        }
    }

    fn choose_next_task(&mut self) {
        if !self.cfg.can_attack_at_random && self.time < self.cfg.first_wander_time + 1.0 {
            self.set_task(task::TRACK_MUD, true);
            return;
        }
        if self.time > 480.0 && !self.asked_donation {
            self.asked_donation = true;
            self.set_task(task::COLLECT_DONATE, true);
            return;
        }
        let mut t = TASK_LIST[self.deck.next(&mut self.rng)];
        while !self.cfg.can_attack_at_random {
            if t != task::NAB_MOUSE { break; }
            t = TASK_LIST[self.deck.next(&mut self.rng)];
        }
        self.set_task(t, true);
    }

    fn set_task(&mut self, t: i32, honk: bool) {
        if honk { self.events.push(Event::sound(snd::HONK)); }
        self.task = t;
        match t {
            task::WANDER => {
                self.set_speed(Tier::Walk);
                let duration = if self.time < 1.0 {
                    self.cfg.first_wander_time
                } else {
                    self.rng.range(self.cfg.min_wandering_time, self.cfg.max_wandering_time)
                };
                self.wander = Wander { start: self.time, duration, pause_start: -1.0, pause_duration: 0.0 };
            }
            task::NAB_MOUSE => {
                self.nab = Nab { stage: NabStage::Seeking, drag_to: Vec2::ZERO, grabbed_time: 0.0, chase_start: self.time, orig_vec: Vec2::ZERO };
            }
            task::COLLECT_MEME | task::COLLECT_NOTEPAD | task::COLLECT_DONATE => {
                let (kind, (w, h)) = match t {
                    task::COLLECT_MEME => (win::IMAGE, IMG_SIZE),
                    task::COLLECT_NOTEPAD => (win::NOTEPAD, NOTEPAD_SIZE),
                    _ => (win::DONATE, DONATE_SIZE),
                };
                self.collect = Collect { stage: CollStage::WalkingOffscreen, secs_to_wait: 0.0, wait_start: 0.0, dir: ScreenDir::Left, offset: Vec2::ZERO, kind, w, h };
                self.set_task(task::COLLECT_ACTIVE, false);
            }
            task::COLLECT_ACTIVE => {
                let dir = self.set_target_offscreen(false);
                self.collect.dir = dir;
                let (w, h) = (self.collect.w, self.collect.h);
                self.collect.offset = match dir {
                    ScreenDir::Left => v(w as f32, (h / 2) as f32),
                    ScreenDir::Top => v((w / 2) as f32, h as f32),
                    ScreenDir::Right => v(0.0, (h / 2) as f32),
                };
            }
            task::TRACK_MUD => {
                self.mud = Mud { next_dir_change: 0.0, stop_running: 0.0, stage: MudStage::DecideToRun };
            }
            _ => {}
        }
    }

    fn set_target_offscreen(&mut self, can_exit_top: bool) -> ScreenDir {
        let (sw, sh) = (self.screen.x as i32, self.screen.y as i32);
        let mut num = self.position.x as i32;
        let mut result = ScreenDir::Left;
        self.target_pos = v(-50.0, lerp(self.position.y, (sh / 2) as f32, 0.4));
        if num > sw / 2 {
            num = sw - self.position.x as i32;
            result = ScreenDir::Right;
            self.target_pos = v((sw + 50) as f32, lerp(self.position.y, (sh / 2) as f32, 0.4));
        }
        if can_exit_top && num as f32 > self.position.y {
            result = ScreenDir::Top;
            self.target_pos = v(lerp(self.position.x, (sw / 2) as f32, 0.4), -50.0);
        }
        result
    }

    // --------------------------------------------------------- feet ----

    fn foot_home(&self, right: bool) -> Vec2 {
        let b = if right { 1.0 } else { 0.0 };
        self.position + from_angle(self.direction + 90.0) * b * 6.0
    }

    fn solve_feet(&mut self) {
        let home_l = self.foot_home(false);
        let home_r = self.foot_home(true);
        let t = self.time;
        if self.l_start < 0.0 && self.r_start < 0.0 {
            if dist(self.l_foot, home_l) > 5.0 {
                self.l_origin = self.l_foot;
                self.l_dir = norm(home_l - self.l_foot);
                self.l_start = t;
                return;
            }
            if dist(self.r_foot, home_r) > 5.0 {
                self.r_origin = self.r_foot;
                self.r_dir = norm(home_r - self.r_foot);
                self.r_start = t;
            }
        } else if self.l_start > 0.0 {
            let b = home_l + self.l_dir * 0.4 * 5.0;
            if t <= self.l_start + self.step_time {
                let p = (t - self.l_start) / self.step_time;
                self.l_foot = vlerp(self.l_origin, b, cubic_in_out(p));
                return;
            }
            self.l_foot = b;
            self.l_start = -1.0;
            self.events.push(Event::sound(snd::PAT));
            if t < self.track_mud_end { self.add_foot_mark(self.l_foot); }
        } else if self.r_start > 0.0 {
            let b = home_r + self.r_dir * 0.4 * 5.0;
            if t > self.r_start + self.step_time {
                self.r_foot = b;
                self.r_start = -1.0;
                self.events.push(Event::sound(snd::PAT));
                if t < self.track_mud_end { self.add_foot_mark(self.r_foot); }
            } else {
                let p = (t - self.r_start) / self.step_time;
                self.r_foot = vlerp(self.r_origin, b, cubic_in_out(p));
            }
        }
    }

    fn add_foot_mark(&mut self, pos: Vec2) {
        self.foot_marks[self.foot_mark_idx] = FootMark { pos, time: self.time };
        self.foot_mark_idx += 1;
        if self.foot_mark_idx >= self.foot_marks.len() { self.foot_mark_idx = 0; }
    }

    // ------------------------------------------------------- render ----

    fn update_rig(&mut self) {
        let dir = from_angle(self.direction);
        let a = v(self.position.x as i32 as f32, self.position.y as i32 as f32);
        let a2 = v(0.0, -1.0);
        let r = &mut self.rig;
        r.underbody_center = a + a2 * 9.0;
        r.body_center = a + a2 * 14.0;
        let num4 = lerp(20.0, 10.0, r.neck_lerp) as i32 as f32;
        let num5 = lerp(3.0, 16.0, r.neck_lerp) as i32 as f32;
        r.neck_base = r.body_center + dir * 15.0;
        r.neck_head = r.neck_base + dir * num5 + a2 * num4;
        r.head1_end = r.neck_head + dir * 3.0 - a2 * 1.0;
        r.head2_end = r.head1_end + dir * 5.0;
    }

    fn render(&mut self) {
        // "hold ESC" bar sits underneath the goose
        if self.quit_alpha > 0.2 {
            let num = (self.quit_alpha - 0.2) / 0.8;
            let y = lerp(-15.0, 10.0, exp_ease_out(num * 2.0)) as i32 as f32;
            self.draws.push(DrawCmd::quit_bar(y, num, self.quit_alpha));
        }
        // mud footprints
        for fm in self.foot_marks.iter() {
            if fm.time != 0.0 {
                let p = clamp(self.time - (fm.time + 8.5), 0.0, 1.0) / 1.0;
                let r = lerp(3.0, 0.0, p) as i32;
                if r > 0 {
                    self.draws.push(DrawCmd::ellipse(ip(fm.pos), v(r as f32, r as f32), SADDLE_BROWN));
                }
            }
        }
        self.update_rig();
        let dir = from_angle(self.direction);
        let dir90 = from_angle(self.direction + 90.0);
        let b = v(1.3, 0.4);
        let a = v(0.0, -1.0);
        let rig = self.rig;
        let pos_i = v(self.position.x as i32 as f32, self.position.y as i32 as f32);
        let d = &mut self.draws;

        d.push(DrawCmd::ellipse(ip(self.l_foot), v(4.0, 4.0), ORANGE));
        d.push(DrawCmd::ellipse(ip(self.r_foot), v(4.0, 4.0), ORANGE));
        d.push(DrawCmd::shadow(pos_i, v(20.0, 15.0)));

        let line = |d: &mut Vec<DrawCmd>, p: Vec2, q: Vec2, w: f32, c: u32| d.push(DrawCmd::line(ip(p), ip(q), w, c));

        // grey outline pass
        line(d, rig.body_center + dir * 11.0, rig.body_center - dir * 11.0, 24.0, LIGHT_GRAY);
        line(d, rig.neck_base, rig.neck_head, 15.0, LIGHT_GRAY);
        line(d, rig.neck_head, rig.head1_end, 17.0, LIGHT_GRAY);
        line(d, rig.head1_end, rig.head2_end, 12.0, LIGHT_GRAY);
        line(d, rig.underbody_center + dir * 7.0, rig.underbody_center - dir * 7.0, 15.0, LIGHT_GRAY);
        // white fill pass
        line(d, rig.body_center + dir * 11.0, rig.body_center - dir * 11.0, 22.0, WHITE);
        line(d, rig.neck_base, rig.neck_head, 13.0, WHITE);
        line(d, rig.neck_head, rig.head1_end, 15.0, WHITE);
        line(d, rig.head1_end, rig.head2_end, 10.0, WHITE);
        // beak
        line(d, rig.head2_end, rig.head2_end + dir * 3.0, 9.0, ORANGE);
        // eyes
        let e1 = rig.neck_head + a * 3.0 + v(-dir90.x * b.x, -dir90.y * b.y) * 5.0 + dir * 5.0;
        let e2 = rig.neck_head + a * 3.0 + v(dir90.x * b.x, dir90.y * b.y) * 5.0 + dir * 5.0;
        d.push(DrawCmd::ellipse(ip(e1), v(2.0, 2.0), BLACK));
        d.push(DrawCmd::ellipse(ip(e2), v(2.0, 2.0), BLACK));
    }

    // ---------------------------------------------------------- mods ----

    fn run_mods(&mut self, inp: &InputState) {
        let mut ctx = TickCtx {
            dt: inp.dt, time: self.time,
            goose: GooseView {
                pos: self.position, head: self.rig.head2_end, neck_head: self.rig.neck_head,
                vel: self.velocity, direction: self.direction, task: self.task, speed_mul: self.speed_mul,
            },
            input: *inp,
            host: std::ptr::null_mut(),
            emit_draw: noop_draw, emit_event: noop_event, emit_command: noop_cmd,
        };
        let mut sink = Sink { draws: &mut self.draws, events: &mut self.events, commands: Vec::new() };
        self.mods.tick(&mut ctx, &mut sink);
        let cmds = std::mem::take(&mut sink.commands);
        for c in cmds {
            match c.kind {
                cmd::SET_SPEED_MUL => self.speed_mul = clamp(c.value, 0.1, 10.0),
                cmd::FORCE_TASK => {
                    if matches!(c.id, task::WANDER | task::NAB_MOUSE | task::COLLECT_MEME
                        | task::COLLECT_NOTEPAD | task::COLLECT_DONATE | task::TRACK_MUD) {
                        self.set_task(c.id, true);
                    }
                }
                _ => {}
            }
        }
    }
}

extern "C" fn noop_draw(_: *mut std::ffi::c_void, _: *const DrawCmd) {}
extern "C" fn noop_event(_: *mut std::ffi::c_void, _: *const Event) {}
extern "C" fn noop_cmd(_: *mut std::ffi::c_void, _: *const Command) {}

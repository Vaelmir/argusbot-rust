# ArgusBot native-mod source audit bundle

Port of ArgusBot 0.2.1 (MIT) to Horizon 9f42064. Licensing, Discord OAuth and PunchyConfigMixin are intentionally absent.

## mixins/argusbot/runtime.rs

```rust
// ArgusBot: client-side bot core for Horizon. No licensing, no Discord.
// Settings and state live here; the hook files apply them to the game.

pub const ID: &str = "argusbot";
pub const NAME: &str = "ArgusBot";
pub const VERSION: &str = "0.4.0";
pub const DESCRIPTION: &str = "Client-side farming bot for Horizon. No licensing, no Discord.";
pub const AUTHOR: &str = "Angkool-Dev";

pub const KEYS: &[[&str; 3]] = &[
    ["hud", "Show or hide the HUD", "key.keyboard.u"],
    ["menu", "Show status and commands", "key.keyboard.m"],
    ["start", "Start or stop ArgusBot", "key.keyboard.b"],
];

pub const HUD_CORNER: usize = 0;
pub const HUD_INK: u32 = 0xFFFFFF;
pub const HUD_BACKGROUND: u32 = 0x7800_0000;

pub const EAT_STEPS: &[i32] = &[6, 10, 14, 18];

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub enabled: bool,
    pub hud: bool,
    pub auto_farm: bool,
    pub idle_mode: bool,
    pub mine_skyblock: bool,
    pub mine_survival: bool,
    pub fight_mobs: bool,
    pub warden_task: bool,
    pub warden_wait_preset: i32,
    pub aim_assist: bool,
    pub auto_eat: bool,
    pub auto_sell: bool,
    pub eat_below: i32,
    pub notify: bool,
    pub debug: bool,
    pub has_home: bool,
    pub home: [f64; 3],
}

impl Default for Config {
    fn default() -> Self {
        Config {
            enabled: true,
            hud: true,
            auto_farm: false,
            idle_mode: false,
            mine_skyblock: false,
            mine_survival: false,
            fight_mobs: false,
            warden_task: false,
            warden_wait_preset: 1,
            aim_assist: false,
            auto_eat: true,
            auto_sell: true,
            eat_below: 14,
            notify: true,
            debug: false,
            has_home: false,
            home: [0.0; 3],
        }
    }
}

static CONFIG: std::sync::Mutex<Option<Config>> = std::sync::Mutex::new(None);
static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static HUNGER: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(20);
static TASK: std::sync::Mutex<&'static str> = std::sync::Mutex::new("idle");
static EAT_COOLDOWN: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static EATING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static EAT_OFF_HAND: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static EAT_TICKS: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

fn read_bool(read: &impl Fn(&str) -> Option<String>, key: &str, default: bool) -> bool {
    read(key)
        .map(|v| v.trim() == "1" || v.trim().eq_ignore_ascii_case("true") || v.trim().eq_ignore_ascii_case("on"))
        .unwrap_or(default)
}

pub fn ensure_config(read: impl Fn(&str) -> Option<String>) -> Config {
    let mut guard = CONFIG.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(c) = guard.as_ref() {
        return c.clone();
    }
    let d = Config::default();
    let c = Config {
        enabled: read_bool(&read, "enabled", d.enabled),
        hud: read_bool(&read, "hud", d.hud),
        auto_farm: read_bool(&read, "auto_farm", d.auto_farm),
        idle_mode: read_bool(&read, "idle_mode", d.idle_mode),
        mine_skyblock: read_bool(&read, "mine_skyblock", d.mine_skyblock),
        mine_survival: read_bool(&read, "mine_survival", d.mine_survival),
        fight_mobs: read_bool(&read, "fight_mobs", d.fight_mobs),
        warden_task: read_bool(&read, "warden_task", d.warden_task),
        warden_wait_preset: read("warden_wait_preset")
            .and_then(|v| v.trim().parse::<i32>().ok())
            .unwrap_or(d.warden_wait_preset)
            .clamp(0, 3),
        aim_assist: read_bool(&read, "aim_assist", d.aim_assist),
        auto_eat: read_bool(&read, "auto_eat", d.auto_eat),
        auto_sell: read_bool(&read, "auto_sell", d.auto_sell),
        eat_below: read("eat_below")
            .and_then(|v| v.trim().parse::<i32>().ok())
            .unwrap_or(d.eat_below)
            .clamp(0, 20),
        notify: read_bool(&read, "notify", d.notify),
        debug: read_bool(&read, "debug", d.debug),
        has_home: read_bool(&read, "has_home", false),
        home: [
            read("home_x").and_then(|v| v.trim().parse().ok()).unwrap_or(0.0),
            read("home_y").and_then(|v| v.trim().parse().ok()).unwrap_or(0.0),
            read("home_z").and_then(|v| v.trim().parse().ok()).unwrap_or(0.0),
        ],
    };
    *guard = Some(c.clone());
    c
}

pub fn current() -> Config {
    CONFIG
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or_default()
}

pub fn update_config(f: impl FnOnce(&mut Config)) -> Config {
    let mut guard = CONFIG.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = guard.clone().unwrap_or_default();
    f(&mut c);
    *guard = Some(c.clone());
    c
}

pub fn store_settings(c: &Config, mut set: impl FnMut(&str, &str)) {
    let b = |v: bool| if v { "1" } else { "0" };
    set("enabled", b(c.enabled));
    set("hud", b(c.hud));
    set("auto_farm", b(c.auto_farm));
    set("idle_mode", b(c.idle_mode));
    set("mine_skyblock", b(c.mine_skyblock));
    set("mine_survival", b(c.mine_survival));
    set("fight_mobs", b(c.fight_mobs));
    set("warden_task", b(c.warden_task));
    set("warden_wait_preset", &c.warden_wait_preset.to_string());
    set("aim_assist", b(c.aim_assist));
    set("auto_eat", b(c.auto_eat));
    set("auto_sell", b(c.auto_sell));
    set("eat_below", &c.eat_below.to_string());
    set("notify", b(c.notify));
    set("debug", b(c.debug));
    set("has_home", b(c.has_home));
    set("home_x", &format!("{:.2}", c.home[0]));
    set("home_y", &format!("{:.2}", c.home[1]));
    set("home_z", &format!("{:.2}", c.home[2]));
}

pub fn started() -> bool {
    STARTED.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_started(v: bool) {
    STARTED.store(v, std::sync::atomic::Ordering::Relaxed);
}

pub fn set_task(task: &'static str) {
    if let Ok(mut guard) = TASK.lock() {
        *guard = task;
    }
}

pub fn task() -> &'static str {
    TASK.lock().map(|g| *g).unwrap_or("idle")
}

pub fn set_hunger(v: i32) {
    HUNGER.store(v, std::sync::atomic::Ordering::Relaxed);
}

pub fn hunger() -> i32 {
    HUNGER.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn eat_state() -> (i32, bool, i32, bool) {
    (
        EAT_COOLDOWN.load(std::sync::atomic::Ordering::Relaxed),
        EATING.load(std::sync::atomic::Ordering::Relaxed),
        EAT_TICKS.load(std::sync::atomic::Ordering::Relaxed),
        EAT_OFF_HAND.load(std::sync::atomic::Ordering::Relaxed),
    )
}

pub fn set_eat_state(cooldown: i32, eating: bool, ticks: i32, off_hand: bool) {
    EAT_COOLDOWN.store(cooldown, std::sync::atomic::Ordering::Relaxed);
    EATING.store(eating, std::sync::atomic::Ordering::Relaxed);
    EAT_TICKS.store(ticks, std::sync::atomic::Ordering::Relaxed);
    EAT_OFF_HAND.store(off_hand, std::sync::atomic::Ordering::Relaxed);
}

pub fn on_join() {
    reset_stats();
    set_started(false);
    set_task("idle");
    set_eat_state(0, false, 0, false);
}

pub fn setting_rows(c: &Config) -> Vec<String> {
    let on = |v: bool| if v { "ON" } else { "OFF" };
    vec![
        format!("Mod: {}  [>]", on(c.enabled)),
        format!("HUD: {}  [>]", on(c.hud)),
        format!("Notifications: {}  [>]", on(c.notify)),
        format!("Auto eat: {}  [>]", on(c.auto_eat)),
        format!("Eat below hunger: {}  [>]", c.eat_below),
        format!("Auto farm: {}  [>]", on(c.auto_farm)),
        format!("Idle mode: {}  [>]", on(c.idle_mode)),
        format!("Skyblock miner: {}  [>]", on(c.mine_skyblock)),
        format!("Survival miner: {}  [>]", on(c.mine_survival)),
        format!("Fight mobs: {}  [>]", on(c.fight_mobs)),
        format!("Warden task: {}  [>]", on(c.warden_task)),
        format!("Aim assist: {}  [>]", on(c.aim_assist)),
        format!("Debug log: {}  [>]", on(c.debug)),
        format!("Auto sell: {}  [>]", on(c.auto_sell)),
        format!("Warden wait: run {}  [>]", c.warden_wait_preset + 1),
    ]
}

pub fn cycle_setting(c: &mut Config, button: usize) {
    match button {
        0 => c.enabled = !c.enabled,
        1 => c.hud = !c.hud,
        2 => c.notify = !c.notify,
        3 => c.auto_eat = !c.auto_eat,
        4 => {
            let i = EAT_STEPS.iter().position(|&v| v == c.eat_below).map_or(0, |i| (i + 1) % EAT_STEPS.len());
            c.eat_below = EAT_STEPS[i];
        }
        5 => c.auto_farm = !c.auto_farm,
        6 => c.idle_mode = !c.idle_mode,
        7 => c.mine_skyblock = !c.mine_skyblock,
        8 => c.mine_survival = !c.mine_survival,
        9 => c.fight_mobs = !c.fight_mobs,
        10 => c.warden_task = !c.warden_task,
        11 => c.aim_assist = !c.aim_assist,
        12 => c.debug = !c.debug,
        13 => c.auto_sell = !c.auto_sell,
        14 => c.warden_wait_preset = (c.warden_wait_preset + 1) % 4,
        _ => {}
    }
}

pub fn hud_lines(c: &Config, pos: Option<(f64, f64, f64)>, env: &str) -> Vec<String> {
    let state = if !c.enabled {
        "disabled"
    } else if started() {
        "running"
    } else {
        "ready"
    };
    let pos = pos.map_or("--".to_string(), |(x, y, z)| format!("{x:.0} {y:.0} {z:.0}"));
    let (attacks, snaps, _, movement, interactions) = stats();
    let task_secs = TASK_TICKS.load(std::sync::atomic::Ordering::Relaxed) / 20;
    vec![
        format!("ArgusBot {VERSION}  {state}"),
        format!("Task: {}   Hunger: {}   Env: {env}", task(), hunger()),
        format!("XYZ: {pos}   Atk {attacks}  Snap {snaps}  Move {movement}  Int {interactions}  T {task_secs}s"),
    ]
}

pub fn status_line(c: &Config) -> String {
    format!(
        "{} {} - {}; task {}; hunger {}; eat<= {}, farm {}, idle {}, sky {}, survival {}, fight {}, warden {}, aim {}",
        NAME,
        VERSION,
        if c.enabled { "enabled" } else { "disabled" },
        task(),
        hunger(),
        c.eat_below,
        c.auto_farm,
        c.idle_mode,
        c.mine_skyblock,
        c.mine_survival,
        c.fight_mobs,
        c.warden_task,
        c.aim_assist
    )
}

pub fn apply_command(c: &mut Config, args: &[&str]) -> Result<String, String> {
    match args {
        [] | ["status"] => Ok(status_line(c)),
        ["start"] => {
            if !c.enabled {
                return Err("ArgusBot is disabled in Options > Mods.".into());
            }
            set_home_mode(false);
            reset_stats();
            set_started(true);
            set_task("idle");
            Ok("ArgusBot started.".into())
        }
        ["stop"] => {
            set_started(false);
            set_home_mode(false);
            set_task("idle");
            Ok("ArgusBot stopped.".into())
        }
        ["help"] => Ok(usage().into()),
        ["home"] => {
            if !c.has_home {
                return Err("No home set. Use /ab sethome first.".into());
            }
            set_home_mode(true);
            Ok("Walking home.".into())
        }
        ["warden", n] => {
            let n = n.parse::<i32>().map_err(|_| "Warden preset is 0..3.".to_string())?;
            c.warden_wait_preset = n.clamp(0, 3);
            Ok(format!("Warden wait: run {}", c.warden_wait_preset + 1))
        }
        ["stats"] => Ok(stats_line()),
        ["record"] => {
            let on = toggle_recording();
            Ok(if on { "Recording started: argusbot-recording.csv".into() } else { "Recording stopped.".into() })
        }
        ["eat", n] => {
            let n = n.parse::<i32>().map_err(|_| "Eat threshold is a number 0..20.".to_string())?;
            c.eat_below = n.clamp(0, 20);
            Ok(format!("Eat below hunger: {}", c.eat_below))
        }
        ["toggle", what] => {
            let before = c.clone();
            match *what {
                "farm" => c.auto_farm = !c.auto_farm,
                "idle" => c.idle_mode = !c.idle_mode,
                "skyblock" => c.mine_skyblock = !c.mine_skyblock,
                "survival" => c.mine_survival = !c.mine_survival,
                "fight" => c.fight_mobs = !c.fight_mobs,
                "warden" => c.warden_task = !c.warden_task,
                "aim" => c.aim_assist = !c.aim_assist,
                "eat" => c.auto_eat = !c.auto_eat,
                "notify" => c.notify = !c.notify,
                "sell" => c.auto_sell = !c.auto_sell,
                "debug" => c.debug = !c.debug,
                _ => return Err(format!("Unknown toggle '{what}'. Try /ab help.")),
            }
            Ok(format!("{} {}", what, if before == *c { "unchanged" } else { "toggled" }))
        }
        _ => Err(usage().into()),
    }
}

pub fn usage() -> &'static str {
    "/ab status | start | stop | home | sethome | record | toggle <farm|idle|skyblock|survival|fight|warden|aim|eat|debug> | eat <0..20>"
}


pub const MAX_REACH: f64 = 3.0;

static ATTACKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static SNAPS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static ROTATION_TICKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static MOVEMENT_TICKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static INTERACTIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static LAST_YAW: std::sync::Mutex<Option<(f32, f32)>> = std::sync::Mutex::new(None);

pub fn warden_wait(preset: i32) -> i32 {
    let (min, max) = match preset {
        0 => (1200, 3600),
        2 => (6000, 8400),
        3 => (8400, 12000),
        _ => (2400, 4800),
    };
    min + (rng_next() % (max - min + 1) as u64) as i32
}
pub fn within_reach(eye: [f64; 3], target: [f64; 3], max: f64) -> bool {
    let d = ((target[0] - eye[0]).powi(2)
        + (target[1] - eye[1]).powi(2)
        + (target[2] - eye[2]).powi(2))
    .sqrt();
    d <= max
}

pub fn note_attack() {
    ATTACKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

pub fn note_rotation(yaw: f32, pitch: f32) {
    let mut guard = LAST_YAW.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((ly, lp)) = *guard {
        let dy = ((yaw - ly + 540.0) % 360.0 - 180.0).abs();
        let dp = (pitch - lp).abs();
        if dy > 1.0 || dp > 1.0 {
            ROTATION_TICKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if dy.max(dp) > 30.0 {
                SNAPS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }
    }
    *guard = Some((yaw, pitch));
}

pub fn note_interaction() {
    INTERACTIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

pub fn note_movement(active: bool) {
    if active {
        MOVEMENT_TICKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

static RUN_TICKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static TASK_TICKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn tick_stats(task_changed: bool) {
    RUN_TICKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if task_changed {
        TASK_TICKS.store(0, std::sync::atomic::Ordering::Relaxed);
    } else {
        TASK_TICKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

pub fn stats_line() -> String {
    let (attacks, snaps, rotations, movement, interactions) = stats();
    let run = RUN_TICKS.load(std::sync::atomic::Ordering::Relaxed) / 20;
    let task = TASK_TICKS.load(std::sync::atomic::Ordering::Relaxed) / 20;
    format!("run {run}s, task {task}s, attacks {attacks}, snaps {snaps}, rotations {rotations}, movement {movement}, interactions {interactions}")
}
pub fn stats() -> (u64, u64, u64, u64, u64) {
    (
        ATTACKS.load(std::sync::atomic::Ordering::Relaxed),
        SNAPS.load(std::sync::atomic::Ordering::Relaxed),
        ROTATION_TICKS.load(std::sync::atomic::Ordering::Relaxed),
        MOVEMENT_TICKS.load(std::sync::atomic::Ordering::Relaxed),
        INTERACTIONS.load(std::sync::atomic::Ordering::Relaxed),
    )
}

pub fn reset_stats() {
    ATTACKS.store(0, std::sync::atomic::Ordering::Relaxed);
    SNAPS.store(0, std::sync::atomic::Ordering::Relaxed);
    ROTATION_TICKS.store(0, std::sync::atomic::Ordering::Relaxed);
    MOVEMENT_TICKS.store(0, std::sync::atomic::Ordering::Relaxed);
    INTERACTIONS.store(0, std::sync::atomic::Ordering::Relaxed);
    RUN_TICKS.store(0, std::sync::atomic::Ordering::Relaxed);
    TASK_TICKS.store(0, std::sync::atomic::Ordering::Relaxed);
    *LAST_YAW.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

pub fn debug_log(c: &Config, line: &str) {
    if !c.debug {
        return;
    }
    use std::io::Write;
    let path = std::env::temp_dir().join("argusbot-debug.log");
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{line}");
    }
}
static HOME_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static RECORDING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static RECORD_TICKS: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static RNG: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0x9E37_79B9_7F4A_7C15);

pub fn rng_next() -> u64 {
    let mut x = RNG.load(std::sync::atomic::Ordering::Relaxed);
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    RNG.store(x, std::sync::atomic::Ordering::Relaxed);
    x
}

/// A tick count around `base`, +/- `spread`.
pub fn jitter(base: i32, spread: i32) -> i32 {
    if spread <= 0 {
        return base;
    }
    let n = (rng_next() % (2 * spread as u64 + 1)) as i32 - spread;
    (base + n).max(1)
}

static FARM_WAIT_UNTIL: std::sync::Mutex<Option<f64>> = std::sync::Mutex::new(None);

/// After returning home from a farm run, wait before harvesting again.
pub fn pause_farm(now: f64, seconds: f64) {
    if let Ok(mut w) = FARM_WAIT_UNTIL.lock() {
        *w = Some(now + seconds);
    }
}

pub fn farm_waiting(now: f64) -> bool {
    let mut guard = FARM_WAIT_UNTIL.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(until) = *guard {
        if now < until {
            return true;
        }
        *guard = None;
    }
    false
}
pub fn home_mode() -> bool {
    HOME_MODE.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_home_mode(v: bool) {
    HOME_MODE.store(v, std::sync::atomic::Ordering::Relaxed);
}

pub fn recording() -> bool {
    RECORDING.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn toggle_recording() -> bool {
    let on = !recording();
    RECORDING.store(on, std::sync::atomic::Ordering::Relaxed);
    RECORD_TICKS.store(0, std::sync::atomic::Ordering::Relaxed);
    on
}

pub fn recording_tick() -> bool {
    let n = RECORD_TICKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    if n >= 4 {
        RECORD_TICKS.store(0, std::sync::atomic::Ordering::Relaxed);
        true
    } else {
        false
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct MoveIntent {
    pub forward: f32,
    pub strafe: f32,
    pub jump: bool,
    pub sneak: bool,
}

static MOVE: std::sync::Mutex<MoveIntent> = std::sync::Mutex::new(MoveIntent {
    forward: 0.0,
    strafe: 0.0,
    jump: false,
    sneak: false,
});

pub fn set_move(forward: f32, strafe: f32, jump: bool, sneak: bool) {
    if let Ok(mut m) = MOVE.lock() {
        *m = MoveIntent { forward, strafe, jump, sneak };
    }
}

pub fn clear_move() {
    set_move(0.0, 0.0, false, false);
}

pub fn move_intent() -> MoveIntent {
    MOVE.lock().map(|m| *m).unwrap_or_default()
}

/// The one task the enabled toggles ask for. Standing still beats moving.
pub fn desired_task(c: &Config) -> &'static str {
    if !c.enabled {
        return "idle";
    }
    if c.mine_skyblock {
        "mine_skyblock"
    } else if c.mine_survival {
        "mine_survival"
    } else if c.auto_farm {
        "farm"
    } else if c.idle_mode {
        "idle_mode"
    } else if c.warden_task {
        "warden"
    } else if c.fight_mobs {
        "fight"
    } else {
        "idle"
    }
}
pub const MENU_W: f32 = 360.0;
pub const MENU_H: f32 = 206.0;
pub const MENU_ROW: f32 = 18.0;
pub const MENU_TOP: f32 = 30.0;
pub const MENU_COL_W: f32 = 172.0;
pub const MENU_PAD: f32 = 8.0;

static MENU_DIRTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn menu_dirty() -> bool {
    MENU_DIRTY.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn clear_menu_dirty() {
    MENU_DIRTY.store(false, std::sync::atomic::Ordering::Relaxed);
}

pub fn set_config(c: Config) {
    let mut guard = CONFIG.lock().unwrap_or_else(|e| e.into_inner());
    *guard = Some(c);
    MENU_DIRTY.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn menu_origin(rect: [f32; 4]) -> (f32, f32) {
    (
        rect[0] + rect[2] * 0.5 - MENU_W * 0.5,
        rect[1] + rect[3] * 0.5 - MENU_H * 0.5,
    )
}

pub fn menu_labels(c: &Config) -> Vec<String> {
    let on = |v: bool| if v { "ON" } else { "OFF" };
    vec![
        if started() { "Stop the bot".into() } else { "Start the bot".into() },
        format!("Mod: {}", on(c.enabled)),
        format!("HUD: {}", on(c.hud)),
        format!("Notifications: {}", on(c.notify)),
        format!("Auto eat: {}", on(c.auto_eat)),
        format!("Eat below: {}", c.eat_below),
        format!("Auto sell: {}", on(c.auto_sell)),
        format!("Debug log: {}", on(c.debug)),
        format!("Auto farm: {}", on(c.auto_farm)),
        format!("Idle mode: {}", on(c.idle_mode)),
        format!("Skyblock miner: {}", on(c.mine_skyblock)),
        format!("Survival miner: {}", on(c.mine_survival)),
        format!("Fight mobs: {}", on(c.fight_mobs)),
        format!("Warden task: {}", on(c.warden_task)),
        format!("Aim assist: {}", on(c.aim_assist)),
        format!("Warden wait: run {}", c.warden_wait_preset + 1),
    ]
}

/// Menu index at a GUI position, or None outside the rows.
pub fn menu_hit(rect: [f32; 4], mouse: [f32; 2]) -> Option<usize> {
    let (ox, oy) = menu_origin(rect);
    let x = mouse[0] - ox;
    let y = mouse[1] - oy;
    if x < MENU_PAD || x >= MENU_W - MENU_PAD || y < MENU_TOP {
        return None;
    }
    let row = ((y - MENU_TOP) / MENU_ROW).floor();
    if !(0.0..8.0).contains(&row) {
        return None;
    }
    let col = if x < MENU_PAD + MENU_COL_W { 0 } else if x < MENU_PAD + MENU_COL_W * 2.0 { 1 } else { return None };
    let index = col * 8 + row as usize;
    (index < 16).then_some(index)
}

pub fn menu_activate(c: &mut Config, index: usize) {
    if index == 0 {
        let on = !started();
        set_home_mode(false);
        reset_stats();
        set_started(on);
        set_task("idle");
        return;
    }
    let settings_index = match index {
        1 => 0,
        2 => 1,
        3 => 2,
        4 => 3,
        5 => 4,
        6 => 13,
        7 => 12,
        8 => 5,
        9 => 6,
        10 => 7,
        11 => 8,
        12 => 9,
        13 => 10,
        14 => 11,
        15 => 14,
        _ => return,
    };
    cycle_setting(c, settings_index);
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_safe() {
        let c = Config::default();
        assert!(c.enabled && c.hud && c.auto_eat);
        assert!(!c.auto_farm && !c.mine_skyblock && !c.mine_survival && !c.fight_mobs);
        assert_eq!(c.eat_below, 14);
    }

    #[test]
    fn settings_cycle() {
        let mut c = Config::default();
        cycle_setting(&mut c, 0);
        assert!(!c.enabled);
        cycle_setting(&mut c, 4);
        assert_eq!(c.eat_below, 18);
        cycle_setting(&mut c, 4);
        assert_eq!(c.eat_below, 6);
        cycle_setting(&mut c, 5);
        assert!(c.auto_farm);
    }

    #[test]
    fn commands_start_stop_and_toggle() {
        let mut c = Config::default();
        assert!(apply_command(&mut c, &["start"]).is_ok());
        assert!(started());
        assert!(apply_command(&mut c, &["stop"]).is_ok());
        assert!(!started());
        assert!(apply_command(&mut c, &["toggle", "fight"]).is_ok());
        assert!(c.fight_mobs);
        assert!(apply_command(&mut c, &["eat", "10"]).is_ok());
        assert_eq!(c.eat_below, 10);
        assert!(apply_command(&mut c, &["nope"]).is_err());
    }

    #[test]
    fn reset_stats_clears_every_counter() {
        note_attack();
        note_movement(true);
        note_interaction();
        tick_stats(true);
        reset_stats();
        assert_eq!(stats(), (0, 0, 0, 0, 0));
        assert!(stats_line().contains("attacks 0"));
        assert!(stats_line().contains("movement 0"));
        assert!(stats_line().contains("interactions 0"));
    }

    #[test]
    fn hud_has_status() {
        let lines = hud_lines(&Config::default(), Some((1.0, 2.0, 3.0)), "survival");
        assert!(lines[0].contains("ArgusBot"));
        assert!(lines[2].contains("1 2 3"));
    }
}
```

## mixins/argusbot/game_side.rs

```rust
// Game-side actions: AutoEat picks safe food from the hotbar, holds use, then stops.
use crate::game::kit_argusbot as m;

fn harmful(item: &str) -> bool {
    matches!(
        item,
        "minecraft:rotten_flesh"
            | "minecraft:spider_eye"
            | "minecraft:poisonous_potato"
            | "minecraft:pufferfish"
            | "minecraft:chicken"
            | "minecraft:suspicious_stew"
    )
}

fn start_eating(game: &mut crate::game::Game<'_>) -> Option<horizon_client::first_person::Hand> {
    if game.remote.is_some() {
        crate::game::remote::kit_argusbot_remote::use_remote(game);
        if game.using.is_some() {
            game.used_hand()
        } else {
            None
        }
    } else {
        game.use_item().ok().flatten()
    }
}

fn stop_eating(game: &mut crate::game::Game<'_>, off_hand: bool) {
    if game.remote.is_some() {
        crate::game::remote::kit_argusbot_remote::release_remote_use(game);
        game.using = None;
        return;
    }
    let stack = if off_hand {
        game.offhand.clone()
    } else {
        game.held().cloned()
    };
    if let Some(stack) = stack {
        game.stop_using_item(&stack);
    }
}

fn food_value(game: &crate::game::Game<'_>, stack: &horizon_client::items::ItemStack) -> Option<i32> {
    game.res
        .items()
        .get(&stack.item)
        .and_then(|i| i.food)
        .map(|(n, _)| n as i32)
}

pub fn auto_eat_tick(game: &mut crate::game::Game<'_>, c: &m::Config) {
    use horizon_client::first_person::Hand;
    let food = match game.player.as_ref() {
        Some(p) => p.health.food.food,
        None => return,
    };
    m::set_hunger(food);
    let (cooldown, eating, ticks, off_hand) = m::eat_state();
    if eating {
        if c.debug {
            m::debug_log(
                c,
                &format!(
                    "EAT tick using={:?} right={} ticks={} food={} off={}",
                    game.using.map(|(_, t)| t),
                    game.right,
                    ticks,
                    food,
                    game.offhand.as_ref().map_or(0, |s| s.count)
                ),
            );
        }
        if game.screen != crate::game::Screen::Playing {
            if c.debug {
                m::debug_log(c, "EAT exit: screen");
            }
            game.right = false;
            stop_eating(game, off_hand);
            m::set_eat_state(0, false, 0, false);
            return;
        }
        game.right = true;
        if game.using.is_none() {
            if c.debug {
                m::debug_log(c, &format!("EAT exit: using_none at ticks={ticks}"));
            }
            game.right = false;
            m::set_eat_state(0, false, 0, false);
            return;
        }
        let next = ticks + 1;
        if next >= 50 {
            if c.debug {
                m::debug_log(c, &format!("EAT exit: timeout at ticks={next}"));
            }
            game.right = false;
            stop_eating(game, off_hand);
            m::set_eat_state(20, false, 0, false);
        } else {
            m::set_eat_state(cooldown, true, next, off_hand);
        }
        return;
    }
    if game.screen != crate::game::Screen::Playing {
        return;
    }
    if !m::started() || !c.enabled || !c.auto_eat {
        return;
    }
    let eye = game.eye_position().unwrap_or([0.0; 3]);
    let near_hostile = game.mobs.iter().any(|mob| {
        if !mob.alive() || mob.kind.category != "monster" {
            return false;
        }
        let dx = mob.position.x - eye[0];
        let dy = mob.position.y + 1.0 - eye[1];
        let dz = mob.position.z - eye[2];
        dx * dx + dy * dy + dz * dz <= 25.0
    });
    if near_hostile {
        return;
    }
    if cooldown > 0 {
        m::set_eat_state(cooldown - 1, false, 0, false);
        return;
    }
    if food > c.eat_below {
        return;
    }
    let offhand_food = game.offhand.as_ref().and_then(|s| {
        (!harmful(&s.item)).then(|| food_value(game, s)).flatten()
    });
    if offhand_food.is_some() && game.remote.is_some() {
        crate::game::remote::kit_argusbot_remote::use_off_hand(game);
        if game.using.is_some() {
            let eaten = game
                .offhand
                .as_ref()
                .map(|s| s.item.to_string())
                .unwrap_or_default();
            game.right = true;
            m::set_eat_state(0, true, 0, true);
            if c.debug {
                m::debug_log(c, &format!("EAT start offhand={eaten}"));
            }
            if c.debug || c.notify {
                game.native_chat(&format!("AutoEat offhand: {eaten}"));
            }
            return;
        }
    }
    let mut best: Option<(usize, i32)> = None;
    for slot in 0..9 {
        let Some(stack) = game.inventory.get(slot).and_then(|s| s.as_ref()) else {
            continue;
        };
        if harmful(&stack.item) {
            continue;
        }
        if let Some(n) = food_value(game, stack) {
            if best.is_none_or(|(_, best_n)| n > best_n) {
                best = Some((slot, n));
            }
        }
    }
    if let Some((slot, _)) = best {
        if game.selected != slot {
            game.selected = slot;
        }
        if let Some(hand) = start_eating(game) {
            let off = hand == Hand::Off;
            let eaten = if off {
                game.offhand.as_ref().map(|s| s.item.to_string()).unwrap_or_default()
            } else {
                game.held().map(|s| s.item.to_string()).unwrap_or_default()
            };
            game.right = true;
            m::set_eat_state(0, true, 0, off);
            if c.debug || c.notify {
                game.native_chat(&format!("AutoEat{}: {eaten}", if off { " offhand" } else { "" }));
            }
        }
        return;
    }
}
use std::sync::Mutex;

static FIGHT_COOLDOWN: Mutex<i32> = Mutex::new(0);
static FIGHT_TARGET: Mutex<Option<u32>> = Mutex::new(None);
static FIGHT_CLEAR: Mutex<i32> = Mutex::new(0);
static FIGHT_RETREAT: Mutex<bool> = Mutex::new(false);
static HAZARD_COOLDOWN: Mutex<i32> = Mutex::new(0);
static SKY_STATE: Mutex<(i32, i32, i32)> = Mutex::new((0, 0, 0));
static SELL_COOLDOWN: Mutex<i32> = Mutex::new(0);
static FARM_CLEAR: Mutex<i32> = Mutex::new(0);
static WARDEN_STATE: Mutex<(i32, i32, i32, i32, i32, i32)> = Mutex::new((0, 0, 0, 0, 0, 0));
static WARDEN_ARRIVAL: Mutex<(i32, bool)> = Mutex::new((0, false));
static WARDEN_POS: Mutex<(f64, f64, i32)> = Mutex::new((0.0, 0.0, 0));

fn is_target_ore(name: &str) -> bool {
    matches!(
        name,
        "minecraft:stone"
            | "minecraft:andesite"
            | "minecraft:diorite"
            | "minecraft:granite"
            | "minecraft:calcite"
            | "minecraft:tuff"
            | "minecraft:deepslate"
            | "minecraft:dripstone_block"
            | "minecraft:netherrack"
            | "minecraft:basalt"
            | "minecraft:blackstone"
            | "minecraft:end_stone"
    ) || name.ends_with("_ore")
}

fn aim_at(game: &mut crate::game::Game<'_>, target: [f64; 3]) {
    let Some(eye) = game.eye_position() else {
        return;
    };
    let (dx, dy, dz) = (target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]);
    let horizontal = (dx * dx + dz * dz).sqrt();
    if horizontal < 1.0e-6 && dy.abs() < 1.0e-6 {
        return;
    }
    let yaw = (-dx).atan2(dz).to_degrees();
    let pitch = (-dy).atan2(horizontal).to_degrees();
    game.yaw = wrap_yaw(yaw as f32);
    game.pitch = pitch.clamp(-90.0, 90.0) as f32;
    m::note_rotation(game.yaw, game.pitch);
}

/// Wrap yaw into [-180, 180), the range aim_at produces.
fn wrap_yaw(yaw: f32) -> f32 {
    (yaw + 180.0).rem_euclid(360.0) - 180.0
}

fn mine_skyblock(game: &mut crate::game::Game<'_>) {
    m::clear_move();
    {
        let mut state = SKY_STATE.lock().unwrap_or_else(|e| e.into_inner());
        if state.1 > 0 {
            state.1 -= 1;
            game.left = false;
            if state.2 % 20 == 0 {
                let r = m::rng_next();
                game.yaw = wrap_yaw(game.yaw + ((r % 41) as f32) - 20.0);
                game.pitch = (((r >> 8) % 21) as f32) - 10.0;
            }
            state.2 += 1;
            return;
        }
        state.0 += 1;
        if state.0 >= 6000 {
            state.0 = 0;
            state.1 = 1200;
            state.2 = 0;
            game.left = false;
            return;
        }
    }
    let Some(eye) = game.eye_position() else {
        game.left = false;
        return;
    };
    let (ex, ey, ez) = (
        eye[0].floor() as i32,
        eye[1].floor() as i32,
        eye[2].floor() as i32,
    );
    let mut best: Option<([f64; 3], f64)> = None;
    for dy in -2..=3 {
        for dx in -4..=4 {
            for dz in -4..=4 {
                let (x, y, z) = (ex + dx, ey + dy, ez + dz);
                let state = game.world.block(x, y, z);
                let name = &game.res.facts().get(state).name;
                if !is_target_ore(name) {
                    continue;
                }
                let centre = [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5];
                let d = ((centre[0] - eye[0]).powi(2)
                    + (centre[1] - eye[1]).powi(2)
                    + (centre[2] - eye[2]).powi(2))
                .sqrt();
                if d <= m::MAX_REACH && best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((centre, d));
                }
            }
        }
    }
    match best {
        Some((target, _)) => {
            aim_at(game, target);
            game.left = true;
            m::note_interaction();
        }
        None => {
            game.left = false;
            if game.world.game_time % 40 == 0 {
                let r = m::rng_next();
                game.yaw = wrap_yaw(game.yaw + ((r % 61) as f32) - 30.0);
                game.pitch = (((r >> 8) % 21) as f32) - 10.0;
            }
        }
    }
}

/// The authoritative attack: seed the tick's crosshair result with the bot's target, then use
/// Horizon's remote attack path, which sends Serverbound::Attack. Falls back to the local attack
/// when there is no remote (a server-side Game, never the window's).
fn send_attack(game: &mut crate::game::Game<'_>, index: usize, c: &m::Config) -> bool {
    if game.using.is_some() {
        return false;
    }
    let Some((i, dist, point)) = game
        .mob_hit_within(3.5)
        .filter(|(i, d, _)| *i == index && game.before_block(*d) && game.held_range_allows(*d))
    else {
        return false;
    };
    game.tick_mob = Some(Some((i, dist, point)));
    game.clicks.miss_time = 0;
    let remote = game.remote.is_some();
    let sent = if remote {
        crate::game::remote::kit_argusbot_remote::attack_seeded(game, i, dist, point)
    } else {
        game.attack_mob(i);
        true
    };
    game.tick_mob = None;
    game.swing_arm();
    m::debug_log(
        c,
        &format!("ATTACK index={i} dist={dist:.1} remote={remote} instant={sent} SWING"),
    );
    sent
}
fn fight(game: &mut crate::game::Game<'_>, warden_only: bool, c: &m::Config) {
    game.left = false;
    let Some(eye) = game.eye_position() else {
        m::clear_move();
        return;
    };
    let mut threat: Option<([f64; 3], f64)> = None;
    for mob in &game.mobs {
        if !mob.alive() || !mob.kind.id.contains("creeper") {
            continue;
        }
        let target = [mob.position.x, mob.position.y + 1.0, mob.position.z];
        let d = ((target[0] - eye[0]).powi(2)
            + (target[1] - eye[1]).powi(2)
            + (target[2] - eye[2]).powi(2))
        .sqrt();
        if d <= 4.0 && threat.is_none_or(|(_, bd)| d < bd) {
            threat = Some((target, d));
        }
    }
    if let Some((target, _)) = threat {
        aim_at(game, target);
        m::set_move(-1.0, 0.0, false, false);
        return;
    }
    let held_id = *FIGHT_TARGET.lock().unwrap_or_else(|e| e.into_inner());
    let mut best: Option<(usize, u32, [f64; 3], f64, bool)> = None;
    let mut held: Option<(usize, u32, [f64; 3], f64, bool)> = None;
    for (index, mob) in game.mobs.iter().enumerate() {
        if !mob.alive() || mob.kind.category != "monster" || (warden_only && !mob.kind.id.ends_with("warden")) {
            continue;
        }
        let target = [
            mob.position.x,
            mob.position.y + f64::from(mob.kind.eye_height),
            mob.position.z,
        ];
        let d = ((target[0] - eye[0]).powi(2)
            + (target[1] - eye[1]).powi(2)
            + (target[2] - eye[2]).powi(2))
        .sqrt();
        let entry = (index, mob.id, target, d, mob.kind.id.contains("creeper"));
        if held_id == Some(mob.id) && d <= 24.0 {
            held = Some(entry);
        }
        if d <= 24.0 && best.is_none_or(|(_, _, _, bd, _)| d < bd) {
            best = Some(entry);
        }
    }
    let chosen = match (held, best) {
        (Some(h), Some(b)) if h.3 <= b.3 + 4.0 => Some(h),
        (_, b) => b,
    };
    let Some((index, target_id, target, dist, target_creeper)) = chosen else {
        let mut clear = FIGHT_CLEAR.lock().unwrap_or_else(|e| e.into_inner());
        *clear += 1;
        if *clear >= 60 {
            m::set_started(false);
            m::set_task("idle");
            m::debug_log(c, "FIGHT area clear");
        }
        m::clear_move();
        return;
    };
    *FIGHT_TARGET.lock().unwrap_or_else(|e| e.into_inner()) = Some(target_id);
    *FIGHT_CLEAR.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    aim_at(game, target);
    if target_creeper && dist < 3.2 {
        m::set_move(-1.0, 0.0, false, false);
        return;
    }
    let (health, food) = game
        .player
        .as_ref()
        .map(|p| (p.health.health(), p.health.food.food))
        .unwrap_or((20.0, 20));
    if food <= 1 {
        m::set_started(false);
        m::set_task("idle");
        m::debug_log(c, "FIGHT disengage: starving");
        m::clear_move();
        return;
    }
    {
        let mut retreating = FIGHT_RETREAT.lock().unwrap_or_else(|e| e.into_inner());
        if health < 10.0 {
            *retreating = true;
        } else if health >= 16.0 {
            *retreating = false;
        }
        if *retreating {
            m::set_move(-1.0, 0.0, false, false);
            return;
        }
    }
    let (on_ground, falling, sprinting) = game
        .player
        .as_ref()
        .map(|p| (p.ground.on_ground, p.velocity.y < 0.0, p.sprinting))
        .unwrap_or((false, false, false));
    let using = game.using.is_some();
    let charge = game.hand_strength.scale(0.0, game.main_hand_attack_speed());
    let nearby = game
        .mobs
        .iter()
        .filter(|mob| {
            if !mob.alive() || mob.kind.category != "monster" {
                return false;
            }
            let dx = mob.position.x - eye[0];
            let dy = mob.position.y + 1.0 - eye[1];
            let dz = mob.position.z - eye[2];
            dx * dx + dy * dy + dz * dz <= 16.0
        })
        .count();
    let sword = game
        .held()
        .is_some_and(|s| s.item.ends_with("_sword"));
    let group = nearby >= 2 && sword;
    let mut cooldown = FIGHT_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
    if *cooldown > 0 {
        *cooldown -= 1;
    }
    let mut strike = false;
    if dist > 2.6 {
        if !using {
            m::set_move(1.0, 0.0, false, false);
        } else {
            m::clear_move();
        }
    } else if group {
        m::clear_move();
        if on_ground && !sprinting && *cooldown == 0 && charge >= 0.98 && !using {
            strike = true;
        }
    } else if on_ground {
        m::set_move(0.0, 0.35, *cooldown == 0 && charge >= 0.98 && !using, false);
    } else {
        m::clear_move();
        if falling && charge >= 0.98 && *cooldown == 0 {
            strike = true;
        }
    }
    if strike && send_attack(game, index, c) {
        m::note_attack();
        m::note_interaction();
        *cooldown = m::jitter(12, 2);
    }
}

static BOT_ACTIVE: Mutex<bool> = Mutex::new(false);
static ENV: Mutex<(&'static str, i32)> = Mutex::new(("unknown", 0));
static LAST_TASK: Mutex<&'static str> = Mutex::new("");

pub fn environment() -> &'static str {
    ENV.lock().map(|e| e.0).unwrap_or("unknown")
}

fn update_environment(game: &crate::game::Game<'_>) {
    let Some(player) = game.player.as_ref() else {
        return;
    };
    let (bx, by, bz) = (
        player.position.x.floor() as i32,
        player.position.y.floor() as i32,
        player.position.z.floor() as i32,
    );
    let mut solid = 0;
    for dx in -3..=3 {
        for dz in -3..=3 {
            for dy in 1..=10 {
                let state = game.world.block(bx + dx, by - dy, bz + dz);
                let facts = game.res.facts().get(state);
                if facts.full_collision && facts.fluid_level == 0 {
                    solid += 1;
                    break;
                }
            }
        }
    }
    let env = if solid < 10 { "skyblock" } else { "survival" };
    if let Ok(mut guard) = ENV.lock() {
        guard.0 = env;
    }
}

fn note_task(game: &mut crate::game::Game<'_>, c: &m::Config, task: &'static str) {
    let mut last = LAST_TASK.lock().unwrap_or_else(|e| e.into_inner());
    let changed = *last != task;
    if changed {
        *last = task;
        m::debug_log(c, &format!("TASK {task}"));
        if c.notify {
            game.native_chat(&format!("ArgusBot task: {task}"));
        }
    }
    drop(last);
    m::tick_stats(changed);
}

pub fn bot_tick(game: &mut crate::game::Game<'_>, c: &m::Config) {
    update_environment(game);
    let control = m::started()
        && c.enabled
        && game.screen == crate::game::Screen::Playing
        && game.player.as_ref().is_some_and(|p| !p.health.dead_or_dying());
    if !control {
        let mut active = BOT_ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
        if *active {
            game.left = false;
            m::clear_move();
            *active = false;
        }
        return;
    }
    *BOT_ACTIVE.lock().unwrap_or_else(|e| e.into_inner()) = true;
    if m::home_mode() {
        m::set_task("home");
        note_task(game, c, "home");
        home_tick(game, c);
        return;
    }
    let task = m::desired_task(c);
    if task == "farm" {
        let now = game.world.game_time as f64 / 20.0;
        if m::farm_waiting(now) {
            game.left = false;
            m::clear_move();
            return;
        }
    }
    if task != "warden" {
        if let Ok(mut w) = WARDEN_STATE.lock() {
            *w = (0, 0, 0, 0, 0, 0);
        }
    }
    if task != "fight" {
        *FIGHT_TARGET.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *FIGHT_CLEAR.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *FIGHT_RETREAT.lock().unwrap_or_else(|e| e.into_inner()) = false;
    }
    m::set_task(task);
    note_task(game, c, task);
    match task {
        "mine_skyblock" => mine_skyblock(game),
        "fight" => fight(game, false, c),
        "warden" => warden_tick(game, c),
        "farm" => farm(game, c),
        "mine_survival" => mine_survival(game),
        "idle_mode" => idle_wander(game),
        _ => {
            game.left = false;
            m::clear_move();
        }
    }
}
fn farm(game: &mut crate::game::Game<'_>, c: &m::Config) {
    let Some(eye) = game.eye_position() else {
        game.left = false;
        m::clear_move();
        return;
    };
    let Some(player) = game.player.as_ref() else {
        game.left = false;
        return;
    };
    let (px, py, pz) = (player.position.x, player.position.y, player.position.z);
    let (bx, by, bz) = (px.floor() as i32, py.floor() as i32, pz.floor() as i32);
    let mut best: Option<([f64; 3], f64)> = None;
    for dy in -1..=2 {
        for dx in -8..=8 {
            for dz in -8..=8 {
                let (x, y, z) = (bx + dx, by + dy, bz + dz);
                let state = game.world.block(x, y, z);
                let name = &game.res.facts().get(state).name;
                let age = game
                    .pack
                    .assets
                    .registry
                    .state(state)
                    .and_then(|s| s.properties.get("age"))
                    .map(String::as_str);
                let mature = match &**name {
                    "minecraft:wheat" | "minecraft:carrots" | "minecraft:potatoes" => age == Some("7"),
                    "minecraft:beetroots" => age == Some("3"),
                    "minecraft:nether_wart" => age == Some("3"),
                    "minecraft:cocoa" => age == Some("2"),
                    "minecraft:melon" | "minecraft:pumpkin" => true,
                    _ => false,
                };
                if !mature {
                    continue;
                }
                let centre = [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5];
                let d = ((centre[0] - eye[0]).powi(2)
                    + (centre[1] - eye[1]).powi(2)
                    + (centre[2] - eye[2]).powi(2))
                .sqrt();
                if best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((centre, d));
                }
            }
        }
    }
    let Some((target, dist)) = best else {
        game.left = false;
        m::clear_move();
        {
            let mut clear = FARM_CLEAR.lock().unwrap_or_else(|e| e.into_inner());
            *clear += 1;
            if *clear >= 120 {
                *clear = 0;
                if c.has_home {
                    m::set_home_mode(true);
                    m::debug_log(c, "FARM clear -> returning home");
                }
            }
        }
        let mut cd = SELL_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
        if *cd > 0 {
            *cd -= 1;
        } else if c.auto_sell {
            let used = game
                .inventory
                .iter()
                .filter(|s| s.as_ref().is_some_and(|st| st.count > 0))
                .count();
            if used >= 32 {
                game.click_command("sellall");
                *cd = 400;
            }
        }
        return;
    };
    *FARM_CLEAR.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    aim_at(game, target);
    if dist <= 3.0 {
        game.left = true;
        m::note_interaction();
        m::clear_move();
        return;
    }
    game.left = false;
    let dx = target[0] - px;
    let dz = target[2] - pz;
    let h = (dx * dx + dz * dz).sqrt();
    if h < 1.0e-6 {
        m::clear_move();
        return;
    }
    let (nx, nz) = (px + dx / h * 1.5, pz + dz / h * 1.5);
    let below = game.world.block(nx.floor() as i32, by - 1, nz.floor() as i32);
    let facts = game.res.facts().get(below);
    if !facts.full_collision || facts.fluid_level > 0 {
        m::clear_move();
        return;
    }
    let feet = game.world.block(nx.floor() as i32, by, nz.floor() as i32);
    let feet = game.res.facts().get(feet);
    if feet.fluid_level > 0 {
        m::clear_move();
        return;
    }
    let jump = target[1] > py + 0.6 || feet.full_collision;
    m::set_move(1.0, 0.0, jump, false);
}
fn mine_survival(game: &mut crate::game::Game<'_>) {
    let Some(player) = game.player.as_ref() else {
        game.left = false;
        m::clear_move();
        return;
    };
    let (px, py, pz) = (player.position.x, player.position.y, player.position.z);
    let feet = py.floor() as i32;
    let yaw = f64::from(game.yaw).to_radians();
    let (dirx, dirz) = (-yaw.sin(), yaw.cos());
    let tx = (px + dirx * 2.0).floor() as i32;
    let tz = (pz + dirz * 2.0).floor() as i32;

    let foot_state = game.world.block(tx, feet, tz);
    let head_state = game.world.block(tx, feet + 1, tz);
    let foot = game.res.facts().get(foot_state);
    let head = game.res.facts().get(head_state);
    let foot_clear = !foot.full_collision && foot.fluid_level == 0;
    let head_clear = !head.full_collision && head.fluid_level == 0;
    let hazard = foot.fluid_level > 0
        || head.fluid_level > 0
        || foot.name.contains("lava")
        || head.name.contains("lava")
        || foot.name.contains("water")
        || head.name.contains("water");
    if hazard {
        game.left = false;
        m::clear_move();
        let mut cd = HAZARD_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
        if *cd == 0 {
            game.yaw = wrap_yaw(game.yaw + 90.0);
            *cd = 40;
        } else {
            *cd -= 1;
        }
        return;
    } else if let Ok(mut cd) = HAZARD_COOLDOWN.lock() {
        *cd = 0;
    }
    if !foot_clear || !head_clear {
        let target = if !foot_clear {
            [f64::from(tx) + 0.5, f64::from(feet) + 0.5, f64::from(tz) + 0.5]
        } else {
            [f64::from(tx) + 0.5, f64::from(feet) + 1.5, f64::from(tz) + 0.5]
        };
        aim_at(game, target);
        game.left = true;
        m::note_interaction();
        m::clear_move();
        return;
    }
    game.left = false;
    let ground = game.world.block(tx, feet - 1, tz);
    let ground = game.res.facts().get(ground);
    if ground.full_collision && ground.fluid_level == 0 {
        m::set_move(1.0, 0.0, false, false);
    } else {
        m::clear_move();
    }
}

static IDLE_STATE: Mutex<(i32, bool, f64)> = Mutex::new((0, false, 0.0));

fn idle_wander(game: &mut crate::game::Game<'_>) {
    game.left = false;
    let Some(player) = game.player.as_ref() else {
        m::clear_move();
        return;
    };
    let (px, py, pz) = (player.position.x, player.position.y, player.position.z);
    let by = py.floor() as i32;
    let time = game.world.game_time;
    let mut state = IDLE_STATE.lock().unwrap_or_else(|e| e.into_inner());
    if state.0 <= 0 {
        state.1 = !state.1;
        state.0 = if state.1 { 160 + (time % 120) as i32 } else { 900 + (time % 600) as i32 };
        if state.1 {
            state.2 = ((time % 360) as f64).to_radians();
        }
    }
    state.0 -= 1;
    if !state.1 {
        drop(state);
        m::clear_move();
        return;
    }
    let angle = state.2;
    drop(state);
    game.yaw = wrap_yaw(angle.to_degrees() as f32);
    let (dx, dz) = (-angle.sin(), angle.cos());
    let nx = px + dx * 1.5;
    let nz = pz + dz * 1.5;
    let below = game.world.block(nx.floor() as i32, by - 1, nz.floor() as i32);
    let below = game.res.facts().get(below);
    if !below.full_collision || below.fluid_level > 0 {
        m::clear_move();
        return;
    }
    m::set_move(1.0, 0.0, false, false);
}
fn home_tick(game: &mut crate::game::Game<'_>, c: &m::Config) {
    let Some(player) = game.player.as_ref() else {
        m::clear_move();
        return;
    };
    let (px, py, pz) = (player.position.x, player.position.y, player.position.z);
    let (hx, hy, hz) = (c.home[0], c.home[1], c.home[2]);
    let dx = hx - px;
    let dy = hy - py;
    let dz = hz - pz;
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    if dist < 1.5 {
        m::set_home_mode(false);
        if c.auto_farm {
            let now = game.world.game_time as f64 / 20.0;
            m::pause_farm(now, 20.0);
        }
        m::clear_move();
        return;
    }
    aim_at(game, [hx, hy + 1.0, hz]);
    let horizontal = (dx * dx + dz * dz).sqrt();
    if horizontal < 1.0e-6 {
        m::clear_move();
        return;
    }
    let nx = px + dx / horizontal * 1.5;
    let nz = pz + dz / horizontal * 1.5;
    let below = game.world.block(nx.floor() as i32, py.floor() as i32 - 1, nz.floor() as i32);
    let below = game.res.facts().get(below);
    if !below.full_collision || below.fluid_level > 0 {
        m::clear_move();
        return;
    }
    m::set_move(1.0, 0.0, dy > 0.6, false);
}

pub fn record_session(game: &mut crate::game::Game<'_>) {
    if !m::recording() || !m::recording_tick() {
        return;
    }
    let Some(p) = game.native_player() else {
        return;
    };
    let dir = game.native_data_dir(m::ID);
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("argusbot-recording.csv");
    let new = !path.exists();
    let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&path) else {
        return;
    };
    use std::io::Write;
    if new {
        let _ = writeln!(file, "tick,x,y,z,yaw,pitch");
    }
    let _ = writeln!(
        file,
        "{},{:.2},{:.2},{:.2},{:.1},{:.1}",
        game.world.game_time, p.x, p.y, p.z, p.yaw, p.pitch
    );
}
fn warden_tick(game: &mut crate::game::Game<'_>, c: &m::Config) {
    game.left = false;
    m::clear_move();
    let mut teleport = false;
    let mut swing_at = 0;
    let mut attack_target: Option<(usize, [f64; 3], f64)> = None;
    let mut done = false;
    {
        let mut s = WARDEN_STATE.lock().unwrap_or_else(|e| e.into_inner());
        if s.0 == 0 {
            s.1 = m::warden_wait(c.warden_wait_preset);
            s.0 = 1;
            s.2 = 0;
            s.3 = 0;
            s.4 = 0;
            m::debug_log(c, &format!("WARDEN waiting {}t", s.1));
        }
        s.3 += 1;
        match s.0 {
            1 => {
                s.1 -= 1;
                if s.1 <= 0 {
                    s.0 = 2;
                    s.1 = 20;
                    teleport = true;
                }
            }
            2 => {
                s.1 -= 1;
                if s.1 <= 0 {
                    s.0 = 5;
                    let ticks = 30 + (m::rng_next() % 31) as i32;
                    let side = m::rng_next() % 2 == 0;
                    if let Ok(mut a) = WARDEN_ARRIVAL.lock() {
                        *a = (ticks, side);
                    }
                }
            }
            5 => {
                let (left, ticks) = {
                    let mut a = WARDEN_ARRIVAL.lock().unwrap_or_else(|e| e.into_inner());
                    a.0 -= 1;
                    (a.1, a.0)
                };
                if ticks <= 0 {
                    s.0 = 6;
                    s.1 = 20 + (m::rng_next() % 81) as i32;
                } else {
                    m::set_move(0.0, if left { 1.0 } else { -1.0 }, false, false);
                }
            }
            6 => {
                s.1 -= 1;
                if s.1 <= 0 {
                    s.0 = 3;
                    s.4 = 0;
                }
            }
            3 => {
                let eye = game.eye_position().unwrap_or([0.0; 3]);
                let mut best: Option<(usize, [f64; 3], f64)> = None;
                for (index, mob) in game.mobs.iter().enumerate() {
                    if !mob.alive()
                        || !mob.kind.id.ends_with("warden")
                        || mob.health > mob.kind.max_health * 0.5
                    {
                        continue;
                    }
                    let target = [
                        mob.position.x,
                        mob.position.y + f64::from(mob.kind.eye_height),
                        mob.position.z,
                    ];
                    let d = ((target[0] - eye[0]).powi(2)
                        + (target[1] - eye[1]).powi(2)
                        + (target[2] - eye[2]).powi(2))
                    .sqrt();
                    if d <= 3.5 && best.is_none_or(|(_, _, bd)| d < bd) {
                        best = Some((index, target, d));
                    }
                }
                if let Some((index, target, dist)) = best {
                    s.4 = 0;
                    let on_ground = game
                        .player
                        .as_ref()
                        .is_some_and(|p| p.ground.on_ground && !p.sprinting);
                    let stationary = game.player.as_ref().is_some_and(|p| {
                        let mut pos = WARDEN_POS.lock().unwrap_or_else(|e| e.into_inner());
                        let moved = (p.position.x - pos.0).abs() + (p.position.z - pos.1).abs() > 0.002;
                        if moved {
                            pos.2 = 0;
                        } else {
                            pos.2 += 1;
                        }
                        pos.0 = p.position.x;
                        pos.1 = p.position.z;
                        pos.2 >= 25
                    });
                    if on_ground
                        && stationary
                        && dist <= 3.5
                        && s.3 >= s.2
                        && game.hand_strength.scale(0.0, game.main_hand_attack_speed()) >= 0.95
                    {
                        attack_target = Some((index, target, dist));
                        swing_at = s.3 + 38;
                    }
                } else {
                    s.4 += 1;
                    if s.4 >= 60 {
                        s.0 = 4;
                        s.1 = 20 + (m::rng_next() % 41) as i32;
                    }
                }
            }
            4 => {
                s.1 -= 1;
                if s.1 <= 0 {
                    s.0 = 0;
                    teleport = true;
                    done = true;
                }
            }
            _ => {}
        }

    }
    if teleport {
        game.click_command("back");
    }
    if let Some((index, target, _)) = attack_target {
        aim_at(game, target);
        if send_attack(game, index, c) {
            if let Ok(mut s) = WARDEN_STATE.lock() {
                s.2 = swing_at;
            }
            m::note_attack();
            m::note_interaction();
            m::debug_log(c, &format!("WARDEN swing index={index}"));
        }
    }
    if done {
        m::set_started(false);
        m::set_task("idle");
        m::debug_log(c, "WARDEN done");
    }
}
```

## mixins/argusbot/remote_attack.rs

```rust
// This module lives inside Horizon's game::remote, so it can use the private authoritative attack
// path. It seeds the tick's crosshair result (which remote_start_attack reads) with the bot's target
// and sends Serverbound::Attack.
pub(crate) fn attack_seeded(
    game: &mut crate::game::Game<'_>,
    index: usize,
    distance: f64,
    point: [f64; 3],
) -> bool {
    game.tick_mob = Some(Some((index, distance, point)));
    game.clicks.miss_time = 0;
    let sent = game.remote_start_attack();
    game.tick_mob = None;
    sent
}

/// Starts item use through Horizon's authoritative remote path (main, then off hand).
pub(crate) fn use_remote(game: &mut crate::game::Game<'_>) {
    game.remote_use();
}

/// Releases the active remote use (sends Serverbound action 6).
pub(crate) fn release_remote_use(game: &mut crate::game::Game<'_>) {
    game.release_remote_use();
}
/// Starts a use for the off hand only: sends UseItem(Off) and sets the active use slot to the
/// off-hand, so `used_hand` and the first-person renderer animate the off hand.
pub(crate) fn use_off_hand(game: &mut crate::game::Game<'_>) {
    if game.offhand.is_none() {
        return;
    }
    game.use_delay = 4;
    let sequence = game.next_sequence();
    game.send(horizon_protocol::packets::play::Serverbound::UseItem(
        horizon_protocol::packets::play::UseItem {
            hand: 1,
            sequence,
            yaw: game.yaw,
            pitch: game.pitch,
        },
    ));
    game.with_hand(horizon_client::first_person::Hand::Off, |g| {
        g.start_using_item();
    });
}
```

## mixins/argusbot/movement.rs

```rust
// Applies ArgusBot's movement intent while it is running; otherwise vanilla input is untouched.
fn argusbot_movement(
    game: &crate::game::Game<'_>,
    forward: &mut f32,
    strafe: &mut f32,
    jump: &mut bool,
    sneak: &mut bool,
) {
    use crate::game::kit_argusbot as m;
    if !game.native_on(m::ID) || !m::started() {
        return;
    }
    let mi = m::move_intent();
    *forward = mi.forward;
    *strafe = mi.strafe;
    *jump = mi.jump;
    *sneak = mi.sneak;
    m::note_movement(mi.forward.abs() > 0.01 || mi.strafe.abs() > 0.01 || mi.jump);
}
```

## mixins/argusbot/tick.rs

```rust
// Per-tick: load settings, track hunger, and run AutoEat while the bot is started.
fn argusbot_tick(game: &mut crate::game::Game<'_>) {
    use crate::game::kit_argusbot as m;
    if !game.native_window() {
        return;
    }
    let c = m::ensure_config(|k| game.native_setting(m::ID, k));
    if game.native_player().is_none() {
        if m::started() {
            m::on_join();
        }
        return;
    }
    if m::menu_dirty() {
        let c = m::current();
        m::store_settings(&c, |k, v| game.native_set_setting(m::ID, k, v));
        m::clear_menu_dirty();
    }
    crate::game::kit_argusbot_game::auto_eat_tick(game, &c);
    crate::game::kit_argusbot_game::bot_tick(game, &c);
    crate::game::kit_argusbot_game::record_session(game);
}
```

## mixins/argusbot/key.rs

```rust
// Keys: U shows/hides the HUD, B starts or stops the bot.
fn argusbot_key(game: &mut crate::game::Game<'_>, key: &str, pressed: bool) {
    use crate::game::kit_argusbot as m;
    if !game.native_on(m::ID) {
        return;
    }
    for [name, _, default] in m::KEYS {
        if key != game.native_mod_key(m::ID, name, default) {
            continue;
        }
        if !pressed || !game.native_playing() {
            continue;
        }
        match *name {
            "hud" => {
                let c = m::update_config(|c| c.hud = !c.hud);
                game.native_set_setting(m::ID, "hud", if c.hud { "1" } else { "0" });
                game.native_chat(if c.hud { "ArgusBot HUD shown" } else { "ArgusBot HUD hidden" });
            }
            "menu" => {
                if game.native_mod_screen() == Some(m::ID) {
                    game.native_mod_screen_close(m::ID);
                } else {
                    game.native_mod_screen_open(m::ID);
                }
            }
            "start" => {
                let c = m::ensure_config(|k| game.native_setting(m::ID, k));
                if !c.enabled {
                    game.native_chat("ArgusBot is disabled in Options > Mods.");
                    continue;
                }
                let on = !m::started();
                if on {
                    m::set_home_mode(false);
                    m::reset_stats();
                }
                m::set_started(on);
                m::set_task("idle");
                game.native_chat(if on {
                    "ArgusBot started"
                } else {
                    "ArgusBot stopped"
                });
            }
            _ => {}
        }
    }
}
```

## mixins/argusbot/command.rs

```rust
// /ab: status, start/stop, feature toggles and the auto-eat threshold.
fn argusbot_command(game: &mut crate::game::Game<'_>, command: &str, ran: &mut bool) {
    use crate::game::kit_argusbot as m;
    if !game.native_on(m::ID) {
        return;
    }
    let mut parts = command.split_whitespace();
    let Some(root) = parts.next() else {
        return;
    };
    if root != "ab" {
        return;
    }
    *ran = true;
    let args: Vec<&str> = parts.collect();
    let mut c = m::ensure_config(|k| game.native_setting(m::ID, k));
    if args.as_slice() == ["sethome"] {
        if let Some(p) = game.native_player() {
            c.has_home = true;
            c.home = [p.x, p.y, p.z];
            m::store_settings(&c, |k, v| game.native_set_setting(m::ID, k, v));
            game.native_chat(&format!("Home set to {:.1} {:.1} {:.1}", p.x, p.y, p.z));
        }
        return;
    }
    if args.as_slice() == ["sell"] {
        game.click_command("sellall");
        game.native_chat("ArgusBot: /sellall sent");
        return;
    }
    let result = m::apply_command(&mut c, &args);
    m::store_settings(&c, |k, v| game.native_set_setting(m::ID, k, v));
    match result {
        Ok(line) => game.native_chat(&line),
        Err(line) => game.native_chat(&line),
    }
}
```

## mixins/argusbot/settings.rs

```rust
// The settings page: every feature toggle and the eat threshold.
fn argusbot_settings(
    game: &mut crate::game::Game<'_>,
    mod_id: &str,
    buttons: &mut Vec<String>,
) {
    use crate::game::kit_argusbot as m;
    if mod_id != m::ID {
        return;
    }
    let c = m::ensure_config(|k| game.native_setting(m::ID, k));
    buttons.extend(m::setting_rows(&c));
}
```

## mixins/argusbot/click.rs

```rust
// A settings-row click cycles that option and keeps it.
fn argusbot_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    use crate::game::kit_argusbot as m;
    if mod_id != m::ID || !game.native_on(m::ID) {
        return;
    }
    m::ensure_config(|k| game.native_setting(m::ID, k));
    let c = m::update_config(|c| m::cycle_setting(c, button));
    m::store_settings(&c, |k, v| game.native_set_setting(m::ID, k, v));
}
```

## mixins/argusbot/hud.rs

```rust
// The HUD status box: version, running state, task, hunger and position.
fn argusbot_hud(
    game: &mut crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    corners: &mut horizon_client::extras_hud::Corners,
) {
    use crate::game::kit_argusbot as m;
    if !game.native_on(m::ID) {
        return;
    }
    let c = m::ensure_config(|k| game.native_setting(m::ID, k));
    if !c.hud {
        return;
    }
    use horizon_client::extras::Corner;
    let corner = [Corner::TopLeft, Corner::TopRight, Corner::BottomLeft, Corner::BottomRight][m::HUD_CORNER];
    if !game.native_corner_shown(corner) {
        return;
    }
    let pos = game.native_player().map(|p| (p.x, p.y, p.z));
    let env = crate::game::kit_argusbot_game::environment(); let lines = m::hud_lines(&c, pos, env);
    let w = lines.iter().map(|l| game.native_text_width(l)).fold(0.0, f32::max) + 4.0;
    let h = 10.0 * lines.len() as f32 + 2.0;
    let (x, y) = corners.place(corner, w, h);
    if m::HUD_BACKGROUND != 0 {
        game.native_fill(batch, [x, y, w, h], m::HUD_BACKGROUND);
    }
    for (i, line) in lines.iter().enumerate() {
        game.native_text(batch, line, [x + 2.0, y + 2.0 + 10.0 * i as f32], m::HUD_INK, true);
    }
}
```

## mixins/argusbot/menu_render.rs

```rust
// Draws the ArgusBot menu over its own mod screen.
fn argusbot_menu_render(
    game: &crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    screen: &NativeScreenView<'_>,
) {
    use crate::game::kit_argusbot as m;
    if !game.native_on(m::ID) || game.native_mod_screen() != Some(m::ID) {
        return;
    }
    let c = m::current();
    let (ox, oy) = m::menu_origin(screen.rect);
    let (w, h) = (m::MENU_W, m::MENU_H);
    game.native_fill(batch, [ox, oy, w, h], 0xE010_1010);
    game.native_fill(batch, [ox, oy, w, 1.0], 0xFF40_4040);
    game.native_fill(batch, [ox, oy + h - 1.0, w, 1.0], 0xFF40_4040);
    game.native_fill(batch, [ox, oy, 1.0, h], 0xFF40_4040);
    game.native_fill(batch, [ox + w - 1.0, oy, 1.0, h], 0xFF40_4040);
    game.native_fill(batch, [ox, oy, w, 22.0], 0xE024_2424);
    game.native_text(
        batch,
        &format!("ArgusBot {}", m::VERSION),
        [ox + 8.0, oy + 7.0],
        0xFFFF_D700,
        true,
    );
    game.native_fill(
        batch,
        [ox + m::MENU_PAD + m::MENU_COL_W - 4.0, oy + m::MENU_TOP, 1.0, 8.0 * m::MENU_ROW],
        0xFF38_3838,
    );
    let labels = m::menu_labels(&c);
    let hover = m::menu_hit(screen.rect, screen.mouse);
    for (i, label) in labels.iter().enumerate() {
        let col = i / 8;
        let row = i % 8;
        let x = ox + m::MENU_PAD + col as f32 * m::MENU_COL_W;
        let y = oy + m::MENU_TOP + row as f32 * m::MENU_ROW;
        if hover == Some(i) {
            game.native_fill(batch, [x - 2.0, y - 2.0, m::MENU_COL_W - 6.0, m::MENU_ROW], 0x50_FFFFFF);
        }
        let color = if i == 0 {
            if m::started() { 0xFFFF_7070 } else { 0xFF70FF_70 }
        } else if label.ends_with("ON") {
            0xFF70_FF70
        } else if label.ends_with("OFF") {
            0xFFFF_7070
        } else {
            0xFFE0_E0E0
        };
        game.native_text(batch, label, [x, y], color, true);
    }
    game.native_fill(batch, [ox + 8.0, oy + h - 22.0, w - 16.0, 1.0], 0xFF38_3838);
    game.native_text(
        batch,
        "M or Esc closes  -  click a row to change it",
        [ox + 8.0, oy + h - 16.0],
        0xFFA0_A0A0,
        true,
    );
}
```

## mixins/argusbot/menu_click.rs

```rust
// Click handling for the ArgusBot menu: a left click on a row activates it.
fn argusbot_menu_click(
    game: &crate::game::Game<'_>,
    screen: &NativeScreenView<'_>,
    button: i32,
    modifiers: u32,
    canceled: &mut bool,
) {
    use crate::game::kit_argusbot as m;
    if !game.native_on(m::ID) || game.native_mod_screen() != Some(m::ID) {
        return;
    }
    let _ = modifiers;
    *canceled = true;
    if button != 0 {
        return;
    }
    if let Some(index) = m::menu_hit(screen.rect, screen.mouse) {
        let mut c = m::current();
        m::menu_activate(&mut c, index);
        m::set_config(c);
    }
}
```

## mixins/argusbot/list.rs

```rust
// The mod's row in Options > Mods, and its keys (name, label, default key).
fn argusbot_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::kit_argusbot as m;
    mods.push(crate::game::native_hooks::NativeMod {
        id: m::ID.into(),
        title: format!("{} {}", m::NAME, m::VERSION),
        description: m::DESCRIPTION.into(),
        keys: m::KEYS.iter().map(|[n, l, d]| [n.to_string(), l.to_string(), d.to_string()]).collect(),
    });
}
```

## mixins/argusbot/horizon-mixin.toml

```toml
[mod]
id = "argusbot"
version = "0.4.0"
priority = 100

# Made with Horizon Translator's mod kit. It hooks only Horizon's native hook points (hooks API 1 in
# compatibility.json), so the launcher builds it on any Horizon that has them. The .hnmod names the commit it was
# made on.

[[module]]
id = "runtime"
file = "crates/horizon-client/src/game.rs"
name = "kit_argusbot"
source = "runtime.rs"

[[module]]
id = "game_side"
file = "crates/horizon-client/src/game.rs"
name = "kit_argusbot_game"
source = "game_side.rs"

[[injection]]
id = "tick"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_tick"
helper = "tick.rs"
bindings = [
  { name = "game", ty = "&mut crate::game::Game<'_>", value = "&mut *self" },
]

[[injection]]
id = "list"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_mods"
helper = "list.rs"
bindings = [
  { name = "mods", ty = "&mut Vec<crate::game::native_hooks::NativeMod>", value = "&mut *mods" },
]

[[injection]]
id = "hud"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_hud"
helper = "hud.rs"
bindings = [
  { name = "game", ty = "&mut crate::game::Game<'_>", value = "&mut *self" },
  { name = "batch", ty = "&mut horizon_client::hud::HudBatch", value = "&mut *batch" },
  { name = "corners", ty = "&mut horizon_client::extras_hud::Corners", value = "&mut *corners" },
]

[[injection]]
id = "key"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_key"
helper = "key.rs"
bindings = [
  { name = "game", ty = "&mut crate::game::Game<'_>", value = "&mut *self" },
  { name = "key", ty = "&str", value = "key" },
  { name = "pressed", ty = "bool", value = "pressed" },
]

[[injection]]
id = "command"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_command"
helper = "command.rs"
bindings = [
  { name = "game", ty = "&mut crate::game::Game<'_>", value = "&mut *self" },
  { name = "command", ty = "&str", value = "command" },
  { name = "ran", ty = "&mut bool", value = "&mut *ran" },
]

[[injection]]
id = "settings"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_settings"
helper = "settings.rs"
bindings = [
  { name = "game", ty = "&mut crate::game::Game<'_>", value = "&mut *self" },
  { name = "mod_id", ty = "&str", value = "mod_id" },
  { name = "buttons", ty = "&mut Vec<String>", value = "&mut *buttons" },
]

[[injection]]
id = "click"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_settings_click"
helper = "click.rs"
bindings = [
  { name = "game", ty = "&mut crate::game::Game<'_>", value = "&mut *self" },
  { name = "mod_id", ty = "&str", value = "mod_id" },
  { name = "button", ty = "usize", value = "button" },
]

[[injection]]
id = "movement"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_movement_input"
helper = "movement.rs"
bindings = [
  { name = "game", ty = "&crate::game::Game<'_>", value = "&*self" },
  { name = "forward", ty = "&mut f32", value = "&mut *forward" },
  { name = "strafe", ty = "&mut f32", value = "&mut *strafe" },
  { name = "jump", ty = "&mut bool", value = "&mut *jump" },
  { name = "sneak", ty = "&mut bool", value = "&mut *sneak" },
]
[[injection]]
id = "menu-render"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_screen_render_post"
helper = "menu_render.rs"
bindings = [
  { name = "game", ty = "&crate::game::Game<'_>", value = "&*self" },
  { name = "batch", ty = "&mut horizon_client::hud::HudBatch", value = "&mut *batch" },
  { name = "screen", ty = "&NativeScreenView<'_>", value = "screen" },
]

[[injection]]
id = "menu-click"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_screen_mouse_button_pressed_pre"
helper = "menu_click.rs"
bindings = [
  { name = "game", ty = "&crate::game::Game<'_>", value = "&*self" },
  { name = "screen", ty = "&NativeScreenView<'_>", value = "screen" },
  { name = "button", ty = "i32", value = "button" },
  { name = "modifiers", ty = "u32", value = "modifiers" },
  { name = "canceled", ty = "&mut bool", value = "&mut *canceled" },
]
[[module]]
id = "remote_attack"
file = "crates/horizon-client/src/game/remote.rs"
name = "kit_argusbot_remote"
source = "remote_attack.rs"
```

## Cargo.toml

```toml
[package]
name = "horizon-mod-argusbot"
version = "0.4.0"
edition = "2024"
publish = false
description = "ArgusBot: Client-side farming bot for Horizon. No licensing, no Discord."

# The mod's logic and its tests (`cargo test`): the same file the bundle adds to the game.
[lib]
path = "mixins/argusbot/runtime.rs"

# Not part of any other workspace.
[workspace]
```

## compatibility.json

```json
{
  "game": "26.3",
  "hooks": 1,
  "horizon_repository": "https://github.com/horizon-rust/horizon",
  "horizon_revision": "a46ce6898bd72016e061aaec1afc1375b384deac",
  "horizon_mixins_repository": "https://github.com/horizon-rust/horizon-mixins",
  "horizon_mixins_revision": "3f99a5c60dfa311cc365524c44ae2fd799bfa1de"
}
```


// ArgusBot: client-side bot core for Horizon. No licensing, no Discord.
// Settings and state live here; the hook files apply them to the game.

pub const ID: &str = "argusbot";
pub const NAME: &str = "ArgusBot";
pub const VERSION: &str = "0.4.44";
pub const DESCRIPTION: &str = "Client-side farming bot for Horizon. No licensing, no Discord.";
pub const AUTHOR: &str = "Angkool-Dev";

pub const KEYS: &[[&str; 3]] = &[
    ["hud", "Show or hide the HUD", "key.keyboard.u"],
    ["menu", "Show status and commands", "key.keyboard.m"],
    ["start", "Start or stop ArgusBot", "key.keyboard.b"],
];

pub const HUD_CORNER: usize = 0;
// ARGB: the hooks' text drawing skips a fully transparent colour, so white is opaque.
pub const HUD_INK: u32 = 0xFFFF_FFFF;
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
    pub smart_weapon: bool,
    pub warden_task: bool,
    pub warden_wait_preset: i32,
    pub aim_assist: bool,
    pub auto_eat: bool,
    pub auto_sell: bool,
    pub eat_below: i32,
    pub notify: bool,
    pub debug: bool,
    pub spruce_farm: bool,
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
            smart_weapon: true,
            warden_task: false,
            warden_wait_preset: 1,
            aim_assist: false,
            auto_eat: true,
            auto_sell: true,
            eat_below: 14,
            notify: true,
            debug: false,
            spruce_farm: false,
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
        smart_weapon: read_bool(&read, "smart_weapon", d.smart_weapon),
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
        spruce_farm: read_bool(&read, "spruce_farm", d.spruce_farm),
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

static WAS_PLAYING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Drops the cached config when the window comes back to the world, so edits made on the
/// game's own settings page (Options > Mods) are read again. The bot's menu edits are kept:
/// they are stored first, on the tick that sees them.
pub fn refresh_after_screen(game: &crate::game::Game<'_>) {
    use std::sync::atomic::Ordering;
    let playing = game.playing();
    if WAS_PLAYING.swap(playing, Ordering::Relaxed) || !playing || menu_dirty() {
        return;
    }
    *CONFIG.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

pub fn update_config(f: impl FnOnce(&mut Config)) -> Config {
    let mut guard = CONFIG.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = guard.clone().unwrap_or_default();
    f(&mut c);
    *guard = Some(c.clone());
    c
}

pub fn store_settings(c: &Config, mut set: impl FnMut(&str, &str)) {
    // The game's settings read a toggle as "true"/"false" (`SettingSpec::read`).
    let b = |v: bool| if v { "true" } else { "false" };
    set("enabled", b(c.enabled));
    set("hud", b(c.hud));
    set("auto_farm", b(c.auto_farm));
    set("idle_mode", b(c.idle_mode));
    set("mine_skyblock", b(c.mine_skyblock));
    set("mine_survival", b(c.mine_survival));
    set("fight_mobs", b(c.fight_mobs));
    set("smart_weapon", b(c.smart_weapon));
    set("warden_task", b(c.warden_task));
    set("warden_wait_preset", &c.warden_wait_preset.to_string());
    set("aim_assist", b(c.aim_assist));
    set("auto_eat", b(c.auto_eat));
    set("auto_sell", b(c.auto_sell));
    set("eat_below", &c.eat_below.to_string());
    set("notify", b(c.notify));
    set("debug", b(c.debug));
    set("spruce_farm", b(c.spruce_farm));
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

static LAST_START_KEY: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(i64::MIN);

pub fn start_key_ready(now: i64) -> bool {
    use std::sync::atomic::Ordering;
    let last = LAST_START_KEY.load(Ordering::Relaxed);
    if last != i64::MIN && now >= last && now - last < 5 {
        return false;
    }
    LAST_START_KEY.store(now, Ordering::Relaxed);
    true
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

static CLIENT_ATTACK_TARGET: std::sync::Mutex<Option<u32>> = std::sync::Mutex::new(None);

pub fn reset_client_attack() {
    *CLIENT_ATTACK_TARGET
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = None;
}

pub fn note_client_attack(target: u32, _player: bool) {
    *CLIENT_ATTACK_TARGET
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = Some(target);
}

pub fn take_client_attack() -> Option<u32> {
    CLIENT_ATTACK_TARGET
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
}

pub struct CreeperPlan {
    pub forward: f32,
    pub strike: bool,
}

pub fn creeper_plan(
    dist: f64,
    on_ground: bool,
    sprinting: bool,
    cooldown: i32,
    charge: f32,
    using: bool,
) -> CreeperPlan {
    if dist < 2.4 {
        CreeperPlan {
            forward: -1.0,
            strike: false,
        }
    } else if dist > 2.9 {
        CreeperPlan {
            forward: if using { 0.0 } else { 1.0 },
            strike: false,
        }
    } else {
        CreeperPlan {
            forward: 0.0,
            strike: on_ground && !sprinting && cooldown == 0 && charge >= 0.98 && !using,
        }
    }
}

pub fn is_golden_apple(id: &str) -> bool {
    matches!(
        id,
        "minecraft:golden_apple" | "minecraft:enchanted_golden_apple"
    )
}

pub fn on_join() {
    reset_stats();
    set_started(false);
    set_task("idle");
    set_eat_state(0, false, 0, false);
    LAST_START_KEY.store(i64::MIN, std::sync::atomic::Ordering::Relaxed);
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
        format!("Spruce farm: {}  [>]", on(c.spruce_farm)),
        format!("Auto sell: {}  [>]", on(c.auto_sell)),
        format!("Warden wait: run {}  [>]", c.warden_wait_preset + 1),
        format!("Smart weapon: {}  [>]", on(c.smart_weapon)),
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
        13 => c.spruce_farm = !c.spruce_farm,
        14 => c.auto_sell = !c.auto_sell,
        15 => c.warden_wait_preset = (c.warden_wait_preset + 1) % 4,
        16 => c.smart_weapon = !c.smart_weapon,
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
        "{} {} - {}; task {}; hunger {}; eat<= {}, farm {}, idle {}, sky {}, survival {}, fight {}, weapon {}, warden {}, aim {}, spruce {}",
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
        c.smart_weapon,
        c.warden_task,
        c.aim_assist,
        c.spruce_farm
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
            if !started() {
                return Err("Start the bot first (/ab start).".into());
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
                "spruce" => c.spruce_farm = !c.spruce_farm,
                "weapon" => c.smart_weapon = !c.smart_weapon,
                _ => return Err(format!("Unknown toggle '{what}'. Try /ab help.")),
            }
            Ok(format!("{} {}", what, if before == *c { "unchanged" } else { "toggled" }))
        }
        _ => Err(usage().into()),
    }
}

pub fn usage() -> &'static str {
    "/ab status | start | stop | home | sethome | sell | stats | record | warden <0..3> | toggle <farm|idle|skyblock|survival|fight|warden|aim|eat|notify|sell|debug|spruce|weapon> | eat <0..20>"
}


pub const MAX_REACH: f64 = 3.0;

pub fn screen_allows_bot(game: &crate::game::Game<'_>) -> bool {
    game.screen == crate::game::Screen::Playing
        || (game.screen == crate::game::Screen::Mod && game.mod_screen() == Some(ID))
}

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

pub fn note_attack() {
    ATTACKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

pub fn note_rotation(yaw: f32, pitch: f32) {
    let mut guard = LAST_YAW.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((ly, lp)) = *guard {
        let dy = ((yaw - ly + 540.0).rem_euclid(360.0) - 180.0).abs();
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

pub fn clear_farm_wait() {
    *FARM_WAIT_UNTIL.lock().unwrap_or_else(|e| e.into_inner()) = None;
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

pub static SPRUCE_PAD: std::sync::Mutex<Option<[[i32; 2]; 4]>> = std::sync::Mutex::new(None);
pub static SPRUCE_SLOT: std::sync::Mutex<i32> = std::sync::Mutex::new(0);
pub static SPRUCE_COOLDOWN: std::sync::Mutex<i32> = std::sync::Mutex::new(0);
pub static SPRUCE_GROUND_Y: std::sync::Mutex<i32> = std::sync::Mutex::new(0);
pub static SPRUCE_WAIT_TICKS: std::sync::Mutex<i32> = std::sync::Mutex::new(0);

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
    } else if c.spruce_farm {
        "spruce"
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
pub const MENU_H: f32 = 224.0;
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
        format!("Spruce farm: {}", on(c.spruce_farm)),
        format!("Warden wait: run {}", c.warden_wait_preset + 1),
        format!("Smart weapon: {}", on(c.smart_weapon)),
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
    if !(0.0..9.0).contains(&row) {
        return None;
    }
    let col = if x < MENU_PAD + MENU_COL_W { 0 } else if x < MENU_PAD + MENU_COL_W * 2.0 { 1 } else { return None };
    let index = col * 9 + row as usize;
    (index < 18).then_some(index)
}

static CLOSE_MENU: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn request_menu_close() {
    CLOSE_MENU.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn take_menu_close() -> bool {
    CLOSE_MENU.swap(false, std::sync::atomic::Ordering::Relaxed)
}

pub fn menu_activate(c: &mut Config, index: usize) {
    if index == 0 {
        if !c.enabled {
            return;
        }
        let on = !started();
        set_home_mode(false);
        if on {
            reset_stats();
        }
        set_started(on);
        request_menu_close();
        set_task("idle");
        return;
    }
    let settings_index = match index {
        1 => 0,
        2 => 1,
        3 => 2,
        4 => 3,
        5 => 4,
        6 => 14,
        7 => 12,
        8 => 5,
        9 => 6,
        10 => 7,
        11 => 8,
        12 => 9,
        13 => 10,
        14 => 11,
        15 => 13,
        16 => 15,
        17 => 16,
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
        assert!(c.smart_weapon);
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

    #[test]
    fn client_attack_confirmation_is_one_shot() {
        reset_client_attack();
        assert_eq!(take_client_attack(), None);
        note_client_attack(42, false);
        assert_eq!(take_client_attack(), Some(42));
        assert_eq!(take_client_attack(), None);
    }

    #[test]
    fn creeper_plan_keeps_distance_and_ground_only_strike() {
        let retreat = creeper_plan(2.0, true, false, 0, 1.0, false);
        assert_eq!((retreat.forward, retreat.strike), (-1.0, false));
        let stop = creeper_plan(2.6, true, false, 0, 1.0, false);
        assert_eq!((stop.forward, stop.strike), (0.0, true));
        let air = creeper_plan(2.6, false, false, 0, 1.0, false);
        assert_eq!((air.forward, air.strike), (0.0, false));
        let approach = creeper_plan(3.0, true, false, 0, 1.0, false);
        assert_eq!((approach.forward, approach.strike), (1.0, false));
        let using = creeper_plan(3.0, true, false, 0, 1.0, true);
        assert_eq!((using.forward, using.strike), (0.0, false));
    }

    #[test]
    fn start_key_debounce_handles_world_time_reset() {
        assert!(start_key_ready(1000));
        assert!(!start_key_ready(1001));
        assert!(!start_key_ready(1004));
        assert!(start_key_ready(1005));
        assert!(start_key_ready(50));
        assert!(!start_key_ready(54));
        assert!(start_key_ready(55));
    }
    #[test]
    fn start_key_debounce_handles_zero_tick() {
        on_join();
        assert!(start_key_ready(0));
        assert!(!start_key_ready(1));
        assert!(start_key_ready(6));
    }
    #[test]
    fn golden_apple_ids_match() {
        assert!(is_golden_apple("minecraft:golden_apple"));
        assert!(is_golden_apple("minecraft:enchanted_golden_apple"));
        assert!(!is_golden_apple("minecraft:apple"));
        assert!(!is_golden_apple("minecraft:bread"));
    }
}

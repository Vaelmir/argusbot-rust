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

fn restore_eat_slot(game: &mut crate::game::Game<'_>, off_hand: bool) {
    if off_hand {
        *EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = None;
        return;
    }
    if let Some((previous, chosen)) = EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()).take() {
        if game.selected == chosen {
            game.selected = previous;
            crate::game::remote::kit_argusbot_remote::sync_carried(game);
        }
    }
}

fn stop_eating(game: &mut crate::game::Game<'_>, off_hand: bool) {
    if game.remote.is_some() {
        crate::game::remote::kit_argusbot_remote::release_remote_use(game);
        game.using = None;
    } else {
        let stack = if off_hand {
            game.offhand.clone()
        } else {
            game.held().cloned()
        };
        if let Some(stack) = stack {
            game.stop_using_item(&stack);
        }
    }
    restore_eat_slot(game, off_hand);
}

fn food_pair(
    game: &crate::game::Game<'_>,
    stack: &horizon_client::items::ItemStack,
) -> Option<(i32, f32)> {
    game.res
        .items()
        .get(&stack.item)
        .and_then(|i| i.food)
        .map(|(n, s)| (n as i32, s))
}

fn food_value(game: &crate::game::Game<'_>, stack: &horizon_client::items::ItemStack) -> Option<i32> {
    food_pair(game, stack).map(|(n, _)| n)
}

fn eat_reason() -> &'static str {
    match *EAT_REASON.lock().unwrap_or_else(|e| e.into_inner()) {
        1 => "hunger",
        2 => "low_sat",
        3 => "low_hp",
        _ => "none",
    }
}


pub fn auto_eat_tick(game: &mut crate::game::Game<'_>, c: &m::Config) {
    use horizon_client::first_person::Hand;
    let (food, saturation, hp) = match game.player.as_ref() {
        Some(p) => (
            p.health.food.food,
            p.health.food.saturation,
            p.health.health(),
        ),
        None => return,
    };
    m::set_hunger(food);
    let (cooldown, eating, ticks, off_hand) = m::eat_state();
    if eating {
        if c.debug {
            m::debug_log(
                c,
                &format!(
                    "EAT tick using={:?} right={} ticks={} food={} sat={:.2} hp={:.1} reason={} off={}",
                    game.using.map(|(_, t)| t),
                    game.right,
                    ticks,
                    food,
                    saturation,
                    hp,
                    eat_reason(),
                    game.offhand.as_ref().map_or(0, |s| s.count)
                ),
            );
        }
        if game.screen != crate::game::Screen::Playing {
            if c.debug {
                m::debug_log(c, &format!("EAT exit: screen food={food} sat={saturation:.2} hp={hp:.1} reason={}", eat_reason()));
            }
            game.right = false;
            stop_eating(game, off_hand);
            m::set_eat_state(0, false, 0, false);
            return;
        }
        game.right = true;
        if game.using.is_none() {
            if c.debug {
                m::debug_log(c, &format!("EAT exit: using_none ticks={ticks} food={food} sat={saturation:.2} hp={hp:.1} reason={}", eat_reason()));
            }
            game.right = false;
            restore_eat_slot(game, off_hand);
            m::set_eat_state(0, false, 0, false);
            return;
        }
        let next = ticks + 1;
        let use_ticks = game.using.map(|(_, t)| t as i32).unwrap_or(0);
        let finished = next > 6 && use_ticks + 2 < next;
        if next >= 50 || finished {
            if c.debug {
                m::debug_log(
                    c,
                    &format!("EAT exit: done next={next} use={use_ticks} food={food} sat={saturation:.2} hp={hp:.1} reason={}", eat_reason()),
                );
            }
            game.right = false;
            stop_eating(game, off_hand);
            let golden = *EAT_GOLDEN.lock().unwrap_or_else(|e| e.into_inner());
            if golden {
                *GOLDEN_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) =
                    if food <= 6 || hp <= 8.0 { 0 } else { 80 };
                *EAT_GOLDEN.lock().unwrap_or_else(|e| e.into_inner()) = false;
            }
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
        if !mob.alive() || mob.kind.category != "monster" || neutral(&mob.kind.id) {
            return false;
        }
        let dx = mob.position.x - eye[0];
        let dy = mob.position.y + 1.0 - eye[1];
        let dz = mob.position.z - eye[2];
        dx * dx + dy * dy + dz * dz <= 25.0
    });
    if near_hostile && !(hp <= 8.0 || food <= 6) {
        return;
    }
    if cooldown > 0 {
        m::set_eat_state(cooldown - 1, false, 0, false);
        return;
    }
    let mut golden_cd = GOLDEN_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
    if *golden_cd > 0 {
        *golden_cd -= 1;
    }
    let golden_ready = *golden_cd == 0 || food <= 6 || hp <= 8.0;
    drop(golden_cd);

    let missing = (20 - food).max(1);
    let mut hotbar_food: Option<(usize, i32, f32)> = None;
    let mut hotbar_score = f64::INFINITY;
    for slot in 0..9 {
        let Some(stack) = game.inventory.get(slot).and_then(|s| s.as_ref()) else {
            continue;
        };
        if harmful(&stack.item) || m::is_golden_apple(&stack.item) {
            continue;
        }
        if let Some((n, sat)) = food_pair(game, stack) {
            let waste = if n >= missing {
                (n - missing) as f64
            } else {
                1000.0 + (missing - n) as f64
            };
            let score = waste - f64::from(sat) * 0.01;
            if score < hotbar_score {
                hotbar_score = score;
                hotbar_food = Some((slot, n, sat));
            }
        }
    }
    let has_hotbar_food = hotbar_food.is_some();
    let offhand_golden = game
        .offhand
        .as_ref()
        .is_some_and(|s| m::is_golden_apple(&s.item));
    let selected_golden = game.held().is_some_and(|s| m::is_golden_apple(&s.item));
    let golden_stop = food >= 20 && saturation >= 15.5;
    let golden_start = (food <= c.eat_below || saturation <= 6.0 || hp <= 14.0) && !golden_stop;
    let prefer_hotbar = hp >= 16.0 && food <= c.eat_below && has_hotbar_food;
    let offhand_ok = hp < 16.0 || saturation <= 6.0 || !has_hotbar_food || food > c.eat_below;
    let reason: u8 = if food <= c.eat_below {
        1
    } else if saturation <= 6.0 {
        2
    } else {
        3
    };
    if golden_start && golden_ready && !prefer_hotbar {
        if offhand_golden && offhand_ok && game.remote.is_some() {
            crate::game::remote::kit_argusbot_remote::use_off_hand(game);
            if game.using.is_some() {
                let eaten = game
                    .offhand
                    .as_ref()
                    .map(|s| s.item.to_string())
                    .unwrap_or_default();
                game.right = true;
                *EAT_GOLDEN.lock().unwrap_or_else(|e| e.into_inner()) = true;
                *EAT_REASON.lock().unwrap_or_else(|e| e.into_inner()) = reason;
                m::set_eat_state(0, true, 0, true);
                if c.debug {
                    m::debug_log(
                        c,
                        &format!(
                            "EAT start offhand={eaten} food={food} sat={saturation:.2} hp={hp:.1} reason={}",
                            eat_reason()
                        ),
                    );
                }
                if c.debug || c.notify {
                    game.native_chat(&format!("AutoEat offhand: {eaten}"));
                }
                return;
            }
        }
        if selected_golden {
            if let Some(hand) = start_eating(game) {
                let off = hand == Hand::Off;
                if off {
                    *EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = None;
                } else {
                    *EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()) =
                        Some((game.selected, game.selected));
                }
                game.right = true;
                *EAT_GOLDEN.lock().unwrap_or_else(|e| e.into_inner()) = true;
                *EAT_REASON.lock().unwrap_or_else(|e| e.into_inner()) = reason;
                m::set_eat_state(0, true, 0, off);
                let eaten = game
                    .held()
                    .map(|s| s.item.to_string())
                    .unwrap_or_default();
                if c.debug {
                    m::debug_log(
                        c,
                        &format!(
                            "EAT start main={eaten} food={food} sat={saturation:.2} hp={hp:.1} reason={}",
                            eat_reason()
                        ),
                    );
                }
                if c.debug || c.notify {
                    game.native_chat(&format!("AutoEat: {eaten}"));
                }
            }
            return;
        }
    }
    if food >= 20 || food > c.eat_below {
        return;
    }
    let offhand_food = game.offhand.as_ref().and_then(|s| {
        (!harmful(&s.item) && !m::is_golden_apple(&s.item))
            .then(|| food_value(game, s))
            .flatten()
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
            *EAT_GOLDEN.lock().unwrap_or_else(|e| e.into_inner()) = false;
            *EAT_REASON.lock().unwrap_or_else(|e| e.into_inner()) = 1;
            m::set_eat_state(0, true, 0, true);
            if c.debug {
                m::debug_log(
                    c,
                    &format!(
                        "EAT start offhand={eaten} food={food} sat={saturation:.2} hp={hp:.1} reason=hunger"
                    ),
                );
            }
            if c.debug || c.notify {
                game.native_chat(&format!("AutoEat offhand: {eaten}"));
            }
            return;
        }
    }
    if let Some((slot, _, _)) = hotbar_food {
        let previous = game.selected;
        if previous != slot {
            game.selected = slot;
            crate::game::remote::kit_argusbot_remote::sync_carried(game);
        }
        if let Some(hand) = start_eating(game) {
            let off = hand == Hand::Off;
            if off {
                *EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = None;
            } else {
                *EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = Some((previous, slot));
            }
            let eaten = if off {
                game.offhand.as_ref().map(|s| s.item.to_string()).unwrap_or_default()
            } else {
                game.held().map(|s| s.item.to_string()).unwrap_or_default()
            };
            game.right = true;
            *EAT_GOLDEN.lock().unwrap_or_else(|e| e.into_inner()) = false;
            *EAT_REASON.lock().unwrap_or_else(|e| e.into_inner()) = 1;
            m::set_eat_state(0, true, 0, off);
            if c.debug {
                m::debug_log(
                    c,
                    &format!(
                        "EAT start main={eaten} food={food} sat={saturation:.2} hp={hp:.1} reason=hunger"
                    ),
                );
            }
            if c.debug || c.notify {
                game.native_chat(&format!("AutoEat{}: {eaten}", if off { " offhand" } else { "" }));
            }
        } else if game.selected == slot {
            game.selected = previous;
            crate::game::remote::kit_argusbot_remote::sync_carried(game);
            *EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        return;
    }
}

use std::sync::Mutex;

static EAT_SLOT: Mutex<Option<(usize, usize)>> = Mutex::new(None);
static EAT_GOLDEN: Mutex<bool> = Mutex::new(false);
static GOLDEN_COOLDOWN: Mutex<i32> = Mutex::new(0);
static EAT_REASON: Mutex<u8> = Mutex::new(0);

static FIGHT_COOLDOWN: Mutex<i32> = Mutex::new(0);
static FIGHT_TARGET: Mutex<Option<u32>> = Mutex::new(None);
static FIGHT_CLEAR: Mutex<i32> = Mutex::new(0);
static FIGHT_RETREAT: Mutex<bool> = Mutex::new(false);
static SWEEP_BACKOFF: Mutex<i32> = Mutex::new(0);
static FIGHT_TARGET_AGE: Mutex<(u32, i32)> = Mutex::new((0, 0));
static FIGHT_LAST_HP: Mutex<Option<f32>> = Mutex::new(None);
static KNOCKBACK_HOLD: Mutex<i32> = Mutex::new(0);
static KNOCKBACK_COOLDOWN: Mutex<i32> = Mutex::new(0);

static HAZARD_COOLDOWN: Mutex<i32> = Mutex::new(0);
static SKY_STATE: Mutex<(i32, i32, i32)> = Mutex::new((0, 0, 0));
static SELL_COOLDOWN: Mutex<i32> = Mutex::new(0);
static FARM_CLEAR: Mutex<i32> = Mutex::new(0);
static WARDEN_STATE: Mutex<(i32, i32, i32, i32, i32, i32)> = Mutex::new((0, 0, 0, 0, 0, 0));
static WARDEN_ARRIVAL: Mutex<(i32, bool)> = Mutex::new((0, false));
static WARDEN_POS: Mutex<(f64, f64, i32)> = Mutex::new((0.0, 0.0, 0));
static WARDEN_BACK_COOLDOWN: Mutex<i32> = Mutex::new(0);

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
            | "minecraft:cobblestone"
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
    let yaw = (-dx).atan2(dz).to_degrees() as f32;
    let pitch = (-dy).atan2(horizontal).to_degrees() as f32;
    game.yaw += wrap_yaw(yaw - game.yaw);
    game.pitch = pitch.clamp(-90.0, 90.0);
    m::note_rotation(game.yaw, game.pitch);
}

/// Wrap yaw into [-180, 180), the range aim_at produces.
fn wrap_yaw(yaw: f32) -> f32 {
    (yaw + 180.0).rem_euclid(360.0) - 180.0
}

fn facing_target(game: &crate::game::Game<'_>, target: [f64; 3], max_deg: f32) -> bool {
    let Some(eye) = game.eye_position() else {
        return false;
    };
    let yaw = (-(target[0] - eye[0]))
        .atan2(target[2] - eye[2])
        .to_degrees() as f32;
    wrap_yaw(yaw - game.yaw).abs() <= max_deg
}

fn aim_at_smooth(game: &mut crate::game::Game<'_>, target: [f64; 3], step: f32) {
    let Some(eye) = game.eye_position() else {
        return;
    };
    let jitter = |range: f64| {
        ((m::rng_next() % 1000) as f64 / 1000.0 * 2.0 - 1.0) * range
    };
    let distance = ((target[0] - eye[0]).powi(2)
        + (target[1] - eye[1]).powi(2)
        + (target[2] - eye[2]).powi(2))
    .sqrt();
    let spread = if distance <= 3.0 { 0.05 } else { 0.18 };
    let tx = target[0] + jitter(spread);
    let ty = target[1] + jitter(spread * 0.67);
    let tz = target[2] + jitter(spread);
    let (dx, dy, dz) = (tx - eye[0], ty - eye[1], tz - eye[2]);
    let horizontal = (dx * dx + dz * dz).sqrt();
    if horizontal < 1.0e-6 && dy.abs() < 1.0e-6 {
        return;
    }
    let target_yaw = (-dx).atan2(dz).to_degrees() as f32;
    let pitch = (-dy).atan2(horizontal).to_degrees() as f32;
    let dyaw = wrap_yaw(target_yaw - game.yaw);
    let dpitch = pitch - game.pitch;
    let j1 = (m::rng_next() % 1000) as f32 / 1000.0;
    let j2 = (m::rng_next() % 1000) as f32 / 1000.0;
    let step_yaw = step * (0.35 + j1 * 0.60);
    let step_pitch = step * (0.30 + j2 * 0.55);
    let step_dyaw = if dyaw.abs() > step_yaw {
        dyaw.signum() * step_yaw
    } else {
        dyaw * (0.55 + j1 * 0.35)
    };
    let next_pitch = if dpitch.abs() > step_pitch {
        game.pitch + dpitch.signum() * step_pitch
    } else {
        game.pitch + dpitch * (0.50 + j2 * 0.35)
    };
    game.yaw += step_dyaw;
    game.pitch = next_pitch.clamp(-90.0, 90.0);
    m::note_rotation(game.yaw, game.pitch);
}

fn aim_assist_tick(game: &mut crate::game::Game<'_>) {
    if game.screen != crate::game::Screen::Playing {
        return;
    }
    if !game
        .player
        .as_ref()
        .is_some_and(|p| !p.health.dead_or_dying())
    {
        return;
    }
    let Some(eye) = game.eye_position() else {
        return;
    };
    let mut best: Option<([f64; 3], f64)> = None;
    for mob in &game.mobs {
        if !mob.alive() || mob.kind.category != "monster" || neutral(&mob.kind.id) {
            continue;
        }
        let centre = mob.bounds().center();
        let target = [centre.x, centre.y, centre.z];
        let d = ((target[0] - eye[0]).powi(2)
            + (target[1] - eye[1]).powi(2)
            + (target[2] - eye[2]).powi(2))
        .sqrt();
        let desired_yaw =
            wrap_yaw((-(target[0] - eye[0])).atan2(target[2] - eye[2]).to_degrees() as f32);
        if wrap_yaw(desired_yaw - game.yaw).abs() > 60.0 {
            continue;
        }
        if d <= 16.0 && best.is_none_or(|(_, bd)| d < bd) && !los_blocked(game, eye, target) {
            best = Some((target, d));
        }
    }
    if let Some((target, _)) = best {
        aim_at_smooth(game, target, 12.0);
    }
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
                game.yaw += ((r % 41) as f32) - 20.0;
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
                game.yaw += ((r % 61) as f32) - 30.0;
                game.pitch = (((r >> 8) % 21) as f32) - 10.0;
            }
        }
    }
}

/// The authoritative attack: seed the tick's crosshair result with the bot's target, then use
/// Horizon's remote attack path, which sends Serverbound::Attack. Falls back to the local attack
/// when there is no remote (a server-side Game, never the window's).
fn send_attack(
    game: &mut crate::game::Game<'_>,
    index: usize,
    c: &m::Config,
    group: bool,
    neutral_near: bool,
    cooldown_before: i32,
) -> bool {
    use crate::game::remote::kit_argusbot_remote::{AttackOutcome, attack_seeded};
    if game.using.is_some() {
        return false;
    }
    let Some((i, dist, point)) = game
        .mob_hit_within(3.5)
        .filter(|(i, d, _)| *i == index && game.before_block(*d) && game.held_range_allows(*d))
    else {
        return false;
    };
    let (target_id, target_type) = (game.mobs[i].id, game.mobs[i].kind.id.to_string());
    game.hand = horizon_client::first_person::Hand::Main;
    let remote = game.remote.is_some();
    let swings_before = game.swings_started;
    let ticks_before = game.attack_ticks;
    let strength = game.hand_strength.scale(0.0, game.main_hand_attack_speed());
    let (ground, falling, sprinting) = game
        .player
        .as_ref()
        .map(|p| (p.ground.on_ground, p.velocity.y < 0.0, p.sprinting))
        .unwrap_or((false, false, false));
    let outcome = if remote {
        attack_seeded(game, i, dist, point)
    } else {
        game.attack_mob(i);
        game.swing_arm();
        AttackOutcome::Sent { instant: true }
    };
    let (name, ok) = match outcome {
        AttackOutcome::Sent { instant } => (if instant { "sent-instant" } else { "sent" }, true),
        AttackOutcome::Rejected => ("rejected", false),
    };
    m::debug_log(
        c,
        &format!(
            "ATTACK outcome={name} target={target_id} type={target_type} dist={dist:.1} strength={strength:.2} ground={ground} falling={falling} sprint={sprinting} group={group} neutral_near={neutral_near} cooldown_before={cooldown_before} hand={:?} swings={swings_before}->{} ticks={ticks_before}->{}",
            game.hand, game.swings_started, game.attack_ticks
        ),
    );
    ok
}
fn neutral(id: &str) -> bool {
    id.ends_with("enderman") || id.ends_with("piglin")
}


fn set_sprint(game: &mut crate::game::Game<'_>, on: bool) {
    use horizon_client::held::Source;
    use winit::keyboard::KeyCode;
    if on {
        if !game.keys.held_by(&KeyCode::ControlLeft, Source::Agent) {
            game.keys.press(KeyCode::ControlLeft, Source::Agent);
        }
        if !game.keys.held_by(&KeyCode::KeyW, Source::Agent) {
            game.keys.press(KeyCode::KeyW, Source::Agent);
        }
        if let Some(p) = game.player.as_mut() {
            if !p.sprinting {
                let _ = p.set_sprinting(true);
            }
        }
    } else {
        game.keys.release(&KeyCode::ControlLeft, Source::Agent);
        game.keys.release(&KeyCode::KeyW, Source::Agent);
        if let Some(p) = game.player.as_mut() {
            if p.sprinting {
                let _ = p.set_sprinting(false);
            }
        }
    }
}

static SPRINT_ON: Mutex<bool> = Mutex::new(false);

fn reset_sprint(game: &mut crate::game::Game<'_>) {
    use horizon_client::held::Source;
    use winit::keyboard::KeyCode;
    *SPRINT_ON.lock().unwrap_or_else(|e| e.into_inner()) = false;
    game.keys.release(&KeyCode::ControlLeft, Source::Agent);
    game.keys.release(&KeyCode::KeyW, Source::Agent);
    if let Some(p) = game.player.as_mut() {
        if p.sprinting {
            let _ = p.set_sprinting(false);
        }
    }
}

fn set_sprint_logged(game: &mut crate::game::Game<'_>, c: &m::Config, on: bool) {
    {
        let mut reported = SPRINT_ON.lock().unwrap_or_else(|e| e.into_inner());
        if *reported != on {
            *reported = on;
            if c.debug {
                m::debug_log(c, &format!("SPRINT {}", if on { "on" } else { "off" }));
            }
        }
    }
    set_sprint(game, on);
}

fn hazard_name(name: &str) -> bool {
    name.contains("lava")
        || name.contains("fire")
        || name.contains("magma")
        || name.contains("cactus")
        || name.contains("powder_snow")
        || name.contains("sweet_berry_bush")
}

fn safe_stand(game: &crate::game::Game<'_>, pos: [f64; 3]) -> bool {
    let bx = pos[0].floor() as i32;
    let by = (pos[1] + 0.25).floor() as i32;
    let bz = pos[2].floor() as i32;
    let ground = game.res.facts().get(game.world.block(bx, by - 1, bz));
    let feet = game.res.facts().get(game.world.block(bx, by, bz));
    let head = game.res.facts().get(game.world.block(bx, by + 1, bz));
    let supported = ground.full_collision
        || ground.name.ends_with("_slab")
        || ground.name.as_ref() == "minecraft:farmland"
        || ground.name.as_ref() == "minecraft:dirt_path";
    supported
        && !hazard_name(&ground.name)
        && ground.fluid_level == 0
        && !feet.full_collision
        && !hazard_name(&feet.name)
        && feet.fluid_level == 0
        && !head.full_collision
        && !hazard_name(&head.name)
        && head.fluid_level == 0
}

fn block_visible(
    game: &crate::game::Game<'_>,
    from: [f64; 3],
    to: [f64; 3],
    block: [i32; 3],
) -> bool {
    let dir = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if !len.is_finite() || len < 1.0e-6 {
        return true;
    }
    match game.clip_ray_fluids(from, dir, len, false) {
        Some(hit) => hit.pos == block,
        None => true,
    }
}

fn los_blocked(game: &crate::game::Game<'_>, from: [f64; 3], to: [f64; 3]) -> bool {
    let dir = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if !len.is_finite() || len < 1.0e-6 {
        return true;
    }
    let Some(hit) = game.clip_ray_fluids(from, dir, len, false) else {
        return false;
    };
    let hd = ((hit.point[0] - from[0]).powi(2)
        + (hit.point[1] - from[1]).powi(2)
        + (hit.point[2] - from[2]).powi(2))
    .sqrt();
    hd + 0.35 < len
}

fn yaw_axes(yaw: f32) -> ([f64; 2], [f64; 2]) {
    let rad = f64::from(yaw).to_radians();
    let forward = [-rad.sin(), rad.cos()];
    let left = [rad.cos(), rad.sin()];
    (forward, left)
}

fn fight(game: &mut crate::game::Game<'_>, warden_only: bool, c: &m::Config) {
    game.left = false;
    let Some(eye) = game.eye_position() else {
        m::clear_move();
        return;
    };

    let hp_now = game
        .player
        .as_ref()
        .map_or(20.0, |p| p.health.health());
    let holding = {
        let mut hold = KNOCKBACK_HOLD.lock().unwrap_or_else(|e| e.into_inner());
        let mut cd = KNOCKBACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
        if *cd > 0 {
            *cd -= 1;
        }
        let mut last = FIGHT_LAST_HP.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(prev) = *last {
            if hp_now + 1.2 < prev && *hold == 0 && *cd == 0 {
                *hold = 6;
                *cd = 30;
                m::debug_log(c, "KNOCKBACK hold");
            }
        }
        *last = Some(hp_now);
        if *hold > 0 {
            *hold -= 1;
            true
        } else {
            false
        }
    };
    let held_id = *FIGHT_TARGET.lock().unwrap_or_else(|e| e.into_inner());
    let mut best: Option<(usize, u32, [f64; 3], f64, bool)> = None;
    let mut held: Option<(usize, u32, [f64; 3], f64, bool)> = None;
    for (index, mob) in game.mobs.iter().enumerate() {
        if !mob.alive()
            || mob.kind.category != "monster"
            || neutral(&mob.kind.id)
            || (warden_only && !mob.kind.id.ends_with("warden"))
        {
            continue;
        }
        let centre = mob.bounds().center();
        let target = [centre.x, centre.y, centre.z];
        let d = ((target[0] - eye[0]).powi(2)
            + (target[1] - eye[1]).powi(2)
            + (target[2] - eye[2]).powi(2))
        .sqrt();
        let creeper = mob.kind.id.contains("creeper");
        let entry = (index, mob.id, target, d, creeper);
        if held_id == Some(mob.id) && d <= 32.0 && !los_blocked(game, eye, target) {
            held = Some(entry);
        }
        if d <= 32.0 && !los_blocked(game, eye, target) && best.is_none_or(|(_, _, _, bd, _)| d < bd) {
            best = Some(entry);
        }
    }
    let mut chosen = match (held, best) {
        (Some(h), Some(b)) if h.3 <= b.3 + 2.0 => Some(h),
        (_, b) => b,
    };
    let Some((index, target_id, target, dist, target_creeper)) = chosen else {
        let mut clear = FIGHT_CLEAR.lock().unwrap_or_else(|e| e.into_inner());
        if *clear < 60 {
            *clear += 1;
            if *clear == 60 {
                m::debug_log(c, "FIGHT area clear; holding");
            }
        }
        *FIGHT_TARGET.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *FIGHT_TARGET_AGE.lock().unwrap_or_else(|e| e.into_inner()) = (0, 0);
        *FIGHT_LAST_HP.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *KNOCKBACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *KNOCKBACK_HOLD.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        set_sprint_logged(game, c, false);
        m::clear_move();
        return;
    };
    *FIGHT_TARGET.lock().unwrap_or_else(|e| e.into_inner()) = Some(target_id);
    *FIGHT_CLEAR.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    let target_age = {
        let mut age = FIGHT_TARGET_AGE.lock().unwrap_or_else(|e| e.into_inner());
        if age.0 == target_id {
            age.1 += 1;
        } else {
            *age = (target_id, 0);
        }
        age.1
    };
    aim_at_smooth(game, target, 15.0);
    let (health, food) = game
        .player
        .as_ref()
        .map(|p| (p.health.health(), p.health.food.food))
        .unwrap_or((20.0, 20));
    if food <= 1 {
        m::set_started(false);
        m::set_task("idle");
        m::debug_log(c, "FIGHT disengage: starving");
        set_sprint_logged(game, c, false);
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
            set_sprint_logged(game, c, false);
            let (forward, _) = yaw_axes(game.yaw);
            let safe = game.player.as_ref().is_some_and(|p| {
                let back = [
                    p.position.x - forward[0] * 1.2,
                    p.position.y,
                    p.position.z - forward[1] * 1.2,
                ];
                safe_stand(game, back)
            });
            if safe {
                m::set_move(-1.0, 0.0, false, false);
            } else {
                m::clear_move();
            }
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
            if !mob.alive() || mob.kind.category != "monster" || neutral(&mob.kind.id) {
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
    let neutral_near = game.mobs.iter().any(|mob| {
        if !mob.alive() || !neutral(&mob.kind.id) {
            return false;
        }
        let dx = mob.position.x - eye[0];
        let dy = mob.position.y + 1.0 - eye[1];
        let dz = mob.position.z - eye[2];
        dx * dx + dy * dy + dz * dz <= 20.25
    });
    let group = nearby >= 2 && sword && !neutral_near && !target_creeper;
    let mut cooldown = FIGHT_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
    if *cooldown > 0 {
        *cooldown -= 1;
    }
    if c.debug && dist > 2.6 && game.world.game_time % 20 == 0 {
        m::debug_log(
            c,
            &format!(
                "APPROACH dist={dist:.1} sprint={sprinting} ground={on_ground}"
            ),
        );
    }
    let mut strike = false;
    let can_jump_crit = game.player.as_ref().is_some_and(|p| {
        let bx = p.position.x.floor() as i32;
        let by = (p.position.y + 0.25).floor() as i32;
        let bz = p.position.z.floor() as i32;
        let feet = game.res.facts().get(game.world.block(bx, by, bz));
        let above = game.res.facts().get(game.world.block(bx, by + 2, bz));
        feet.fluid_level == 0 && !above.full_collision
    });
    if holding {
        set_sprint_logged(game, c, false);
        game.left = false;
        game.right = false;
        m::clear_move();
    } else if target_creeper {
        set_sprint_logged(game, c, false);
        let plan = m::creeper_plan(dist, on_ground, sprinting, *cooldown, charge, using);
        if plan.forward == 0.0 {
            m::clear_move();
        } else {
            m::set_move(plan.forward, 0.0, false, false);
        }
        strike = plan.strike;
    } else if group {
        let mut back = SWEEP_BACKOFF.lock().unwrap_or_else(|e| e.into_inner());
        if *back > 0 {
            *back -= 1;
            set_sprint_logged(game, c, false);
            m::set_move(-1.0, 1.0, false, false);
        } else if dist > 2.8 {
            if !using && food > 6 {
                set_sprint_logged(game, c, true);
                m::set_move(1.0, 0.0, false, false);
            } else {
                set_sprint_logged(game, c, false);
                m::clear_move();
            }
        } else if !on_ground {
            set_sprint_logged(game, c, false);
            if dist > 1.8 {
                m::set_move(1.0, 0.0, false, false);
            } else {
                m::clear_move();
            }
        } else {
            set_sprint_logged(game, c, false);
            m::clear_move();
            if on_ground && !sprinting && *cooldown == 0 && charge >= 0.98 && !using
                && facing_target(game, target, 8.0) && !los_blocked(game, eye, target)
            {
                strike = true;
            }
        }
    } else if !on_ground {
        let crit_window =
            falling && !sprinting && !using && dist <= 3.1 && charge >= 0.98 && *cooldown == 0;
        if crit_window {
            set_sprint_logged(game, c, false);
            if dist > 2.4 {
                m::set_move(1.0, 0.0, false, false);
            } else if dist < 1.2 {
                m::set_move(-1.0, 0.0, false, false);
            } else {
                m::clear_move();
            }
            strike = true;
        } else if dist > 3.5 {
            if food > 6 {
                set_sprint_logged(game, c, true);
            } else {
                set_sprint_logged(game, c, false);
            }
            m::set_move(1.0, 0.0, false, false);
        } else {
            set_sprint_logged(game, c, false);
            if dist > 2.4 {
                m::set_move(1.0, 0.0, false, false);
            } else if dist < 1.2 {
                m::set_move(-1.0, 0.0, false, false);
            } else {
                m::clear_move();
            }
        }
    } else if dist > 2.6 {
        if !using && food > 6 {
            set_sprint_logged(game, c, true);
            m::set_move(1.0, 0.0, false, false);
        } else {
            set_sprint_logged(game, c, false);
            m::clear_move();
        }
    } else {
        set_sprint_logged(game, c, false);
        let ready = !sprinting && *cooldown == 0 && charge >= 0.98 && !using;
        if can_jump_crit && target_age >= 4 && facing_target(game, target, 25.0) {
            m::set_move(0.0, 0.0, ready, false);
        } else {
            m::clear_move();
            if ready
                && facing_target(game, target, 8.0)
                && !los_blocked(game, eye, target)
            {
                strike = true;
            }
        }
    }
    if strike && target_age >= 2 && send_attack(game, index, c, group, neutral_near, *cooldown) {
        m::note_attack();
        m::note_interaction();
        *cooldown = m::jitter(12, 2);
        if group {
            *SWEEP_BACKOFF.lock().unwrap_or_else(|e| e.into_inner()) = 8;
        }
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

pub fn reset_state(game: &mut crate::game::Game<'_>) {
    let (_, eating, _, off_hand) = m::eat_state();
    if eating {
        game.right = false;
        stop_eating(game, off_hand);
    }
    *FIGHT_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *SWEEP_BACKOFF.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *FIGHT_TARGET.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *FIGHT_TARGET_AGE.lock().unwrap_or_else(|e| e.into_inner()) = (0, 0);
        *FIGHT_LAST_HP.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *KNOCKBACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *KNOCKBACK_HOLD.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *FIGHT_CLEAR.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *FIGHT_RETREAT.lock().unwrap_or_else(|e| e.into_inner()) = false;
    *WARDEN_STATE.lock().unwrap_or_else(|e| e.into_inner()) = (0, 0, 0, 0, 0, 0);
    *GOURD_LANE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *WARDEN_ARRIVAL.lock().unwrap_or_else(|e| e.into_inner()) = (0, false);
    *WARDEN_POS.lock().unwrap_or_else(|e| e.into_inner()) = (0.0, 0.0, 0);
            *WARDEN_BACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *IDLE_STATE.lock().unwrap_or_else(|e| e.into_inner()) = (0, false, 0.0);
    *LAST_TASK.lock().unwrap_or_else(|e| e.into_inner()) = "";
    m::clear_farm_wait();
    reset_sprint(game);
    *HAZARD_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *SKY_STATE.lock().unwrap_or_else(|e| e.into_inner()) = (0, 0, 0);
    *SELL_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *FARM_CLEAR.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *EAT_GOLDEN.lock().unwrap_or_else(|e| e.into_inner()) = false;
    *GOLDEN_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *EAT_REASON.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    m::set_eat_state(0, false, 0, false);
    reset_spruce_state();
    game.left = false;
    game.right = false;
    m::clear_move();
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
    if m::take_menu_close() && game.native_mod_screen() == Some(m::ID) {
        game.native_mod_screen_close(m::ID);
    }
    if !c.enabled && m::started() {
        m::set_started(false);
        m::set_task("idle");
        m::clear_move();
    }
    let alive = game
        .player
        .as_ref()
        .is_some_and(|p| !p.health.dead_or_dying());
    let control = m::started()
        && c.enabled
        && game.screen == crate::game::Screen::Playing
        && alive;
    if !control {
        if m::started() && c.enabled && alive {
            game.left = false;
            game.right = false;
            m::clear_move();
            set_sprint(game, false);
            return;
        }
        let mut active = BOT_ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
        if *active {
            reset_state(game);
            *active = false;
        }
        return;
    }
    *BOT_ACTIVE.lock().unwrap_or_else(|e| e.into_inner()) = true;
    if c.aim_assist && !m::home_mode() && m::desired_task(c) == "idle" {
        aim_assist_tick(game);
    }
    if game.using.is_some() || m::eat_state().1 {
        game.left = false;
        m::clear_move();
        set_sprint(game, false);
        return;
    }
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
        *WARDEN_ARRIVAL.lock().unwrap_or_else(|e| e.into_inner()) = (0, false);
        *WARDEN_POS.lock().unwrap_or_else(|e| e.into_inner()) = (0.0, 0.0, 0);
    }
    if task != "fight" {
        *FIGHT_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *SWEEP_BACKOFF.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *FIGHT_TARGET.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *FIGHT_TARGET_AGE.lock().unwrap_or_else(|e| e.into_inner()) = (0, 0);
        *FIGHT_LAST_HP.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *KNOCKBACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *KNOCKBACK_HOLD.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *FIGHT_CLEAR.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *FIGHT_RETREAT.lock().unwrap_or_else(|e| e.into_inner()) = false;
        reset_sprint(game);
    }
    if task != "farm" {
        *GOURD_LANE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
    if task != "spruce" {
        *m::SPRUCE_PAD.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *m::SPRUCE_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *m::SPRUCE_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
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
        "spruce" => spruce_farm_tick(game, c),
        _ => {
            game.left = false;
            m::clear_move();
        }
    }
}
#[derive(Clone, Copy)]
struct GourdLane {
    fx: f32,
    fz: f32,
    wall_side: i8,
    opp_wall: bool,
}

static GOURD_LANE: Mutex<Option<GourdLane>> = Mutex::new(None);

fn is_gourd_name(name: &str) -> bool {
    matches!(name, "minecraft:pumpkin" | "minecraft:melon")
}

fn is_lane_name(name: &str) -> bool {
    is_gourd_name(name)
        || matches!(name, "minecraft:pumpkin_stem" | "minecraft:melon_stem")
}

fn is_barrier_name(name: &str, full: bool) -> bool {
    if is_gourd_name(name) {
        return false;
    }
    full
        || name.ends_with("_slab")
        || name.ends_with("_stairs")
        || name.ends_with("_wall")
        || name.ends_with("_fence")
        || name.ends_with("_fence_gate")
        || name.ends_with("_trapdoor")
        || name.ends_with("_pane")
        || name == "minecraft:iron_bars"
        || name == "minecraft:glass"
}

fn is_floor_name(name: &str, full: bool) -> bool {
    full
        || name.ends_with("_slab")
        || name.ends_with("_stairs")
        || name == "minecraft:farmland"
        || name == "minecraft:dirt_path"
}

fn lane_cell_passable(game: &crate::game::Game<'_>, x: i32, by: i32, z: i32) -> bool {
    let ground = game.res.facts().get(game.world.block(x, by - 1, z));
    if !is_floor_name(&ground.name, ground.full_collision) || ground.fluid_level > 0 {
        return false;
    }
    for y in [by, by + 1] {
        let f = game.res.facts().get(game.world.block(x, y, z));
        if is_barrier_name(&f.name, f.full_collision) || f.fluid_level > 0 {
            return false;
        }
    }
    true
}

fn side_barrier(
    game: &crate::game::Game<'_>,
    feet: [f64; 3],
    fx: f32,
    fz: f32,
    sign: i8,
    dist: i32,
) -> i32 {
    let by = (feet[1] + 0.25).floor() as i32;
    let bx = feet[0].floor() as i32;
    let bz = feet[2].floor() as i32;
    let left = [fz as f64, -fx as f64];
    let mut count = 0;
    for k in 0..=4 {
        let nx = (bx as f64 + 0.5 + fx as f64 * k as f64 + left[0] * f64::from(sign) * f64::from(dist)).floor() as i32;
        let nz = (bz as f64 + 0.5 + fz as f64 * k as f64 + left[1] * f64::from(sign) * f64::from(dist)).floor() as i32;
        for y in [by, by + 1] {
            let f = game.res.facts().get(game.world.block(nx, y, nz));
            if is_barrier_name(&f.name, f.full_collision) {
                count += 1;
            }
        }
    }
    count
}

fn nearest_lane_block(game: &crate::game::Game<'_>, eye: [f64; 3], max: f64) -> Option<[f64; 3]> {
    let bx = eye[0].floor() as i32;
    let by = eye[1].floor() as i32;
    let bz = eye[2].floor() as i32;
    let mut best: Option<([f64; 3], f64)> = None;
    for dy in -2..=2 {
        for dx in -8..=8 {
            for dz in -8..=8 {
                let (x, y, z) = (bx + dx, by + dy, bz + dz);
                let name = &game.res.facts().get(game.world.block(x, y, z)).name;
                if !is_lane_name(name) {
                    continue;
                }
                let c = [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5];
                let d = ((c[0] - eye[0]).powi(2)
                    + (c[1] - eye[1]).powi(2)
                    + (c[2] - eye[2]).powi(2))
                .sqrt();
                if d > 0.7 && d <= max && best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((c, d));
                }
            }
        }
    }
    best.map(|(c, _)| c)
}

fn walkable_len(game: &crate::game::Game<'_>, feet: [f64; 3], fx: f32, fz: f32) -> i32 {
    let bx = feet[0].floor() as i32;
    let by = (feet[1] + 0.25).floor() as i32;
    let bz = feet[2].floor() as i32;
    for k in 1..=8 {
        let x = bx + (fx as f64 * k as f64).round() as i32;
        let z = bz + (fz as f64 * k as f64).round() as i32;
        if !lane_cell_passable(game, x, by, z) {
            return k - 1;
        }
    }
    8
}

fn gourds_in_column(
    game: &crate::game::Game<'_>,
    feet: [f64; 3],
    fx: f32,
    fz: f32,
    column: i8,
    max: i32,
) -> i32 {
    let bx = feet[0].floor() as i32;
    let by = (feet[1] + 0.25).floor() as i32;
    let bz = feet[2].floor() as i32;
    let left = [fz as f64, -fx as f64];
    let mut count = 0;
    for k in 1..=max {
        let x = (bx as f64 + 0.5 + fx as f64 * k as f64 + left[0] * f64::from(column)).floor() as i32;
        let z = (bz as f64 + 0.5 + fz as f64 * k as f64 + left[1] * f64::from(column)).floor() as i32;
        for y in [by - 1, by, by + 1] {
            let name = &game.res.facts().get(game.world.block(x, y, z)).name;
            if is_gourd_name(name) {
                count += 1;
            }
        }
    }
    count
}

fn pick_gourd_lane(
    game: &crate::game::Game<'_>,
    eye: [f64; 3],
    feet: [f64; 3],
    yaw: f32,
) -> Option<GourdLane> {
    if nearest_lane_block(game, eye, 8.0).is_none() {
        return None;
    }
    let bx = feet[0].floor() as i32;
    let by = (feet[1] + 0.25).floor() as i32;
    let bz = feet[2].floor() as i32;
    let yaw_rad = f64::from(yaw).to_radians();
    let facing = [-yaw_rad.sin(), yaw_rad.cos()];
    let mut best: Option<(GourdLane, f64)> = None;
    for [fx, fz] in [[0.0f32, 1.0f32], [-1.0, 0.0], [0.0, -1.0], [1.0, 0.0]] {
        let nx = bx + fx as i32;
        let nz = bz + fz as i32;
        if !lane_cell_passable(game, nx, by, nz) {
            continue;
        }
        let left_count = side_barrier(game, feet, fx, fz, 1, 1);
        let right_count = side_barrier(game, feet, fx, fz, -1, 1);
        let (wall_side, opp_wall) = if left_count >= 2 && right_count >= 2 {
            if left_count >= right_count {
                (1, side_barrier(game, feet, fx, fz, -1, 1) >= 2)
            } else {
                (-1, side_barrier(game, feet, fx, fz, 1, 1) >= 2)
            }
        } else if left_count >= 2 {
            (1, side_barrier(game, feet, fx, fz, -1, 1) >= 2)
        } else if right_count >= 2 {
            (-1, side_barrier(game, feet, fx, fz, 1, 1) >= 2)
        } else {
            let left_count_2 = side_barrier(game, feet, fx, fz, 1, 2);
            let right_count_2 = side_barrier(game, feet, fx, fz, -1, 2);
            if left_count_2 >= 2 && right_count_2 >= 2 {
                if left_count_2 >= right_count_2 {
                    (1, side_barrier(game, feet, fx, fz, -1, 1) >= 2)
                } else {
                    (-1, side_barrier(game, feet, fx, fz, 1, 1) >= 2)
                }
            } else if left_count_2 >= 2 {
                (1, side_barrier(game, feet, fx, fz, -1, 1) >= 2)
            } else if right_count_2 >= 2 {
                (-1, side_barrier(game, feet, fx, fz, 1, 1) >= 2)
            } else {
                (0, false)
            }
        };
        let gourds = gourds_in_column(game, feet, fx, fz, 0, 8)
            + if wall_side != 0 {
                gourds_in_column(game, feet, fx, fz, -wall_side, 8)
            } else {
                0
            };
        let walk = walkable_len(game, feet, fx, fz);
        let align = fx as f64 * facing[0] + fz as f64 * facing[1];
        let score = gourds as f64 * 20.0 + walk as f64 * 2.0 + align * 3.0;
        if best.is_none_or(|(_, b)| score > b) {
            best = Some((
                GourdLane {
                    fx,
                    fz,
                    wall_side,
                    opp_wall,
                },
                score,
            ));
        }
    }
    best.map(|(lane, _)| lane)
}

fn nearest_lane_behind(
    game: &crate::game::Game<'_>,
    feet: [f64; 3],
    fx: f32,
    fz: f32,
    max: f64,
) -> bool {
    let bx = feet[0].floor() as i32;
    let by = (feet[1] + 0.25).floor() as i32;
    let bz = feet[2].floor() as i32;
    for dy in -2..=2 {
        for dx in -6..=6 {
            for dz in -6..=6 {
                let (x, y, z) = (bx + dx, by + dy, bz + dz);
                let name = &game.res.facts().get(game.world.block(x, y, z)).name;
                if !is_lane_name(name) {
                    continue;
                }
                let rx = x as f64 + 0.5 - feet[0];
                let rz = z as f64 + 0.5 - feet[2];
                if rx * f64::from(fx) + rz * f64::from(fz) < -0.5 {
                    return true;
                }
            }
        }
    }
    false
}

fn aim_gourd_ahead(
    game: &mut crate::game::Game<'_>,
    eye: [f64; 3],
    feet: [f64; 3],
    fx: f32,
    fz: f32,
    wall_side: i8,
    opp_wall: bool,
) -> Option<(i32, [f64; 3])> {
    let bx = feet[0].floor() as i32;
    let by = (feet[1] + 0.25).floor() as i32;
    let bz = feet[2].floor() as i32;
    let left = [fz as f64, -fx as f64];
    for k in 0..=3 {
        for col in [0i8, if !opp_wall { -wall_side } else { 0 }] {
            let x = (bx as f64 + 0.5 + fx as f64 * k as f64 + left[0] * f64::from(col)).floor() as i32;
            let z = (bz as f64 + 0.5 + fz as f64 * k as f64 + left[1] * f64::from(col)).floor() as i32;
            for y in [by - 1, by, by + 1] {
                let name = &game.res.facts().get(game.world.block(x, y, z)).name;
                if !is_gourd_name(name) {
                    continue;
                }
                let c = [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5];
                let d = ((c[0] - eye[0]).powi(2)
                    + (c[1] - eye[1]).powi(2)
                    + (c[2] - eye[2]).powi(2))
                .sqrt();
                if d > 4.0 || !block_visible(game, eye, c, [x, y, z]) {
                    continue;
                }
                return Some((k, c));
            }
        }
    }
    None
}

fn has_farm_ahead(
    game: &crate::game::Game<'_>,
    feet: [f64; 3],
    fx: f32,
    fz: f32,
) -> bool {
    let by = (feet[1] + 0.25).floor() as i32;
    let bx = feet[0].floor() as i32;
    let bz = feet[2].floor() as i32;
    let left = [fz as f64, -fx as f64];
    for k in 1..=4 {
        for col in -2i8..=2i8 {
            for y in [by - 1, by, by + 1] {
                let nx = (bx as f64 + 0.5 + fx as f64 * k as f64 + left[0] * f64::from(col)).floor() as i32;
                let nz = (bz as f64 + 0.5 + fz as f64 * k as f64 + left[1] * f64::from(col)).floor() as i32;
                let name = &game.res.facts().get(game.world.block(nx, y, nz)).name;
                if is_lane_name(name) {
                    return true;
                }
            }
        }
    }
    false
}

fn quantize_move(v: f64) -> f32 {
    if v > 0.25 {
        1.0
    } else if v < -0.25 {
        -1.0
    } else {
        0.0
    }
}

fn gourd_lane_tick(game: &mut crate::game::Game<'_>, c: &m::Config) -> bool {
    let Some(eye) = game.eye_position() else {
        return false;
    };
    let Some(player) = game.player.as_ref() else {
        return false;
    };
    let feet = [player.position.x, player.position.y, player.position.z];
    if game.using.is_some() {
        game.left = false;
        m::clear_move();
        return true;
    }
    let mut lane_opt = GOURD_LANE.lock().unwrap_or_else(|e| e.into_inner());
    if lane_opt.is_none() {
        let Some(lane) = pick_gourd_lane(game, eye, feet, game.yaw) else {
            return false;
        };
        *lane_opt = Some(lane);
    }
    let lane = lane_opt.unwrap();
    let lane_yaw = (-lane.fx).atan2(lane.fz).to_degrees();
    let default_yaw = if lane.opp_wall {
        lane_yaw
    } else {
        lane_yaw + lane.wall_side as f32 * 25.0
    };
    let lane_wall = [
        f64::from(lane.wall_side) * lane.fz as f64,
        -f64::from(lane.wall_side) * lane.fx as f64,
    ];
    let aim = aim_gourd_ahead(
        game,
        eye,
        feet,
        lane.fx,
        lane.fz,
        lane.wall_side,
        lane.opp_wall,
    );
    let gourd_k = aim.map(|(k, _)| k);
    let desired = if gourd_k == Some(0) {
        [lane_wall[0] * 0.45, lane_wall[1] * 0.45]
    } else {
        [
            lane.fx as f64 + lane_wall[0] * 0.45,
            lane.fz as f64 + lane_wall[1] * 0.45,
        ]
    };
    // Smoothly aim at the nearest visible gourd (k = 0 included), else at the lane heading.
    let target = match aim {
        Some((_, c)) => {
            let (dx, dy, dz) = (c[0] - eye[0], c[1] - eye[1], c[2] - eye[2]);
            let horizontal = (dx * dx + dz * dz).sqrt();
            if horizontal < 1.0e-6 && dy.abs() < 1.0e-6 {
                (default_yaw, 32.0)
            } else {
                ((-dx).atan2(dz).to_degrees() as f32, (-dy).atan2(horizontal).to_degrees() as f32)
            }
        }
        None => (default_yaw, 32.0),
    };
    let turn_step = 25.0;
    let dyaw = wrap_yaw(target.0 - game.yaw);
    game.yaw += if dyaw.abs() > turn_step {
        dyaw.signum() * turn_step
    } else {
        dyaw
    };
    let dpitch = target.1 - game.pitch;
    game.pitch += if dpitch.abs() > turn_step {
        dpitch.signum() * turn_step
    } else {
        dpitch
    };
    m::note_rotation(game.yaw, game.pitch);
    let facing_ok = wrap_yaw(lane_yaw - game.yaw).abs() <= 75.0;
    if !facing_ok {
        game.left = false;
        m::clear_move();
        return true;
    }
    let (fw, lw) = yaw_axes(game.yaw);
    let f = quantize_move(desired[0] * fw[0] + desired[1] * fw[1]);
    let s = quantize_move(desired[0] * lw[0] + desired[1] * lw[1]);
    m::set_move(f, s, false, false);
    let by = (feet[1] + 0.25).floor() as i32;
    let bx = feet[0].floor() as i32;
    let bz = feet[2].floor() as i32;
    let next_ok = lane_cell_passable(game, bx + lane.fx as i32, by, bz + lane.fz as i32);
    let ahead = [
        feet[0] + lane.fx as f64 * 0.85,
        feet[1],
        feet[2] + lane.fz as f64 * 0.85,
    ];
    let ahead_ok = lane_cell_passable(
        game,
        ahead[0].floor() as i32,
        by,
        ahead[2].floor() as i32,
    );
    if !next_ok || !ahead_ok || !has_farm_ahead(game, feet, lane.fx, lane.fz) {
        game.left = false;
        m::clear_move();
        // Check if there's a grown gourd behind along the lane (within k = 1..=12)
        let bx = feet[0].floor() as i32;
        let by = (feet[1] + 0.25).floor() as i32;
        let bz = feet[2].floor() as i32;
        let left = [lane.fz as f64, -lane.fx as f64];
        let mut gourd_behind = false;
        for k in 1..=12 {
            for col in [0i8, -lane.wall_side] {
                let nx = (bx as f64 - lane.fx as f64 * k as f64 + left[0] * f64::from(col)).floor() as i32;
                let nz = (bz as f64 - lane.fz as f64 * k as f64 + left[1] * f64::from(col)).floor() as i32;
                for y in [by - 1, by, by + 1] {
                    let name = &game.res.facts().get(game.world.block(nx, y, nz)).name;
                    if is_gourd_name(name) {
                        gourd_behind = true;
                        break;
                    }
                }
                if gourd_behind {
                    break;
                }
            }
            if gourd_behind {
                break;
            }
        }
        // Also check reversed direction if no gourd behind and no home
        let reverse_ok = if !gourd_behind && !c.has_home {
            let fx = -lane.fx;
            let fz = -lane.fz;
            has_farm_ahead(game, feet, fx, fz)
        } else {
            false
        };
        if gourd_behind || reverse_ok {
            // Reverse 180°
            let fx = -lane.fx;
            let fz = -lane.fz;
            let wall_side = -lane.wall_side;
            let opp_wall =
                wall_side != 0 && side_barrier(game, feet, fx, fz, -wall_side, 1) >= 2;
            *lane_opt = Some(GourdLane {
                fx,
                fz,
                wall_side,
                opp_wall,
            });
        } else {
            *lane_opt = None;
            let mut clear = FARM_CLEAR.lock().unwrap_or_else(|e| e.into_inner());
            *clear = (*clear + 1).min(120);
            if *clear >= 120 && c.has_home {
                m::set_home_mode(true);
            }
        }
        return true;
    }
    let yaw = f64::from(game.yaw).to_radians();
    let pitch = f64::from(game.pitch).to_radians();
    let dir = [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ];
    let allow_break = match game.clip_ray_fluids(eye, dir, 4.2, false) {
        None => true,
        Some(hit) => {
            let f = game.res.facts().get(game.world.block(
                hit.pos[0],
                hit.pos[1],
                hit.pos[2],
            ));
            let name: &str = f.name.as_ref();
            if hit.pos[1] < by {
                // Allow breaking on normal floor blocks (dirt, grass_block, etc.)
                // but NOT on farmland, stems, slabs, walls, fences, trapdoors, or fluids
                let is_fluid = f.fluid_level > 0;
                let is_farmland = name == "minecraft:farmland";
                let is_stem = matches!(
                    name,
                    "minecraft:pumpkin_stem" | "minecraft:melon_stem" | "minecraft:attached_pumpkin_stem" | "minecraft:attached_melon_stem"
                );
                let is_slab_or_wall_or_fence = name.ends_with("_slab")
                    || name.ends_with("_stairs")
                    || name.ends_with("_wall")
                    || name.ends_with("_fence")
                    || name.ends_with("_fence_gate")
                    || name.ends_with("_trapdoor")
                    || name.ends_with("_pane");
                (!is_fluid && !is_farmland && !is_stem && !is_slab_or_wall_or_fence)
            } else {
                is_gourd_name(name)
            }
        }
    };
    game.left = allow_break;
    if allow_break {
        m::note_interaction();
    }
    true
}
fn auto_sell_tick(game: &mut crate::game::Game<'_>, c: &m::Config) {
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
}

fn is_soil_name(name: &str) -> bool {
    matches!(
        name,
        "minecraft:podzol" | "minecraft:dirt" | "minecraft:grass_block"
            | "minecraft:coarse_dirt" | "minecraft:rooted_dirt" | "minecraft:mycelium"
            | "minecraft:moss_block"
    )
}

fn is_spruce_wood(name: &str) -> bool {
    matches!(
        name,
        "minecraft:spruce_log" | "minecraft:stripped_spruce_log"
            | "minecraft:spruce_leaves"
    )
}

fn is_spruce_sapling_name(name: &str) -> bool {
    name == "minecraft:spruce_sapling"
}

fn is_dispenser_name(name: &str) -> bool {
    name == "minecraft:dispenser"
}

fn is_axe_name(name: &str) -> bool {
    name.ends_with("_axe")
}

fn find_axe(
    game: &crate::game::Game<'_>,
) -> Option<(i32, horizon_client::items::ItemStack)> {
    if let Some(stack) = game.held() {
        if is_axe_name(&stack.item) {
            return Some((-1, stack.clone()));
        }
    }
    if let Some(stack) = &game.offhand {
        if is_axe_name(&stack.item) {
            return Some((-2, stack.clone()));
        }
    }
    for (i, slot) in game.inventory.iter().enumerate() {
        if let Some(stack) = slot {
            if is_axe_name(&stack.item) {
                return Some((i as i32, stack.clone()));
            }
        }
    }
    None
}

fn find_sapling(
    game: &crate::game::Game<'_>,
) -> Option<(i32, horizon_client::items::ItemStack)> {
    if let Some(stack) = &game.offhand {
        if is_spruce_sapling_name(&stack.item) {
            return Some((-2, stack.clone()));
        }
    }
    for (i, slot) in game.inventory.iter().enumerate() {
        if let Some(stack) = slot {
            if is_spruce_sapling_name(&stack.item) {
                return Some((i as i32, stack.clone()));
            }
        }
    }
    None
}

fn block_name(game: &crate::game::Game<'_>, x: i32, y: i32, z: i32) -> String {
    let state = game.world.block(x, y, z);
    game.res.facts().get(state).name.to_string()
}

fn ground_below(game: &crate::game::Game<'_>, x: i32, y: i32, z: i32) -> i32 {
    let mut y = y - 1;
    while y > -64 {
        if is_soil_name(&block_name(game, x, y, z)) {
            return y;
        }
        y -= 1;
    }
    y
}

fn pad_contains_dispenser_adjacent(
    game: &crate::game::Game<'_>,
    x: i32,
    z: i32,
    ground_y: i32,
) -> bool {
    for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        let adj = block_name(game, x + dx, ground_y + 1, z + dz);
        if is_dispenser_name(&adj) {
            return true;
        }
        let adj2 = block_name(game, x + dx, ground_y, z + dz);
        if is_dispenser_name(&adj2) {
            return true;
        }
    }
    false
}

fn spruce_farm_tick(game: &mut crate::game::Game<'_>, c: &m::Config) {
    game.left = false;
    game.right = false;
    m::clear_move();
    set_sprint(game, false);

    let Some(eye) = game.eye_position() else {
        return;
    };
    let Some(player) = game.player.as_ref() else {
        return;
    };
    let feet = [player.position.x, player.position.y, player.position.z];
    let items = game.res.items();

    // --- Timber 3 axe requirement ---
    let axe = find_axe(game);
    let Some((axe_slot, axe_stack)) = axe else {
        game.native_chat("ArgusBot: Axe required for spruce farm.");
        m::set_started(false);
        reset_state(game);
        return;
    };
    // --- Durability auto-stop (20%) ---
    let max_dmg = items
        .get(&axe_stack.item)
        .map_or(0, |i| i.max_damage as i32);
    let dmg = axe_stack.damage as i32;
    if max_dmg > 0 {
        let remaining = max_dmg - dmg;
        if remaining <= max_dmg * 20 / 100 {
            game.native_chat("ArgusBot: Axe durability low (20%), stopping.");
            m::set_started(false);
            reset_state(game);
            return;
        }
    }
    // --- Stop if any player is hidden, admin, or nearby ---
    for mob in game.mobs.iter() {
        if !mob.alive() || mob.kind.category != "player" {
            continue;
        }
        let dx = mob.position.x - eye[0];
        let dy = mob.position.y + 1.0 - eye[1];
        let dz = mob.position.z - eye[2];
        if dx * dx + dy * dy + dz * dz <= 16.0 {
            game.native_chat("ArgusBot: Player nearby, stopping spruce farm.");
            m::set_started(false);
            reset_state(game);
            return;
        }
    }

    // --- 2x2 pad anchoring (crosshair first, dispenser-adjacent always last) ---
    let mut pad = m::SPRUCE_PAD.lock().unwrap_or_else(|e| e.into_inner());
    if pad.is_none() {
        let (yaw, pitch) = (game.yaw, game.pitch);
        let dir: [f64; 3] = [
            -(yaw.to_radians() as f64).sin() * (pitch.to_radians() as f64).cos(),
            -(pitch.to_radians() as f64).sin(),
            (yaw.to_radians() as f64).cos() * (pitch.to_radians() as f64).cos(),
        ];
        if let Some(hit) = game.clip_ray_fluids(eye, dir, 4.5, false) {
            let hx = hit.pos[0];
            let hy = hit.pos[1];
            let hz = hit.pos[2];
            let hit_name = block_name(game, hx, hy, hz);
            let mut ground_y = hy;
            if is_soil_name(&hit_name) {
                ground_y = hy;
            } else if is_spruce_wood(&hit_name) {
                ground_y = ground_below(game, hx, hy, hz);
            } else {
                ground_y = ground_below(game, hx, hy, hz);
            }
            let first = [hx, hz];
            // Build candidate 2x2 around first ground block
            let mut pad_cols: Vec<[i32; 2]> = Vec::new();
            for dx in -1..=1 {
                for dz in -1..=1 {
                    let (x, z) = (first[0] + dx, first[1] + dz);
                    if is_soil_name(&block_name(game, x, ground_y, z)) {
                        pad_cols.push([x, z]);
                    }
                }
            }
            // Need a 2x2 containing first
            let found_2x2 = pad_cols.iter().any(|p| p[0] == first[0] && p[1] == first[1])
                && pad_cols.len() >= 4;
            if found_2x2 {
                // Order: first at slot 0, dispenser-adjacent always last
                let mut ordered: Vec<[i32; 2]> = vec![first];
                let mut rest: Vec<[i32; 2]> = Vec::new();
                for p in &pad_cols {
                    if p[0] == first[0] && p[1] == first[1] {
                        continue;
                    }
                    rest.push(*p);
                }
                let disp_idx = rest.iter().position(|p| {
                    pad_contains_dispenser_adjacent(game, p[0], p[1], ground_y)
                });
                let mut non_disp: Vec<[i32; 2]> = Vec::new();
                let mut disp: Option<[i32; 2]> = None;
                for (i, p) in rest.iter().enumerate() {
                    if Some(i) == disp_idx {
                        disp = Some(*p);
                    } else {
                        non_disp.push(*p);
                    }
                }
                let non_disp_len = non_disp.len();
                ordered.extend(non_disp.into_iter().take(2));
                if let Some(d) = disp {
                    ordered.push(d);
                } else if non_disp_len > 2 {
                    // non_disp was moved, but we know there are at least 3 elements;
                    // use the first rest element that's not the dispenser
                    ordered.push(rest[2]);
                }
                while ordered.len() < 4 {
                    ordered.push([0, 0]);
                }
                let ordered_arr: [[i32; 2]; 4] = [
                    ordered[0],
                    ordered[1],
                    ordered[2],
                    ordered[3],
                ];
                *pad = Some(ordered_arr);
                *m::SPRUCE_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = 0;
                *m::SPRUCE_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
            }
        }
        drop(pad);
        return;
    }
    drop(pad);

    let slots = *m::SPRUCE_PAD.lock().unwrap_or_else(|e| e.into_inner()).as_ref().unwrap();

    let ground_y = ground_below(game, slots[0][0], 255, slots[0][1]);

    // --- State machine ---
    let mut slot = *m::SPRUCE_SLOT.lock().unwrap_or_else(|e| e.into_inner());

    // Chop phase: clear logs above pad
    let mut log_found = false;
    let mut lowest_log: Option<[f64; 3]> = None;
    for &[x, z] in &slots {
        if x == 0 && z == 0 {
            continue;
        }
        for y in (ground_y + 1)..=(ground_y + 4) {
            let name = block_name(game, x, y, z);
            if is_spruce_wood(&name) {
                log_found = true;
                let c = [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5];
                if lowest_log.is_none_or(|l| c[1] < l[1]) {
                    lowest_log = Some(c);
                }
            }
        }
    }

    if !log_found {
        // All logs cleared — reset slot so replanting starts from slot 0
        *m::SPRUCE_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    }

    if log_found {
        // Select axe
        if axe_slot >= 0 {
            game.selected = axe_slot as usize;
            crate::game::remote::kit_argusbot_remote::sync_carried(game);
        }
        // Smoothly aim at lowest visible log
        if let Some(log) = lowest_log {
            if block_visible(game, eye, log, [log[0] as i32, log[1] as i32, log[2] as i32]) {
                let (yaw, pitch) = (game.yaw, game.pitch);
                let dyaw = wrap_yaw(log[0].atan2(log[2]).to_degrees() as f32 - yaw);
                let turn_step = 25.0;
                game.yaw += if dyaw.abs() > turn_step {
                    dyaw.signum() * turn_step
                } else {
                    dyaw
                };
                let dpitch = (-((log[1] - eye[1]).abs()).atan2(((log[0] - eye[0]).powi(2) + (log[2] - eye[2]).powi(2)).sqrt()) as f32) - pitch;
                game.pitch += if dpitch.abs() > turn_step {
                    dpitch.signum() * turn_step
                } else {
                    dpitch
                };
                m::note_rotation(game.yaw, game.pitch);
                // Hold left only when crosshair hits a log within reach
                let (fyaw, fpitch) = (game.yaw.to_radians(), game.pitch.to_radians());
                let fdir: [f64; 3] = [
                    -(fyaw as f64).sin() * (fpitch as f64).cos(),
                    -(fpitch as f64).sin(),
                    (fyaw as f64).cos() * (fpitch as f64).cos(),
                ];
                if let Some(hit) = game.clip_ray_fluids(eye, fdir, 4.2, false) {
                    let hname = block_name(game, hit.pos[0], hit.pos[1], hit.pos[2]);
                    if is_spruce_wood(&hname) {
                        game.left = true;
                        m::note_interaction();
                    }
                }
            }
        }
        return;
    }

    // Replant phase: plant saplings in empty slots
    if slot < 4 {
        let [sx, sz] = slots[slot as usize];
        let top_name = block_name(game, sx, ground_y + 1, sz);
        let soil_name = block_name(game, sx, ground_y, sz);
        if !is_spruce_sapling_name(&top_name) {
            // Break leaves if present
            if top_name == "minecraft:spruce_leaves" {
                // Select axe and break
                if axe_slot >= 0 {
                    game.selected = axe_slot as usize;
                    crate::game::remote::kit_argusbot_remote::sync_carried(game);
                }
                let c = [sx as f64 + 0.5, ground_y as f64 + 1.5, sz as f64 + 0.5];
                let (fyaw, fpitch) = (game.yaw.to_radians(), game.pitch.to_radians());
                let fdir: [f64; 3] = [
                    -(fyaw as f64).sin() * (fpitch as f64).cos(),
                    -(fpitch as f64).sin(),
                    (fyaw as f64).cos() * (fpitch as f64).cos(),
                ];
                if let Some(hit) = game.clip_ray_fluids(eye, fdir, 4.2, false) {
                    let hname = block_name(game, hit.pos[0], hit.pos[1], hit.pos[2]);
                    if hname == "minecraft:spruce_leaves" {
                        game.left = true;
                        m::note_interaction();
                    }
                }
                return;
            }
            // Ensure sapling available
            let sapling = find_sapling(game);
            let sap_slot = sapling.map(|(s, _)| s);
            if sap_slot.is_none() {
                game.native_chat("ArgusBot: Out of spruce saplings, stopping.");
                m::set_started(false);
                reset_state(game);
                return;
            }
            // Never place slots[3] unless slots[0..3] have saplings
            if slot == 3 {
                let mut all_planted = true;
                for i in 0..3 {
                    let [x, z] = slots[i];
                    if !is_spruce_sapling_name(&block_name(game, x, ground_y + 1, z)) {
                        all_planted = false;
                        break;
                    }
                }
                if !all_planted {
                    return;
                }
            }
            // Select sapling
            match sap_slot {
                Some(-2) => {} // offhand
                Some(s) => {
                    game.selected = s as usize;
                    crate::game::remote::kit_argusbot_remote::sync_carried(game);
                }
                None => return,
            }
            // Smoothly aim at top center
            let target = [sx as f64 + 0.5, ground_y as f64 + 1.0, sz as f64 + 0.5];
            let (fyaw, fpitch) = (game.yaw.to_radians(), game.pitch.to_radians());
            let fdir: [f64; 3] = [
                -(fyaw as f64).sin() * (fpitch as f64).cos(),
                -(fpitch as f64).sin(),
                (fyaw as f64).cos() * (fpitch as f64).cos(),
            ];
            if let Some(hit) = game.clip_ray_fluids(eye, fdir, 4.2, false) {
                if hit.pos[0] == sx && hit.pos[1] == ground_y && hit.pos[2] == sz {
                    let cd = *m::SPRUCE_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
                    if cd <= 0 {
                        game.right = true;
                        m::note_interaction();
                        *m::SPRUCE_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) =
                            m::jitter(3, 1);
                    }
                }
            }
            // Smooth rotation toward target
            let dx = target[0] - eye[0];
            let dy = target[1] - eye[1];
            let dz = target[2] - eye[2];
            let horizontal = (dx * dx + dz * dz).sqrt();
            if horizontal > 1.0e-6 || dy.abs() > 1.0e-6 {
                let tyaw = (-dx).atan2(dz).to_degrees() as f32;
                let tpitch = (-dy).atan2(horizontal).to_degrees() as f32;
                let dyaw = wrap_yaw(tyaw - game.yaw);
                let turn_step = 25.0;
                game.yaw += if dyaw.abs() > turn_step {
                    dyaw.signum() * turn_step
                } else {
                    dyaw
                };
                let dpitch = tpitch - game.pitch;
                game.pitch += if dpitch.abs() > turn_step {
                    dpitch.signum() * turn_step
                } else {
                    dpitch
                };
                m::note_rotation(game.yaw, game.pitch);
            }
            return;
        }
        // Slot has sapling, advance
        *m::SPRUCE_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = slot + 1;
        *m::SPRUCE_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        return;
    }

    // Wait phase: all 4 planted, rest aim on slot 0
    *m::SPRUCE_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    let target = [
        slots[0][0] as f64 + 0.5,
        ground_y as f64 + 1.5,
        slots[0][1] as f64 + 0.5,
    ];
    let dx = target[0] - eye[0];
    let dy = target[1] - eye[1];
    let dz = target[2] - eye[2];
    let horizontal = (dx * dx + dz * dz).sqrt();
    if horizontal > 1.0e-6 || dy.abs() > 1.0e-6 {
        let tyaw = (-dx).atan2(dz).to_degrees() as f32;
        let tpitch = (-dy).atan2(horizontal).to_degrees() as f32;
        let dyaw = wrap_yaw(tyaw - game.yaw);
        let turn_step = 25.0;
        game.yaw += if dyaw.abs() > turn_step {
            dyaw.signum() * turn_step
        } else {
            dyaw
        };
        let dpitch = tpitch - game.pitch;
        game.pitch += if dpitch.abs() > turn_step {
            dpitch.signum() * turn_step
        } else {
            dpitch
        };
        m::note_rotation(game.yaw, game.pitch);
    }
}

fn reset_spruce_state() {
    *m::SPRUCE_PAD.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *m::SPRUCE_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *m::SPRUCE_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
}

fn farm(game: &mut crate::game::Game<'_>, c: &m::Config) {
    auto_sell_tick(game, c);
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
    let (bx, by, bz) = (px.floor() as i32, (py + 0.25).floor() as i32, pz.floor() as i32);
    if gourd_lane_tick(game, c) {
        return;
    }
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
        return;
    };
    *FARM_CLEAR.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    aim_at(game, target);
    if dist <= 3.0 {
        let block = [
            target[0].floor() as i32,
            target[1].floor() as i32,
            target[2].floor() as i32,
        ];
        if block_visible(game, eye, target, block) {
            game.left = true;
            m::note_interaction();
        } else {
            game.left = false;
        }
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
    let supported = facts.full_collision
        || facts.name.ends_with("_slab")
        || facts.name.as_ref() == "minecraft:farmland"
        || facts.name.as_ref() == "minecraft:dirt_path";
    if !supported || facts.fluid_level > 0 {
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
    let feet = (py + 0.25).floor() as i32;
    let yaw = f64::from(game.yaw).to_radians();
    let (dirx, dirz) = (-yaw.sin(), yaw.cos());
    let tx = (px + dirx * 1.2).floor() as i32;
    let tz = (pz + dirz * 1.2).floor() as i32;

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
            game.yaw += 90.0;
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
    let by = (py + 0.25).floor() as i32;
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
    game.yaw += wrap_yaw(angle.to_degrees() as f32 - game.yaw);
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
    let below = game.world.block(nx.floor() as i32, (py + 0.25).floor() as i32 - 1, nz.floor() as i32);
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
fn nearest_warden(game: &crate::game::Game<'_>, max_dist: f64) -> Option<[f64; 3]> {
    let eye = game.eye_position()?;
    let mut best: Option<([f64; 3], f64)> = None;
    for mob in &game.mobs {
        if !mob.alive() || !mob.kind.id.ends_with("warden") {
            continue;
        }
        let centre = mob.bounds().center();
        let target = [centre.x, centre.y, centre.z];
        let d = ((target[0] - eye[0]).powi(2)
            + (target[1] - eye[1]).powi(2)
            + (target[2] - eye[2]).powi(2))
        .sqrt();
        if d <= max_dist && best.is_none_or(|(_, bd)| d < bd) {
            best = Some((target, d));
        }
    }
    best.map(|(target, _)| target)
}

fn warden_tick(game: &mut crate::game::Game<'_>, c: &m::Config) {
    game.left = false;
    m::clear_move();
    let mut teleport = false;
    let mut swing_at = 0;
    let mut attack_target: Option<(usize, [f64; 3], f64)> = None;
    let mut look = false;
    {
        let mut s = WARDEN_STATE.lock().unwrap_or_else(|e| e.into_inner());
        if s.0 == 0 {
            s.1 = m::warden_wait(c.warden_wait_preset);
            s.0 = 1;
            s.2 = 0;
            s.3 = 0;
            s.4 = 0;
            *WARDEN_ARRIVAL.lock().unwrap_or_else(|e| e.into_inner()) = (0, false);
            *WARDEN_POS.lock().unwrap_or_else(|e| e.into_inner()) = (0.0, 0.0, 0);
            *WARDEN_BACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
            m::debug_log(c, &format!("WARDEN waiting {}t", s.1));
        }
        s.3 += 1;
        {
            let mut cd = WARDEN_BACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
            if *cd > 0 {
                *cd -= 1;
            }
        }
        match s.0 {
            1 => {
                s.1 -= 1;
                if s.1 <= 0 {
                    s.0 = 2;
                    s.1 = 100;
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
                look = true;
                let (left, ticks) = {
                    let mut a = WARDEN_ARRIVAL.lock().unwrap_or_else(|e| e.into_inner());
                    a.0 -= 1;
                    (a.1, a.0)
                };
                if ticks <= 0 {
                    s.0 = 6;
                    s.1 = 20 + (m::rng_next() % 81) as i32;
                } else {
                    let mut side = if left { 1.0 } else { -1.0 };
                    let mut safe = false;
                    if let Some(feet) = game
                        .player
                        .as_ref()
                        .map(|p| [p.position.x, p.position.y, p.position.z])
                    {
                        let (_, left_axis) = yaw_axes(game.yaw);
                        let first = [
                            feet[0] + left_axis[0] * f64::from(side) * 1.2,
                            feet[1],
                            feet[2] + left_axis[1] * f64::from(side) * 1.2,
                        ];
                        safe = safe_stand(game, first);
                        if !safe {
                            let second = [
                                feet[0] - left_axis[0] * f64::from(side) * 1.2,
                                feet[1],
                                feet[2] - left_axis[1] * f64::from(side) * 1.2,
                            ];
                            if safe_stand(game, second) {
                                side = -side;
                                safe = true;
                            }
                        }
                    }
                    if safe {
                        m::set_move(0.0, side, false, false);
                    } else {
                        m::clear_move();
                    }
                }
            }
            6 => {
                s.1 -= 1;
                look = true;
                if s.1 <= 0 {
                    s.0 = 3;
                    s.4 = 0;
                }
            }
            3 => {
                let eye = game.eye_position().unwrap_or([0.0; 3]);
                look = true;
                let mut best: Option<(usize, [f64; 3], f64, f32, f32)> = None;
                for (index, mob) in game.mobs.iter().enumerate() {
                    if !mob.alive() || !mob.kind.id.ends_with("warden") {
                        continue;
                    }
                    let max_health = if mob.kind.max_health > 1.0 {
                        mob.kind.max_health
                    } else {
                        500.0
                    };
                    let weakened = mob.health <= max_health * 0.5;
                    let centre = mob.bounds().center();
                    let target = [centre.x, centre.y, centre.z];
                    let d = ((target[0] - eye[0]).powi(2)
                        + (target[1] - eye[1]).powi(2)
                        + (target[2] - eye[2]).powi(2))
                    .sqrt();
                    if c.debug && s.3 % 40 == 0 && d <= 16.0 {
                        m::debug_log(
                            c,
                            &format!(
                                "WARDEN seen id={} dist={:.1} hp={:.1}/{:.1} weakened={weakened}",
                                mob.id, d, mob.health, max_health
                            ),
                        );
                    }
                    if d <= 2.9 && best.is_none_or(|(_, _, bd, _, _)| d < bd) {
                        best = Some((index, target, d, mob.health, max_health));
                    }
                }
                if let Some((index, target, dist, hp, max_hp)) = best {
                    s.4 = 0;
                    let on_ground = game
                        .player
                        .as_ref()
                        .is_some_and(|p| p.ground.on_ground && !p.sprinting);
                    let using = game.using.is_some();
                    let charge = game.hand_strength.scale(0.0, game.main_hand_attack_speed());
                    let cd_ok = s.3 >= s.2;
                    if on_ground && !using && dist <= 2.9 && cd_ok && charge >= 0.95 {
                        attack_target = Some((index, target, dist));
                        swing_at = s.3 + 38;
                    } else if c.debug && s.3 % 20 == 0 {
                        m::debug_log(
                            c,
                            &format!(
                                "WARDEN gate dist={:.1} hp={hp:.1}/{max_hp:.1} ground={on_ground} using={using} cd={cd_ok} charge={charge:.2}",
                                dist
                            ),
                        );
                    }
                } else {
                    let mut approaching = false;
                    if let Some(p) = game.player.as_ref() {
                        if p.ground.on_ground && game.using.is_none() {
                            if let (Some(eye), Some(w)) =
                                (game.eye_position(), nearest_warden(game, 16.0))
                            {
                                let d = ((w[0] - eye[0]).powi(2)
                                    + (w[1] - eye[1]).powi(2)
                                    + (w[2] - eye[2]).powi(2))
                                .sqrt();
                                let feet = [p.position.x, p.position.y, p.position.z];
                                let yaw = f64::from(game.yaw).to_radians();
                                let ahead = [
                                    feet[0] - yaw.sin() * 1.2,
                                    feet[1],
                                    feet[2] + yaw.cos() * 1.2,
                                ];
                                if d > 2.9 && d <= 16.0 && safe_stand(game, ahead) {
                                    m::set_move(1.0, 0.0, false, false);
                                    approaching = true;
                                }
                                s.4 = 0;
                            }
                        }
                    }
                    if !approaching {
                        s.4 += 1;
                        if s.4 >= 60 {
                            s.0 = 4;
                            s.1 = 20 + (m::rng_next() % 41) as i32;
                        }
                    }
                }
            }
            4 => {
                s.1 -= 1;
                if s.1 <= 0 {
                    s.0 = 0;
                    teleport = true;
                    m::debug_log(c, "WARDEN complete; looping");
                }
            }
            _ => {}
        }

    }
    if look && attack_target.is_none() {
        if let Some(target) = nearest_warden(game, 16.0) {
            aim_at(game, target);
        }
    }
    if teleport {
        let mut cd = WARDEN_BACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
        if *cd == 0 {
            *cd = 100;
            game.click_command("back");
            m::debug_log(c, "WARDEN /back");
        }
    }
    if let Some((index, target, _)) = attack_target {
        aim_at(game, target);
        if send_attack(game, index, c, false, false, -1) {
            if let Ok(mut s) = WARDEN_STATE.lock() {
                s.2 = swing_at;
            }
            m::note_attack();
            m::note_interaction();
            m::debug_log(c, &format!("WARDEN swing index={index}"));
        } else if c.debug && game.world.game_time % 20 == 0 {
            m::debug_log(c, "WARDEN attack rejected: no clear hit");
        }
    }
}







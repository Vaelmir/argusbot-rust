//! ArgusBot: client-side farming bot for Horizon.
//!
//! The bot's logic lives in the game modules the package declares (`[native.module]`); this
//! crate root registers what the game needs to know about it: its settings page, Controls
//! bindings, and the empty listeners that keep the hook functions our mixins patch on the
//! call path. The settings keys are the ones `kit_argusbot::Config` reads and writes.
use mod_api::{
    self, ClientAttackTargetEvent, ClientHost, Flow, Hooks, KeyRegistration, MovementInputEvent,
    Registrar, RegistrationContext, ScreenRenderPostEvent, SettingSpec,
};

#[derive(Default)]
struct Mod;

/// Controls bindings, as the bot reads them: name, what it does, its default key.
const KEYS: [[&str; 3]; 3] = [
    ["hud", "Show or hide the HUD", "key.keyboard.u"],
    ["menu", "Show status and commands", "key.keyboard.m"],
    ["start", "Start or stop ArgusBot", "key.keyboard.b"],
];

/// Every setting the bot keeps, with its kind and default. `kit_argusbot::Config` reads each
/// by these keys; the game draws the page in Options > Mods.
fn settings() -> Vec<SettingSpec> {
    vec![
        SettingSpec::toggle("enabled", "Mod enabled", true),
        SettingSpec::toggle("hud", "HUD", true),
        SettingSpec::toggle("notify", "Notifications", true),
        SettingSpec::toggle("auto_eat", "Auto eat", true),
        SettingSpec::range("eat_below", "Eat below hunger", 0.0, 20.0, 1.0, 14.0),
        SettingSpec::toggle("auto_farm", "Auto farm", false),
        SettingSpec::toggle("idle_mode", "Idle mode", false),
        SettingSpec::toggle("mine_skyblock", "Skyblock miner", false),
        SettingSpec::toggle("mine_survival", "Survival miner", false),
        SettingSpec::toggle("fight_mobs", "Fight mobs", false),
        SettingSpec::toggle("warden_task", "Warden task", false),
        SettingSpec::choice(
            "warden_wait_preset",
            "Warden wait",
            ["Run 1", "Run 2", "Run 3", "Run 4"],
            1,
        ),
        SettingSpec::toggle("aim_assist", "Aim assist", false),
        SettingSpec::toggle("debug", "Debug log", false),
        SettingSpec::toggle("spruce_farm", "Spruce farm", false),
        SettingSpec::toggle("auto_sell", "Auto sell", true),
        SettingSpec::toggle("smart_weapon", "Smart weapon", true),
        SettingSpec::toggle("has_home", "Home saved", false),
        SettingSpec::range("home_x", "Home X", -30_000_000.0, 30_000_000.0, 0.01, 0.0),
        SettingSpec::range("home_y", "Home Y", -64.0, 320.0, 0.01, 0.0),
        SettingSpec::range("home_z", "Home Z", -30_000_000.0, 30_000_000.0, 0.01, 0.0),
    ]
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for setting in settings() {
            let _ = registrar.register_setting(setting);
        }
        for [name, _, default] in KEYS {
            registrar.register_key_mapping(KeyRegistration::new(name, default));
        }
    }

    // The game calls a hook's function only when some mod listens to it. These listeners do
    // nothing themselves: they keep `movement_input`, `client_attack_target` and
    // `screen_render_post` on the call path, where our mixins (the bot's movement, its attack
    // tracking and its menu) run at the head of each function.
    fn movement_input(&self, _: &dyn ClientHost, _: &mut MovementInputEvent) {}
    fn client_attack_target(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientAttackTargetEvent<'_>,
    ) -> Flow {
        Flow::Continue
    }
    fn screen_render_post(&self, _: &dyn ClientHost, _: &mut ScreenRenderPostEvent<'_>) {}
}

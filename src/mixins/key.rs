// Keys: U shows/hides the HUD, B starts or stops the bot.

fn argusbot_key(game: &mut crate::game::Game<'_>, key: &str, action: mod_api::KeyAction) {
    use crate::game::kit_argusbot as m;
    let pressed = matches!(action, mod_api::KeyAction::Press);
    let cfg = m::current();
    if cfg.debug {
        m::debug_log(&cfg, &format!("KEY {key} pressed={pressed}"));
    }
    if !game.on(m::ID) {
        return;
    }
    for [name, _, default] in m::KEYS {
        if key != game.mod_key(m::ID, name).map(|(key, _)| key).unwrap_or_else(|| default.to_string()) {
            continue;
        }
        if !pressed {
            continue;
        }
        if *name == "menu" {
            if game.mod_screen() == Some(m::ID) {
                game.mod_screen_close(m::ID);
            } else if game.playing() {
                game.mod_screen_open(m::ID);
            }
            continue;
        }
        if !game.playing() {
            continue;
        }
        match *name {
            "hud" => {
                let c = m::update_config(|c| c.hud = !c.hud);
                game.set_setting(m::ID, "hud", if c.hud { "true" } else { "false" });
                game.native_chat(if c.hud { "ArgusBot HUD shown" } else { "ArgusBot HUD hidden" });
            }
            "start" => {
                if !m::start_key_ready(game.world.game_time) {
                    continue;
                }
                let c = m::ensure_config(|k| game.setting(m::ID, k));
                if !c.enabled {
                    game.native_chat("ArgusBot is disabled in Options > Mods.");
                    continue;
                }
                let on = !m::started();
                m::set_home_mode(false);
                if on {
                    m::reset_stats();
                }
                m::set_started(on);
                m::set_task("idle");
                if !on {
                    crate::game::kit_argusbot_game::reset_state(game);
                }
                game.native_chat(if on {
                    "ArgusBot started"
                } else {
                    "ArgusBot stopped"
                });
                if game.mod_screen() == Some(m::ID) {
                    game.mod_screen_close(m::ID);
                }
            }
            _ => {}
        }
    }
}

// /ab: status, start/stop, feature toggles and the auto-eat threshold.
fn argusbot_command(game: &mut crate::game::Game<'_>, command: &str, ran: &mut bool) {
    use crate::game::kit_argusbot as m;
    if !game.on(m::ID) {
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
    let mut c = m::ensure_config(|k| game.setting(m::ID, k));
    if args.as_slice() == ["sethome"] {
        if let Some(p) = game.native_player() {
            c.has_home = true;
            c.home = [p.x, p.y, p.z];
            m::update_config(|live| *live = c.clone());
            m::store_settings(&c, |k, v| game.set_setting(m::ID, k, v));
            game.native_chat(&format!("Home set to {:.1} {:.1} {:.1}", p.x, p.y, p.z));
        }
        return;
    }
    if args.as_slice() == ["swing"] {
        let before = game.swing.ticks;
        game.swing_arm();
        let line = format!(
            "ArgusBot swing: before={} after={} anim={:.2} started={}",
            before, game.swing.ticks, game.swing.animation, game.swings_started
        );
        game.native_chat(&line);
        return;
    }
    if args.as_slice() == ["sell"] {
        game.click_command("sellall inventory");
        game.native_chat("ArgusBot: /sellall inventory sent");
        return;
    }
    let result = m::apply_command(&mut c, &args);
    if args.as_slice() == ["stop"] {
        crate::game::kit_argusbot_game::reset_state(game);
    }
    m::update_config(|live| *live = c.clone());
    m::store_settings(&c, |k, v| game.set_setting(m::ID, k, v));
    match result {
        Ok(line) => game.native_chat(&line),
        Err(line) => game.native_chat(&line),
    }
}

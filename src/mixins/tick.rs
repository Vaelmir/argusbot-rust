// Per-tick: load settings, track hunger, and run AutoEat while the bot is started.
fn argusbot_tick(game: &mut crate::game::Game<'_>) {
    use crate::game::kit_argusbot as m;
    if !game.native_window() {
        return;
    }
    // Back in the world: re-read settings the game's own page may have changed.
    m::refresh_after_screen(game);
    if !game.on(m::ID) {
        if m::started() || m::eat_state().1 {
            m::set_started(false);
            m::set_task("idle");
            crate::game::kit_argusbot_game::reset_state(game);
        }
        return;
    }
    let c = m::ensure_config(|k| game.setting(m::ID, k));
    if game.native_player().is_none() {
        crate::game::kit_argusbot_game::reset_state(game);
        m::on_join();
        return;
    }
    if c.debug && game.swing.current.is_some() {
        m::debug_log(
            &c,
            &format!(
                "SWINGTICK ticks={} anim={:.2} hand={:?}",
                game.swing.ticks,
                game.swing.animation,
                game.swing.current.map(|s| s.hand)
            ),
        );
    }
    if m::menu_dirty() {
        let c = m::current();
        m::store_settings(&c, |k, v| game.set_setting(m::ID, k, v));
        m::clear_menu_dirty();
    }
    crate::game::kit_argusbot_game::auto_eat_tick(game, &c);
    crate::game::kit_argusbot_game::bot_tick(game, &c);
    crate::game::kit_argusbot_game::record_session(game);
}

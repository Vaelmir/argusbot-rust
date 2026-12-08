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

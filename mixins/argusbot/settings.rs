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

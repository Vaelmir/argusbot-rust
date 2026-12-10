// Records the target id of an attack that actually left for the server.
// Runs at HEAD of `native_client_attack_target`; the hook's target list holds the
// entities the crosshair attack would hit. The first one is what the bot reports.
fn argusbot_client_attack(
    game: &mut crate::game::Game<'_>,
    targets: &mut Vec<mod_api::EntityRef>,
    _canceled: &mut bool,
) {
    use crate::game::kit_argusbot as m;
    if !game.on(m::ID) {
        return;
    }
    if let Some(target) = targets.first() {
        m::note_client_attack(target.id(), false);
    }
}

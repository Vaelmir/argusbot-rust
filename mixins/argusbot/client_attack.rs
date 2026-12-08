// Records the target id of an attack that actually left for the server.
fn argusbot_client_attack(game: &mut crate::game::Game<'_>, target: u32, player: bool) {
    use crate::game::kit_argusbot as m;
    if !game.native_on(m::ID) {
        return;
    }
    m::note_client_attack(target, player);
}

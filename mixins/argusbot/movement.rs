// Applies ArgusBot's movement intent while it is running; otherwise vanilla input is untouched.
fn argusbot_movement(
    game: &crate::game::Game<'_>,
    forward: &mut f32,
    strafe: &mut f32,
    jump: &mut bool,
    sneak: &mut bool,
) {
    use crate::game::kit_argusbot as m;
    if !game.native_on(m::ID) || !m::started() {
        return;
    }
    let c = m::current();
    if !c.enabled {
        return;
    }
    let task = m::task();
    if task == "idle" || (task == "home" && !m::home_mode()) {
        return;
    }
    let mi = m::move_intent();
    *forward = mi.forward;
    *strafe = mi.strafe;
    *jump = mi.jump;
    *sneak = mi.sneak;
    m::note_movement(mi.forward.abs() > 0.01 || mi.strafe.abs() > 0.01 || mi.jump);
}

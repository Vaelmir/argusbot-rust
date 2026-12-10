// The HUD status box: version, running state, task, hunger and position.
// Runs at HEAD of `native_render_gui_post`, the function the typed `render_gui_post` hook
// fires from: the game is `&self` there, and `batch`/`corners` are the hook's drawing context.
fn argusbot_hud(
    game: &crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    corners: &mut horizon_client::extras_hud::Corners,
) {
    use crate::game::kit_argusbot as m;
    if !game.on(m::ID) {
        return;
    }
    let c = m::ensure_config(|k| game.setting(m::ID, k));
    if !c.hud {
        return;
    }
    use horizon_client::extras::Corner;
    let corner = [Corner::TopLeft, Corner::TopRight, Corner::BottomLeft, Corner::BottomRight][m::HUD_CORNER];
    if !game.native_corner_shown(corner) {
        return;
    }
    let pos = game.native_player().map(|p| (p.x, p.y, p.z));
    let env = crate::game::kit_argusbot_game::environment(); let lines = m::hud_lines(&c, pos, env);
    let w = lines
        .iter()
        .map(|l| game.native_text_width(batch, l))
        .fold(0.0, f32::max)
        + 4.0;
    let h = 10.0 * lines.len() as f32 + 2.0;
    let (x, y) = corners.place(corner, w, h);
    if m::HUD_BACKGROUND != 0 {
        game.native_fill(batch, [x, y, w, h], m::HUD_BACKGROUND);
    }
    for (i, line) in lines.iter().enumerate() {
        game.native_text(batch, line, [x + 2.0, y + 2.0 + 10.0 * i as f32], m::HUD_INK, true);
    }
}

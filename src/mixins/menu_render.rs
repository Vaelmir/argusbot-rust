// Draws the ArgusBot menu over its own mod screen.
// Runs at HEAD of `native_screen_render_post`; `screen` is the hook's `ScreenView`.
fn argusbot_menu_render(
    game: &crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    screen: &mod_api::ScreenView<'_>,
) {
    use crate::game::kit_argusbot as m;
    if !game.on(m::ID) || game.mod_screen() != Some(m::ID) {
        return;
    }
    let c = m::current();
    let (ox, oy) = m::menu_origin(screen.rect);
    let (w, h) = (m::MENU_W, m::MENU_H);
    game.native_fill(batch, [ox, oy, w, h], 0xE010_1010);
    game.native_fill(batch, [ox, oy, w, 1.0], 0xFF40_4040);
    game.native_fill(batch, [ox, oy + h - 1.0, w, 1.0], 0xFF40_4040);
    game.native_fill(batch, [ox, oy, 1.0, h], 0xFF40_4040);
    game.native_fill(batch, [ox + w - 1.0, oy, 1.0, h], 0xFF40_4040);
    game.native_fill(batch, [ox, oy, w, 22.0], 0xE024_2424);
    game.native_text(
        batch,
        &format!("ArgusBot {}", m::VERSION),
        [ox + 8.0, oy + 7.0],
        0xFFFF_D700,
        true,
    );
    game.native_fill(
        batch,
        [ox + m::MENU_PAD + m::MENU_COL_W - 4.0, oy + m::MENU_TOP, 1.0, 9.0 * m::MENU_ROW],
        0xFF38_3838,
    );
    let labels = m::menu_labels(&c);
    let hover = m::menu_hit(screen.rect, screen.mouse);
    for (i, label) in labels.iter().enumerate() {
        let col = i / 9;
        let row = i % 9;
        let x = ox + m::MENU_PAD + col as f32 * m::MENU_COL_W;
        let y = oy + m::MENU_TOP + row as f32 * m::MENU_ROW;
        if hover == Some(i) {
            game.native_fill(batch, [x - 2.0, y - 2.0, m::MENU_COL_W - 6.0, m::MENU_ROW], 0x50_FFFFFF);
        }
        let color = if i == 0 {
            if m::started() { 0xFFFF_7070 } else { 0xFF70_FF70 }
        } else if label.ends_with("ON") {
            0xFF70_FF70
        } else if label.ends_with("OFF") {
            0xFFFF_7070
        } else {
            0xFFE0_E0E0
        };
        game.native_text(batch, label, [x, y], color, true);
    }
    game.native_fill(batch, [ox + 8.0, oy + h - 22.0, w - 16.0, 1.0], 0xFF38_3838);
    game.native_text(
        batch,
        "M or Esc closes  -  click a row to change it",
        [ox + 8.0, oy + h - 16.0],
        0xFFA0_A0A0,
        true,
    );
}

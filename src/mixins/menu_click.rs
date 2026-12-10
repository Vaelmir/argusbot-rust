// Click handling for the ArgusBot menu: a left click on a row activates it.
// Runs at HEAD of `native_screen_mouse_button_pressed_pre`; `screen` is the hook's `ScreenView`.
fn argusbot_menu_click(
    game: &crate::game::Game<'_>,
    screen: &mod_api::ScreenView<'_>,
    button: i32,
    modifiers: u32,
    canceled: &mut bool,
) {
    use crate::game::kit_argusbot as m;
    if !game.on(m::ID) || game.mod_screen() != Some(m::ID) {
        return;
    }
    let _ = modifiers;
    *canceled = true;
    if button != 0 {
        return;
    }
    if let Some(index) = m::menu_hit(screen.rect, screen.mouse) {
        let mut c = m::current();
        m::menu_activate(&mut c, index);
        m::set_config(c);
    }
}

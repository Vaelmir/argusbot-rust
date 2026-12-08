// Click handling for the ArgusBot menu: a left click on a row activates it.
fn argusbot_menu_click(
    game: &crate::game::Game<'_>,
    screen: &NativeScreenView<'_>,
    button: i32,
    modifiers: u32,
    canceled: &mut bool,
) {
    use crate::game::kit_argusbot as m;
    if !game.native_on(m::ID) || game.native_mod_screen() != Some(m::ID) {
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

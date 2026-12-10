// This module lives inside Horizon's game::remote, so it can use the private authoritative attack
// path. It seeds the tick's crosshair result (which remote_start_attack reads) with the bot's target
// and sends Serverbound::Attack.
pub(crate) enum AttackOutcome {
    Sent { instant: bool },
    Rejected,
}

pub(crate) fn attack_seeded(
    game: &mut crate::game::Game<'_>,
    index: usize,
    distance: f64,
    point: [f64; 3],
) -> AttackOutcome {
    use crate::game::kit_argusbot as m;
    let Some(target_id) = game.mobs.get(index).map(|mob| mob.id) else {
        return AttackOutcome::Rejected;
    };
    let spear = game
        .held()
        .and_then(|s| horizon_client::spear::Kinetic::of(&s.item))
        .is_some();
    game.tick_mob = Some(Some((index, distance, point)));
    game.clicks.miss_time = 0;
    m::reset_client_attack();
    let attack_result = game.remote_start_attack();
    let confirmed = m::take_client_attack() == Some(target_id)
        || (spear && attack_result && !game.spectator());
    game.tick_mob = None;
    if confirmed {
        AttackOutcome::Sent {
            instant: attack_result,
        }
    } else {
        AttackOutcome::Rejected
    }
}

/// Sends the carried hotbar slot through MultiPlayerGameMode.ensureHasSentCarriedItem.
pub(crate) fn sync_carried(game: &mut crate::game::Game<'_>) {
    if game.remote.is_some() {
        game.remote_send_carried();
    }
}

/// Starts item use through Horizon's authoritative remote path (main, then off hand).
pub(crate) fn use_remote(game: &mut crate::game::Game<'_>) {
    // The attempt the use key makes on its press; `Held` is the repeat while it stays down.
    game.remote_use(mod_api::InteractionAttempt::Press);
}

/// Releases the active remote use (sends Serverbound action 6).
pub(crate) fn release_remote_use(game: &mut crate::game::Game<'_>) {
    game.release_remote_use();
}
/// Starts a use for the off hand only: sends UseItem(Off) and sets the active use slot to the
/// off-hand, so `used_hand` and the first-person renderer animate the off hand.
pub(crate) fn use_off_hand(game: &mut crate::game::Game<'_>) {
    if game.offhand.is_none() {
        return;
    }
    game.use_delay = 4;
    let sequence = game.next_sequence();
    game.send(horizon_protocol::packets::play::Serverbound::UseItem(
        horizon_protocol::packets::play::UseItem {
            hand: 1,
            sequence,
            yaw: game.yaw,
            pitch: game.pitch,
        },
    ));
    game.with_hand(horizon_client::first_person::Hand::Off, |g| {
        g.start_using_item();
    });
}
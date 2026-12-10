# ArgusBot

Client-side farming bot for Horizon. No licensing, no Discord.

A Horizon native mod by Angkool-Dev, ported to the current native-mod API.

## What it does

- A HUD box in the top left corner (U shows or hides it).
- `/ab`: status, start/stop, task toggles and the eat threshold.
- M opens the bot's own menu; B starts or stops the bot.
- Settings are on the mod's page in Options > Mods.

## Install it

`dist/argusbot-11cd443.hmod` is the ready mod: copy it into
`horizon-native-mods/` of the instance, then enable and build it from the
launcher's Mods page (native mods must be allowed in Settings first).

The package is exact-build only: it pins Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`
(Nightly 2026-12-06) and horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.
It changes the game's own code, so another Horizon build needs a rebuild
against that build.

## Change it

| File | What it is |
|---|---|
| `horizon-mod.toml` | The package: id, version, the pinned build, and which mixin or module goes where |
| `src/lib.rs` | The mod crate root: settings page registration, Controls bindings, and the empty listeners that keep hooked functions on the call path |
| `src/modules/runtime.rs` | The bot core: config, stats, menu, command handling |
| `src/modules/game_side.rs` | The game actions: auto-eat, fight, farm, mining, warden, idle, home |
| `src/modules/remote_attack.rs` | The authoritative remote attack and use paths |
| `src/mixins/*.rs` | One hook each: the file `horizon-mod.toml` injects into a game function |
| `compatibility.json` | The Horizon and horizon-mixins revisions it is made for |

Native mods run with the player's rights and are not sandboxed: only share
mods whose code you know.

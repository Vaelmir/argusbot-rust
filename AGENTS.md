# AGENTS.md

ArgusBot (`argusbot`) is a Horizon native mod made with Horizon Translator's mod kit: a horizon-mixins bundle in
`mixins/argusbot/`, packed as `argusbot.hnmod`. README.md says what each file is.

`horizon-port` below is `java -jar horizon-port.jar` (Horizon Translator's `app` folder has it; on Windows
with the app installed: `"$LOCALAPPDATA/Programs/Horizon Translator/runtime/bin/java.exe" -jar
"$LOCALAPPDATA/Programs/Horizon Translator/app/horizon-port.jar"`). `SRC` is Horizon's source folder.

- **What Horizon offers:** HOOKS.md lists every hook point (with the `[[injection]]` to paste into
  `horizon-mixin.toml`) and every helper, with the hooks API each came in. Make it again for another
  Horizon: `horizon-port hooks --horizon-src SRC --out HOOKS.md` (`--json` for JSON).
- **Logic** goes in `runtime.rs` (the game module `crate::game::kit_argusbot` and this project's library):
  test it with `cargo test`. Each other file is one hook: one function taking its `bindings` in order.
- **Check for real:** `horizon-port compile . --horizon-src SRC` applies the mod to a copy of Horizon and
  compiles it, as the launcher does. Its last line is `RESULT: ok`, `RESULT: failed (...)` or
  `RESULT: not checked`. The first run takes a few GB and several minutes.
- **Pack:** `horizon-port pack . --horizon-src SRC --compile --install` (compile, `cargo test`, pack
  `argusbot.hnmod`, add it to the launcher). Plain `pack` checks against stand-ins for Horizon's helpers
  only, and fails on code that uses the game's own types (`game.player`, `game.items()`...).
- **Don't** run `horizon-port new` on this folder (it starts over), and don't press the launcher's Build or
  pass `--trust-native-code` yourself: building native code is the player's decision.
- In `runtime.rs`: no `//!` comments, `#![...]` attributes, `mod x;` files or `include!`.
- Check `game.native_on(m::ID)` first in every hook. Keep the id; bump `version` in
  `horizon-mixin.toml` and `Cargo.toml` for a new version.

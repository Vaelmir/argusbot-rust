# AGENTS.md

ArgusBot (`argusbot`) is a Horizon native mod in the current native-mod package format:
`horizon-mod.toml` at the root, the mod crate in `src/`, and the game modules the manifest
injects next to the hooks.

- **The pin is exact.** `[native] horizon` in `horizon-mod.toml` must be the build the mod is
  made for, and `mixins` its horizon-mixins revision. A mod that changes game code (mixins,
  modules, internals) loads only on that exact build. Update both when moving to another.
- **Layout:** `src/lib.rs` is the mod crate root (settings and key registration, hook
  listeners). `src/mixins/<row>.rs` is one hook helper, wired by a `[[native.mixin]]` row in
  `horizon-mod.toml`; its bindings name the target function's parameters. `src/modules/<id>.rs`
  is injected into a game file by a `[[native.module]]` row.
- **Settings:** register every key the bot reads or writes with
  `Registrar::register_setting` in `lib.rs`; the game draws the page and keeps the values.
  Toggles are stored as `true`/`false`. Controls bindings go through
  `Registrar::register_key_mapping`.
- **Hook functions can be gated on listeners.** Some game functions (movement input, screen
  render, client attack target) only run when a mod subscribes to their typed hook, so
  `lib.rs` keeps an empty listener for each of those. Removing one silently kills the mixin.
- **Check for real:** compile the package inside the exact Horizon checkout with the
  launcher's own Rust (`cargo check -p horizon-client` after applying the manifest's mixins
  and modules), not only the mod crate. The mod crate alone builds against the SDK with
  `rustc --extern mod_api=<sdk>/runtime/deps/mod_api.dll`.
- **Pack:** a flat zip of the folder, `/`-separated entry names, no BOMs in source files.
- **Don't** edit the launcher or the installed game to make a mod fit; fix the package.

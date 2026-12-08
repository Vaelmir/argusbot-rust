# ArgusBot 0.4.40 correctness audit + full source

Horizon source 9f42064; compiled with horizon-mixins tool e59da90 (0.6.0); artifact pins launcher mixins 5a64af93; hooks API 360.

## 2026-11-19 0.4.40: gourd lane audit fixes

- `pick_gourd_lane` evaluates all four cardinal directions, requires the next cell to be passable (`lane_cell_passable`), scans `k=1..=4` for a wall side, scores walkable length, gourds in columns `0`/`-wall_side`, and yaw alignment.
- `lane_cell_passable` allows pumpkins/melons at feet/head and only rejects real non-gourd barriers or missing/fluid floors. End-of-lane no longer uses `safe_stand`, so a pumpkin in front does not cause a false reversal.
- Aim posture uses `lane_yaw` when the opposite side is also walled, otherwise `lane_yaw + wall_side*25`; pitch 32°. Gourd search checks columns `0` and `-wall_side`, requires `block_visible`, and the left-hold raycast refuses slabs/walls/stems at `y >= by`.
- Wall lean is projected correctly: `lane_wall = [wall_side*fz, -wall_side*fx]`, `desired = lane_fwd + lane_wall*0.45`, projected onto `yaw_axes(game.yaw)`.
- End-of-lane reverses 180° with the same wall if a lane block is behind; otherwise clears and advances `FARM_CLEAR`.

### Verification

- `cargo test`: 9 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.40: `argusbot.hnmod`, 31,088 bytes, SHA-256 `DB6FEA571E1B18B55BBD420C577613E80E21EFDC385956F15CFD4885F9EB5B75`; installed in the offline-20261119-0011 launcher; 0.4.39 kept as `argusbot-0.4.39.hnmod`.
- Source bundle: 14 files, 123,036 bytes.
- **Latest built manifest is 0.4.39**; 0.4.40 is installed but not built.

### NOT TESTED

- Gourd lanes in all four directions, wall-side selection, anti-wall-break raycast, and lane-end reversal; needs Build and a farm test.

## 2026-11-19 0.4.39: gourd lane farming

`farm()` now uses a direction-agnostic lane mode when a pumpkin, melon or pumpkin/melon stem is within 8 m. It falls back to the existing crop logic otherwise.

- `GOURD_LANE` stores `forward [fx, fz]` and `wall_side` (+1 left, -1 right).
- The nearest gourd (or stem) determines a cardinal forward; `barrier_side()` checks 1.2-block left/right at feet and head for walls/slabs/fences (excluding pumpkins/melons) and picks the wall side.
- Lane posture is `lane_yaw + wall_side * 25°` and pitch 32° for a 2-wide lane; a 1-wide lane uses `lane_yaw`. A gourd within 3.5 m ahead overrides with `aim_at`.
- Movement projects `lane_fwd + lane_wall * 0.45` onto `yaw_axes(game.yaw)` and calls `set_move(forward, strafe, false, false)` while holding `game.left = true` and `note_interaction()` continuously.
- At a wall/drop, `game.left` stops, then the lane reverses 180° with the same wall if a lane block exists behind; otherwise the lane clears and `FARM_CLEAR` advances toward home.
- `GOURD_LANE` is cleared in `reset_state` and when `task != "farm"`.

### Verification

- `cargo test`: 9 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.39: `argusbot.hnmod`, 30,143 bytes, SHA-256 `3939D37C8656CE501F63B69A4E2615A17315274FDBFA0CD93A05D167D7BC28CA`; installed in the offline-20261119-0011 launcher; 0.4.38 kept as `argusbot-0.4.38.hnmod`.
- Source bundle: `argusbot_rs_bundle.md`, 14 files, 117,386 bytes.
- **Latest built manifest in that offline install is 0.4.38**; 0.4.39 is installed but not built.

### NOT TESTED

- Gourd lane in each cardinal direction, lane-end reversal, and fallback to crops/home; needs a new Build and a farm test.

## 2026-11-19 0.4.38: Warden side movement guard removed

The 22:20 log is from build **0.4.37**: `ArgusBot started` at 22:17:35, ran until 22:20:26, with `/back` responses at 22:20:02/17. The Warden task is now running, but state 5 did not visibly strafe.

Cause: 0.4.33 added a `too_far` guard in the Warden arrival strafe that cleared movement whenever the nearest warden was more than 4.5 m away. In the Warden chamber the target is often beyond that, so the bot stood still instead of doing the Java side-move.

0.4.38 removes the distance guard. State 5 strafes whenever the 1.2-block side position is safe, matching the Java ArgusBot; if both sides are blocked it holds. The 100-tick post-`/back` hold and the rest of the Warden state machine are unchanged.

### Verification

- `cargo test`: 9 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.38: `argusbot.hnmod`, 28,728 bytes, SHA-256 `6BAC48633F72C04BB918F9A04269838365A4D49A92DA9D9B16F0DA86FAE7B934`; installed in the offline-20261119-0011 launcher; 0.4.37 kept as `argusbot-0.4.37.hnmod`.
- Source bundle regenerated: `argusbot_rs_bundle.md`, 14 files, 110,030 bytes.
- **Latest built manifest in that offline install is 0.4.37**; 0.4.38 is installed but not built.

### NOT TESTED

- Warden side movement after Build; needs `/ab toggle debug` to see `WARDEN waiting`/state and confirm lateral movement.

## 2026-11-19 0.4.37: Warden task did not start while the mod menu stayed open

Latest log checked: `horizon-windows-x64-release-offline-20261119-0011\logs\latest.log`, last write **21:29:18**. The built manifest is **0.4.36**.

- `ArgusBot started` at 21:20:27; stopped and restarted at 21:20:28. There is **no `ArgusBot task: warden`**, no `WARDEN waiting`, and no bot `/back` after the start. The `/back` responses at 21:20:17/23 were manual.
- `warden_task=1`, `warden_wait_preset=0`, `fight_mobs=0`, so the task setting is correct. The bot was paused because a screen was open: 0.4.32's screen-pause returns without running tasks while the M menu/inventory is open. Pressing B inside the M menu started the bot but left the menu open.

0.4.37:

- Pressing B while the ArgusBot screen is open now closes that screen after toggling start/stop.
- Clicking the Start/Stop row in the M menu sets a pending menu-close flag, processed by `bot_tick`, so the bot returns to `Playing` and the Warden task can run.
- The Warden polling/debug behavior is otherwise unchanged.

### Verification

- `cargo test`: 9 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.37: `argusbot.hnmod`, 28,833 bytes, SHA-256 `2AB07836637532CD46BB985F7FDE164E4E0915F77F9A66A0126FD89C4CA06833`; installed in the offline-20261119-0011 launcher; 0.4.36 kept as `argusbot-0.4.36.hnmod`.
- Source bundle regenerated: `argusbot_rs_bundle.md`, 14 files, 110,856 bytes.
- **Latest built manifest in that offline install is 0.4.36**; 0.4.37 is installed but not built.

### NOT TESTED

- Warden task activation after closing the menu; needs `/ab toggle debug` and a new Build.

## 2026-11-19 0.4.36: knockback hold stun-lock fix

0.4.35's hold could re-trigger on every health drop and return before aim/cooldown/retreat. 0.4.36 changes it to:

- `FIGHT_LAST_HP` is `Option<f32>` initialized to `None`; starting below 20 HP no longer causes a spurious freeze.
- A hold triggers only when health drops by more than **1.2** (ignoring poison/fire 1.0 ticks) and only once per **30-tick cooldown**.
- The hold lasts **6 ticks**, and it no longer returns from `fight()`. Aiming, `FIGHT_COOLDOWN` decay and `FIGHT_RETREAT` still run.
- During the hold, movement/sprint and left/right clicks are cleared; the bot still tracks the target and can retreat at health < 10.
- `FIGHT_LAST_HP`, `KNOCKBACK_HOLD` and `KNOCKBACK_COOLDOWN` reset in the fight clear/task/reset paths.

### Verification

- `cargo test`: 9 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.36: `argusbot.hnmod`, 28,719 bytes, SHA-256 `366EF73F2577571B26030F0B5A78A99CF9872E03F58B95613C33CC047F190B26`; installed in `horizon-windows-x64-release-offline-20261119-0011\horizon-native-mods`; 0.4.35 kept as `argusbot-0.4.35.hnmod`.
- Source bundle regenerated: `argusbot_rs_bundle.md`, 14 files, 110,252 bytes.
- **Latest built manifest in that offline install is 0.4.30**; 0.4.31-0.4.36 are installed but not built.

### NOT TESTED

- Knockback hold under poison/fire/multi-mob pressure and AntiKB re-test.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-19 0.4.35: AntiKB kick and hurt/knockback hold

The 18:03:03 server log shows:

```text
YC » AngKool got kicked by Console - Unfair PvP advantage (AntiKB)
```

The running build was **0.4.34**; the kick occurred during Wave 9 while the bot was taking hits. AntiKB is a knockback check, and the fight controller was continuously pressing forward/sprint and attacking while the player was being knocked back, reducing the observed knockback displacement.

0.4.35 adds a hurt/knockback hold:

- `fight()` tracks the player's health between ticks. Any health decrease starts a **10-tick hold**.
- During the hold the bot clears movement, releases sprint, stops left/right clicks and does not attack, so vanilla knockback velocity is allowed to carry the player.
- `FIGHT_LAST_HP`/`KNOCKBACK_HOLD` reset in the fight clear/task/reset paths.

This is protocol-behavior hygiene, not a guarantee against GrimAC; other checks (Post, Simulation, Reach) can still flag automation, and automation may violate the server's rules.

### Verification

- `cargo test`: 9 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.35: `argusbot.hnmod`, 28,674 bytes, SHA-256 `45BB6B0B9BC7EC4B39E08400C62875A44C3415E891047693A926399490045A81`; installed in `horizon-windows-x64-release-offline-20261119-0011\horizon-native-mods`; 0.4.34 kept as `argusbot-0.4.34.hnmod`.
- Source bundle regenerated: `argusbot_rs_bundle.md`, 14 files, 109,871 bytes.
- **Latest built manifest in that offline install is 0.4.30**; 0.4.31-0.4.35 are installed but not built.

### NOT TESTED

- Whether AntiKB stops firing with the 10-tick hold, and whether other GrimAC checks appear.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-19 0.4.34: farm LOS regression and remaining edge cases

- **Farm LOS regression fixed:** `los_blocked` treated a block target's own front face as an obstruction. Added `block_visible()`, which allows the ray when its first hit is the target block itself; farm harvesting now checks that instead.
- **safe_stand:** uses `(py + 0.25).floor()` and accepts slabs, farmland and dirt paths as supporting ground.
- **farm ground:** slabs, farmland and dirt paths are accepted as walkable support instead of requiring `full_collision`.
- **AutoEat hotbar leak:** when hotbar eating falls back to `Hand::Off`, `game.selected` is restored to the previous slot before clearing `EAT_SLOT`.
- **Jump-crit facing:** the single-target jump now also requires `facing_target(game, target, 25°)`, not just `target_age >= 4`, so a 180° turn cannot trigger repeated jumps before facing the mob.

### Verification

- `cargo test`: 9 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.34: `argusbot.hnmod`, 28,479 bytes, SHA-256 `BB820CD3871473A43ACB00178E0A0A38E58C5EE7103C9175DF0AA8115090F402`; installed in `horizon-windows-x64-release-offline-20261119-0011\horizon-native-mods`; 0.4.33 kept as `argusbot-0.4.33.hnmod`.
- Source bundle regenerated: `argusbot_rs_bundle.md`, 14 files, 108,438 bytes.
- **Latest built manifest in that offline install is 0.4.30**; 0.4.31-0.4.34 are installed but not built.

### NOT TESTED

- Melon/pumpkin/wheat harvesting after the block-visibility fix.
- Slab/farmland retreat and Warden approach.
- Jump-crit facing and all earlier in-game items.

## 2026-11-19 0.4.33: bug-review fixes

Fixes from the 14-file review:

- **Lifecycle:** `BOT_ACTIVE` is now set true after the control gate, so `reset_state()` actually runs on stop, death, disable or disconnect. Screen pauses (chat/inventory/M menu) clear `game.left`, `game.right`, sprint and movement but preserve task state.
- **Feet level:** farm, mine_survival and idle use `(py + 0.25).floor()` for the feet block, avoiding the farmland/slab/dirt-path off-by-one.
- **AutoEat/task conflict:** `bot_tick` returns early while `game.using` is active or an eat cycle is running, so mining/farming cannot swing or aim-cancel the use. When hotbar eating falls back to the off-hand, the previous hotbar slot is restored.
- **mine_survival:** look-ahead changed from 2.0 to 1.2 blocks to catch the immediate pit/lava/wall.
- **Menu:** Start now refuses when Mod is disabled; stats reset only on start, not on Stop.
- **Fight:** target selection requires `los_blocked()` false, so it no longer locks through walls; jump-crit waits for `target_age >= 4`; health retreat checks `safe_stand` behind the player; starving disengage calls `reset_state`.
- **Farm:** `auto_sell_tick` runs every farm tick even when crops remain, and the crop break requires line of sight.
- **Skyblock:** `minecraft:cobblestone` is now a target block.
- **Warden:** approach covers 2.9-16 m (not only 2.9-6 m) with a `safe_stand` forward check.
- **AutoEat:** near-hostile now excludes neutral mobs and allows emergency eating at hp<=8 or food<=6; non-golden food is never attempted at food 20.

### Verification

- `cargo test`: 9 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.33: `argusbot.hnmod`, 28,236 bytes, SHA-256 `EB67BBF5D53FD0C3B3C262EAEA43295421A2C23D99FFAB6503BF1A68F5D81EB2`; installed in `horizon-windows-x64-release-offline-20261119-0011\horizon-native-mods`; 0.4.32 kept as `argusbot-0.4.32.hnmod`.
- Source bundle regenerated: `argusbot_rs_bundle.md`, 14 files, 107,050 bytes.
- **Latest built manifest in that offline install is 0.4.30**; 0.4.31-0.4.33 are installed but not built.

### NOT TESTED

- All reviewed fixes in live gameplay; the unit suite covers only runtime helpers.
- Warden wait/retreat, farm auto-sell, eating/task conflict, screen pause and fight LOS remain in-game verification items.

## 2026-11-19 0.4.32: Warden wait survives chat/inventory screens

The 0.4.30 server log shows `TASK warden` repeating around 13:14:23, 13:14:32, 13:14:36 and 13:16:20/25/28. The `/back` responses in that log were manual (confirmed by the user).

Cause: `bot_tick` treated `game.screen != Playing` as loss of control and called `reset_state(game)`. Opening chat to type `/back` or opening inventory therefore wiped `WARDEN_STATE` (including the wait countdown) and `LAST_TASK`, so the bot restarted its wait and never reached its own `/back` state transition.

Fix in 0.4.32:

- If the player is alive, ArgusBot is started and enabled, but a screen is open, `bot_tick` now clears movement/sprint and returns **without** resetting state. The Warden wait, fight target/age, AutoEat state and task remain intact while chat/inventory is open.
- Full `reset_state` still runs on stop, disable, death or disconnect.
- Removed the leftover early `aim_assist_tick` call before the control gate; aim assist now runs only after the gate and only for the started idle task.
- The 0.4.31 100-tick post-`/back` hold and `/back` cooldown remain.

### Verification

- `cargo test`: 9 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.32: `argusbot.hnmod`, 27,930 bytes, SHA-256 `BFB54C68833455698737D1EAA29747C6BC297846C6535B397DC98D1778A572D8`; installed in `horizon-windows-x64-release-offline-20261119-0011\horizon-native-mods`; 0.4.31 kept as `argusbot-0.4.31.hnmod`.
- **Latest built manifest in that offline install is 0.4.30**; 0.4.31/0.4.32 are installed but not built.

### NOT TESTED

- Warden wait now continuing after closing chat/inventory and reaching the bot's own `/back`; needs `/ab toggle debug` and a new Build.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-19 0.4.31: Warden wait and /back hold

Server log findings from the Warden run:

- `ArgusBot task: warden` at 13:14:23; the server's `/back` response `Returned to last saved location` appears at 13:16:20, about 117 seconds later. The configured wait is 2400-4800 ticks (2-4 min), so the wait is being honored; it is not being skipped.
- The server also prints `Teleporting to 1 in 3s. Don't move.` and `Teleported to 1.` The old post-`/back` state held only 20 ticks (1 s), then state 5 strafed. That can cancel or race the 3 s teleport.
- Multiple `/back` responses within seconds (13:16:20, 13:16:25, 13:16:28) indicate repeated commands/task restarts, not a missing `/back`.

Fix in 0.4.31:

- State 2 after `/back` now holds for **100 ticks (5 s)** instead of 20, with movement cleared, so the server's 3 s teleport can finish.
- Added a 100-tick `/back` cooldown (`WARDEN_BACK_COOLDOWN`) so a task restart cannot spam the command; it logs `WARDEN /back` when it dispatches.
- The wait countdown and presets are unchanged.

### Verification

- `cargo test`: 9 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.31: `argusbot.hnmod`, 27,938 bytes, SHA-256 `FF46B36B0D6A933E9C27511E454DC41678FFA437169DD003C5A51D74886B3D69`; installed in `horizon-windows-x64-release-offline-20261119-0011\horizon-native-mods`; 0.4.30 kept as `argusbot-0.4.30.hnmod`.
- **Latest built manifest in that offline install is 0.4.27**; 0.4.28-0.4.31 are installed but not built.

### NOT TESTED

- Warden `/back` with the 5 s hold and command cooldown; needs `/ab toggle debug` and a new Build.
- The Warden wait timing in the new build; all earlier acceptance tests remain outstanding.

## 2026-11-19 0.4.30: Warden reach and fight close-range aim audit

### Warden task audit

VERIFIED defect: the Warden candidate and approach thresholds were 3.5 m, equal to `send_attack`'s prefilter but beyond the held item's real `held_range_allows` reach in some cases. If a Warden sat at 3.1–3.5 m, it became `best`, the approach branch did not run, and `send_attack` could keep rejecting, leaving the bot looking at the Warden without attacking.

Fix:
- Warden `best` selection is now `d <= 2.9`.
- The attack gate is `dist <= 2.9`.
- The approach branch now runs for `2.9 < d <= 6.0`.
- `send_attack` still applies the final vanilla reach/block/target-ID checks.

LIKELY limitation: any Warden within 16 m resets the 60-tick no-Warden counter, so an unreachable far Warden can keep state 3 waiting indefinitely. This is intentional to avoid exiting while approaching, but a progress timeout would be needed for a fully closed loop.

`WARDEN_POS` is no longer used by the attack gate after the stationary requirement was removed; it is only reset and kept for state cleanup.

### Fight task audit

- VERIFIED: the humanized aim jitter (±0.18 blocks) was large at close range and could push the crosshair off a mob at ≤3 m, causing `send_attack` rejects. Jitter is now ±0.05 blocks inside 3 m and ±0.18 beyond.
- VERIFIED: target age resets on target loss/task change; attacks are suppressed for 2 ticks after a switch; yaw remains continuous; reach and 12±2 cooldown checks remain.
- Creeper policy, group sweep, single-target jump-crit, AutoEat, sprint and key handling are unchanged.
- No other source-level fight defect was confirmed. Aim humanization cannot guarantee GrimAC acceptance.

### Verification

- `cargo test`: 9 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.30: `argusbot.hnmod`, 27,879 bytes, SHA-256 `A87640315B4468780153C360F0662038C3072BA734513118B3E5A4B16D016303`; installed in the offline-20261119-0011 launcher; 0.4.29 kept as `argusbot-0.4.29.hnmod`.
- **Latest built manifest in that offline install is 0.4.27**; 0.4.28–0.4.30 are installed but not built.

### NOT TESTED

- Warden kill at 2.9 m and the 2.9–6 m approach.
- Fight close-range aim after the jitter reduction.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-19 0.4.29: continuous player yaw (AimModulo360 seam fix)

The 01:44:48 kick was `Unfair PvP advantage (AimModulo360)` on build 0.4.27. The likely cause is the client wrapping `game.yaw` into `[-180, 180)` itself. Vanilla yaw is continuous; crossing North from +178 to +182 should be a +4° delta. Wrapping writes -178, which the server sees as a -356° single-tick delta, matching the AimModulo360 condition.

0.4.29 fixes the client-side yaw invariant:

- `aim_at` computes `dyaw = wrap_yaw(target - game.yaw)` and applies `game.yaw += dyaw`; it no longer assigns a wrapped absolute yaw.
- `aim_at_smooth` applies `step_dyaw` to `game.yaw` without wrapping the absolute value.
- `mine_skyblock` uses `game.yaw += ...`, `mine_survival` uses `game.yaw += 90.0`, and `idle_wander` adds a wrapped delta.
- `runtime.rs::note_rotation` uses `.rem_euclid(360.0)` for its diagnostic delta so stats remain correct at any continuous yaw.
- The 2-tick target-switch pause and 15° cap remain.

This makes yaw protocol-continuous. It does not guarantee that GrimAC or another anticheat will accept automation; other checks (Post, Simulation, Reach) can still flag it, and automation may violate the server's rules.

### Verification

- `cargo test`: 9 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.29: `argusbot.hnmod`, 27,832 bytes, SHA-256 `BE5E43BD52342E96B2AAB852624328BA38352507588B96F5EC4A48FADD4DFA83`; installed in `horizon-windows-x64-release-offline-20261119-0011\horizon-native-mods`; 0.4.28 kept as `argusbot-0.4.28.hnmod`.
- **Latest built manifest in that offline install is 0.4.27**; 0.4.28/0.4.29 are installed but not built.

### NOT TESTED

- Whether AimModulo360 stops flagging and whether other GrimAC checks appear.
- Live server combat and all earlier in-game acceptance tests.

## 2026-11-19 0.4.28: humanized fight aim after AimModulo360 kick

The new offline log contains the actual kick:

```text
[01:44:48] YC » AngKool got kicked by Console - Unfair PvP advantage (AimModulo360)
[01:44:48] Horizon: disconnected: yakisova
```

The build in that session was **0.4.27**. The server anticheat flagged the rotation pattern, not a crash. 0.4.27 used a fixed 15°/tick smooth step toward the exact mob center, which produces regular yaw deltas and perfect tracking.

0.4.28 humanizes `aim_at_smooth`:

- Adds a small random aim-point offset per tick: ±0.18 blocks horizontal and ±0.12 vertical.
- Uses a random yaw step of 35–95% of the 15° cap and a random pitch step of 30–85%.
- When within one step, closes only 55–90% of the remaining yaw and 50–85% of the pitch instead of snapping exactly.
- The attack gate remains 2 ticks after a target switch and still requires `mob_hit_within` + `held_range_allows`.

This is a best-effort reduction of machine-like rotation; no client-side change can guarantee that a server's anticheat will not flag automation, and using automation may violate that server's rules.

### Verification

- `cargo test`: 9 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.28: `argusbot.hnmod`, 27,834 bytes, SHA-256 `D9E33BE0151DD2562CB4D2E71F7FB5126C8EBF049290B1C444ABB08BAD0028EF`; installed in `horizon-windows-x64-release-offline-20261119-0011\horizon-native-mods`.
- **Latest built manifest in that offline install is 0.4.27**; 0.4.28 is installed but not built.

### NOT TESTED

- Whether AimModulo360 still flags the humanized rotation.
- Live server combat and all earlier in-game acceptance tests.

## 2026-11-18 0.4.27: smooth fight aim and target-switch pause

The only disconnect in the offline-build log is `os error 10054` (remote closed the connection); there is no Rust panic or ArgusBot stack trace. As a protocol-hygiene step while isolating that server-side issue:

- `fight()` now uses `aim_at_smooth(game, target, 15.0)` instead of an instant `aim_at` snap, so target switches rotate at 15° per tick.
- Added `FIGHT_TARGET_AGE`; `send_attack` is suppressed for the first **2 ticks** after a target change, giving the rotation and server state a brief settling window.
- The attack still goes through `mob_hit_within(3.5)` and `held_range_allows()`, which enforces the held item's vanilla attack range (3.0 for a sword); the cooldown remains randomized 12±2 ticks.
- Sprint remains idempotent (`set_sprinting` only on state changes; no rapid on/off), and EAT does not start another item before the post-eat cooldown/SetHealth sync.
- No command-rate changes were needed: `/sellall` and `/back` are not called in a tight loop by the fight controller.

### Verification

- `cargo test`: 9 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.27: `argusbot.hnmod`, 27,599 bytes, SHA-256 `85F8E8395D61F23D5C20FA9EAF2AC0784840DA0E2B46D3A5F2CCFFC5E9E72025`; installed in `horizon-windows-x64-release-offline-20261118-1849\horizon-native-mods`.
- **Latest built manifest in that offline install is 0.4.26**; 0.4.27 is installed but not built.

### NOT TESTED

- Whether the 10054 disconnect is server-side/network or reproducible only with ArgusBot active.
- Smooth aim/target-switch pause on the server and packet rates in `argusbot-debug.log`.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-18 0.4.26: remove arrow dodging and ranged cover/strafe

- Removed the `ranged_tick` call from `fight()`. Skeletons and other ranged mobs now use the normal melee approach (`set_sprint_logged(true)` + `set_move(1.0, 0, ...)` beyond 2.6 m) and normal melee/sweep/jump-crit behavior.
- Removed `ranged_tick`, `scan_arrows`, `dodge_components`, `find_cover`, `safe_path`, `move_components`, `ArrowThreat`, `RangedState`, `RANGED_STATE`, `reset_ranged`, and the runtime projectile/dodge/tactical helpers and their tests.
- Kept `los_blocked()` for aim assist, and kept `safe_stand()`/`yaw_axes()` because Warden state 5 still uses them for its arrival strafe. They are not dead code.
- Kept nearest-target selection, `neutral()`, `creeper_plan()`, group sweeping-edge/`SWEEP_BACKOFF`, single-target in-range jump-crit with the ceiling/fluid guard, and all AutoEat/sprint/key/aim-assist logic.

### Verification

- `cargo test`: **9 passed, 0 failed** (the 7 ranged-dodge tests were removed with their code; creeper, client-attack, start-key, golden-apple, config/stats/HUD tests remain).
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.26: `argusbot.hnmod`, 27,481 bytes, SHA-256 `E640090E9064A094FEC0465B53503099F796E7831DCC700A3BC8D7223554AD68`; installed in the batch2 launcher; 0.4.25 kept as `argusbot-0.4.25.hnmod`.
- **Latest built manifest is 0.4.24**; 0.4.25/0.4.26 are installed but not built.

### NOT TESTED

- Live server arena: bot sprints straight into skeletons without dodging/strafing and kills them normally.
- Regression of creeper, group sweep, jump-crit and Warden strafe paths.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-18 0.4.25: advance while dodging server-arena arrows

The server session (`logs/latest.log`, 18:19:48 start, 18:22:52 stop) ran on the 18:07 build, argusbot 0.4.24. `argusbot-debug.log` was stale and `debug=0`, so there is no per-tick server trace. The code-level cause of “refuses to go near the skeletons” is the predicted-hit dodge: it used pure lateral movement, so a stream of skeleton arrows in a multi-skeleton arena kept the bot in dodge pulses and it never closed the distance. A single-player skeleton gives gaps and lets the bot reach melee.

### Change

When a projectile collision is predicted and the target is a non-creeper more than 3.0 m away, the bot now moves forward at `0.5` plus lateral `0.65` (normalized) instead of pure lateral. Inside 3 m, with a creeper, while airborne, or while using an item, it keeps the pure lateral dodge. This preserves avoidance while making progress under sustained fire. The non-predicted incoming-arrow path already used strafe + forward progress.

### Verification

- `cargo test`: 16 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.25: `argusbot.hnmod`, 32,741 bytes, SHA-256 `90B7537A1B7EE858C46B9CD0917427C56BB172888322A4E37451F443E4FE6BF4`; installed in the batch2 launcher.
- **Latest built manifest is 0.4.24** (18:07 build); 0.4.25 is installed but not built.

### NOT TESTED

- Server arena approach under sustained skeleton fire; needs `APPROACH`/`RANGED`/`ARROW` debug lines with `debug=1`.
- Arena barriers: the bot still has no pathfinder. If debug shows distance not decreasing and `COVER route blocked`/`ATTACK rejected`, the blocker is terrain, not dodging.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-18 0.4.24: Warden can actually attack the chamber target

The Warden task was aiming at the Warden but the attack gate never opened. Two source-level blockers:

- The scan only accepted a Warden at **<=50% max health**. A full-health chamber Warden was logged/aimed at but never added to `best`.
- The gate also required **25 consecutive stationary ticks**. A chamber that pushes the player (water, piston, positioning) can reset `WARDEN_POS` indefinitely.

Changes:

- Any live Warden within 3.5 m is now an attack candidate; the 50% check remains only in the `WARDEN seen` log.
- The stationary requirement is removed from the attack gate. The gate is now on ground, not using an item, `dist <= 3.5`, 38-tick cooldown, charge >= 0.95, and the shared target-ID/block/reach check.
- If no Warden is within 3.5 m but one is within 6 m, state 3 walks forward at 0.5 to close the gap; any Warden within 16 m resets the 60-tick no-warden timeout so it does not exit while approaching.
- The `WARDEN gate` log now shows `ground`, `using`, `cd`, `charge`, and health.

The debug log was not updated during the 0.4.22 test (`debug=0`), so the exact prior health/stationary values are unverified. Enable `/ab toggle debug` for the next run to see `WARDEN seen`/`WARDEN gate`/`WARDEN attack rejected`.

### Verification

- `cargo test`: 16 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.24: `argusbot.hnmod`, 32,678 bytes, SHA-256 `CFD0C8D1886B17247C07353FFAAE153B527B3C3E132470250036F229FF17177C`; installed in the batch2 launcher; 0.4.23 kept as `argusbot-0.4.23.hnmod` and `argusbot.hnmod.bak-0.4.23`.
- **Latest built manifest is 0.4.22** (16:54 build); 0.4.23/0.4.24 are installed but not built.

### NOT TESTED

- Warden kill in the chamber at full health and while being pushed.
- The 3.5–6 m approach and the new attack gate.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-18 0.4.23: golden-apple hysteresis, regen cooldown, waste-aware food

### Saturation verification

Horizon's `FoodData` is `{ food: i32, saturation: f32, exhaustion: f32 }`; `game/consume.rs:71` adds the food's saturation on completion, and `game/remote.rs:4511`/`:5936` writes `(health, food, saturation)` from `ClientboundSetHealth`. Saturation is therefore live; no Horizon patch is needed. The old debug log's `EAT` lines predate 0.4.22 and have no `sat=` field, so the next 0.4.23 run is the live confirmation.

### AutoEat behavior

- **Golden start:** only when `food <= c.eat_below` (hunger), or a held/selected golden apple and (`saturation <= 6.0` low_sat or `health <= 14.0` low_hp). It will not start another golden apple at `food >= 20 && saturation >= 15.5`.
- **Golden regen cooldown:** finishing a golden apple sets an 80-tick cooldown, bypassed only when `food <= 6` or `health <= 8.0`.
- **Save off-hand golden apples:** when `health >= 16` and a safe non-golden hotbar food exists for the hunger case, the bot eats hotbar food first. Off-hand golden apples are used when `health < 16`, `saturation <= 6` with no better hotbar food, or hotbar food is empty.
- **Waste-aware hotbar:** `missing = (20 - food).max(1)`; foods that cover the missing amount without overfilling rank first, otherwise the largest food value, with higher saturation as the tie-breaker.
- **Logs:** `EAT start/tick/exit` now include `food`, `sat={:.2}`, `hp={:.1}` and `reason={hunger|low_sat|low_hp}`.
- Generic non-golden off-hand food behavior remains, and golden apples in unselected hotbar slots are never auto-selected.

### Verification

- `cargo test`: **16 passed, 0 failed**.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.23: `argusbot.hnmod`, 32,692 bytes, SHA-256 `CAEB4EB67160B939789FE12EDB4896CD68EDB274651445E66177C6B25475DDC7`; installed in the batch2 launcher; 0.4.22 kept as `argusbot-0.4.22.hnmod` and `argusbot.hnmod.bak-0.4.22`.
- **Latest built manifest is 0.4.22** (16:54 build); 0.4.23 is installed but not built.

### NOT TESTED

- Live `sat` rising after eating and stopping at `food=20 sat=20.00` without a second apple.
- Golden regen cooldown, off-hand saving while healthy, and waste-aware selection in game.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-18 0.4.22: real sprint enforcement + golden apple saturation eating

### Sprint root cause and fix

- Horizon reads `keys.sprint` from `HeldKeys::held(Action::Sprint)` (ControlLeft) and `keys.direction()[1]` after `native_movement_input`; `SprintState::tick` then calls `PlayerMotion::set_sprinting`. The old ArgusBot code only pressed Agent ControlLeft+KeyW, and the log showed `APPROACH ... sprint=false` even at 21.6/19.8 m, so the key-only path did not reliably leave `player.sprinting` true (key-state/desync and the saved `SPRINT_HELD` shortcut were both plausible).
- `set_sprint(true)` now also enforces the real state: if `player.sprinting` is false it calls `PlayerMotion::set_sprinting(true)`. `set_sprint(false)` calls `set_sprinting(false)`. Horizon's `remote_send_state` compares `p.sprinting` to `was_sprinting` and sends Start/StopSprinting, so the server stays in sync.
- The Agent ControlLeft/KeyW keys are still held, and are re-pressed if missing, instead of trusting `SPRINT_HELD`. `reset_sprint` releases keys and sets the player's sprint false.
- Sprint remains off for creeper, using/eating, ground sweeps, jump-crit wind-up and falling crits.

### Golden apple saturation

- Horizon does expose `p.health.food.saturation` (`FoodData { food: i32, saturation: f32, exhaustion: f32 }`) and the `ClientboundSetHealth` handler writes `(health, food, saturation)` into the player at `game/remote.rs:4511`/`:5936`. No missing-field or dropped-saturation issue.
- AutoEat now reads `(food, saturation)` and, when the off-hand or the currently selected main-hand is `minecraft:golden_apple` or `minecraft:enchanted_golden_apple`, starts/continues eating while `food < 20 || saturation < 19.9`.
- It does not hotbar-switch for a golden apple in another slot. Non-golden foods keep the existing `food <= eat_below` behavior and never use the 20/20 condition.
- `EAT start`, `EAT tick`, and `EAT exit` now include `sat={:.2}`.
- `is_golden_apple` and its unit test were added.

### Verification

- `cargo test`: **16 passed, 0 failed**.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.22: `argusbot.hnmod`, 31,976 bytes, SHA-256 `E35F32E5987D6A41A31F2829931ACB658E09083CF7AC64CE31715F5B9AB2BE78`; installed in the batch2 launcher; 0.4.21 kept as `argusbot-0.4.21.hnmod` and `argusbot.hnmod.bak-0.4.21`.
- **Latest built manifest is 0.4.19** (02:22 build); 0.4.20–0.4.22 are installed but not built.

### NOT TESTED

- `APPROACH ... sprint=true` on a long open approach and actual sprint speed.
- Golden apple eating stopping at `food=20 sat=20.00` and not consuming a second apple after SetHealth arrives.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-18 0.4.21: aim assist only while started-idle; B toggle/stop fixes

- **Aim assist gating:** `bot_tick` now calls `aim_assist_tick` only after the `control` gate (`started && enabled && Playing && alive`) and only when `desired_task(c) == "idle" && !home_mode()`. It never runs while stopped, disabled, in a screen, or during farm/mine/fight/warden.
- **B stop cleanup:** pressing B to stop now immediately sets home mode off, task idle and calls `reset_state(game)` on the same tick, releasing movement, sprint keys and active eating.
- **B from the mod menu:** the start key is accepted while `native_playing()` or while the ArgusBot screen is open; chat/other screens remain ignored.
- **Debounce/world reset:** `start_key_ready` now only debounces when `now >= last && now - last < 5`; a lower game time (new world) is accepted and updates the timestamp. `tick.rs` calls `m::on_join()` whenever `native_player().is_none()`, even if the bot was stopped, so `LAST_START_KEY` is reset on every world transition.
- Added `start_key_debounce_handles_world_time_reset`.
- **Prompt 1 was already active in 0.4.20:** single-target jump-crit only at `dist <= 2.6` with the ceiling/fluid guard, sprint off through the arc, no approach/group/creeper/ranged hops.

### Verification

- `cargo test`: **15 passed, 0 failed**.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.21: `argusbot.hnmod`, 31,669 bytes, SHA-256 `902F41097B89AA532217A6E0332BFB81E52624A032C28C43A3C44F1B3F3B2296`; installed in the batch2 launcher; 0.4.20 kept as `argusbot-0.4.20.hnmod` and `argusbot.hnmod.bak-0.4.20`.
- **Latest built manifest is 0.4.19** (02:22 build); 0.4.20/0.4.21 are installed but not built.

### NOT TESTED

- Aim assist inert while stopped and active only when started in idle.
- B start/stop in gameplay and from the M menu, including the reset_state cleanup.
- Single-target crit line `ground=false falling=true sprint=false strength=1.00 group=false` and no-hop approach/sweeps.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-18 0.4.20: single-target jump-crit only in range

- Reintroduced the jump-crit only in the single-target in-range branch (`dist <= 2.6`, not a creeper, not a group). Approach, group, creeper and ranged movement keep `jump = false`; no bunny-hop approach returns.
- `can_jump_crit` checks feet fluid and a non-solid block two blocks above, so it does not hop under a 2-block roof or in water.
- In range it waits for `!sprinting`, cooldown 0, charge >= 0.98 and not using before jumping; the airborne branch keeps sprint off while the crit window is pending and requires `!sprinting && !using` on the falling strike. This avoids a sprint-jump cancelling the crit.
- Group Sweeping Edge is unchanged: the group branch runs before the airborne branch and remains a grounded sweep. The dedicated creeper policy is still first.

### Verification

- `cargo test`: 14 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.20: `argusbot.hnmod`, 31,572 bytes, SHA-256 `92818FFB9AB07DDB956A56BE8953C71F3D7D1B290342C53BDA63297C3B9B07FE`; installed in the batch2 launcher; 0.4.19 kept as `argusbot-0.4.19.hnmod` and `argusbot.hnmod.bak-0.4.19bis`.
- **Latest built manifest is 0.4.19** (02:22 build); 0.4.20 is installed but not built.

### NOT TESTED

- Single-target crit line: `ATTACK ... ground=false falling=true sprint=false strength=1.00 group=false`.
- No-jump approach and grounded group sweeps after the change.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-18 0.4.19: aim-assist start race/FOV, Warden strafe guard



- **Aim assist tick-0 race fixed.** `bot_tick` now runs aim assist only when the bot is stopped, or when `desired_task(c) == "idle"` and home mode is off. Starting a farm/mine/warden task no longer gives one aim-assist tick before the task changes.
- **Aim assist is limited to a forward 120° cone** (60° each side of current yaw). It no longer turns 360° toward monsters behind the player while idle.
- **Warden state-5 strafe guard.** The arrival strafe now checks `safe_stand` at the 1.2-block side position (flipping side if the first is blocked) and stops the strafe if the nearest warden is more than 4.5 m away; it logs `WARDEN strafe held: warden too far` every second while the guard is active. The tick countdown still advances, so state 5 transitions normally.
- **Single-target jump-crits stay disabled by design.** In-range attacks remain ground strikes so sweeping edge works; this was the explicit 0.4.7 behavior request. No 0.4.11 hop was reintroduced.

### Verification

- `cargo test`: 14 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.19: `argusbot.hnmod`, 31,464 bytes, SHA-256 `837F4EB97DEC544C5EE28C16DEF95FA73B0F457F2901C58A3CBBA64783447833`; installed in the batch2 launcher; 0.4.18 kept as `argusbot-0.4.18.hnmod` and `argusbot.hnmod.bak-0.4.18`.
- **Latest built manifest is 0.4.14**; 0.4.15–0.4.19 are installed but not built.

### NOT TESTED

- Aim assist at task start and the 120° cone.
- Warden strafe safety/distance guard in the killing chamber.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-17 Punchy was not a Horizon-version mismatch

The launcher's `left_out: other-version` for punchy is a generic fallback after a failed native compile, not a real revision mismatch. `handyhand-rust-preview-0.1.3.hnmod` declares `horizon = 9f42064...` and `mixins = 5a64af93...`, exactly the active build.

The actual `native/build.log` error is:

```text
error: couldn't read native-crates\punchy\engine\data/animations.json
error: couldn't read native-crates\punchy\engine\data/geometry.json
error: couldn't read native-crates\punchy\engine\data/tuning.json
error: could not compile `punchy-engine` ...
warning: punchy was left out: made for another Horizon version
```

`native/stage/native-crates/punchy/engine/data/` existed but was empty, and `native/installed.incoming/punchy/mixins/punchy/engine/` had no `data` directory, while `D:\Projects\handyhand-work\mixins\punchy\engine\data\` contains all three files. The fix is to restore those data files into the staged/installed source; they were copied back on 2026-11-17. A rebuild should include punchy. If it is left out again, the `.hnmod` packaging step is omitting the engine `data` directory and needs to carry it explicitly.

## 2026-11-17 0.4.18: menu key, movement freeze, passive aim assist

- **M closes the mod menu.** The `"menu"` case is now handled before the `native_playing()` gate: M closes the mod screen when it is open, or opens it only while playing. A debug `KEY <key> pressed=<bool>` line is emitted when `debug` is on, so the next run confirms whether `native_key` fires while the screen is open.
- **Movement freeze fixed.** `movement.rs` now applies ArgusBot's `move_intent()` only when the mod is enabled and the task is not `idle` (or an inactive `home`). Starting the bot in idle no longer zeroes W/A/S/D. `bot_tick` also clears `started` and the task when the mod is disabled, so the hook cannot keep overriding after disable.
- **Aim assist is now real and look-only.** When `aim_assist` is on and the bot is either stopped or in the idle task, `aim_assist_tick` chooses the nearest visible monster within 16 m and rotates yaw/pitch toward it in 12° steps per tick. It never calls `set_move`, never starts `fight()`, and does not run while the fight/farm/warden controllers are driving.
- **`LAST_START_KEY` resets in `on_join()`**, so a reconnect to a world with a lower `game_time` cannot debounce the first B press.
- Not implemented in this patch: consolidating `setting_rows`/`menu_labels`/`menu_activate` into one table, and the Warden empty-cycle notification counter.

### Verification

- `cargo test`: 14 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.18: `argusbot.hnmod`, 31,095 bytes, SHA-256 `2FF98A3A3E247EECA8F34B06B7943B30260F45F857E9CBA0DCBBDD3B3BA960CC`; installed in the batch2 launcher; 0.4.17 kept as `argusbot-0.4.17.hnmod` and `argusbot.hnmod.bak-0.4.17`.
- **Latest built manifest is 0.4.14**; 0.4.15–0.4.18 are installed but not built.

### NOT TESTED

- M closing the mod menu, and whether `KEY key.keyboard.m pressed=true` appears in the debug log with the screen open.
- Player movement while ArgusBot is started in idle, and unfreezing by disabling the mod.
- Aim assist target selection/smoothing and that it leaves movement fully to the player.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-17 0.4.17: continuous Warden loop

The Warden task no longer stops after a completed run. State 4 now sets state 0 and keeps `started` true; state 0 resets `WARDEN_POS`/`WARDEN_ARRIVAL`, picks a fresh wait, and enters state 1. The loop is:

`pos1 wait -> /back -> side move -> settle -> detect/attack -> state 4 wait -> /back -> state 0 wait -> ...`

`WARDEN complete; looping` replaces `WARDEN done`. The bot stops only if the user stops it, disables the mod, changes the task, dies/disconnects, or the fight is disengaged by the player (`set_started(false)` paths outside the Warden task). No Warden-specific auto-stop remains.

### Verification

- `cargo test`: 14 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.17: `argusbot.hnmod`, 30,679 bytes, SHA-256 `6FC4CAE0915E6ACCED45389F4E4F630E9E870A4A4E864830C0AEE0A003F3E78F`; installed in the batch2 launcher; 0.4.16 kept as `argusbot-0.4.16.hnmod` and `argusbot.hnmod.bak-0.4.16`.
- **Latest built manifest is 0.4.14**; 0.4.15–0.4.17 are installed but not built.

### NOT TESTED

- The full loop: /back to pos1, wait, /back to chamber, kill, /back to pos1 again, repeated.
- That `/back` on the server actually returns to pos1 after every completion.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-17 0.4.16: Warden look-at and kill-chamber attack diagnostics

- Warden states 5 (side move), 6 (settle) and 3 (detect/attack) now set `look = true`; if no attack is dispatched, `nearest_warden()` finds the closest live warden within 16 m and `aim_at()` turns the bot toward it. The bot now looks at the warden while circling and waiting instead of staring at its previous yaw.
- The warden health gate now falls back to `500.0` when `mob.kind.max_health` is missing or invalid (<=1), so a server/custom warden whose registry max health is not populated can still pass the 50% test.
- Added throttled diagnostics in state 3: `WARDEN seen id=... dist=... hp=.../... weakened=...` every 40 ticks for wardens within 16 m, `WARDEN gate ... ground=... stationary=... cd=... charge=...` every 20 ticks when a weakened warden is within 3.5 m, and `WARDEN attack rejected: no clear hit` when `send_attack()` fails.
- The attack gate itself is unchanged: on ground, not sprinting, stationary 25 ticks, distance <=3.5, 38-tick gate, charge >=0.95, and the shared target-ID/block/reach checks.

### Verification

- `cargo test`: 14 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.16: `argusbot.hnmod`, 30,670 bytes, SHA-256 `2CCFF9E11F1D388CDC53A88A29BB0CAAD0AC666C578707A607A3EE1031099395`; installed in the batch2 launcher; 0.4.15 kept as `argusbot-0.4.15.hnmod` and `argusbot.hnmod.bak-0.4.15`.
- **Latest built manifest is 0.4.14** (21:27 build); 0.4.15/0.4.16 are installed but not built.

### NOT TESTED

- Warden look-at while side-moving and waiting.
- Warden attack inside the killing chamber; the new `WARDEN seen/gate/rejected` lines will identify health, distance, stationary, charge or block-ray rejection.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-17 0.4.15: B debounce and nearest-mob targeting

### B key

The 0.4.14 log shows `ArgusBot stopped` at 21:35:16, 21:35:42, 21:39:00 and later, so the key does toggle in gameplay. It also shows rapid start/stop pairs within one second at 21:41:44-45, consistent with duplicate key events toggling twice. A 5-tick (0.25 s) debounce (`runtime.rs::start_key_ready`) now ignores a second start/stop key within 5 ticks. B is still not handled while the chat or another screen has focus; use `/ab stop` there. The mod screen case is unchanged in 0.4.15.

### Skeleton targeting in the arena

The log shows the bot did attack skeletons 95, 1014, 27 and 103 at close range. The failure was target choice: it selected skeleton 427 at 8.8 m, started cover/fallback, wandered to 10.5 m, then the target was lost and the area was declared clear. The 0.4.8 rule still gave a ranged LOS target a 3-block bonus, so a distant skeleton could outrank a closer wave mob. 0.4.15 removes that bonus entirely: the nearest valid monster wins, with only the 2 m held-target leeway. A skeleton can no longer pull the bot past closer melee mobs. If a skeleton is behind an arena wall, the bot still has no pathfinder and can stall; nearest targeting at least makes it fight the mobs it can reach.

### Verification

- `cargo test`: 14 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.15: `argusbot.hnmod`, 30,308 bytes, SHA-256 `CF75F6933E400CE4017DF90E60931FA90C2BFDC5FA6FB4ECCD216187D99A8091`; installed in the batch2 launcher; 0.4.14 kept as `argusbot-0.4.14.hnmod` and `argusbot.hnmod.bak-0.4.14`.
- **Latest built manifest is 0.4.14** (21:27 build); 0.4.15 is installed but not built.

### NOT TESTED

- B stop/start with the debounce, including double press and chat-screen behavior.
- Nearest-target behavior in the arena with mixed melee and skeletons.
- Arena pathing around solid barriers remains unverified and unimplemented.

## 2026-11-17 0.4.14: sprint verification log and ranged fallback sprint

- Added `APPROACH dist=... sprint=... ground=...` once per second (`game_time % 20 == 0`) for targets beyond 2.6 m. This reports the actual `player.sprinting`, not just ArgusBot's key intent, so a walking-but-logging-on sprint bug is visible.
- The ranged fallback advance (no cover, no incoming projectile, target beyond 3.0 m) now sprints. Cover-waypoint movement remains walking so the bot does not overshoot the short cover hop.
- No bunny hopping: every self-inflicted approach/dodge jump remains removed from 0.4.13.
- `set_sprint(true)` still presses `ControlLeft` + `KeyW`; `set_sprint` is idempotent and `reset_sprint` releases both keys.

### Verification

- `cargo test`: 14 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.14: `argusbot.hnmod`, 30,526 bytes, SHA-256 `CFD4451007EBA442902A18CB6894CF2BA7E831AAF5C85FD593637C6417BDF452`; installed in the batch2 launcher; 0.4.13 kept as `argusbot-0.4.13.hnmod` and `argusbot.hnmod.bak-0.4.13`.
- **Latest built manifest is 0.4.12** (20:28 build); 0.4.13/0.4.14 are installed but not built.

### NOT TESTED

- `APPROACH ... sprint=true` over a long approach and a low `SPRINT on` count.
- Visible sprint speed without hopping, and no double movement from the Agent KeyW press.
- Ranged fallback sprint closing distance without overshoot.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-17 0.4.13: remove bunny hop, sprint diagnosis

**Removed all bunny hopping.** Every approach and dodge `set_move` that had `jump = true` is back to `false`; the diagonal dodge landing check was removed with it. The only remaining crit path is the natural airborne branch (knockback/falls), not self-inflicted hops.

**Sprint investigation.** The 0.4.12 debug log contains 3,547 `SPRINT on` and 3,541 `SPRINT off` lines and every `ATTACK` shows `sprint=false`. Two separate facts explain that:

1. Attacks occur at 0.4–2.6 m, where the code intentionally releases sprint for ground sweeps and the falling crit. `sprint=false` on the attack line is expected and is not evidence that the approach was walking.
2. The hop cycle itself released sprint on every airborne tick. Sprint was on for one ground tick, then off for the whole jump arc, so there was never a sustained sprint even at long range.

With hops removed, the ground approach keeps sprint on until the target is in range. In addition, `set_sprint(true)` now presses `KeyW` with `ControlLeft` (and releases both on false/reset), because Horizon's sprint start condition requires forward input in the same tick. ArgusBot's movement hook still overrides the actual forward/strafe values, so `KeyW` does not double-apply movement.

### Verification

- `cargo test`: 14 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.13: `argusbot.hnmod`, 30,428 bytes, SHA-256 `0C1E70672CC57BEB8A61A4F2ECE077CE3065DE0DC3F77031790C55A2A0C4CB5E`; installed in the batch2 launcher; 0.4.12 kept as `argusbot-0.4.12.hnmod` and `argusbot.hnmod.bak-0.4.12`.
- **Latest built manifest is 0.4.12** (20:28 build); 0.4.13 is installed but not built.

### NOT TESTED

- That the bot visibly runs (sprint speed) on a long approach with no hopping.
- That `SPRINT on` is a single sustained state during a far approach, not alternating.
- That `KeyW` + `ControlLeft` engages sprint without double movement.
- Ground sweep/crit lines after hop removal; all earlier in-game tests remain outstanding.

## 2026-11-17 0.4.12: keep sprint through the jump arc

0.4.11 made the bot hop on approach, but the general `!on_ground` branch still released sprint on every airborne tick. Sprint was therefore on for one ground tick and off for the entire arc: hopping without running.

### Fix

The general airborne branch now splits into:

- `crit_window` (`falling && dist <= 3.1 && charge >= 0.98 && cooldown == 0`): release sprint, close or hold, set `strike = true`.
- Airborne approach (`dist > 2.6`): keep sprint on and move forward `0.7`.
- Close/descending without a crit window: release sprint; back off below 1.2 m, otherwise hold.

The group airborne-in-range drift branch is unchanged. Creeper and ranged dodge/cover behavior are untouched.

### Verification

- `cargo test`: 14 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.12: `argusbot.hnmod`, 30,475 bytes, SHA-256 `06F96E25DCB5B904D4E4A7C7F8CC1149003A8061CFE89F90A2D1C41AD06DC557`; installed in the batch2 launcher; 0.4.11 kept as `argusbot-0.4.11.hnmod` and `argusbot.hnmod.bak-0.4.11`.
- **Latest built manifest is 0.4.11** (19:56 build); 0.4.12 is installed but not built.

### NOT TESTED

- `SPRINT on` held once through the jump arc instead of alternating with `SPRINT off`.
- `ATTACK ... ground=false falling=true sprint=false strength=1.00` on the crit.
- If `sprint=true` still appears on a falling strike, release sprint when `falling && dist <= 3.5` for a 1–2 tick head start (documented next step, not applied).
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-17 0.4.11: sprint-jump approach and crit window

Applied the option B + bunny-hop diff:

- Single-target approach at `dist > 2.6` now calls `set_move(1.0, 0.0, true, false)`, so the approach is a sprint-jump chain.
- Group approach at `dist > 2.8` also jumps. A new group `!on_ground` sub-branch keeps forward drift `0.5` while airborne within 2.8 m (full stop below 1.8 m), so a hop lands inside the group instead of decelerating short.
- The existing general `!on_ground` crit branch is unchanged and now reachable: landing/approach hops create the falling window (`ground=false falling=true`) at full charge. The crit gate still has no `!sprinting` condition.
- Creeper branch is untouched: no jump, no sprint, ground-only strike. Ranged dodge/cover paths are untouched.

Debug note: after Build, a valid crit should show `ATTACK ... ground=false falling=true sprint=false strength=1.00`. If `sprint=true` appears there, the sprint release did not take before `send_attack`, and the next change is to release one tick earlier or add `!sprinting` to the crit gate.

### Verification

- `cargo test`: 14 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.11: `argusbot.hnmod`, 30,443 bytes, SHA-256 `D2E8C8B3B9D42E3DA7259DE6992EB5E17A38A9C3DBC93AEB5B05C5CA3281E053`; installed in the batch2 launcher; 0.4.10 kept as `argusbot-0.4.10.hnmod` and `argusbot.hnmod.bak-0.4.10`.
- **Latest built manifest is 0.4.10** (19:33 build); 0.4.11 is installed but not built.

### NOT TESTED

- Single target 8–10 m: rising HUD `Move` and at least one `ground=false falling=true sprint=false strength=1.00` crit.
- Group 3+: sweep lines `ground=true falling=false`; no crit line for group hits.
- Creeper 3–4 m: no jump, 2.4/2.9 band intact.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-17 0.4.10: lifecycle hardening for dodge and sprint

Verification of the 0.4.9 concerns:

- `ranged_tick` uses only `if st.dodge_threat_id != key`; `dodge_lock_until` no longer exists in `RangedState`. The side is chosen once per projectile id.
- `reset_state` now calls `reset_ranged()` and `reset_sprint(game)`. `reset_sprint` unconditionally releases the Agent sprint key and clears both `SPRINT_HELD` and `SPRINT_ON`, so a game-cancelled sprint cannot leave `set_sprint(true)` as a permanent no-op.
- The `task != "fight"` guard also uses `reset_ranged()` + `reset_sprint(game)`.
- The diagonal strafe path now checks `safe_stand` at its projected 1.2-block landing before setting `jump = true`, reducing the bunny-hop cliff risk. The pure lateral dodge still uses the already safety-checked side.

### Verification

- `cargo test`: 14 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.10: `argusbot.hnmod`, 30,417 bytes, SHA-256 `04A903BFC742F82382FDBB9E735CC075C2DC13339F92516B1EDE39741158D2C0`; installed in the batch2 launcher; 0.4.9 kept as `argusbot-0.4.9.hnmod` and `argusbot.hnmod.bak-0.4.9`.
- **Launcher manifest is still 0.4.8** (latest built) until Build.

### NOT TESTED

- In-game dodge direction stability, lateral travel, hopping/landing safety and sprint engagement after Build.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-17 0.4.9: dodge direction lock, hop, and sprint idempotence

Diagnosis confirmed in 0.4.8:

- `dodge_components` recomputed the side from the current player/projectile positions every 5 ticks. As the player moved, `dodge_direction`'s lateral offset changed sign, so the bot alternated left/right and produced little net displacement.
- All dodge `set_move` calls passed `jump = false`.
- `fight()` still released sprint every tick before `ranged_tick`, then re-pressed it in melee approach; `set_sprint` also press/released on every call.
- The diagonal strafe-and-advance path ran at walk speed because sprint was released.

### Changes

- `RangedState` now stores `dodge_threat_id`. The dodge side is chosen once per projectile id and held for that projectile's flight; a new projectile id re-evaluates once. `dodge_threat_id` is cleared when the dodge pulse expires.
- Dodge and strafe `set_move` calls now pass `jump = true` (bunny-hop while strafing). Cover movement remains non-jumping.
- Removed the unconditional sprint release before `ranged_tick`.
- `set_sprint` is idempotent via `SPRINT_HELD`: the key is pressed only on a false→true transition and released only on true→false. The diag strafe-and-advance path sprints; the pure lateral predicted-hit dodge does not.
- The `SPRINT on/off` transition log and `sprint=` in the `ATTACK` line remain for verification.

### Verification

- `cargo test`: 14 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.9: `argusbot.hnmod`, 30,289 bytes, SHA-256 `E71624E780DA426490A9D22E5AD5F7861BF0E05884505929776DA1C2C0BD1B9E`; installed in the batch2 launcher; 0.4.8 kept as `argusbot-0.4.8.hnmod` and `argusbot.hnmod.bak-0.4.8`.
- **Launcher manifest is still 0.4.7** until Build.

### NOT TESTED

- That one projectile now shows one `dodge=left/right` and sustained lateral travel.
- That hopping avoids arrows without excessive fall damage or bad landings.
- That `sprint=true` appears on melee approach and diagonal strafe after A–D; if it stays false, the next step is the forward-key hypothesis (press KeyW with sprint for approach only).
- All earlier in-game tests remain outstanding.

## 2026-11-17 0.4.8: target priority + far-mob scan + sprint diagnostics

The 18:21 launcher build manifest confirms **0.4.7** was running. The debug log shows `RANGED mode=1 target=341 dist=23.9` followed by distance 23.9 -> 20.0 -> 16.0 -> 12.8 -> 10.1 -> 4.7 -> 3.1 and only then an attack. That is the reported behavior: a distant skeleton with LOS overrode closer melee mobs and the bot walked past them.

### Changes

- **Target score instead of an unconditional ranged override.** `best` is the nearest monster; a ranged candidate gets a 3-block score bonus only within 16 m. The ranged target is chosen only when `ranged_dist - 3.0 + 0.5 < nearest_dist`; otherwise the nearest melee mob wins. Held-target stability is reduced from +4 m to +2 m.
- **Far-mob scan extended from 24 m to 32 m** for `best`, `held` and ranged candidates, so a target outside 24 m can still be selected and approached.
- **Sprint diagnostics.** 0.4.8 logs `SPRINT on/off` transitions and adds `sprint=` to the `ATTACK` line. 0.4.7 already pressed the real `ControlLeft` key for non-creeper approaches; the logs will now confirm whether the key reaches the game.
- Swing/sweep, continuous incoming strafe and all creeper rules are unchanged.

### Verification

- `cargo test`: 14 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.8: `argusbot.hnmod`, 30,203 bytes, SHA-256 `484AAFA9BEF87196ED45A076237731EF5C436847DDA2C1F5462B4B30BB9CE4D7`; installed in the batch2 launcher; 0.4.7 kept as `argusbot-0.4.7.hnmod` and `argusbot.hnmod.bak-0.4.7`.
- **Launcher manifest is still 0.4.7** until Build.

### NOT TESTED

- That the score now kills nearby melee mobs before a distant skeleton.
- That the 32 m scan improves far-mob chasing without terrain stalls.
- Sprint state from the new `SPRINT`/`sprint=` logs.
- All earlier arrow, sweep, creeper, AutoEat and Warden tests remain outstanding.

## 2026-11-17 0.4.7: continuous arrow strafe + sprint approach + ground sweep

The 17:42 launcher build manifest confirms the user tested **0.4.6** (`argusbot 0.4.6`, SHA `42088c5c...`). Feedback: the bot still took arrows and never activated sweeping edge.

### Changes

- **Continuous incoming strafe.** `scan_arrows` now returns any live, hostile, closing projectile within 16 m, with a `predicted` flag; prediction still samples the 8-tick ballistic path with a 1.2 m radius for arrows/tridents and 1.4 m for fireballs. The old code only moved during a 5-tick predicted-hit pulse.
  - Predicted collision: pure lateral dodge (safe side, then other side, back/forward, hold).
  - Incoming but not predicted: strafe laterally **and** keep forward progress when the target is not a creeper, outside 2.9 m, on ground and not using an item.
  - The pulse refreshes while any incoming projectile exists and expires two ticks after the last one, so there is no stale dodge.
- **Sprint approach.** ArgusBot presses the actual sprint key (`ControlLeft`, `Source::Agent`) while closing on non-creeper melee targets: group approach beyond 2.8 m and normal approach beyond 2.6 m. Sprint is released in range, while using, airborne, retreating, starving, during ranged cover/dodge, for creepers, and on stop/task/disable via `reset_state`.
- **Ground sweep instead of jump-critical.** The normal in-range branch now stops movement (`set_move(0, 0, ...)`), does not jump, and strikes on the ground when cooldown/charge are ready and the player is not sprinting. The dedicated creeper branch and the group-sweep branch keep their existing movement; this enables sweeping edge on ordinary sword attacks. Jump-critical attacks against normal mobs are no longer issued.

### Verification

- `cargo test`: 14 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed 0.4.7: `argusbot.hnmod`, 30,065 bytes, SHA-256 `C640E38A9CD018CFE91BB7F63A020C5209B8F5964DDD2E0D820ED4B2820EB131`; installed in the batch2 launcher; 0.4.6 kept as `argusbot-0.4.6.hnmod` and `argusbot.hnmod.bak-0.4.6-ranged`.
- **Launcher manifest is still 0.4.6** until the player presses Build. The 0.4.7 hnmod is installed, not yet compiled into a game binary.

### NOT TESTED

- Live arrow avoidance with continuous strafe; skeleton aim leading and the 1.2 m radius.
- Sprint start/stop via the agent key and ground sweeping edge against groups.
- That removing jump-critical does not reduce single-target kill speed unacceptably.
- All earlier in-game acceptance tests remain outstanding.

## 2026-11-17 0.4.6 ranged combat survival + Warden audit

### Source inspection

- Actual working source: `D:\Projects\Horizon-Translator-main\Horizon-Translator-main\out\argusbot-core`. The path named in the request, `D:\Projects\Active\ArgusBot`, is an older Android/Gradle tree, not this native mod; it was not edited.
- Horizon `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0` inspected for `Projectile` (`crates/horizon-client/src/projectiles.rs`), `ProjectileKind`, `Who`, `Mob`/`RemoteMob` data, `game.creatures.projectiles`, player position/velocity, `clip_ray_fluids()` (`game/clip_ray.rs`), block facts (`full_collision`, `fluid_level`, `name`) and the existing `clip_ray`/`pick` path.
- Projectiles are **not** in `game.mobs`; they are in `game.creatures.projectiles`.

### Implemented (Phase 1)

- **Projectile detection.** Bounded scan of `game.creatures.projectiles` (max 64): arrows, tridents, small/large fireballs and llama spit; skips stuck projectiles and player-owned projectiles. Arrows/tridents use 0.05 blocks/tick² gravity; fireballs/spit use linear motion.
- **Threat prediction.** `runtime.rs::projectile_threat` computes relative position/velocity against the player center, requires a closing path, and samples 32 points over an 8-tick horizon. Threat radius is 1.0 m around the player's body center. `time` and `separation` are logged. This is a short ballistic approximation, not a long-horizon or server-authoritative prediction.
- **Dodge.** `dodge_direction` moves perpendicular to the projectile's horizontal velocity, away from the player's side of the line. `dodge_choice` tries the preferred side, the other side, backward, then forward; blocked/unsafe candidates are rejected through `safe_stand` (support block, feet/head clearance, no fluid/lava/fire/magma/cactus/powder snow/sweet berry bush). A dodge is a 5-tick pulse with a 5-tick direction lock, then re-evaluated; no threat for 5 ticks clears it.
- **Line of sight.** `los_blocked` uses `game.clip_ray_fluids(player_eye, dir, distance, false)` and compares the hit distance with the target distance. A valid block occlusion counts; an invalid/zero ray fails safe as blocked.
- **Cover search.** When a non-creeper ranged target has LOS and is farther than 3.0 m, a bounded 11x11 local grid (±5 blocks, same feet level) is searched every 20 ticks. Candidates need a valid support surface, feet/head clearance, a real block occlusion between the target and the candidate eye, and a clear straight approach (`safe_path`). Score is target distance + 0.15 * player distance. The selected waypoint is cached for at most 60 ticks and rechecked each tick for occlusion; a blocked route or lost protection clears it.
- **Approach/fallback.** With cover, the bot moves to the waypoint, then releases to the normal melee approach. Without usable cover, it advances at an angle (forward + alternating lateral), with arrow dodges still taking priority, until 3.0 m where the normal melee logic engages. Cover is not the final destination.
- **Target priority.** Ranged mobs (skeleton, stray, bogged, pillager, illusioner, witch) with actual block-clearing LOS within 24 m are collected in a fixed 8-slot array and preferred over a nearer melee mob. A held target is preserved if it is the same ranged threat or another ranged threat within 4 m; a held melee target does not block a LOS ranged threat. The `FIGHT_TARGET` held rule remains otherwise.
- **Tactical ordering.** `tactical_priority` makes an imminent arrow (DODGE) override the dedicated creeper policy (CREEPER), which overrides ranged LOS (RANGED), which overrides melee (MELEE). The creeper plan is unchanged and is evaluated only after `ranged_tick` declines to take over.
- **State/cleanup.** `RANGED_STATE` holds target id, dodge pulse, cover waypoint and timing. `reset_state()` and the `task != "fight"` guard call `reset_ranged()`; the area-clear branch also clears `FIGHT_TARGET`, so no dodge or old waypoint survives a stopped fight, target loss, disable, disconnect or task change.
- **Debug.** Event-based logs: `RANGED mode=...`, `RANGED LOS exposed/blocked`, `ARROW predicted collision`, `ARROW ... dodge=...`, `COVER search started`, `COVER selected waypoint=...`, `COVER no longer protective`, `COVER route blocked`, `COVER reached`, `RANGED fallback: no safe cover`, `RANGED target eliminated`.

### Preserved

- Creeper branch stays first among melee policies: retreat <2.4 m, stop 2.4–2.9 m, approach >2.9 m, ground-only strike, no group/falling-critical; `group` remains false for creepers.
- Normal attack confirmation remains the `native_client_attack` target-id match; ranged logic never dispatches an attack directly.
- AutoEat, farming, mining, idle, home, HUD/settings, recording, fight area-clear holding and disabled-mod cleanup are unchanged.

### Verification

- `cargo test`: **14 passed, 0 failed** (projectile head-on/near-miss/away/still/relative-motion/invalid, dodge direction/choice, creeper-vs-ranged priority, ranged id classification, creeper plan, client-attack storage, existing config/stats tests).
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0` with horizon-mixins `e59da90`: `RESULT: ok`; 2 pre-existing warnings (`AUTHOR` unused, `within_reach` unused).
- Packed version 0.4.6: `argusbot.hnmod`, 29,402 bytes, SHA-256 `63E8D08558225DEF639F59D46BCC365F7229E6AF5E0E575F02D4CD1CDDD369E3`; installed in the batch2 launcher; prior 0.4.5 kept as `argusbot.hnmod.bak-0.4.5-preranged` and `argusbot-0.4.5.hnmod`.
- **Launcher manifest: not yet 0.4.6.** The newest built version directory still reports `argusbot 0.4.5`; the 0.4.6 `.hnmod` is installed but requires the launcher's Build. Do not treat the installed hnmod as running.

### NOT TESTED

- Scenarios A–F from the request: open-terrain skeleton, cover, no-cover fallback, multiple skeletons, mixed mobs, stop/disable cleanup.
- In-game LOS/cover quality, arrow prediction accuracy against live skeleton aim and gravity, and whether the 1.0 m radius/dodge timing avoids actual damage.
- Blocking by slabs/stairs (the conservative support check may reject valid slab cover), multiple simultaneous ranged enemies, and server-specific arrow behavior.
- Warden runtime behavior; see `WARDEN-AUDIT.md` (audit only, no Warden code changed).

## 2026-11-17 15:28 run: active build is still 0.4.2

- `versions/native-9f42064-146dd4c038ef/native-mods.json` lists argusbot **0.4.2** (`sha256 ee7b355fd59fcd96bb0be79c1c73456b164c282947d6374cfc37b4da4fb48e87`); its `horizon-client.exe` was built at 12:08. No version directory exists after that.
- `horizon-native-mods/argusbot.hnmod` and `native/installed.incoming/argusbot` are 0.4.5 (`sha256 F78542DDE989C2D92557C5E7A45C4EFC83AE4BB32F7D41951CBBC7ECAB89CBC9`) but the launcher has not built them into a game binary.
- Game log `logs/latest.log`: started 15:08:50, stopped 15:08:52; started 15:28:44, stopped 15:28:54. These are the pre-0.4.3 area-clear auto-stops, not a 0.4.5 regression.
- `horizon-mods/.horizon-mod-data/argusbot/debug` is `0`, so `argusbot-debug.log` was not updated after 13:02; the last debug line there is the old `FIGHT area clear` from the 0.4.2 build.
- Action: press **Build** on the launcher's Mods page, then verify the new `versions/native-.../native-mods.json` lists argusbot 0.4.5. Enable `/ab toggle debug` before the acceptance run to capture `FIGHT area clear; holding`.

## 2026-11-17 0.4.4 audit follow-up (0.4.5)

### Fixed

- **Creeper policy is now its own top-level branch**, before the group-sweep and airborne paths, so neither can bypass the creeper distance rules:
  - `dist < 2.4`: retreat and do not strike.
  - `dist > 2.9`: approach; hold if the bot is using an item.
  - `2.4 <= dist <= 2.9`: stop.
  - Strike only when `dist <= 2.9`, on ground, not sprinting, cooldown 0, charge >= 0.98 and not using. No falling-critical attack against creepers.
  - `group` is forced false for creeper targets, so a creeper hit cannot set the 8-tick sweep backoff.
  - The policy lives in `runtime.rs::creeper_plan`, with the unit test `creeper_plan_keeps_distance_and_ground_only_strike` covering retreat, stop/strike, airborne, approach and using cases.
- **Spear confirmation.** The spear fallback is now `spear && attack_result && !game.spectator()`. Horizon's spectator branch returns `true` before the spear branch, so a spectator holding a spear can no longer produce a false `Sent`. Spear attacks still cannot be target-ID confirmed because action 8 has no client-attack callback; that boundary is documented.
- Normal mob confirmation remains the `native_client_attack` target-id match. `Sent` means the client dispatched `S::Attack` for the selected mob, not that the server applied damage.

### Verification

- `cargo test`: 7 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed version 0.4.5: `argusbot.hnmod`, 24,098 bytes, SHA-256 `F78542DDE989C2D92557C5E7A45C4EFC83AE4BB32F7D41951CBBC7ECAB89CBC9`; installed in the batch2 launcher (0.4.4 backed up as `argusbot.hnmod.bak-0.4.4-audit`).

### NOT TESTED

- In-game creeper combat with the dedicated branch (fuse timing and real player position).
- In-game normal hit, miss, canceled interaction, projectile-in-front-of-mob, spear and spectator-with-spear paths.
- In-game AutoEat natural completion and manual slot change.
- In-game disabled-mod cleanup and continuous fight after area clear.

## 2026-11-17 0.4.3 audit follow-up (0.4.4)

### Fixed

- **Attack confirmation.** `remote_attack.rs` no longer infers a hit from `swings_started`/`attack_ticks`; Horizon swings on misses and canceled interactions too. New `mixins/argusbot/client_attack.rs` hooks `native_client_attack` (the local player's attack right after `S::Attack` leaves for the server) and records the target id. `attack_seeded` clears the record, calls `remote_start_attack`, and only reports `Sent` when the recorded target equals the chosen mob id. A spear jab (which sends action 8, not `S::Attack`) is accepted when the spear path returns `instant = true`.
- **AutoEat hotbar restoration.** `stop_eating` no longer calls `stop_using_item` twice. The `using_none` natural-completion branch now calls `restore_eat_slot`, so a main-hand food slot is restored (only if the player has not changed selection) and a second apple is not selected by the stale slot. Off-hand eating still leaves the hotbar untouched.
- **Disabled mod.** `tick.rs` now checks `game.native_on(m::ID)` before config/AutoEat/bot work. Disabling ArgusBot in Options > Mods stops the bot, resets the task, releases any active eat use, restores the hotbar and clears movement instead of leaving the tick logic running. The movement hook already had the same check.
- **Creeper band.** A creeper target now approaches only until 2.9 m (instead of 2.6 m), retreats under 2.4 m (instead of 2.2 m), and can strike at 2.9 m or closer while on the ground with cooldown/charge ready. This removes the previous “walk forward while striking” overlap and keeps more distance from the fuse without the old 4.0 m infinite retreat.
- **Metadata.** `runtime.rs` `VERSION` is now `0.4.4` (was `0.4.1`), matching `Cargo.toml` and `horizon-mixin.toml`; the manifest comment now says hooks API 360, matching `compatibility.json`.

### Verification

- `cargo test`: 6 passed, 0 failed (new `client_attack_confirmation_is_one_shot` test).
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings). The new `native_client_attack` injection compiles.
- Packed version 0.4.4: `argusbot.hnmod`, 23,783 bytes, SHA-256 `65B8820C1FE222F0957097EA68EA915224B70FC707E2495A63DA5629F9B476D8`; installed in the batch2 launcher (0.4.3 backed up as `argusbot.hnmod.bak-0.4.3-areaHold`).

### NOT TESTED

- In-game attack confirmation under misses, canceled interactions, projectiles and spears.
- In-game AutoEat natural completion with a main-hand food slot and with a manual slot change during eating.
- In-game disabled-mod cleanup from Options > Mods.
- In-game creeper kill with the 2.4/2.9 band.

## 2026-11-17 fight auto-stop fix (0.4.3)

### Symptom

After the last mob around the player dies, ArgusBot stops by itself a few seconds later; the user has to keep re-enabling it.

### Cause (VERIFIED from log + source)

- Game log `C:\Users\Administrator\Desktop\horizon-windows-x64-release-batch2\logs\latest.log`: `ArgusBot started` + `task: fight` at 13:00:31, `ArgusBot stopped` at 13:00:33; the same cycle repeats at 13:02:20, 13:02:30, 13:02:37, 13:04:10, 13:04:25 and 13:06:21.
- Debug log `C:\Users\Administrator\AppData\Local\Temp\argusbot-debug.log` shows `FIGHT area clear` at those moments.
- `fight()` counts ticks with no living monster within 24 m in `FIGHT_CLEAR`. At 60 ticks (3 s) it called `m::set_started(false)` and `m::set_task("idle")`, which is a stop, not a wait. This is the auto-stop.

### Fix

- Area clear no longer stops the bot. `FIGHT_CLEAR` caps at 60 and logs `FIGHT area clear; holding` once; `started` stays true and the task stays `fight`, so the bot waits for the next monster and resumes when one enters 24 m. The next target resets `FIGHT_CLEAR` to 0.
- Starving disengage and `WARDEN done` still stop the bot; those are separate intentional exits.

### Verification

- `cargo test`: 5 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`: `RESULT: ok` (2 pre-existing warnings).
- Packed version 0.4.3: `argusbot.hnmod`, 23,047 bytes, SHA-256 `DA4CD0F7B52DBB4CF1470DA252D87763903F8B768F665526F79B5CAAE4BD577E`; installed in the batch2 launcher (0.4.2 backed up as `argusbot.hnmod.bak-0.4.2-autostop`).

### NOT TESTED

- In-game continuous fight after the launcher's Build (no stop after the area is clear, and a new mob resumes combat).

## 2026-11-17 creeper fight fix (0.4.2)

### Symptom

Fighting a creeper, the bot walks backwards indefinitely and never attacks. It only stops after the player manually kills the creeper.

### Cause (VERIFIED in source)

- `fight()` ran a creeper threat scan **before** target selection: any living creeper within 4.0 m forced `aim_at` + `set_move(-1.0, 0.0, ...)` and `return` (`mixins/argusbot/game_side.rs`, old lines 411-429). This bypassed the whole target/attack path.
- A second guard did the same for the chosen creeper when `dist < 3.2` (old lines 473-476), which is also inside sword reach, so the bot could never strike.
- A creeper follows at least as fast as the bot walks backwards, so the distance never grew past 4.0 m; the scan re-triggered every tick and the bot retreated forever.

### Fix

- Removed the pre-target creeper threat scan.
- Creeper targets now back off only when closer than 2.2 m (`creeper_close`), and that branch no longer returns: the bot can still strike while retreating.
- Added a creeper strike gate: `target_creeper && dist <= 2.9 && on_ground && !sprinting && cooldown == 0 && charge >= 0.98 && !using`. Non-creeper targets keep the existing jump-crit path; creepers use a direct ground strike so the bot does not jump into the explosion.
- Creeper targets no longer request a jump in the close-range movement branch.

### Verification

- `cargo test`: 5 passed, 0 failed.
- `horizon-port compile` against `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0` with horizon-mixins `e59da90`: `RESULT: ok` (2 pre-existing warnings).
- Packed version 0.4.2: `argusbot.hnmod`, 23,047 bytes, SHA-256 `1FA69196D790ABE202D242107E0148987710371DCFE38C5F36C5A1426C984E6F`; installed in the batch2 launcher (0.4.1 backed up as `argusbot.hnmod.bak-0.4.1-precreeperfix`).

### NOT TESTED

- In-game creeper kill after the launcher's Build; whether the 2.2 m retreat + 2.9 m strike cycle keeps the bot out of the 3 m explosion radius with every weapon/timing.

## 2026-11-17 animation pass: swing and eat invisible in game

### Fresh evidence (0.4.1 run, not the earlier 0.4.0 log below)

- Build actually launched: `native-9f42064-96a4119f9ab7`; manifest has argusbot 0.4.1 (`sha256 251ea23e05942e3ad0199bd36d5be31ff4a15409bbf6e6a7b33a0ba2ca9b310b`) and punchy 0.1.3. Launcher root: `C:\Users\Administrator\Desktop\horizon-windows-x64-release-batch2`.
- Debug log: `C:\Users\Administrator\AppData\Local\Temp\argusbot-debug.log`, 1,306 lines, last write 2026-11-17 02:23:46 (game started 02:19:47).
- Counts in the fresh log: 381 `ATTACK`, 350 `SWINGTICK`, 427 `EAT tick`, 10 `EAT start`, 11 `EAT exit`.
- The file is appended across game sessions: its head still has the earlier 0.4.0 format (`ATTACK index=... sent=false`); the 02:19-02:23 tail is the 0.4.1 format quoted below.

```text
ATTACK outcome=sent target=601 type=minecraft:skeleton dist=2.4 strength=1.00 ground=false falling=true group=false neutral_near=false cooldown_before=0 swings=39->40 ticks=0->0
SWINGTICK ticks=1 anim=0.00
SWINGTICK ticks=2 anim=0.17
SWINGTICK ticks=3 anim=0.33
SWINGTICK ticks=4 anim=0.50
SWINGTICK ticks=5 anim=0.67
SWINGTICK ticks=6 anim=0.83
SWINGTICK ticks=7 anim=1.00
EAT start offhand=minecraft:golden_apple
EAT tick using=Some(1) right=true ticks=0 food=17 off=58
EAT tick using=Some(2) right=true ticks=1 food=17 off=58
...
EAT tick using=Some(31) right=true ticks=30 food=17 off=58
EAT tick using=Some(1) right=true ticks=31 food=20 off=57
EAT exit: done next=32 use=1 food=20
```

The attack path increments `swings_started` (39->40), keeps the verified `attack_ticks` reset (0->0), and the swing state ticks 1..7 with `animation` 0.00..1.00. AutoEat sets `using=Some(...)`, `right=true`, runs 31 use ticks and completes one item. **ArgusBot's attack/eat state is correct; the missing animation is downstream of it.**

### Root cause (VERIFIED in source): Punchy 0.1.3 replaces the first-person hand pose

- Punchy is enabled in the launcher: `horizon-mods.txt` has `mod.punchy:true`; `horizon-mods/.horizon-mod-data/punchy/hand_poses` contains `punchy`.
- Punchy 0.1.3 hooks `horizon_client::game::frame_geometry::Game<'_>::hand_geometry` at HEAD with `cancellable = true` (`mixins/punchy/horizon-mixin.toml`, injection `hand_geometry`). When its embedded clips load, `render.rs` returns `ControlFlow::Break`, so Horizon's own `hand_geometry` -- the code that applies `self.swing.animation(a)` -- never runs.
- Punchy's replacement reuses Horizon's pose math but calls `punchy::item_pose` / `punchy::arm_pose`. Before this fix, `punchy::begin` published `authored[i] = Some(pose)` on **every** frame, not only while a Punchy clip was active (`mixins/punchy/runtime.rs:450-503`), and `item_pose` returns `pose.item` immediately when an authored pose exists (`runtime.rs:531-534`), **ignoring the `attack` argument**. The arm does the same. Result: a static authored pose hides both the Horizon swing and the use/eat pose.
- Punchy starts its own clips only from physical input: `input.attack` requires `attack_down` (`runtime.rs:168`), and the consume controller requires `use_down` (`mixins/punchy/engine/phases.rs:365`: `consuming = using_item && use_down && using_consume`). ArgusBot sends synthetic swings and `UseItem` without pressing the physical attack/use keys, so Punchy never starts a clip for them. The two effects combine into a frozen first-person hand.

### Fix applied (Punchy preview)

- `D:\Projects\handyhand-work\mixins\punchy\runtime.rs`: authored poses are now published only when `s.active.is_some()`. With no Punchy clip running, its renderer falls back to Horizon's `item_pose` / `player_arm_pose`, which apply `game.swing.animation(a)` and the item-use pose. This restores bot swing and auto-eat visuals, while Punchy's authored clips still play for physical input.
- Compile check against 9f42064 with the launcher's horizon-mixins `e59da90`: `RESULT: ok (Horizon compiles with the mod)`.
- Rebuilt artifact: `D:\Projects\handyhand-work\punchy.hnmod` and `dist\punchy-rust-preview-0.1.3.hnmod`, 69,917 bytes, SHA-256 `34C63C12A08370DAD5E4DA201A7B9C504949F545AF818585BD2D0CB9F84C5486`; copied to the batch2 launcher as `horizon-native-mods\handyhand-rust-preview-0.1.3.hnmod` (previous copy backed up as `...bak-0.1.3-preanimationfix`).

### Still NOT TESTED after this fix

- In-game first-person swing/eat visibility after the launcher's Build (the game binary must be rebuilt with the new Punchy hnmod).
- Whether the arm visibly moves when a Punchy clip is also active (`authored` still replaces Horizon's pose in that case).
- Manual hotbar eat, manual slot change during eating, and live server damage confirmation.

### Implication for ArgusBot

No further ArgusBot change is indicated for these two animations. Without Punchy, Horizon's own hand renderer consumes the same `swing`/`using` state shown in the log. If animation still fails after the Punchy fix plus a Build, the next check is Horizon's `hand_geometry` path (hand visible, HUD/F1, first-person camera), not the attack/eat state.

## VERIFIED
- Source checkout revision: 9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0.
- Mixins tool checkout: e59da9094f0c2fdda6c627fe9eff22dec6a906f0 (0.6.0); artifact manifest mixins 5a64af938ec86b00d53d16a408aabc0038fb3e57.
- remote_start_attack returns instant, not attack success; normal mob attacks send Attack, reset strength, swing, send Punch, and return false.
- Off-hand AutoEat completes one item; logs show off count decreasing and one apple consumed per use.

## PROPOSED / IMPLEMENTED
- AttackOutcome::Sent{instant}/Rejected now confirmed by the `native_client_attack` target id; the spear path requires `!spectator` so the spectator branch cannot be counted; accounting only on Sent.
- Remote path no longer calls a second swing_arm; local fallback swings once.
- AutoEat saves/restores hotbar selection, only if the player has not changed it; SetCarriedItem is synced before hotbar UseItem; natural completion restores the slot; duplicate stop_using_item removed.
- reset_state clears fight/warden/farm/idle/eat transient state on disconnect, stop and task transitions.
- Creeper targets use a dedicated branch before group/airborne logic: retreat <2.4 m, stop 2.4-2.9 m, approach >2.9 m, ground-only strike <=2.9 m; group is forced false for creepers; the policy is the pure, tested `creeper_plan()` helper.
- Fight area clear no longer stops ArgusBot; the fight task holds and resumes on the next monster.
- tick.rs disarms and cleans up when the mod is disabled in Options > Mods.
- 0.4.6 adds bounded projectile detection/prediction, safe lateral dodging, block-raycast LOS, a bounded cover search, ranged-threat target priority and `RANGED_STATE` cleanup. Creepers still take their dedicated policy before ranged/melee.
- 0.4.7 keeps strafing while any closing projectile is in flight (predicted hits get pure dodge, other incoming arrows get strafe + forward progress), sprints on the approach, and ground-strikes in range instead of jump-crit so sweeping edge activates.
- 0.4.8 scores ranged LOS threats with only a 3-block bonus inside 16 m instead of overriding closer melee mobs, reduces held-target leeway to 2 m, extends the scan to 32 m and adds `SPRINT`/`sprint=` diagnostics.
- 0.4.9 locks the dodge side per projectile id, adds jump to dodge/strafe movement, removes the pre-ranged sprint release and makes `set_sprint` idempotent.
- 0.4.10 adds `reset_ranged()`/`reset_sprint()` to `reset_state` and the task guard and adds a landing safety check to the diagonal hop.
- 0.4.11 enables sprint-jump approach for single and group targets, keeps forward drift when airborne inside a group, and makes the existing falling crit window reachable.
- 0.4.12 keeps sprint on during the airborne approach arc and releases it only for the crit window or close/descending deceleration.
- 0.4.13 removes all self-inflicted hops and presses KeyW with sprint so Horizon receives forward input for sprint start.
- 0.4.14 adds a per-second APPROACH sprint log and sprints the ranged fallback advance (cover approach stays walking).
- 0.4.15 removes the ranged target priority so the nearest monster wins, and adds a 5-tick debounce to the B start/stop key.
- 0.4.16 makes the Warden task look at the nearest warden in states 5/6/3 and adds health/max, gate and rejected-attack diagnostics; the health gate falls back to 500 max HP when the registry value is missing.
- 0.4.17 loops the Warden task: completion `/back` returns to state 0 for a fresh wait instead of stopping ArgusBot.
- 0.4.18 fixes M closing the menu, stops the movement override in idle/disabled states, implements passive look-only aim assist and resets the B debounce on join.
- 0.4.19 gates aim assist to not-started/idle non-home states and a 120° forward cone; Warden arrival strafe checks safe standing and stops beyond 4.5 m from the warden.
- 0.4.20 re-adds a ground-jump crit only for single targets within 2.6 m, with a ceiling/fluid guard and sprint off through the arc; approach/group/creeper/ranged hops stay off.
- 0.4.21 runs aim assist only when started-idle/non-home, makes B stop reset state immediately, allows B from the mod screen, and fixes the debounce/world-time reset.
- 0.4.22 enforces `player.sprinting` through `set_sprinting` (server packet sync) and eats held golden apples until food 20/saturation 19.9, logging saturation.
- 0.4.23 adds golden-apple hysteresis (start only at low saturation/health), an 80-tick regen cooldown with emergency bypass, off-hand golden saving while healthy, waste-aware hotbar choice and richer EAT logs.
- 0.4.24 removes the Warden 50% health and 25-tick stationary gates, adds a 3.5-6 m approach and resets the no-warden timeout while any warden is near.
- 0.4.25 adds forward progress to predicted-hit dodges beyond 3 m so sustained skeleton fire does not freeze the approach.
- 0.4.26 removes the ranged dodge/cover/strafe controller entirely; skeletons now use the normal melee sprint approach.
- 0.4.27 uses smooth 15°/tick fight aim and suppresses attacks for 2 ticks after a target switch.
- 0.4.28 humanizes fight aim with per-tick target jitter and randomized rotation steps after the server kick "Unfair PvP advantage (AimModulo360)".
- 0.4.29 stops wrapping game.yaw itself; only yaw deltas are wrapped, so crossing the ±180 seam is a small continuous delta instead of a 356° jump.
- 0.4.30 lowers the Warden best/attack threshold to 2.9 m with a 2.9-6 m approach, and reduces fight aim jitter to 0.05 blocks inside 3 m.
- 0.4.31 holds 100 ticks after `/back` so the server 3 s teleport completes and adds a 100-tick `/back` cooldown.
- 0.4.32 pauses without resetting state when chat/inventory is open, so the Warden wait and task survive screen changes.
- 0.4.33 fixes BOT_ACTIVE/reset lifecycle, feet floor on farmland/slabs, AutoEat/task conflicts, mine look-ahead, menu start/stop, fight LOS/jump/retreat, farm auto-sell/LOS, cobblestone mining, Warden 16 m approach and AutoEat emergency/hostile rules.
- 0.4.34 fixes the farm block LOS self-hit regression, safe_stand/farm support on slabs and farmland, restores the hotbar slot on off-hand fallback, and requires the bot to face the target before jump-critting.
- 0.4.35 adds a 10-tick hurt/knockback hold in fight() so the bot stops moving/sprinting/attacking while taking knockback.
- 0.4.36 makes the knockback hold non-blocking: Option HP baseline, >1.2 damage threshold, 6-tick hold with a 30-tick cooldown, while aim/cooldown/retreat continue.
- 0.4.37 closes the ArgusBot menu when B toggles start/stop and when the Start/Stop row is clicked, so the Warden task is not paused behind the menu.
- 0.4.38 removes the 4.5 m distance guard from the Warden arrival strafe, restoring Java-like left/right movement whenever the side step is safe.
- 0.4.39 adds direction-agnostic pumpkin/melon/stem lane farming with wall-side detection, lane posture, continuous left-hold breaking, and 180° lane-end reversal.
- 0.4.40 fixes the lane audit: four-direction scoring, passable-cell selection, gourd-safe end detection, block-visible aim and anti-wall-break raycast.
- VERSION, Cargo.toml and horizon-mixin.toml all say 0.4.40; the manifest comment says hooks API 360.
- Warden behavior changed in 0.4.16 (look-at/diagnostics), 0.4.17 (continuous loop), 0.4.19 (strafe guard), 0.4.24 (attack gate/approach), 0.4.30 (2.9 m reach), 0.4.31 (/back hold) and 0.4.32 (screen pause); see `WARDEN-AUDIT.md` for the earlier audit.

## NOT TESTED
- In-game first-person swing visibility, hotbar eat/manual-change test, SetCarriedItem ordering against a live server, and actual damage confirmation. These require launching the built game.
- In-game creeper fight with the dedicated branch (fuse timing, explosion safety, group/airborne exclusion).
- In-game continuous fight after the 0.4.3 Build (no auto-stop after area clear).
- In-game attack confirmation for misses, canceled interactions, projectiles, spears and spectator-with-spear.
- In-game AutoEat natural completion and disabled-mod cleanup.
- In-game ranged scenarios A–F (skeleton open terrain, cover, no cover, multiple skeletons, mixed mobs, stop/disable cleanup), live arrow prediction/dodge and LOS/cover quality.
- In-game 0.4.7 continuous incoming strafe, sprint approach and ground sweeping edge; jump-critical removal trade-off.
- In-game 0.4.8 target score (nearby melee before a distant skeleton), 32 m far-mob chasing and the new `SPRINT`/`sprint=` log evidence.
- In-game 0.4.9/0.4.10 dodge-direction stability, lateral travel, hopping/landing safety, sprint idempotence and `sprint=true` at attack time.
- In-game 0.4.11 sprint-jump approach, group airborne drift, falling crit line and the sprint=false condition at the crit.
- In-game 0.4.12 sprint held through the jump arc and a `ground=false falling=true sprint=false` crit line.
- In-game 0.4.13 no-hop approach, sustained visible sprint and `SPRINT on` held through a far approach.
- In-game 0.4.14 APPROACH sprint log, sustained visible sprint without hops, and ranged fallback sprint.
- In-game 0.4.15 B debounce, nearest-target arena behavior.
- In-game 0.4.16 Warden look-at and kill-chamber attack diagnostics.
- In-game 0.4.17 continuous Warden loop and /back return to pos1 each cycle.
- In-game 0.4.18 M menu close, idle movement, aim assist and disable cleanup.
- In-game 0.4.19 aim assist start/cones and Warden strafe guard.
- In-game 0.4.20 single-target jump-crit and no-approach-hop behavior.
- In-game 0.4.21 aim-assist stop/idle gating, B stop cleanup, B from M menu, and single-target crit.
- In-game 0.4.22 sprint=true on far approach and golden apple stopping at sat=20.00.
- In-game 0.4.23 saturation rise, golden cooldown/offhand saving and waste-aware food choice.
- In-game 0.4.24 Warden full-health kill, approach and gate after the health/stationary removal.
- In-game 0.4.25 server arena approach under sustained arrow fire.
- In-game 0.4.26 direct skeleton approach without dodging or cover.
- In-game 0.4.27 smooth aim, target-switch pause, and whether the 10054 disconnect recurs only with ArgusBot.
- In-game 0.4.28 humanized aim against AimModulo360; server detection may still occur.
- In-game 0.4.29 continuous-yaw AimModulo360 result and any other GrimAC check.
- In-game 0.4.30 Warden 2.9 m kill/approach and fight close-range aim.
- In-game 0.4.31 Warden wait and /back 5 s hold/cooldown.
- In-game 0.4.32 Warden wait surviving chat/inventory and reaching its own `/back`.
- In-game 0.4.33 lifecycle, feet-level, AutoEat/task, farm auto-sell, fight LOS and Warden 16 m fixes.
- In-game 0.4.34 melon/pumpkin harvest, slab/farmland retreat and facing-based jump-crit.
- In-game 0.4.35 AntiKB hold and GrimAC follow-up checks.
- In-game 0.4.36 knockback hold under poison/fire/multi-mob and AntiKB re-test.
- In-game 0.4.37 Warden task activation after the menu-close change.
- In-game 0.4.38 Warden side movement after the distance-guard removal.
- In-game 0.4.39 gourd lanes in all four directions and lane-end reversal.
- In-game 0.4.40 gourd lane direction scoring, passability, anti-wall-break and reversal.
EAT tick using=Some(13) right=true ticks=12 food=17 off=0
EAT tick using=Some(14) right=true ticks=13 food=17 off=0
EAT tick using=Some(15) right=true ticks=14 food=17 off=0
EAT tick using=Some(16) right=true ticks=15 food=17 off=0
EAT tick using=Some(17) right=true ticks=16 food=17 off=0
EAT tick using=Some(18) right=true ticks=17 food=17 off=0
EAT tick using=Some(19) right=true ticks=18 food=17 off=0
EAT tick using=Some(20) right=true ticks=19 food=17 off=0
EAT tick using=Some(21) right=true ticks=20 food=17 off=0
EAT tick using=Some(22) right=true ticks=21 food=17 off=0
EAT tick using=Some(23) right=true ticks=22 food=17 off=0
EAT tick using=Some(24) right=true ticks=23 food=17 off=0
EAT tick using=Some(25) right=true ticks=24 food=17 off=0
EAT tick using=Some(26) right=true ticks=25 food=17 off=0
EAT tick using=Some(27) right=true ticks=26 food=17 off=0
EAT tick using=Some(28) right=true ticks=27 food=17 off=0
EAT tick using=Some(29) right=true ticks=28 food=17 off=0
EAT tick using=Some(30) right=true ticks=29 food=17 off=0
EAT tick using=Some(31) right=true ticks=30 food=17 off=0
EAT tick using=Some(32) right=true ticks=31 food=17 off=0
EAT tick using=Some(1) right=true ticks=32 food=20 off=0
EAT exit: done next=33 use=1 food=20
ATTACK index=45 dist=2.5 remote=true instant=false SWING ticks=0 anim=0.00 started=48
ATTACK index=44 dist=2.5 remote=true instant=false SWING ticks=0 anim=0.00 started=50
ATTACK index=39 dist=2.1 remote=true instant=false SWING ticks=0 anim=0.00 started=55
ATTACK index=39 dist=2.0 remote=true instant=false SWING ticks=0 anim=0.00 started=57
ATTACK index=40 dist=1.7 remote=true instant=false SWING ticks=0 anim=0.00 started=59
ATTACK index=33 dist=2.3 remote=true instant=false SWING ticks=0 anim=0.00 started=61
ATTACK index=109 dist=0.7 remote=true instant=false SWING ticks=0 anim=0.00 started=63
ATTACK index=33 dist=1.7 remote=true instant=false SWING ticks=0 anim=0.00 started=65
FIGHT area clear
ATTACK index=101 dist=1.1 remote=true instant=false SWING ticks=0 anim=0.00 started=67
ATTACK index=99 dist=2.1 remote=true instant=false SWING ticks=0 anim=0.00 started=69
ATTACK index=97 dist=1.2 remote=true instant=false SWING ticks=0 anim=0.00 started=71
ATTACK index=97 dist=2.4 remote=true instant=false SWING ticks=0 anim=0.00 started=73
ATTACK index=96 dist=1.1 remote=true instant=false SWING ticks=0 anim=0.00 started=75
ATTACK index=96 dist=2.4 remote=true instant=false SWING ticks=0 anim=0.00 started=77
ATTACK index=93 dist=1.3 remote=true instant=false SWING ticks=0 anim=0.00 started=79
ATTACK index=95 dist=1.2 remote=true instant=false SWING ticks=0 anim=0.00 started=81
ATTACK index=95 dist=2.0 remote=true instant=false SWING ticks=0 anim=0.00 started=83
ATTACK index=97 dist=2.2 remote=true instant=false SWING ticks=0 anim=0.00 started=85
ATTACK index=93 dist=1.4 remote=true instant=false SWING ticks=0 anim=0.00 started=87
ATTACK index=95 dist=2.4 remote=true instant=false SWING ticks=0 anim=0.00 started=89
ATTACK index=96 dist=2.2 remote=true instant=false SWING ticks=0 anim=0.00 started=91
ATTACK index=94 dist=2.1 remote=true instant=false SWING ticks=0 anim=0.00 started=93
ATTACK index=93 dist=1.3 remote=true instant=false SWING ticks=0 anim=0.00 started=95
ATTACK index=93 dist=1.6 remote=true instant=false SWING ticks=0 anim=0.00 started=97
EAT start offhand=minecraft:golden_apple
EAT tick using=Some(1) right=true ticks=0 food=17 off=63
EAT tick using=Some(2) right=true ticks=1 food=17 off=63
EAT tick using=Some(3) right=true ticks=2 food=17 off=63
EAT tick using=Some(4) right=true ticks=3 food=17 off=63
EAT tick using=Some(5) right=true ticks=4 food=17 off=63
EAT tick using=Some(6) right=true ticks=5 food=17 off=63
EAT tick using=Some(7) right=true ticks=6 food=17 off=63
EAT tick using=Some(8) right=true ticks=7 food=17 off=63
EAT tick using=Some(9) right=true ticks=8 food=17 off=63
EAT tick using=Some(10) right=true ticks=9 food=17 off=63
EAT tick using=Some(11) right=true ticks=10 food=17 off=63
EAT tick using=Some(12) right=true ticks=11 food=17 off=63
EAT tick using=Some(13) right=true ticks=12 food=17 off=63
EAT tick using=Some(14) right=true ticks=13 food=17 off=63
EAT tick using=Some(15) right=true ticks=14 food=17 off=63
EAT tick using=Some(16) right=true ticks=15 food=17 off=63
EAT tick using=Some(17) right=true ticks=16 food=17 off=63
EAT tick using=Some(18) right=true ticks=17 food=17 off=63
EAT tick using=Some(19) right=true ticks=18 food=17 off=63
EAT tick using=Some(20) right=true ticks=19 food=17 off=63
EAT tick using=Some(21) right=true ticks=20 food=17 off=63
EAT tick using=Some(22) right=true ticks=21 food=17 off=63
EAT tick using=Some(23) right=true ticks=22 food=17 off=63
EAT tick using=Some(24) right=true ticks=23 food=17 off=63
EAT tick using=Some(25) right=true ticks=24 food=17 off=63
EAT tick using=Some(26) right=true ticks=25 food=17 off=63
EAT tick using=Some(27) right=true ticks=26 food=17 off=63
EAT tick using=Some(28) right=true ticks=27 food=17 off=63
EAT tick using=Some(29) right=true ticks=28 food=17 off=63
EAT tick using=Some(30) right=true ticks=29 food=17 off=63
EAT tick using=Some(31) right=true ticks=30 food=17 off=63
EAT tick using=Some(32) right=true ticks=31 food=17 off=63
EAT tick using=Some(1) right=true ticks=32 food=20 off=62
EAT exit: done next=33 use=1 food=20
ATTACK index=57 dist=2.1 remote=true instant=false SWING ticks=0 anim=0.00 started=99
ATTACK index=57 dist=2.3 remote=true instant=false SWING ticks=0 anim=0.00 started=101
ATTACK index=87 dist=2.0 remote=true instant=false SWING ticks=0 anim=0.00 started=103
ATTACK index=84 dist=2.4 remote=true instant=false SWING ticks=0 anim=0.00 started=105
ATTACK index=89 dist=2.1 remote=true instant=false SWING ticks=0 anim=0.00 started=107
ATTACK index=89 dist=2.0 remote=true instant=false SWING ticks=0 anim=0.00 started=109
ATTACK index=87 dist=2.3 remote=true instant=false SWING ticks=0 anim=0.00 started=111
ATTACK index=68 dist=1.2 remote=true instant=false SWING ticks=0 anim=0.00 started=114
ATTACK index=66 dist=2.2 remote=true instant=false SWING ticks=0 anim=0.00 started=116
ATTACK index=45 dist=1.1 remote=true instant=false SWING ticks=0 anim=0.00 started=118
ATTACK index=43 dist=2.3 remote=true instant=false SWING ticks=0 anim=0.00 started=120
ATTACK index=58 dist=1.5 remote=true instant=false SWING ticks=0 anim=0.00 started=122
ATTACK index=56 dist=2.2 remote=true instant=false SWING ticks=0 anim=0.00 started=124
ATTACK index=47 dist=2.3 remote=true instant=false SWING ticks=0 anim=0.00 started=126
ATTACK index=47 dist=2.3 remote=true instant=false SWING ticks=0 anim=0.00 started=128
ATTACK index=49 dist=2.0 remote=true instant=false SWING ticks=0 anim=0.00 started=130
EAT start offhand=minecraft:golden_apple
EAT tick using=Some(1) right=true ticks=0 food=18 off=62
EAT tick using=Some(2) right=true ticks=1 food=18 off=62
EAT tick using=Some(3) right=true ticks=2 food=18 off=62
EAT tick using=Some(4) right=true ticks=3 food=18 off=62
EAT tick using=Some(5) right=true ticks=4 food=18 off=62
EAT tick using=Some(6) right=true ticks=5 food=18 off=62
EAT tick using=Some(7) right=true ticks=6 food=18 off=62
EAT tick using=Some(8) right=true ticks=7 food=18 off=62
EAT tick using=Some(9) right=true ticks=8 food=18 off=62
EAT tick using=Some(10) right=true ticks=9 food=18 off=62
EAT tick using=Some(11) right=true ticks=10 food=18 off=62
EAT tick using=Some(12) right=true ticks=11 food=18 off=62
EAT tick using=Some(13) right=true ticks=12 food=18 off=62
EAT tick using=Some(14) right=true ticks=13 food=18 off=62
EAT tick using=Some(15) right=true ticks=14 food=18 off=62
EAT tick using=Some(16) right=true ticks=15 food=18 off=62
EAT tick using=Some(17) right=true ticks=16 food=17 off=62
EAT tick using=Some(18) right=true ticks=17 food=17 off=62
EAT tick using=Some(19) right=true ticks=18 food=17 off=62
EAT tick using=Some(20) right=true ticks=19 food=17 off=62
EAT tick using=Some(21) right=true ticks=20 food=17 off=62
EAT tick using=Some(22) right=true ticks=21 food=17 off=62
EAT tick using=Some(23) right=true ticks=22 food=17 off=62
EAT tick using=Some(24) right=true ticks=23 food=17 off=62
EAT tick using=Some(25) right=true ticks=24 food=17 off=62
EAT tick using=Some(26) right=true ticks=25 food=17 off=62
EAT tick using=Some(27) right=true ticks=26 food=17 off=62
EAT tick using=Some(28) right=true ticks=27 food=17 off=62
EAT tick using=Some(29) right=true ticks=28 food=17 off=62
EAT tick using=Some(30) right=true ticks=29 food=17 off=62
EAT tick using=Some(31) right=true ticks=30 food=17 off=62
EAT tick using=Some(32) right=true ticks=31 food=17 off=62
EAT tick using=None right=true ticks=32 food=20 off=61
EAT exit: using_none at ticks=32
ATTACK index=42 dist=1.4 remote=true instant=false SWING ticks=0 anim=0.00 started=132
ATTACK index=41 dist=2.6 remote=true instant=false SWING ticks=0 anim=0.00 started=134
```

## Game log (tail, previous run -- the 0.4.1 run log is `...\batch2\logs\latest.log`, 02:19-02:23)

```text
[01:16:27] [Server thread/INFO]: System chat: [MiDPlaysMC: Applied enchantment Unbreaking III to MiDPlaysMC's item]
[01:16:27] [Render thread/INFO]: [CHAT] Applied enchantment Unbreaking III to MiDPlaysMC's item
[01:16:29] [Server thread/INFO]: System chat: [MiDPlaysMC: Applied enchantment Unbreaking III to MiDPlaysMC's item]
[01:16:29] [Render thread/INFO]: [CHAT] Applied enchantment Unbreaking III to MiDPlaysMC's item
[01:16:32] [Server thread/INFO]: System chat: [MiDPlaysMC: Applied enchantment Unbreaking III to MiDPlaysMC's item]
[01:16:32] [Render thread/INFO]: [CHAT] Applied enchantment Unbreaking III to MiDPlaysMC's item
[01:16:35] [Server thread/INFO]: System chat: [MiDPlaysMC: Applied enchantment Unbreaking III to MiDPlaysMC's item]
[01:16:35] [Render thread/INFO]: [CHAT] Applied enchantment Unbreaking III to MiDPlaysMC's item
[01:16:39] [Render thread/INFO]: [CHAT] Netherite Axe cannot support that enchantment
[01:16:59] [Server thread/INFO]: System chat: [MiDPlaysMC: Applied enchantment Sharpness V to MiDPlaysMC's item]
[01:16:59] [Render thread/INFO]: [CHAT] Applied enchantment Sharpness V to MiDPlaysMC's item
[01:17:05] [Server thread/INFO]: System chat: [MiDPlaysMC: Applied enchantment Sweeping Edge III to MiDPlaysMC's item]
[01:17:05] [Render thread/INFO]: [CHAT] Applied enchantment Sweeping Edge III to MiDPlaysMC's item
[01:17:15] [Server thread/INFO]: System chat: [MiDPlaysMC: Applied enchantment Fire Aspect II to MiDPlaysMC's item]
[01:17:15] [Render thread/INFO]: [CHAT] Applied enchantment Fire Aspect II to MiDPlaysMC's item
[01:17:25] [Server thread/INFO]: System chat: [MiDPlaysMC: Set minecraft:overworld to time marker minecraft:night]
[01:17:25] [Render thread/INFO]: [CHAT] Set minecraft:overworld to time marker minecraft:night
[01:17:49] [Render thread/INFO]: [CHAT] ArgusBot started
[01:17:53] [Render thread/INFO]: [CHAT] MiDPlaysMC has made the advancement [Monster Hunter]
[01:18:10] [Render thread/INFO]: [CHAT] ArgusBot started
[01:18:33] [Server thread/INFO]: System chat: [MiDPlaysMC: Gave 64 [Golden Apple] to MiDPlaysMC]
[01:18:33] [Render thread/INFO]: [CHAT] Gave 64 [Golden Apple] to MiDPlaysMC
[01:18:33] [Render thread/INFO]: [CHAT] AutoEat: minecraft:golden_apple
[01:18:49] [Render thread/INFO]: [CHAT] ArgusBot stopped
[01:18:50] [Render thread/INFO]: [CHAT] ArgusBot started
[01:19:40] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:40] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:41] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:41] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:42] [Render thread/INFO]: [CHAT] ArgusBot started
[01:19:44] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:44] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:45] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:45] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:45] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:45] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:46] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:46] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:49] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:49] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:49] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:49] [Render thread/INFO]: [CHAT] MiDPlaysMC has made the advancement [Acquire Hardware]
[01:19:49] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:50] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:50] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:50] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:50] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:51] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:51] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:52] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:52] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:52] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:52] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:53] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:53] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:54] [Server thread/INFO]: System chat: [MiDPlaysMC: Summoned new Zombie]
[01:19:54] [Render thread/INFO]: [CHAT] Summoned new Zombie
[01:19:57] [Render thread/INFO]: [CHAT] AutoEat offhand: minecraft:golden_apple
[01:20:50] [Render thread/INFO]: [CHAT] AutoEat offhand: minecraft:golden_apple
[01:21:03] [Render thread/INFO]: [CHAT] ArgusBot stopped
```

## mixins/argusbot/runtime.rs

```rust
// ArgusBot: client-side bot core for Horizon. No licensing, no Discord.
// Settings and state live here; the hook files apply them to the game.

pub const ID: &str = "argusbot";
pub const NAME: &str = "ArgusBot";
pub const VERSION: &str = "0.4.40";
pub const DESCRIPTION: &str = "Client-side farming bot for Horizon. No licensing, no Discord.";
pub const AUTHOR: &str = "Angkool-Dev";

pub const KEYS: &[[&str; 3]] = &[
    ["hud", "Show or hide the HUD", "key.keyboard.u"],
    ["menu", "Show status and commands", "key.keyboard.m"],
    ["start", "Start or stop ArgusBot", "key.keyboard.b"],
];

pub const HUD_CORNER: usize = 0;
pub const HUD_INK: u32 = 0xFFFFFF;
pub const HUD_BACKGROUND: u32 = 0x7800_0000;

pub const EAT_STEPS: &[i32] = &[6, 10, 14, 18];

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub enabled: bool,
    pub hud: bool,
    pub auto_farm: bool,
    pub idle_mode: bool,
    pub mine_skyblock: bool,
    pub mine_survival: bool,
    pub fight_mobs: bool,
    pub warden_task: bool,
    pub warden_wait_preset: i32,
    pub aim_assist: bool,
    pub auto_eat: bool,
    pub auto_sell: bool,
    pub eat_below: i32,
    pub notify: bool,
    pub debug: bool,
    pub has_home: bool,
    pub home: [f64; 3],
}

impl Default for Config {
    fn default() -> Self {
        Config {
            enabled: true,
            hud: true,
            auto_farm: false,
            idle_mode: false,
            mine_skyblock: false,
            mine_survival: false,
            fight_mobs: false,
            warden_task: false,
            warden_wait_preset: 1,
            aim_assist: false,
            auto_eat: true,
            auto_sell: true,
            eat_below: 14,
            notify: true,
            debug: false,
            has_home: false,
            home: [0.0; 3],
        }
    }
}

static CONFIG: std::sync::Mutex<Option<Config>> = std::sync::Mutex::new(None);
static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static HUNGER: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(20);
static TASK: std::sync::Mutex<&'static str> = std::sync::Mutex::new("idle");
static EAT_COOLDOWN: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static EATING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static EAT_OFF_HAND: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static EAT_TICKS: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

fn read_bool(read: &impl Fn(&str) -> Option<String>, key: &str, default: bool) -> bool {
    read(key)
        .map(|v| v.trim() == "1" || v.trim().eq_ignore_ascii_case("true") || v.trim().eq_ignore_ascii_case("on"))
        .unwrap_or(default)
}

pub fn ensure_config(read: impl Fn(&str) -> Option<String>) -> Config {
    let mut guard = CONFIG.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(c) = guard.as_ref() {
        return c.clone();
    }
    let d = Config::default();
    let c = Config {
        enabled: read_bool(&read, "enabled", d.enabled),
        hud: read_bool(&read, "hud", d.hud),
        auto_farm: read_bool(&read, "auto_farm", d.auto_farm),
        idle_mode: read_bool(&read, "idle_mode", d.idle_mode),
        mine_skyblock: read_bool(&read, "mine_skyblock", d.mine_skyblock),
        mine_survival: read_bool(&read, "mine_survival", d.mine_survival),
        fight_mobs: read_bool(&read, "fight_mobs", d.fight_mobs),
        warden_task: read_bool(&read, "warden_task", d.warden_task),
        warden_wait_preset: read("warden_wait_preset")
            .and_then(|v| v.trim().parse::<i32>().ok())
            .unwrap_or(d.warden_wait_preset)
            .clamp(0, 3),
        aim_assist: read_bool(&read, "aim_assist", d.aim_assist),
        auto_eat: read_bool(&read, "auto_eat", d.auto_eat),
        auto_sell: read_bool(&read, "auto_sell", d.auto_sell),
        eat_below: read("eat_below")
            .and_then(|v| v.trim().parse::<i32>().ok())
            .unwrap_or(d.eat_below)
            .clamp(0, 20),
        notify: read_bool(&read, "notify", d.notify),
        debug: read_bool(&read, "debug", d.debug),
        has_home: read_bool(&read, "has_home", false),
        home: [
            read("home_x").and_then(|v| v.trim().parse().ok()).unwrap_or(0.0),
            read("home_y").and_then(|v| v.trim().parse().ok()).unwrap_or(0.0),
            read("home_z").and_then(|v| v.trim().parse().ok()).unwrap_or(0.0),
        ],
    };
    *guard = Some(c.clone());
    c
}

pub fn current() -> Config {
    CONFIG
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or_default()
}

pub fn update_config(f: impl FnOnce(&mut Config)) -> Config {
    let mut guard = CONFIG.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = guard.clone().unwrap_or_default();
    f(&mut c);
    *guard = Some(c.clone());
    c
}

pub fn store_settings(c: &Config, mut set: impl FnMut(&str, &str)) {
    let b = |v: bool| if v { "1" } else { "0" };
    set("enabled", b(c.enabled));
    set("hud", b(c.hud));
    set("auto_farm", b(c.auto_farm));
    set("idle_mode", b(c.idle_mode));
    set("mine_skyblock", b(c.mine_skyblock));
    set("mine_survival", b(c.mine_survival));
    set("fight_mobs", b(c.fight_mobs));
    set("warden_task", b(c.warden_task));
    set("warden_wait_preset", &c.warden_wait_preset.to_string());
    set("aim_assist", b(c.aim_assist));
    set("auto_eat", b(c.auto_eat));
    set("auto_sell", b(c.auto_sell));
    set("eat_below", &c.eat_below.to_string());
    set("notify", b(c.notify));
    set("debug", b(c.debug));
    set("has_home", b(c.has_home));
    set("home_x", &format!("{:.2}", c.home[0]));
    set("home_y", &format!("{:.2}", c.home[1]));
    set("home_z", &format!("{:.2}", c.home[2]));
}

pub fn started() -> bool {
    STARTED.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_started(v: bool) {
    STARTED.store(v, std::sync::atomic::Ordering::Relaxed);
}

static LAST_START_KEY: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

pub fn start_key_ready(now: i64) -> bool {
    use std::sync::atomic::Ordering;
    let last = LAST_START_KEY.load(Ordering::Relaxed);
    if last != 0 && now >= last && now - last < 5 {
        return false;
    }
    LAST_START_KEY.store(now, Ordering::Relaxed);
    true
}

pub fn set_task(task: &'static str) {
    if let Ok(mut guard) = TASK.lock() {
        *guard = task;
    }
}

pub fn task() -> &'static str {
    TASK.lock().map(|g| *g).unwrap_or("idle")
}

pub fn set_hunger(v: i32) {
    HUNGER.store(v, std::sync::atomic::Ordering::Relaxed);
}

pub fn hunger() -> i32 {
    HUNGER.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn eat_state() -> (i32, bool, i32, bool) {
    (
        EAT_COOLDOWN.load(std::sync::atomic::Ordering::Relaxed),
        EATING.load(std::sync::atomic::Ordering::Relaxed),
        EAT_TICKS.load(std::sync::atomic::Ordering::Relaxed),
        EAT_OFF_HAND.load(std::sync::atomic::Ordering::Relaxed),
    )
}

pub fn set_eat_state(cooldown: i32, eating: bool, ticks: i32, off_hand: bool) {
    EAT_COOLDOWN.store(cooldown, std::sync::atomic::Ordering::Relaxed);
    EATING.store(eating, std::sync::atomic::Ordering::Relaxed);
    EAT_TICKS.store(ticks, std::sync::atomic::Ordering::Relaxed);
    EAT_OFF_HAND.store(off_hand, std::sync::atomic::Ordering::Relaxed);
}

static CLIENT_ATTACK_TARGET: std::sync::Mutex<Option<u32>> = std::sync::Mutex::new(None);

pub fn reset_client_attack() {
    *CLIENT_ATTACK_TARGET
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = None;
}

pub fn note_client_attack(target: u32, _player: bool) {
    *CLIENT_ATTACK_TARGET
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = Some(target);
}

pub fn take_client_attack() -> Option<u32> {
    CLIENT_ATTACK_TARGET
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
}

pub struct CreeperPlan {
    pub forward: f32,
    pub strike: bool,
}

pub fn creeper_plan(
    dist: f64,
    on_ground: bool,
    sprinting: bool,
    cooldown: i32,
    charge: f32,
    using: bool,
) -> CreeperPlan {
    if dist < 2.4 {
        CreeperPlan {
            forward: -1.0,
            strike: false,
        }
    } else if dist > 2.9 {
        CreeperPlan {
            forward: if using { 0.0 } else { 1.0 },
            strike: false,
        }
    } else {
        CreeperPlan {
            forward: 0.0,
            strike: on_ground && !sprinting && cooldown == 0 && charge >= 0.98 && !using,
        }
    }
}

pub fn is_golden_apple(id: &str) -> bool {
    matches!(
        id,
        "minecraft:golden_apple" | "minecraft:enchanted_golden_apple"
    )
}

pub fn on_join() {
    reset_stats();
    set_started(false);
    set_task("idle");
    set_eat_state(0, false, 0, false);
    LAST_START_KEY.store(0, std::sync::atomic::Ordering::Relaxed);
}

pub fn setting_rows(c: &Config) -> Vec<String> {
    let on = |v: bool| if v { "ON" } else { "OFF" };
    vec![
        format!("Mod: {}  [>]", on(c.enabled)),
        format!("HUD: {}  [>]", on(c.hud)),
        format!("Notifications: {}  [>]", on(c.notify)),
        format!("Auto eat: {}  [>]", on(c.auto_eat)),
        format!("Eat below hunger: {}  [>]", c.eat_below),
        format!("Auto farm: {}  [>]", on(c.auto_farm)),
        format!("Idle mode: {}  [>]", on(c.idle_mode)),
        format!("Skyblock miner: {}  [>]", on(c.mine_skyblock)),
        format!("Survival miner: {}  [>]", on(c.mine_survival)),
        format!("Fight mobs: {}  [>]", on(c.fight_mobs)),
        format!("Warden task: {}  [>]", on(c.warden_task)),
        format!("Aim assist: {}  [>]", on(c.aim_assist)),
        format!("Debug log: {}  [>]", on(c.debug)),
        format!("Auto sell: {}  [>]", on(c.auto_sell)),
        format!("Warden wait: run {}  [>]", c.warden_wait_preset + 1),
    ]
}

pub fn cycle_setting(c: &mut Config, button: usize) {
    match button {
        0 => c.enabled = !c.enabled,
        1 => c.hud = !c.hud,
        2 => c.notify = !c.notify,
        3 => c.auto_eat = !c.auto_eat,
        4 => {
            let i = EAT_STEPS.iter().position(|&v| v == c.eat_below).map_or(0, |i| (i + 1) % EAT_STEPS.len());
            c.eat_below = EAT_STEPS[i];
        }
        5 => c.auto_farm = !c.auto_farm,
        6 => c.idle_mode = !c.idle_mode,
        7 => c.mine_skyblock = !c.mine_skyblock,
        8 => c.mine_survival = !c.mine_survival,
        9 => c.fight_mobs = !c.fight_mobs,
        10 => c.warden_task = !c.warden_task,
        11 => c.aim_assist = !c.aim_assist,
        12 => c.debug = !c.debug,
        13 => c.auto_sell = !c.auto_sell,
        14 => c.warden_wait_preset = (c.warden_wait_preset + 1) % 4,
        _ => {}
    }
}

pub fn hud_lines(c: &Config, pos: Option<(f64, f64, f64)>, env: &str) -> Vec<String> {
    let state = if !c.enabled {
        "disabled"
    } else if started() {
        "running"
    } else {
        "ready"
    };
    let pos = pos.map_or("--".to_string(), |(x, y, z)| format!("{x:.0} {y:.0} {z:.0}"));
    let (attacks, snaps, _, movement, interactions) = stats();
    let task_secs = TASK_TICKS.load(std::sync::atomic::Ordering::Relaxed) / 20;
    vec![
        format!("ArgusBot {VERSION}  {state}"),
        format!("Task: {}   Hunger: {}   Env: {env}", task(), hunger()),
        format!("XYZ: {pos}   Atk {attacks}  Snap {snaps}  Move {movement}  Int {interactions}  T {task_secs}s"),
    ]
}

pub fn status_line(c: &Config) -> String {
    format!(
        "{} {} - {}; task {}; hunger {}; eat<= {}, farm {}, idle {}, sky {}, survival {}, fight {}, warden {}, aim {}",
        NAME,
        VERSION,
        if c.enabled { "enabled" } else { "disabled" },
        task(),
        hunger(),
        c.eat_below,
        c.auto_farm,
        c.idle_mode,
        c.mine_skyblock,
        c.mine_survival,
        c.fight_mobs,
        c.warden_task,
        c.aim_assist
    )
}

pub fn apply_command(c: &mut Config, args: &[&str]) -> Result<String, String> {
    match args {
        [] | ["status"] => Ok(status_line(c)),
        ["start"] => {
            if !c.enabled {
                return Err("ArgusBot is disabled in Options > Mods.".into());
            }
            set_home_mode(false);
            reset_stats();
            set_started(true);
            set_task("idle");
            Ok("ArgusBot started.".into())
        }
        ["stop"] => {
            set_started(false);
            set_home_mode(false);
            set_task("idle");
            Ok("ArgusBot stopped.".into())
        }
        ["help"] => Ok(usage().into()),
        ["home"] => {
            if !c.has_home {
                return Err("No home set. Use /ab sethome first.".into());
            }
            set_home_mode(true);
            Ok("Walking home.".into())
        }
        ["warden", n] => {
            let n = n.parse::<i32>().map_err(|_| "Warden preset is 0..3.".to_string())?;
            c.warden_wait_preset = n.clamp(0, 3);
            Ok(format!("Warden wait: run {}", c.warden_wait_preset + 1))
        }
        ["stats"] => Ok(stats_line()),
        ["record"] => {
            let on = toggle_recording();
            Ok(if on { "Recording started: argusbot-recording.csv".into() } else { "Recording stopped.".into() })
        }
        ["eat", n] => {
            let n = n.parse::<i32>().map_err(|_| "Eat threshold is a number 0..20.".to_string())?;
            c.eat_below = n.clamp(0, 20);
            Ok(format!("Eat below hunger: {}", c.eat_below))
        }
        ["toggle", what] => {
            let before = c.clone();
            match *what {
                "farm" => c.auto_farm = !c.auto_farm,
                "idle" => c.idle_mode = !c.idle_mode,
                "skyblock" => c.mine_skyblock = !c.mine_skyblock,
                "survival" => c.mine_survival = !c.mine_survival,
                "fight" => c.fight_mobs = !c.fight_mobs,
                "warden" => c.warden_task = !c.warden_task,
                "aim" => c.aim_assist = !c.aim_assist,
                "eat" => c.auto_eat = !c.auto_eat,
                "notify" => c.notify = !c.notify,
                "sell" => c.auto_sell = !c.auto_sell,
                "debug" => c.debug = !c.debug,
                _ => return Err(format!("Unknown toggle '{what}'. Try /ab help.")),
            }
            Ok(format!("{} {}", what, if before == *c { "unchanged" } else { "toggled" }))
        }
        _ => Err(usage().into()),
    }
}

pub fn usage() -> &'static str {
    "/ab status | start | stop | home | sethome | record | toggle <farm|idle|skyblock|survival|fight|warden|aim|eat|debug> | eat <0..20>"
}


pub const MAX_REACH: f64 = 3.0;

static ATTACKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static SNAPS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static ROTATION_TICKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static MOVEMENT_TICKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static INTERACTIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static LAST_YAW: std::sync::Mutex<Option<(f32, f32)>> = std::sync::Mutex::new(None);

pub fn warden_wait(preset: i32) -> i32 {
    let (min, max) = match preset {
        0 => (1200, 3600),
        2 => (6000, 8400),
        3 => (8400, 12000),
        _ => (2400, 4800),
    };
    min + (rng_next() % (max - min + 1) as u64) as i32
}
pub fn within_reach(eye: [f64; 3], target: [f64; 3], max: f64) -> bool {
    let d = ((target[0] - eye[0]).powi(2)
        + (target[1] - eye[1]).powi(2)
        + (target[2] - eye[2]).powi(2))
    .sqrt();
    d <= max
}

pub fn note_attack() {
    ATTACKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

pub fn note_rotation(yaw: f32, pitch: f32) {
    let mut guard = LAST_YAW.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((ly, lp)) = *guard {
        let dy = ((yaw - ly + 540.0).rem_euclid(360.0) - 180.0).abs();
        let dp = (pitch - lp).abs();
        if dy > 1.0 || dp > 1.0 {
            ROTATION_TICKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if dy.max(dp) > 30.0 {
                SNAPS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }
    }
    *guard = Some((yaw, pitch));
}

pub fn note_interaction() {
    INTERACTIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

pub fn note_movement(active: bool) {
    if active {
        MOVEMENT_TICKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

static RUN_TICKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static TASK_TICKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn tick_stats(task_changed: bool) {
    RUN_TICKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if task_changed {
        TASK_TICKS.store(0, std::sync::atomic::Ordering::Relaxed);
    } else {
        TASK_TICKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

pub fn stats_line() -> String {
    let (attacks, snaps, rotations, movement, interactions) = stats();
    let run = RUN_TICKS.load(std::sync::atomic::Ordering::Relaxed) / 20;
    let task = TASK_TICKS.load(std::sync::atomic::Ordering::Relaxed) / 20;
    format!("run {run}s, task {task}s, attacks {attacks}, snaps {snaps}, rotations {rotations}, movement {movement}, interactions {interactions}")
}
pub fn stats() -> (u64, u64, u64, u64, u64) {
    (
        ATTACKS.load(std::sync::atomic::Ordering::Relaxed),
        SNAPS.load(std::sync::atomic::Ordering::Relaxed),
        ROTATION_TICKS.load(std::sync::atomic::Ordering::Relaxed),
        MOVEMENT_TICKS.load(std::sync::atomic::Ordering::Relaxed),
        INTERACTIONS.load(std::sync::atomic::Ordering::Relaxed),
    )
}

pub fn reset_stats() {
    ATTACKS.store(0, std::sync::atomic::Ordering::Relaxed);
    SNAPS.store(0, std::sync::atomic::Ordering::Relaxed);
    ROTATION_TICKS.store(0, std::sync::atomic::Ordering::Relaxed);
    MOVEMENT_TICKS.store(0, std::sync::atomic::Ordering::Relaxed);
    INTERACTIONS.store(0, std::sync::atomic::Ordering::Relaxed);
    RUN_TICKS.store(0, std::sync::atomic::Ordering::Relaxed);
    TASK_TICKS.store(0, std::sync::atomic::Ordering::Relaxed);
    *LAST_YAW.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

pub fn debug_log(c: &Config, line: &str) {
    if !c.debug {
        return;
    }
    use std::io::Write;
    let path = std::env::temp_dir().join("argusbot-debug.log");
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{line}");
    }
}
static HOME_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static RECORDING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static RECORD_TICKS: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static RNG: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0x9E37_79B9_7F4A_7C15);

pub fn rng_next() -> u64 {
    let mut x = RNG.load(std::sync::atomic::Ordering::Relaxed);
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    RNG.store(x, std::sync::atomic::Ordering::Relaxed);
    x
}

/// A tick count around `base`, +/- `spread`.
pub fn jitter(base: i32, spread: i32) -> i32 {
    if spread <= 0 {
        return base;
    }
    let n = (rng_next() % (2 * spread as u64 + 1)) as i32 - spread;
    (base + n).max(1)
}

static FARM_WAIT_UNTIL: std::sync::Mutex<Option<f64>> = std::sync::Mutex::new(None);

/// After returning home from a farm run, wait before harvesting again.
pub fn pause_farm(now: f64, seconds: f64) {
    if let Ok(mut w) = FARM_WAIT_UNTIL.lock() {
        *w = Some(now + seconds);
    }
}

pub fn clear_farm_wait() {
    *FARM_WAIT_UNTIL.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

pub fn farm_waiting(now: f64) -> bool {
    let mut guard = FARM_WAIT_UNTIL.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(until) = *guard {
        if now < until {
            return true;
        }
        *guard = None;
    }
    false
}
pub fn home_mode() -> bool {
    HOME_MODE.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_home_mode(v: bool) {
    HOME_MODE.store(v, std::sync::atomic::Ordering::Relaxed);
}

pub fn recording() -> bool {
    RECORDING.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn toggle_recording() -> bool {
    let on = !recording();
    RECORDING.store(on, std::sync::atomic::Ordering::Relaxed);
    RECORD_TICKS.store(0, std::sync::atomic::Ordering::Relaxed);
    on
}

pub fn recording_tick() -> bool {
    let n = RECORD_TICKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    if n >= 4 {
        RECORD_TICKS.store(0, std::sync::atomic::Ordering::Relaxed);
        true
    } else {
        false
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct MoveIntent {
    pub forward: f32,
    pub strafe: f32,
    pub jump: bool,
    pub sneak: bool,
}

static MOVE: std::sync::Mutex<MoveIntent> = std::sync::Mutex::new(MoveIntent {
    forward: 0.0,
    strafe: 0.0,
    jump: false,
    sneak: false,
});

pub fn set_move(forward: f32, strafe: f32, jump: bool, sneak: bool) {
    if let Ok(mut m) = MOVE.lock() {
        *m = MoveIntent { forward, strafe, jump, sneak };
    }
}

pub fn clear_move() {
    set_move(0.0, 0.0, false, false);
}

pub fn move_intent() -> MoveIntent {
    MOVE.lock().map(|m| *m).unwrap_or_default()
}

/// The one task the enabled toggles ask for. Standing still beats moving.
pub fn desired_task(c: &Config) -> &'static str {
    if !c.enabled {
        return "idle";
    }
    if c.mine_skyblock {
        "mine_skyblock"
    } else if c.mine_survival {
        "mine_survival"
    } else if c.auto_farm {
        "farm"
    } else if c.idle_mode {
        "idle_mode"
    } else if c.warden_task {
        "warden"
    } else if c.fight_mobs {
        "fight"
    } else {
        "idle"
    }
}
pub const MENU_W: f32 = 360.0;
pub const MENU_H: f32 = 206.0;
pub const MENU_ROW: f32 = 18.0;
pub const MENU_TOP: f32 = 30.0;
pub const MENU_COL_W: f32 = 172.0;
pub const MENU_PAD: f32 = 8.0;

static MENU_DIRTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn menu_dirty() -> bool {
    MENU_DIRTY.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn clear_menu_dirty() {
    MENU_DIRTY.store(false, std::sync::atomic::Ordering::Relaxed);
}

pub fn set_config(c: Config) {
    let mut guard = CONFIG.lock().unwrap_or_else(|e| e.into_inner());
    *guard = Some(c);
    MENU_DIRTY.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn menu_origin(rect: [f32; 4]) -> (f32, f32) {
    (
        rect[0] + rect[2] * 0.5 - MENU_W * 0.5,
        rect[1] + rect[3] * 0.5 - MENU_H * 0.5,
    )
}

pub fn menu_labels(c: &Config) -> Vec<String> {
    let on = |v: bool| if v { "ON" } else { "OFF" };
    vec![
        if started() { "Stop the bot".into() } else { "Start the bot".into() },
        format!("Mod: {}", on(c.enabled)),
        format!("HUD: {}", on(c.hud)),
        format!("Notifications: {}", on(c.notify)),
        format!("Auto eat: {}", on(c.auto_eat)),
        format!("Eat below: {}", c.eat_below),
        format!("Auto sell: {}", on(c.auto_sell)),
        format!("Debug log: {}", on(c.debug)),
        format!("Auto farm: {}", on(c.auto_farm)),
        format!("Idle mode: {}", on(c.idle_mode)),
        format!("Skyblock miner: {}", on(c.mine_skyblock)),
        format!("Survival miner: {}", on(c.mine_survival)),
        format!("Fight mobs: {}", on(c.fight_mobs)),
        format!("Warden task: {}", on(c.warden_task)),
        format!("Aim assist: {}", on(c.aim_assist)),
        format!("Warden wait: run {}", c.warden_wait_preset + 1),
    ]
}

/// Menu index at a GUI position, or None outside the rows.
pub fn menu_hit(rect: [f32; 4], mouse: [f32; 2]) -> Option<usize> {
    let (ox, oy) = menu_origin(rect);
    let x = mouse[0] - ox;
    let y = mouse[1] - oy;
    if x < MENU_PAD || x >= MENU_W - MENU_PAD || y < MENU_TOP {
        return None;
    }
    let row = ((y - MENU_TOP) / MENU_ROW).floor();
    if !(0.0..8.0).contains(&row) {
        return None;
    }
    let col = if x < MENU_PAD + MENU_COL_W { 0 } else if x < MENU_PAD + MENU_COL_W * 2.0 { 1 } else { return None };
    let index = col * 8 + row as usize;
    (index < 16).then_some(index)
}

static CLOSE_MENU: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn request_menu_close() {
    CLOSE_MENU.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn take_menu_close() -> bool {
    CLOSE_MENU.swap(false, std::sync::atomic::Ordering::Relaxed)
}

pub fn menu_activate(c: &mut Config, index: usize) {
    if index == 0 {
        if !c.enabled {
            return;
        }
        let on = !started();
        set_home_mode(false);
        if on {
            reset_stats();
        }
        set_started(on);
        request_menu_close();
        set_task("idle");
        return;
    }
    let settings_index = match index {
        1 => 0,
        2 => 1,
        3 => 2,
        4 => 3,
        5 => 4,
        6 => 13,
        7 => 12,
        8 => 5,
        9 => 6,
        10 => 7,
        11 => 8,
        12 => 9,
        13 => 10,
        14 => 11,
        15 => 14,
        _ => return,
    };
    cycle_setting(c, settings_index);
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_safe() {
        let c = Config::default();
        assert!(c.enabled && c.hud && c.auto_eat);
        assert!(!c.auto_farm && !c.mine_skyblock && !c.mine_survival && !c.fight_mobs);
        assert_eq!(c.eat_below, 14);
    }

    #[test]
    fn settings_cycle() {
        let mut c = Config::default();
        cycle_setting(&mut c, 0);
        assert!(!c.enabled);
        cycle_setting(&mut c, 4);
        assert_eq!(c.eat_below, 18);
        cycle_setting(&mut c, 4);
        assert_eq!(c.eat_below, 6);
        cycle_setting(&mut c, 5);
        assert!(c.auto_farm);
    }

    #[test]
    fn commands_start_stop_and_toggle() {
        let mut c = Config::default();
        assert!(apply_command(&mut c, &["start"]).is_ok());
        assert!(started());
        assert!(apply_command(&mut c, &["stop"]).is_ok());
        assert!(!started());
        assert!(apply_command(&mut c, &["toggle", "fight"]).is_ok());
        assert!(c.fight_mobs);
        assert!(apply_command(&mut c, &["eat", "10"]).is_ok());
        assert_eq!(c.eat_below, 10);
        assert!(apply_command(&mut c, &["nope"]).is_err());
    }

    #[test]
    fn reset_stats_clears_every_counter() {
        note_attack();
        note_movement(true);
        note_interaction();
        tick_stats(true);
        reset_stats();
        assert_eq!(stats(), (0, 0, 0, 0, 0));
        assert!(stats_line().contains("attacks 0"));
        assert!(stats_line().contains("movement 0"));
        assert!(stats_line().contains("interactions 0"));
    }

    #[test]
    fn hud_has_status() {
        let lines = hud_lines(&Config::default(), Some((1.0, 2.0, 3.0)), "survival");
        assert!(lines[0].contains("ArgusBot"));
        assert!(lines[2].contains("1 2 3"));
    }

    #[test]
    fn client_attack_confirmation_is_one_shot() {
        reset_client_attack();
        assert_eq!(take_client_attack(), None);
        note_client_attack(42, false);
        assert_eq!(take_client_attack(), Some(42));
        assert_eq!(take_client_attack(), None);
    }

    #[test]
    fn creeper_plan_keeps_distance_and_ground_only_strike() {
        let retreat = creeper_plan(2.0, true, false, 0, 1.0, false);
        assert_eq!((retreat.forward, retreat.strike), (-1.0, false));
        let stop = creeper_plan(2.6, true, false, 0, 1.0, false);
        assert_eq!((stop.forward, stop.strike), (0.0, true));
        let air = creeper_plan(2.6, false, false, 0, 1.0, false);
        assert_eq!((air.forward, air.strike), (0.0, false));
        let approach = creeper_plan(3.0, true, false, 0, 1.0, false);
        assert_eq!((approach.forward, approach.strike), (1.0, false));
        let using = creeper_plan(3.0, true, false, 0, 1.0, true);
        assert_eq!((using.forward, using.strike), (0.0, false));
    }

    #[test]
    fn start_key_debounce_handles_world_time_reset() {
        assert!(start_key_ready(1000));
        assert!(!start_key_ready(1001));
        assert!(!start_key_ready(1004));
        assert!(start_key_ready(1005));
        assert!(start_key_ready(50));
        assert!(!start_key_ready(54));
        assert!(start_key_ready(55));
    }
    #[test]
    fn golden_apple_ids_match() {
        assert!(is_golden_apple("minecraft:golden_apple"));
        assert!(is_golden_apple("minecraft:enchanted_golden_apple"));
        assert!(!is_golden_apple("minecraft:apple"));
        assert!(!is_golden_apple("minecraft:bread"));
    }
}
```

## mixins/argusbot/game_side.rs

```rust
// Game-side actions: AutoEat picks safe food from the hotbar, holds use, then stops.
use crate::game::kit_argusbot as m;

fn harmful(item: &str) -> bool {
    matches!(
        item,
        "minecraft:rotten_flesh"
            | "minecraft:spider_eye"
            | "minecraft:poisonous_potato"
            | "minecraft:pufferfish"
            | "minecraft:chicken"
            | "minecraft:suspicious_stew"
    )
}

fn start_eating(game: &mut crate::game::Game<'_>) -> Option<horizon_client::first_person::Hand> {
    if game.remote.is_some() {
        crate::game::remote::kit_argusbot_remote::use_remote(game);
        if game.using.is_some() {
            game.used_hand()
        } else {
            None
        }
    } else {
        game.use_item().ok().flatten()
    }
}

fn restore_eat_slot(game: &mut crate::game::Game<'_>, off_hand: bool) {
    if off_hand {
        *EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = None;
        return;
    }
    if let Some((previous, chosen)) = EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()).take() {
        if game.selected == chosen {
            game.selected = previous;
            crate::game::remote::kit_argusbot_remote::sync_carried(game);
        }
    }
}

fn stop_eating(game: &mut crate::game::Game<'_>, off_hand: bool) {
    if game.remote.is_some() {
        crate::game::remote::kit_argusbot_remote::release_remote_use(game);
        game.using = None;
    } else {
        let stack = if off_hand {
            game.offhand.clone()
        } else {
            game.held().cloned()
        };
        if let Some(stack) = stack {
            game.stop_using_item(&stack);
        }
    }
    restore_eat_slot(game, off_hand);
}

fn food_pair(
    game: &crate::game::Game<'_>,
    stack: &horizon_client::items::ItemStack,
) -> Option<(i32, f32)> {
    game.res
        .items()
        .get(&stack.item)
        .and_then(|i| i.food)
        .map(|(n, s)| (n as i32, s))
}

fn food_value(game: &crate::game::Game<'_>, stack: &horizon_client::items::ItemStack) -> Option<i32> {
    food_pair(game, stack).map(|(n, _)| n)
}

fn eat_reason() -> &'static str {
    match *EAT_REASON.lock().unwrap_or_else(|e| e.into_inner()) {
        1 => "hunger",
        2 => "low_sat",
        3 => "low_hp",
        _ => "none",
    }
}


pub fn auto_eat_tick(game: &mut crate::game::Game<'_>, c: &m::Config) {
    use horizon_client::first_person::Hand;
    let (food, saturation, hp) = match game.player.as_ref() {
        Some(p) => (
            p.health.food.food,
            p.health.food.saturation,
            p.health.health(),
        ),
        None => return,
    };
    m::set_hunger(food);
    let (cooldown, eating, ticks, off_hand) = m::eat_state();
    if eating {
        if c.debug {
            m::debug_log(
                c,
                &format!(
                    "EAT tick using={:?} right={} ticks={} food={} sat={:.2} hp={:.1} reason={} off={}",
                    game.using.map(|(_, t)| t),
                    game.right,
                    ticks,
                    food,
                    saturation,
                    hp,
                    eat_reason(),
                    game.offhand.as_ref().map_or(0, |s| s.count)
                ),
            );
        }
        if game.screen != crate::game::Screen::Playing {
            if c.debug {
                m::debug_log(c, &format!("EAT exit: screen food={food} sat={saturation:.2} hp={hp:.1} reason={}", eat_reason()));
            }
            game.right = false;
            stop_eating(game, off_hand);
            m::set_eat_state(0, false, 0, false);
            return;
        }
        game.right = true;
        if game.using.is_none() {
            if c.debug {
                m::debug_log(c, &format!("EAT exit: using_none ticks={ticks} food={food} sat={saturation:.2} hp={hp:.1} reason={}", eat_reason()));
            }
            game.right = false;
            restore_eat_slot(game, off_hand);
            m::set_eat_state(0, false, 0, false);
            return;
        }
        let next = ticks + 1;
        let use_ticks = game.using.map(|(_, t)| t as i32).unwrap_or(0);
        let finished = next > 6 && use_ticks + 2 < next;
        if next >= 50 || finished {
            if c.debug {
                m::debug_log(
                    c,
                    &format!("EAT exit: done next={next} use={use_ticks} food={food} sat={saturation:.2} hp={hp:.1} reason={}", eat_reason()),
                );
            }
            game.right = false;
            stop_eating(game, off_hand);
            let golden = *EAT_GOLDEN.lock().unwrap_or_else(|e| e.into_inner());
            if golden {
                *GOLDEN_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) =
                    if food <= 6 || hp <= 8.0 { 0 } else { 80 };
                *EAT_GOLDEN.lock().unwrap_or_else(|e| e.into_inner()) = false;
            }
            m::set_eat_state(20, false, 0, false);
        } else {
            m::set_eat_state(cooldown, true, next, off_hand);
        }
        return;
    }
    if game.screen != crate::game::Screen::Playing {
        return;
    }
    if !m::started() || !c.enabled || !c.auto_eat {
        return;
    }
    let eye = game.eye_position().unwrap_or([0.0; 3]);
    let near_hostile = game.mobs.iter().any(|mob| {
        if !mob.alive() || mob.kind.category != "monster" || neutral(&mob.kind.id) {
            return false;
        }
        let dx = mob.position.x - eye[0];
        let dy = mob.position.y + 1.0 - eye[1];
        let dz = mob.position.z - eye[2];
        dx * dx + dy * dy + dz * dz <= 25.0
    });
    if near_hostile && !(hp <= 8.0 || food <= 6) {
        return;
    }
    if cooldown > 0 {
        m::set_eat_state(cooldown - 1, false, 0, false);
        return;
    }
    let mut golden_cd = GOLDEN_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
    if *golden_cd > 0 {
        *golden_cd -= 1;
    }
    let golden_ready = *golden_cd == 0 || food <= 6 || hp <= 8.0;
    drop(golden_cd);

    let missing = (20 - food).max(1);
    let mut hotbar_food: Option<(usize, i32, f32)> = None;
    let mut hotbar_score = f64::INFINITY;
    for slot in 0..9 {
        let Some(stack) = game.inventory.get(slot).and_then(|s| s.as_ref()) else {
            continue;
        };
        if harmful(&stack.item) || m::is_golden_apple(&stack.item) {
            continue;
        }
        if let Some((n, sat)) = food_pair(game, stack) {
            let waste = if n >= missing {
                (n - missing) as f64
            } else {
                1000.0 + (missing - n) as f64
            };
            let score = waste - f64::from(sat) * 0.01;
            if score < hotbar_score {
                hotbar_score = score;
                hotbar_food = Some((slot, n, sat));
            }
        }
    }
    let has_hotbar_food = hotbar_food.is_some();
    let offhand_golden = game
        .offhand
        .as_ref()
        .is_some_and(|s| m::is_golden_apple(&s.item));
    let selected_golden = game.held().is_some_and(|s| m::is_golden_apple(&s.item));
    let golden_stop = food >= 20 && saturation >= 15.5;
    let golden_start = (food <= c.eat_below || saturation <= 6.0 || hp <= 14.0) && !golden_stop;
    let prefer_hotbar = hp >= 16.0 && food <= c.eat_below && has_hotbar_food;
    let offhand_ok = hp < 16.0 || saturation <= 6.0 || !has_hotbar_food || food > c.eat_below;
    let reason: u8 = if food <= c.eat_below {
        1
    } else if saturation <= 6.0 {
        2
    } else {
        3
    };
    if golden_start && golden_ready && !prefer_hotbar {
        if offhand_golden && offhand_ok && game.remote.is_some() {
            crate::game::remote::kit_argusbot_remote::use_off_hand(game);
            if game.using.is_some() {
                let eaten = game
                    .offhand
                    .as_ref()
                    .map(|s| s.item.to_string())
                    .unwrap_or_default();
                game.right = true;
                *EAT_GOLDEN.lock().unwrap_or_else(|e| e.into_inner()) = true;
                *EAT_REASON.lock().unwrap_or_else(|e| e.into_inner()) = reason;
                m::set_eat_state(0, true, 0, true);
                if c.debug {
                    m::debug_log(
                        c,
                        &format!(
                            "EAT start offhand={eaten} food={food} sat={saturation:.2} hp={hp:.1} reason={}",
                            eat_reason()
                        ),
                    );
                }
                if c.debug || c.notify {
                    game.native_chat(&format!("AutoEat offhand: {eaten}"));
                }
                return;
            }
        }
        if selected_golden {
            if let Some(hand) = start_eating(game) {
                let off = hand == Hand::Off;
                if off {
                    *EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = None;
                } else {
                    *EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()) =
                        Some((game.selected, game.selected));
                }
                game.right = true;
                *EAT_GOLDEN.lock().unwrap_or_else(|e| e.into_inner()) = true;
                *EAT_REASON.lock().unwrap_or_else(|e| e.into_inner()) = reason;
                m::set_eat_state(0, true, 0, off);
                let eaten = game
                    .held()
                    .map(|s| s.item.to_string())
                    .unwrap_or_default();
                if c.debug {
                    m::debug_log(
                        c,
                        &format!(
                            "EAT start main={eaten} food={food} sat={saturation:.2} hp={hp:.1} reason={}",
                            eat_reason()
                        ),
                    );
                }
                if c.debug || c.notify {
                    game.native_chat(&format!("AutoEat: {eaten}"));
                }
            }
            return;
        }
    }
    if food >= 20 || food > c.eat_below {
        return;
    }
    let offhand_food = game.offhand.as_ref().and_then(|s| {
        (!harmful(&s.item) && !m::is_golden_apple(&s.item))
            .then(|| food_value(game, s))
            .flatten()
    });
    if offhand_food.is_some() && game.remote.is_some() {
        crate::game::remote::kit_argusbot_remote::use_off_hand(game);
        if game.using.is_some() {
            let eaten = game
                .offhand
                .as_ref()
                .map(|s| s.item.to_string())
                .unwrap_or_default();
            game.right = true;
            *EAT_GOLDEN.lock().unwrap_or_else(|e| e.into_inner()) = false;
            *EAT_REASON.lock().unwrap_or_else(|e| e.into_inner()) = 1;
            m::set_eat_state(0, true, 0, true);
            if c.debug {
                m::debug_log(
                    c,
                    &format!(
                        "EAT start offhand={eaten} food={food} sat={saturation:.2} hp={hp:.1} reason=hunger"
                    ),
                );
            }
            if c.debug || c.notify {
                game.native_chat(&format!("AutoEat offhand: {eaten}"));
            }
            return;
        }
    }
    if let Some((slot, _, _)) = hotbar_food {
        let previous = game.selected;
        if previous != slot {
            game.selected = slot;
            crate::game::remote::kit_argusbot_remote::sync_carried(game);
        }
        if let Some(hand) = start_eating(game) {
            let off = hand == Hand::Off;
            if off {
                *EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = None;
            } else {
                *EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = Some((previous, slot));
            }
            let eaten = if off {
                game.offhand.as_ref().map(|s| s.item.to_string()).unwrap_or_default()
            } else {
                game.held().map(|s| s.item.to_string()).unwrap_or_default()
            };
            game.right = true;
            *EAT_GOLDEN.lock().unwrap_or_else(|e| e.into_inner()) = false;
            *EAT_REASON.lock().unwrap_or_else(|e| e.into_inner()) = 1;
            m::set_eat_state(0, true, 0, off);
            if c.debug {
                m::debug_log(
                    c,
                    &format!(
                        "EAT start main={eaten} food={food} sat={saturation:.2} hp={hp:.1} reason=hunger"
                    ),
                );
            }
            if c.debug || c.notify {
                game.native_chat(&format!("AutoEat{}: {eaten}", if off { " offhand" } else { "" }));
            }
        } else if game.selected == slot {
            game.selected = previous;
            crate::game::remote::kit_argusbot_remote::sync_carried(game);
            *EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        return;
    }
}

use std::sync::Mutex;

static EAT_SLOT: Mutex<Option<(usize, usize)>> = Mutex::new(None);
static EAT_GOLDEN: Mutex<bool> = Mutex::new(false);
static GOLDEN_COOLDOWN: Mutex<i32> = Mutex::new(0);
static EAT_REASON: Mutex<u8> = Mutex::new(0);

static FIGHT_COOLDOWN: Mutex<i32> = Mutex::new(0);
static FIGHT_TARGET: Mutex<Option<u32>> = Mutex::new(None);
static FIGHT_CLEAR: Mutex<i32> = Mutex::new(0);
static FIGHT_RETREAT: Mutex<bool> = Mutex::new(false);
static SWEEP_BACKOFF: Mutex<i32> = Mutex::new(0);
static FIGHT_TARGET_AGE: Mutex<(u32, i32)> = Mutex::new((0, 0));
static FIGHT_LAST_HP: Mutex<Option<f32>> = Mutex::new(None);
static KNOCKBACK_HOLD: Mutex<i32> = Mutex::new(0);
static KNOCKBACK_COOLDOWN: Mutex<i32> = Mutex::new(0);

static HAZARD_COOLDOWN: Mutex<i32> = Mutex::new(0);
static SKY_STATE: Mutex<(i32, i32, i32)> = Mutex::new((0, 0, 0));
static SELL_COOLDOWN: Mutex<i32> = Mutex::new(0);
static FARM_CLEAR: Mutex<i32> = Mutex::new(0);
static WARDEN_STATE: Mutex<(i32, i32, i32, i32, i32, i32)> = Mutex::new((0, 0, 0, 0, 0, 0));
static WARDEN_ARRIVAL: Mutex<(i32, bool)> = Mutex::new((0, false));
static WARDEN_POS: Mutex<(f64, f64, i32)> = Mutex::new((0.0, 0.0, 0));
static WARDEN_BACK_COOLDOWN: Mutex<i32> = Mutex::new(0);

fn is_target_ore(name: &str) -> bool {
    matches!(
        name,
        "minecraft:stone"
            | "minecraft:andesite"
            | "minecraft:diorite"
            | "minecraft:granite"
            | "minecraft:calcite"
            | "minecraft:tuff"
            | "minecraft:deepslate"
            | "minecraft:dripstone_block"
            | "minecraft:netherrack"
            | "minecraft:basalt"
            | "minecraft:blackstone"
            | "minecraft:end_stone"
            | "minecraft:cobblestone"
    ) || name.ends_with("_ore")
}

fn aim_at(game: &mut crate::game::Game<'_>, target: [f64; 3]) {
    let Some(eye) = game.eye_position() else {
        return;
    };
    let (dx, dy, dz) = (target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]);
    let horizontal = (dx * dx + dz * dz).sqrt();
    if horizontal < 1.0e-6 && dy.abs() < 1.0e-6 {
        return;
    }
    let yaw = (-dx).atan2(dz).to_degrees() as f32;
    let pitch = (-dy).atan2(horizontal).to_degrees() as f32;
    game.yaw += wrap_yaw(yaw - game.yaw);
    game.pitch = pitch.clamp(-90.0, 90.0);
    m::note_rotation(game.yaw, game.pitch);
}

/// Wrap yaw into [-180, 180), the range aim_at produces.
fn wrap_yaw(yaw: f32) -> f32 {
    (yaw + 180.0).rem_euclid(360.0) - 180.0
}

fn facing_target(game: &crate::game::Game<'_>, target: [f64; 3], max_deg: f32) -> bool {
    let Some(eye) = game.eye_position() else {
        return false;
    };
    let yaw = (-(target[0] - eye[0]))
        .atan2(target[2] - eye[2])
        .to_degrees() as f32;
    wrap_yaw(yaw - game.yaw).abs() <= max_deg
}

fn aim_at_smooth(game: &mut crate::game::Game<'_>, target: [f64; 3], step: f32) {
    let Some(eye) = game.eye_position() else {
        return;
    };
    let jitter = |range: f64| {
        ((m::rng_next() % 1000) as f64 / 1000.0 * 2.0 - 1.0) * range
    };
    let distance = ((target[0] - eye[0]).powi(2)
        + (target[1] - eye[1]).powi(2)
        + (target[2] - eye[2]).powi(2))
    .sqrt();
    let spread = if distance <= 3.0 { 0.05 } else { 0.18 };
    let tx = target[0] + jitter(spread);
    let ty = target[1] + jitter(spread * 0.67);
    let tz = target[2] + jitter(spread);
    let (dx, dy, dz) = (tx - eye[0], ty - eye[1], tz - eye[2]);
    let horizontal = (dx * dx + dz * dz).sqrt();
    if horizontal < 1.0e-6 && dy.abs() < 1.0e-6 {
        return;
    }
    let target_yaw = (-dx).atan2(dz).to_degrees() as f32;
    let pitch = (-dy).atan2(horizontal).to_degrees() as f32;
    let dyaw = wrap_yaw(target_yaw - game.yaw);
    let dpitch = pitch - game.pitch;
    let j1 = (m::rng_next() % 1000) as f32 / 1000.0;
    let j2 = (m::rng_next() % 1000) as f32 / 1000.0;
    let step_yaw = step * (0.35 + j1 * 0.60);
    let step_pitch = step * (0.30 + j2 * 0.55);
    let step_dyaw = if dyaw.abs() > step_yaw {
        dyaw.signum() * step_yaw
    } else {
        dyaw * (0.55 + j1 * 0.35)
    };
    let next_pitch = if dpitch.abs() > step_pitch {
        game.pitch + dpitch.signum() * step_pitch
    } else {
        game.pitch + dpitch * (0.50 + j2 * 0.35)
    };
    game.yaw += step_dyaw;
    game.pitch = next_pitch.clamp(-90.0, 90.0);
    m::note_rotation(game.yaw, game.pitch);
}

fn aim_assist_tick(game: &mut crate::game::Game<'_>) {
    if game.screen != crate::game::Screen::Playing {
        return;
    }
    if !game
        .player
        .as_ref()
        .is_some_and(|p| !p.health.dead_or_dying())
    {
        return;
    }
    let Some(eye) = game.eye_position() else {
        return;
    };
    let mut best: Option<([f64; 3], f64)> = None;
    for mob in &game.mobs {
        if !mob.alive() || mob.kind.category != "monster" || neutral(&mob.kind.id) {
            continue;
        }
        let centre = mob.bounds().center();
        let target = [centre.x, centre.y, centre.z];
        let d = ((target[0] - eye[0]).powi(2)
            + (target[1] - eye[1]).powi(2)
            + (target[2] - eye[2]).powi(2))
        .sqrt();
        let desired_yaw =
            wrap_yaw((-(target[0] - eye[0])).atan2(target[2] - eye[2]).to_degrees() as f32);
        if wrap_yaw(desired_yaw - game.yaw).abs() > 60.0 {
            continue;
        }
        if d <= 16.0 && best.is_none_or(|(_, bd)| d < bd) && !los_blocked(game, eye, target) {
            best = Some((target, d));
        }
    }
    if let Some((target, _)) = best {
        aim_at_smooth(game, target, 12.0);
    }
}

fn mine_skyblock(game: &mut crate::game::Game<'_>) {
    m::clear_move();
    {
        let mut state = SKY_STATE.lock().unwrap_or_else(|e| e.into_inner());
        if state.1 > 0 {
            state.1 -= 1;
            game.left = false;
            if state.2 % 20 == 0 {
                let r = m::rng_next();
                game.yaw += ((r % 41) as f32) - 20.0;
                game.pitch = (((r >> 8) % 21) as f32) - 10.0;
            }
            state.2 += 1;
            return;
        }
        state.0 += 1;
        if state.0 >= 6000 {
            state.0 = 0;
            state.1 = 1200;
            state.2 = 0;
            game.left = false;
            return;
        }
    }
    let Some(eye) = game.eye_position() else {
        game.left = false;
        return;
    };
    let (ex, ey, ez) = (
        eye[0].floor() as i32,
        eye[1].floor() as i32,
        eye[2].floor() as i32,
    );
    let mut best: Option<([f64; 3], f64)> = None;
    for dy in -2..=3 {
        for dx in -4..=4 {
            for dz in -4..=4 {
                let (x, y, z) = (ex + dx, ey + dy, ez + dz);
                let state = game.world.block(x, y, z);
                let name = &game.res.facts().get(state).name;
                if !is_target_ore(name) {
                    continue;
                }
                let centre = [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5];
                let d = ((centre[0] - eye[0]).powi(2)
                    + (centre[1] - eye[1]).powi(2)
                    + (centre[2] - eye[2]).powi(2))
                .sqrt();
                if d <= m::MAX_REACH && best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((centre, d));
                }
            }
        }
    }
    match best {
        Some((target, _)) => {
            aim_at(game, target);
            game.left = true;
            m::note_interaction();
        }
        None => {
            game.left = false;
            if game.world.game_time % 40 == 0 {
                let r = m::rng_next();
                game.yaw += ((r % 61) as f32) - 30.0;
                game.pitch = (((r >> 8) % 21) as f32) - 10.0;
            }
        }
    }
}

/// The authoritative attack: seed the tick's crosshair result with the bot's target, then use
/// Horizon's remote attack path, which sends Serverbound::Attack. Falls back to the local attack
/// when there is no remote (a server-side Game, never the window's).
fn send_attack(
    game: &mut crate::game::Game<'_>,
    index: usize,
    c: &m::Config,
    group: bool,
    neutral_near: bool,
    cooldown_before: i32,
) -> bool {
    use crate::game::remote::kit_argusbot_remote::{AttackOutcome, attack_seeded};
    if game.using.is_some() {
        return false;
    }
    let Some((i, dist, point)) = game
        .mob_hit_within(3.5)
        .filter(|(i, d, _)| *i == index && game.before_block(*d) && game.held_range_allows(*d))
    else {
        return false;
    };
    let (target_id, target_type) = (game.mobs[i].id, game.mobs[i].kind.id.to_string());
    game.hand = horizon_client::first_person::Hand::Main;
    let remote = game.remote.is_some();
    let swings_before = game.swings_started;
    let ticks_before = game.attack_ticks;
    let strength = game.hand_strength.scale(0.0, game.main_hand_attack_speed());
    let (ground, falling, sprinting) = game
        .player
        .as_ref()
        .map(|p| (p.ground.on_ground, p.velocity.y < 0.0, p.sprinting))
        .unwrap_or((false, false, false));
    let outcome = if remote {
        attack_seeded(game, i, dist, point)
    } else {
        game.attack_mob(i);
        game.swing_arm();
        AttackOutcome::Sent { instant: true }
    };
    let (name, ok) = match outcome {
        AttackOutcome::Sent { instant } => (if instant { "sent-instant" } else { "sent" }, true),
        AttackOutcome::Rejected => ("rejected", false),
    };
    m::debug_log(
        c,
        &format!(
            "ATTACK outcome={name} target={target_id} type={target_type} dist={dist:.1} strength={strength:.2} ground={ground} falling={falling} sprint={sprinting} group={group} neutral_near={neutral_near} cooldown_before={cooldown_before} hand={:?} swings={swings_before}->{} ticks={ticks_before}->{}",
            game.hand, game.swings_started, game.attack_ticks
        ),
    );
    ok
}
fn neutral(id: &str) -> bool {
    id.ends_with("enderman") || id.ends_with("piglin")
}


fn set_sprint(game: &mut crate::game::Game<'_>, on: bool) {
    use horizon_client::held::Source;
    use winit::keyboard::KeyCode;
    if on {
        if !game.keys.held_by(&KeyCode::ControlLeft, Source::Agent) {
            game.keys.press(KeyCode::ControlLeft, Source::Agent);
        }
        if !game.keys.held_by(&KeyCode::KeyW, Source::Agent) {
            game.keys.press(KeyCode::KeyW, Source::Agent);
        }
        if let Some(p) = game.player.as_mut() {
            if !p.sprinting {
                let _ = p.set_sprinting(true);
            }
        }
    } else {
        game.keys.release(&KeyCode::ControlLeft, Source::Agent);
        game.keys.release(&KeyCode::KeyW, Source::Agent);
        if let Some(p) = game.player.as_mut() {
            if p.sprinting {
                let _ = p.set_sprinting(false);
            }
        }
    }
}

static SPRINT_ON: Mutex<bool> = Mutex::new(false);

fn reset_sprint(game: &mut crate::game::Game<'_>) {
    use horizon_client::held::Source;
    use winit::keyboard::KeyCode;
    *SPRINT_ON.lock().unwrap_or_else(|e| e.into_inner()) = false;
    game.keys.release(&KeyCode::ControlLeft, Source::Agent);
    game.keys.release(&KeyCode::KeyW, Source::Agent);
    if let Some(p) = game.player.as_mut() {
        if p.sprinting {
            let _ = p.set_sprinting(false);
        }
    }
}

fn set_sprint_logged(game: &mut crate::game::Game<'_>, c: &m::Config, on: bool) {
    {
        let mut reported = SPRINT_ON.lock().unwrap_or_else(|e| e.into_inner());
        if *reported != on {
            *reported = on;
            if c.debug {
                m::debug_log(c, &format!("SPRINT {}", if on { "on" } else { "off" }));
            }
        }
    }
    set_sprint(game, on);
}

fn hazard_name(name: &str) -> bool {
    name.contains("lava")
        || name.contains("fire")
        || name.contains("magma")
        || name.contains("cactus")
        || name.contains("powder_snow")
        || name.contains("sweet_berry_bush")
}

fn safe_stand(game: &crate::game::Game<'_>, pos: [f64; 3]) -> bool {
    let bx = pos[0].floor() as i32;
    let by = (pos[1] + 0.25).floor() as i32;
    let bz = pos[2].floor() as i32;
    let ground = game.res.facts().get(game.world.block(bx, by - 1, bz));
    let feet = game.res.facts().get(game.world.block(bx, by, bz));
    let head = game.res.facts().get(game.world.block(bx, by + 1, bz));
    let supported = ground.full_collision
        || ground.name.ends_with("_slab")
        || ground.name.as_ref() == "minecraft:farmland"
        || ground.name.as_ref() == "minecraft:dirt_path";
    supported
        && !hazard_name(&ground.name)
        && ground.fluid_level == 0
        && !feet.full_collision
        && !hazard_name(&feet.name)
        && feet.fluid_level == 0
        && !head.full_collision
        && !hazard_name(&head.name)
        && head.fluid_level == 0
}

fn block_visible(
    game: &crate::game::Game<'_>,
    from: [f64; 3],
    to: [f64; 3],
    block: [i32; 3],
) -> bool {
    let dir = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if !len.is_finite() || len < 1.0e-6 {
        return true;
    }
    match game.clip_ray_fluids(from, dir, len, false) {
        Some(hit) => hit.pos == block,
        None => true,
    }
}

fn los_blocked(game: &crate::game::Game<'_>, from: [f64; 3], to: [f64; 3]) -> bool {
    let dir = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if !len.is_finite() || len < 1.0e-6 {
        return true;
    }
    let Some(hit) = game.clip_ray_fluids(from, dir, len, false) else {
        return false;
    };
    let hd = ((hit.point[0] - from[0]).powi(2)
        + (hit.point[1] - from[1]).powi(2)
        + (hit.point[2] - from[2]).powi(2))
    .sqrt();
    hd + 0.35 < len
}

fn yaw_axes(yaw: f32) -> ([f64; 2], [f64; 2]) {
    let rad = f64::from(yaw).to_radians();
    let forward = [-rad.sin(), rad.cos()];
    let left = [rad.cos(), rad.sin()];
    (forward, left)
}

fn fight(game: &mut crate::game::Game<'_>, warden_only: bool, c: &m::Config) {
    game.left = false;
    let Some(eye) = game.eye_position() else {
        m::clear_move();
        return;
    };

    let hp_now = game
        .player
        .as_ref()
        .map_or(20.0, |p| p.health.health());
    let holding = {
        let mut hold = KNOCKBACK_HOLD.lock().unwrap_or_else(|e| e.into_inner());
        let mut cd = KNOCKBACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
        if *cd > 0 {
            *cd -= 1;
        }
        let mut last = FIGHT_LAST_HP.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(prev) = *last {
            if hp_now + 1.2 < prev && *hold == 0 && *cd == 0 {
                *hold = 6;
                *cd = 30;
                m::debug_log(c, "KNOCKBACK hold");
            }
        }
        *last = Some(hp_now);
        if *hold > 0 {
            *hold -= 1;
            true
        } else {
            false
        }
    };
    let held_id = *FIGHT_TARGET.lock().unwrap_or_else(|e| e.into_inner());
    let mut best: Option<(usize, u32, [f64; 3], f64, bool)> = None;
    let mut held: Option<(usize, u32, [f64; 3], f64, bool)> = None;
    for (index, mob) in game.mobs.iter().enumerate() {
        if !mob.alive()
            || mob.kind.category != "monster"
            || neutral(&mob.kind.id)
            || (warden_only && !mob.kind.id.ends_with("warden"))
        {
            continue;
        }
        let centre = mob.bounds().center();
        let target = [centre.x, centre.y, centre.z];
        let d = ((target[0] - eye[0]).powi(2)
            + (target[1] - eye[1]).powi(2)
            + (target[2] - eye[2]).powi(2))
        .sqrt();
        let creeper = mob.kind.id.contains("creeper");
        let entry = (index, mob.id, target, d, creeper);
        if held_id == Some(mob.id) && d <= 32.0 && !los_blocked(game, eye, target) {
            held = Some(entry);
        }
        if d <= 32.0 && !los_blocked(game, eye, target) && best.is_none_or(|(_, _, _, bd, _)| d < bd) {
            best = Some(entry);
        }
    }
    let mut chosen = match (held, best) {
        (Some(h), Some(b)) if h.3 <= b.3 + 2.0 => Some(h),
        (_, b) => b,
    };
    let Some((index, target_id, target, dist, target_creeper)) = chosen else {
        let mut clear = FIGHT_CLEAR.lock().unwrap_or_else(|e| e.into_inner());
        if *clear < 60 {
            *clear += 1;
            if *clear == 60 {
                m::debug_log(c, "FIGHT area clear; holding");
            }
        }
        *FIGHT_TARGET.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *FIGHT_TARGET_AGE.lock().unwrap_or_else(|e| e.into_inner()) = (0, 0);
        *FIGHT_LAST_HP.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *KNOCKBACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *KNOCKBACK_HOLD.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        set_sprint_logged(game, c, false);
        m::clear_move();
        return;
    };
    *FIGHT_TARGET.lock().unwrap_or_else(|e| e.into_inner()) = Some(target_id);
    *FIGHT_CLEAR.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    let target_age = {
        let mut age = FIGHT_TARGET_AGE.lock().unwrap_or_else(|e| e.into_inner());
        if age.0 == target_id {
            age.1 += 1;
        } else {
            *age = (target_id, 0);
        }
        age.1
    };
    aim_at_smooth(game, target, 15.0);
    let (health, food) = game
        .player
        .as_ref()
        .map(|p| (p.health.health(), p.health.food.food))
        .unwrap_or((20.0, 20));
    if food <= 1 {
        m::set_started(false);
        m::set_task("idle");
        m::debug_log(c, "FIGHT disengage: starving");
        set_sprint_logged(game, c, false);
        m::clear_move();
        return;
    }
    {
        let mut retreating = FIGHT_RETREAT.lock().unwrap_or_else(|e| e.into_inner());
        if health < 10.0 {
            *retreating = true;
        } else if health >= 16.0 {
            *retreating = false;
        }
        if *retreating {
            set_sprint_logged(game, c, false);
            let (forward, _) = yaw_axes(game.yaw);
            let safe = game.player.as_ref().is_some_and(|p| {
                let back = [
                    p.position.x - forward[0] * 1.2,
                    p.position.y,
                    p.position.z - forward[1] * 1.2,
                ];
                safe_stand(game, back)
            });
            if safe {
                m::set_move(-1.0, 0.0, false, false);
            } else {
                m::clear_move();
            }
            return;
        }
    }
    let (on_ground, falling, sprinting) = game
        .player
        .as_ref()
        .map(|p| (p.ground.on_ground, p.velocity.y < 0.0, p.sprinting))
        .unwrap_or((false, false, false));
    let using = game.using.is_some();
    let charge = game.hand_strength.scale(0.0, game.main_hand_attack_speed());
    let nearby = game
        .mobs
        .iter()
        .filter(|mob| {
            if !mob.alive() || mob.kind.category != "monster" || neutral(&mob.kind.id) {
                return false;
            }
            let dx = mob.position.x - eye[0];
            let dy = mob.position.y + 1.0 - eye[1];
            let dz = mob.position.z - eye[2];
            dx * dx + dy * dy + dz * dz <= 16.0
        })
        .count();
    let sword = game
        .held()
        .is_some_and(|s| s.item.ends_with("_sword"));
    let neutral_near = game.mobs.iter().any(|mob| {
        if !mob.alive() || !neutral(&mob.kind.id) {
            return false;
        }
        let dx = mob.position.x - eye[0];
        let dy = mob.position.y + 1.0 - eye[1];
        let dz = mob.position.z - eye[2];
        dx * dx + dy * dy + dz * dz <= 20.25
    });
    let group = nearby >= 2 && sword && !neutral_near && !target_creeper;
    let mut cooldown = FIGHT_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
    if *cooldown > 0 {
        *cooldown -= 1;
    }
    if c.debug && dist > 2.6 && game.world.game_time % 20 == 0 {
        m::debug_log(
            c,
            &format!(
                "APPROACH dist={dist:.1} sprint={sprinting} ground={on_ground}"
            ),
        );
    }
    let mut strike = false;
    let can_jump_crit = game.player.as_ref().is_some_and(|p| {
        let bx = p.position.x.floor() as i32;
        let by = (p.position.y + 0.25).floor() as i32;
        let bz = p.position.z.floor() as i32;
        let feet = game.res.facts().get(game.world.block(bx, by, bz));
        let above = game.res.facts().get(game.world.block(bx, by + 2, bz));
        feet.fluid_level == 0 && !above.full_collision
    });
    if holding {
        set_sprint_logged(game, c, false);
        game.left = false;
        game.right = false;
        m::clear_move();
    } else if target_creeper {
        set_sprint_logged(game, c, false);
        let plan = m::creeper_plan(dist, on_ground, sprinting, *cooldown, charge, using);
        if plan.forward == 0.0 {
            m::clear_move();
        } else {
            m::set_move(plan.forward, 0.0, false, false);
        }
        strike = plan.strike;
    } else if group {
        let mut back = SWEEP_BACKOFF.lock().unwrap_or_else(|e| e.into_inner());
        if *back > 0 {
            *back -= 1;
            set_sprint_logged(game, c, false);
            m::set_move(-0.8, 0.4, false, false);
        } else if dist > 2.8 {
            if !using {
                set_sprint_logged(game, c, true);
                m::set_move(1.0, 0.0, false, false);
            } else {
                set_sprint_logged(game, c, false);
                m::clear_move();
            }
        } else if !on_ground {
            set_sprint_logged(game, c, false);
            if dist > 1.8 {
                m::set_move(0.5, 0.0, false, false);
            } else {
                m::clear_move();
            }
        } else {
            set_sprint_logged(game, c, false);
            m::clear_move();
            if on_ground && !sprinting && *cooldown == 0 && charge >= 0.98 && !using {
                strike = true;
            }
        }
    } else if !on_ground {
        let crit_window =
            falling && !sprinting && !using && dist <= 3.1 && charge >= 0.98 && *cooldown == 0;
        if crit_window {
            set_sprint_logged(game, c, false);
            if dist > 2.4 {
                m::set_move(0.7, 0.0, false, false);
            } else if dist < 1.2 {
                m::set_move(-0.5, 0.0, false, false);
            } else {
                m::clear_move();
            }
            strike = true;
        } else if dist > 3.5 {
            set_sprint_logged(game, c, true);
            m::set_move(0.7, 0.0, false, false);
        } else {
            set_sprint_logged(game, c, false);
            if dist > 2.4 {
                m::set_move(0.5, 0.0, false, false);
            } else if dist < 1.2 {
                m::set_move(-0.5, 0.0, false, false);
            } else {
                m::clear_move();
            }
        }
    } else if dist > 2.6 {
        if !using {
            set_sprint_logged(game, c, true);
            m::set_move(1.0, 0.0, false, false);
        } else {
            set_sprint_logged(game, c, false);
            m::clear_move();
        }
    } else {
        set_sprint_logged(game, c, false);
        let ready = !sprinting && *cooldown == 0 && charge >= 0.98 && !using;
        if can_jump_crit && target_age >= 4 && facing_target(game, target, 25.0) {
            m::set_move(0.0, 0.0, ready, false);
        } else {
            m::clear_move();
            if ready {
                strike = true;
            }
        }
    }
    if strike && target_age >= 2 && send_attack(game, index, c, group, neutral_near, *cooldown) {
        m::note_attack();
        m::note_interaction();
        *cooldown = m::jitter(12, 2);
        if group {
            *SWEEP_BACKOFF.lock().unwrap_or_else(|e| e.into_inner()) = 8;
        }
    }
}

static BOT_ACTIVE: Mutex<bool> = Mutex::new(false);
static ENV: Mutex<(&'static str, i32)> = Mutex::new(("unknown", 0));
static LAST_TASK: Mutex<&'static str> = Mutex::new("");

pub fn environment() -> &'static str {
    ENV.lock().map(|e| e.0).unwrap_or("unknown")
}

fn update_environment(game: &crate::game::Game<'_>) {
    let Some(player) = game.player.as_ref() else {
        return;
    };
    let (bx, by, bz) = (
        player.position.x.floor() as i32,
        player.position.y.floor() as i32,
        player.position.z.floor() as i32,
    );
    let mut solid = 0;
    for dx in -3..=3 {
        for dz in -3..=3 {
            for dy in 1..=10 {
                let state = game.world.block(bx + dx, by - dy, bz + dz);
                let facts = game.res.facts().get(state);
                if facts.full_collision && facts.fluid_level == 0 {
                    solid += 1;
                    break;
                }
            }
        }
    }
    let env = if solid < 10 { "skyblock" } else { "survival" };
    if let Ok(mut guard) = ENV.lock() {
        guard.0 = env;
    }
}

pub fn reset_state(game: &mut crate::game::Game<'_>) {
    let (_, eating, _, off_hand) = m::eat_state();
    if eating {
        game.right = false;
        stop_eating(game, off_hand);
    }
    *FIGHT_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *SWEEP_BACKOFF.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *FIGHT_TARGET.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *FIGHT_TARGET_AGE.lock().unwrap_or_else(|e| e.into_inner()) = (0, 0);
        *FIGHT_LAST_HP.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *KNOCKBACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *KNOCKBACK_HOLD.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *FIGHT_CLEAR.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *FIGHT_RETREAT.lock().unwrap_or_else(|e| e.into_inner()) = false;
    *WARDEN_STATE.lock().unwrap_or_else(|e| e.into_inner()) = (0, 0, 0, 0, 0, 0);
    *GOURD_LANE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *WARDEN_ARRIVAL.lock().unwrap_or_else(|e| e.into_inner()) = (0, false);
    *WARDEN_POS.lock().unwrap_or_else(|e| e.into_inner()) = (0.0, 0.0, 0);
            *WARDEN_BACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *IDLE_STATE.lock().unwrap_or_else(|e| e.into_inner()) = (0, false, 0.0);
    *LAST_TASK.lock().unwrap_or_else(|e| e.into_inner()) = "";
    m::clear_farm_wait();
    reset_sprint(game);
    *HAZARD_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *SKY_STATE.lock().unwrap_or_else(|e| e.into_inner()) = (0, 0, 0);
    *SELL_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *FARM_CLEAR.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *EAT_SLOT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *EAT_GOLDEN.lock().unwrap_or_else(|e| e.into_inner()) = false;
    *GOLDEN_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    *EAT_REASON.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    m::set_eat_state(0, false, 0, false);
    game.left = false;
    game.right = false;
    m::clear_move();
}
fn note_task(game: &mut crate::game::Game<'_>, c: &m::Config, task: &'static str) {
    let mut last = LAST_TASK.lock().unwrap_or_else(|e| e.into_inner());
    let changed = *last != task;
    if changed {
        *last = task;
        m::debug_log(c, &format!("TASK {task}"));
        if c.notify {
            game.native_chat(&format!("ArgusBot task: {task}"));
        }
    }
    drop(last);
    m::tick_stats(changed);
}

pub fn bot_tick(game: &mut crate::game::Game<'_>, c: &m::Config) {
    update_environment(game);
    if m::take_menu_close() && game.native_mod_screen() == Some(m::ID) {
        game.native_mod_screen_close(m::ID);
    }
    if !c.enabled && m::started() {
        m::set_started(false);
        m::set_task("idle");
        m::clear_move();
    }
    let alive = game
        .player
        .as_ref()
        .is_some_and(|p| !p.health.dead_or_dying());
    let control = m::started()
        && c.enabled
        && game.screen == crate::game::Screen::Playing
        && alive;
    if !control {
        if m::started() && c.enabled && alive {
            game.left = false;
            game.right = false;
            m::clear_move();
            set_sprint(game, false);
            return;
        }
        let mut active = BOT_ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
        if *active {
            reset_state(game);
            *active = false;
        }
        return;
    }
    *BOT_ACTIVE.lock().unwrap_or_else(|e| e.into_inner()) = true;
    if c.aim_assist && !m::home_mode() && m::desired_task(c) == "idle" {
        aim_assist_tick(game);
    }
    if game.using.is_some() || m::eat_state().1 {
        game.left = false;
        m::clear_move();
        set_sprint(game, false);
        return;
    }
    if m::home_mode() {
        m::set_task("home");
        note_task(game, c, "home");
        home_tick(game, c);
        return;
    }
    let task = m::desired_task(c);
    if task == "farm" {
        let now = game.world.game_time as f64 / 20.0;
        if m::farm_waiting(now) {
            game.left = false;
            m::clear_move();
            return;
        }
    }
    if task != "warden" {
        if let Ok(mut w) = WARDEN_STATE.lock() {
            *w = (0, 0, 0, 0, 0, 0);
        }
    }
    if task != "fight" {
        *FIGHT_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *SWEEP_BACKOFF.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *FIGHT_TARGET.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *FIGHT_TARGET_AGE.lock().unwrap_or_else(|e| e.into_inner()) = (0, 0);
        *FIGHT_LAST_HP.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *KNOCKBACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *KNOCKBACK_HOLD.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *FIGHT_CLEAR.lock().unwrap_or_else(|e| e.into_inner()) = 0;
        *FIGHT_RETREAT.lock().unwrap_or_else(|e| e.into_inner()) = false;
        reset_sprint(game);
    }
    if task != "farm" {
        *GOURD_LANE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
    m::set_task(task);
    note_task(game, c, task);
    match task {
        "mine_skyblock" => mine_skyblock(game),
        "fight" => fight(game, false, c),
        "warden" => warden_tick(game, c),
        "farm" => farm(game, c),
        "mine_survival" => mine_survival(game),
        "idle_mode" => idle_wander(game),
        _ => {
            game.left = false;
            m::clear_move();
        }
    }
}
#[derive(Clone, Copy)]
struct GourdLane {
    fx: f32,
    fz: f32,
    wall_side: i8,
    opp_wall: bool,
}

static GOURD_LANE: Mutex<Option<GourdLane>> = Mutex::new(None);

fn is_gourd_name(name: &str) -> bool {
    matches!(name, "minecraft:pumpkin" | "minecraft:melon")
}

fn is_lane_name(name: &str) -> bool {
    is_gourd_name(name)
        || matches!(name, "minecraft:pumpkin_stem" | "minecraft:melon_stem")
}

fn is_barrier_name(name: &str, full: bool) -> bool {
    if is_gourd_name(name) {
        return false;
    }
    full
        || name.ends_with("_slab")
        || name.ends_with("_stairs")
        || name.ends_with("_wall")
        || name.ends_with("_fence")
        || name.ends_with("_fence_gate")
        || name.ends_with("_trapdoor")
        || name.ends_with("_pane")
        || name == "minecraft:iron_bars"
        || name == "minecraft:glass"
}

fn is_floor_name(name: &str, full: bool) -> bool {
    full
        || name.ends_with("_slab")
        || name.ends_with("_stairs")
        || name == "minecraft:farmland"
        || name == "minecraft:dirt_path"
}

fn lane_cell_passable(game: &crate::game::Game<'_>, x: i32, by: i32, z: i32) -> bool {
    let ground = game.res.facts().get(game.world.block(x, by - 1, z));
    if !is_floor_name(&ground.name, ground.full_collision) || ground.fluid_level > 0 {
        return false;
    }
    for y in [by, by + 1] {
        let f = game.res.facts().get(game.world.block(x, y, z));
        if is_barrier_name(&f.name, f.full_collision) || f.fluid_level > 0 {
            return false;
        }
    }
    true
}

fn side_barrier(
    game: &crate::game::Game<'_>,
    feet: [f64; 3],
    fx: f32,
    fz: f32,
    sign: i8,
) -> bool {
    let by = (feet[1] + 0.25).floor() as i32;
    let bx = feet[0].floor() as i32;
    let bz = feet[2].floor() as i32;
    let left = [fz as f64, -fx as f64];
    for k in 1..=4 {
        let nx = (bx as f64 + 0.5 + left[0] * f64::from(sign) * k as f64).floor() as i32;
        let nz = (bz as f64 + 0.5 + left[1] * f64::from(sign) * k as f64).floor() as i32;
        for y in [by, by + 1] {
            let f = game.res.facts().get(game.world.block(nx, y, nz));
            if is_barrier_name(&f.name, f.full_collision) {
                return true;
            }
        }
    }
    false
}

fn nearest_lane_block(game: &crate::game::Game<'_>, eye: [f64; 3], max: f64) -> Option<[f64; 3]> {
    let bx = eye[0].floor() as i32;
    let by = eye[1].floor() as i32;
    let bz = eye[2].floor() as i32;
    let mut best: Option<([f64; 3], f64)> = None;
    for dy in -2..=2 {
        for dx in -8..=8 {
            for dz in -8..=8 {
                let (x, y, z) = (bx + dx, by + dy, bz + dz);
                let name = &game.res.facts().get(game.world.block(x, y, z)).name;
                if !is_lane_name(name) {
                    continue;
                }
                let c = [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5];
                let d = ((c[0] - eye[0]).powi(2)
                    + (c[1] - eye[1]).powi(2)
                    + (c[2] - eye[2]).powi(2))
                .sqrt();
                if d > 0.7 && d <= max && best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((c, d));
                }
            }
        }
    }
    best.map(|(c, _)| c)
}

fn walkable_len(game: &crate::game::Game<'_>, feet: [f64; 3], fx: f32, fz: f32) -> i32 {
    let bx = feet[0].floor() as i32;
    let by = (feet[1] + 0.25).floor() as i32;
    let bz = feet[2].floor() as i32;
    for k in 1..=8 {
        let x = bx + (fx as f64 * k as f64).round() as i32;
        let z = bz + (fz as f64 * k as f64).round() as i32;
        if !lane_cell_passable(game, x, by, z) {
            return k - 1;
        }
    }
    8
}

fn gourds_in_column(
    game: &crate::game::Game<'_>,
    feet: [f64; 3],
    fx: f32,
    fz: f32,
    column: i8,
    max: i32,
) -> i32 {
    let bx = feet[0].floor() as i32;
    let by = (feet[1] + 0.25).floor() as i32;
    let bz = feet[2].floor() as i32;
    let left = [fz as f64, -fx as f64];
    let mut count = 0;
    for k in 1..=max {
        let x = (bx as f64 + 0.5 + fx as f64 * k as f64 + left[0] * f64::from(column)).floor() as i32;
        let z = (bz as f64 + 0.5 + fz as f64 * k as f64 + left[1] * f64::from(column)).floor() as i32;
        for y in [by - 1, by, by + 1] {
            let name = &game.res.facts().get(game.world.block(x, y, z)).name;
            if is_gourd_name(name) {
                count += 1;
            }
        }
    }
    count
}

fn pick_gourd_lane(
    game: &crate::game::Game<'_>,
    eye: [f64; 3],
    feet: [f64; 3],
    yaw: f32,
) -> Option<GourdLane> {
    if nearest_lane_block(game, eye, 8.0).is_none() {
        return None;
    }
    let bx = feet[0].floor() as i32;
    let by = (feet[1] + 0.25).floor() as i32;
    let bz = feet[2].floor() as i32;
    let yaw_rad = f64::from(yaw).to_radians();
    let facing = [-yaw_rad.sin(), yaw_rad.cos()];
    let mut best: Option<(GourdLane, f64)> = None;
    for [fx, fz] in [[0.0f32, 1.0f32], [-1.0, 0.0], [0.0, -1.0], [1.0, 0.0]] {
        let nx = bx + fx as i32;
        let nz = bz + fz as i32;
        if !lane_cell_passable(game, nx, by, nz) {
            continue;
        }
        let left_blocked = side_barrier(game, feet, fx, fz, 1);
        let right_blocked = side_barrier(game, feet, fx, fz, -1);
        let wall_side = if left_blocked {
            1
        } else if right_blocked {
            -1
        } else {
            0
        };
        let opp_wall = wall_side != 0 && side_barrier(game, feet, fx, fz, -wall_side);
        let gourds = gourds_in_column(game, feet, fx, fz, 0, 8)
            + if wall_side != 0 {
                gourds_in_column(game, feet, fx, fz, -wall_side, 8)
            } else {
                0
            };
        let walk = walkable_len(game, feet, fx, fz);
        let align = fx as f64 * facing[0] + fz as f64 * facing[1];
        let score = gourds as f64 * 20.0 + walk as f64 * 2.0 + align * 3.0;
        if best.is_none_or(|(_, b)| score > b) {
            best = Some((
                GourdLane {
                    fx,
                    fz,
                    wall_side,
                    opp_wall,
                },
                score,
            ));
        }
    }
    best.map(|(lane, _)| lane)
}

fn nearest_lane_behind(
    game: &crate::game::Game<'_>,
    feet: [f64; 3],
    fx: f32,
    fz: f32,
    max: f64,
) -> bool {
    let bx = feet[0].floor() as i32;
    let by = (feet[1] + 0.25).floor() as i32;
    let bz = feet[2].floor() as i32;
    for dy in -2..=2 {
        for dx in -6..=6 {
            for dz in -6..=6 {
                let (x, y, z) = (bx + dx, by + dy, bz + dz);
                let name = &game.res.facts().get(game.world.block(x, y, z)).name;
                if !is_lane_name(name) {
                    continue;
                }
                let rx = x as f64 + 0.5 - feet[0];
                let rz = z as f64 + 0.5 - feet[2];
                if rx * f64::from(fx) + rz * f64::from(fz) < -0.5 {
                    return true;
                }
            }
        }
    }
    false
}

fn aim_gourd_ahead(
    game: &mut crate::game::Game<'_>,
    eye: [f64; 3],
    feet: [f64; 3],
    fx: f32,
    fz: f32,
    wall_side: i8,
    opp_wall: bool,
) -> bool {
    let bx = feet[0].floor() as i32;
    let by = (feet[1] + 0.25).floor() as i32;
    let bz = feet[2].floor() as i32;
    let left = [fz as f64, -fx as f64];
    let mut best: Option<([f64; 3], f64)> = None;
    for k in 1..=3 {
        for col in [0i8, if opp_wall { 0 } else { -wall_side }] {
            let x = (bx as f64 + 0.5 + fx as f64 * k as f64 + left[0] * f64::from(col)).floor() as i32;
            let z = (bz as f64 + 0.5 + fz as f64 * k as f64 + left[1] * f64::from(col)).floor() as i32;
            for y in [by - 1, by, by + 1] {
                let name = &game.res.facts().get(game.world.block(x, y, z)).name;
                if !is_gourd_name(name) {
                    continue;
                }
                let c = [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5];
                if !block_visible(game, eye, c, [x, y, z]) {
                    continue;
                }
                let d = ((c[0] - eye[0]).powi(2)
                    + (c[1] - eye[1]).powi(2)
                    + (c[2] - eye[2]).powi(2))
                .sqrt();
                if best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((c, d));
                }
            }
        }
    }
    if let Some((target, _)) = best {
        aim_at(game, target);
        true
    } else {
        false
    }
}

fn gourd_lane_tick(game: &mut crate::game::Game<'_>, c: &m::Config) -> bool {
    let Some(eye) = game.eye_position() else {
        return false;
    };
    let Some(player) = game.player.as_ref() else {
        return false;
    };
    let feet = [player.position.x, player.position.y, player.position.z];
    if game.using.is_some() {
        game.left = false;
        m::clear_move();
        return true;
    }
    let mut lane_opt = GOURD_LANE.lock().unwrap_or_else(|e| e.into_inner());
    if lane_opt.is_none() {
        let Some(lane) = pick_gourd_lane(game, eye, feet, game.yaw) else {
            return false;
        };
        *lane_opt = Some(lane);
    }
    let lane = lane_opt.unwrap();
    let lane_yaw = (-lane.fx).atan2(lane.fz).to_degrees();
    let default_yaw = if lane.opp_wall {
        lane_yaw
    } else {
        lane_yaw + lane.wall_side as f32 * 25.0
    };
    game.yaw = wrap_yaw(default_yaw as f32);
    game.pitch = 32.0;
    m::note_rotation(game.yaw, game.pitch);
    aim_gourd_ahead(
        game,
        eye,
        feet,
        lane.fx,
        lane.fz,
        lane.wall_side,
        lane.opp_wall,
    );
    let lane_wall = [
        f64::from(lane.wall_side) * lane.fz as f64,
        -f64::from(lane.wall_side) * lane.fx as f64,
    ];
    let desired = [
        lane.fx as f64 + lane_wall[0] * 0.45,
        lane.fz as f64 + lane_wall[1] * 0.45,
    ];
    let (fw, lw) = yaw_axes(game.yaw);
    let mut f = desired[0] * fw[0] + desired[1] * fw[1];
    let mut s = desired[0] * lw[0] + desired[1] * lw[1];
    let norm = (f * f + s * s).sqrt().max(1.0);
    f /= norm;
    s /= norm;
    m::set_move(f as f32, s as f32, false, false);
    let by = (feet[1] + 0.25).floor() as i32;
    let bx = feet[0].floor() as i32;
    let bz = feet[2].floor() as i32;
    let next_ok = lane_cell_passable(game, bx + lane.fx as i32, by, bz + lane.fz as i32);
    let ahead = [
        feet[0] + lane.fx as f64 * 0.85,
        feet[1],
        feet[2] + lane.fz as f64 * 0.85,
    ];
    let ahead_ok = lane_cell_passable(
        game,
        ahead[0].floor() as i32,
        by,
        ahead[2].floor() as i32,
    );
    if !next_ok || !ahead_ok {
        game.left = false;
        if nearest_lane_behind(game, feet, lane.fx, lane.fz, 6.0) {
            let fx = -lane.fx;
            let fz = -lane.fz;
            let wall_side = -lane.wall_side;
            let opp_wall = wall_side != 0 && side_barrier(game, feet, fx, fz, -wall_side);
            *lane_opt = Some(GourdLane {
                fx,
                fz,
                wall_side,
                opp_wall,
            });
        } else {
            *lane_opt = None;
            m::clear_move();
            let mut clear = FARM_CLEAR.lock().unwrap_or_else(|e| e.into_inner());
            *clear = (*clear + 1).min(120);
            if *clear >= 120 && c.has_home {
                m::set_home_mode(true);
            }
        }
        return true;
    }
    let yaw = f64::from(game.yaw).to_radians();
    let pitch = f64::from(game.pitch).to_radians();
    let dir = [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ];
    let allow_break = match game.clip_ray_fluids(eye, dir, 4.5, false) {
        None => true,
        Some(hit) => {
            let f = game.res.facts().get(game.world.block(
                hit.pos[0],
                hit.pos[1],
                hit.pos[2],
            ));
            is_gourd_name(&f.name)
                || (hit.pos[1] < by && !is_barrier_name(&f.name, f.full_collision))
        }
    };
    game.left = allow_break;
    if allow_break {
        m::note_interaction();
    }
    true
}
fn auto_sell_tick(game: &mut crate::game::Game<'_>, c: &m::Config) {
    let mut cd = SELL_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
    if *cd > 0 {
        *cd -= 1;
    } else if c.auto_sell {
        let used = game
            .inventory
            .iter()
            .filter(|s| s.as_ref().is_some_and(|st| st.count > 0))
            .count();
        if used >= 32 {
            game.click_command("sellall");
            *cd = 400;
        }
    }
}

fn farm(game: &mut crate::game::Game<'_>, c: &m::Config) {
    auto_sell_tick(game, c);
    let Some(eye) = game.eye_position() else {
        game.left = false;
        m::clear_move();
        return;
    };
    let Some(player) = game.player.as_ref() else {
        game.left = false;
        return;
    };
    let (px, py, pz) = (player.position.x, player.position.y, player.position.z);
    let (bx, by, bz) = (px.floor() as i32, (py + 0.25).floor() as i32, pz.floor() as i32);
    if gourd_lane_tick(game, c) {
        return;
    }
    let mut best: Option<([f64; 3], f64)> = None;
    for dy in -1..=2 {
        for dx in -8..=8 {
            for dz in -8..=8 {
                let (x, y, z) = (bx + dx, by + dy, bz + dz);
                let state = game.world.block(x, y, z);
                let name = &game.res.facts().get(state).name;
                let age = game
                    .pack
                    .assets
                    .registry
                    .state(state)
                    .and_then(|s| s.properties.get("age"))
                    .map(String::as_str);
                let mature = match &**name {
                    "minecraft:wheat" | "minecraft:carrots" | "minecraft:potatoes" => age == Some("7"),
                    "minecraft:beetroots" => age == Some("3"),
                    "minecraft:nether_wart" => age == Some("3"),
                    "minecraft:cocoa" => age == Some("2"),
                    "minecraft:melon" | "minecraft:pumpkin" => true,
                    _ => false,
                };
                if !mature {
                    continue;
                }
                let centre = [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5];
                let d = ((centre[0] - eye[0]).powi(2)
                    + (centre[1] - eye[1]).powi(2)
                    + (centre[2] - eye[2]).powi(2))
                .sqrt();
                if best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((centre, d));
                }
            }
        }
    }
    let Some((target, dist)) = best else {
        game.left = false;
        m::clear_move();
        {
            let mut clear = FARM_CLEAR.lock().unwrap_or_else(|e| e.into_inner());
            *clear += 1;
            if *clear >= 120 {
                *clear = 0;
                if c.has_home {
                    m::set_home_mode(true);
                    m::debug_log(c, "FARM clear -> returning home");
                }
            }
        }
        return;
    };
    *FARM_CLEAR.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    aim_at(game, target);
    if dist <= 3.0 {
        let block = [
            target[0].floor() as i32,
            target[1].floor() as i32,
            target[2].floor() as i32,
        ];
        if block_visible(game, eye, target, block) {
            game.left = true;
            m::note_interaction();
        } else {
            game.left = false;
        }
        m::clear_move();
        return;
    }
    game.left = false;
    let dx = target[0] - px;
    let dz = target[2] - pz;
    let h = (dx * dx + dz * dz).sqrt();
    if h < 1.0e-6 {
        m::clear_move();
        return;
    }
    let (nx, nz) = (px + dx / h * 1.5, pz + dz / h * 1.5);
    let below = game.world.block(nx.floor() as i32, by - 1, nz.floor() as i32);
    let facts = game.res.facts().get(below);
    let supported = facts.full_collision
        || facts.name.ends_with("_slab")
        || facts.name.as_ref() == "minecraft:farmland"
        || facts.name.as_ref() == "minecraft:dirt_path";
    if !supported || facts.fluid_level > 0 {
        m::clear_move();
        return;
    }
    let feet = game.world.block(nx.floor() as i32, by, nz.floor() as i32);
    let feet = game.res.facts().get(feet);
    if feet.fluid_level > 0 {
        m::clear_move();
        return;
    }
    let jump = target[1] > py + 0.6 || feet.full_collision;
    m::set_move(1.0, 0.0, jump, false);
}
fn mine_survival(game: &mut crate::game::Game<'_>) {
    let Some(player) = game.player.as_ref() else {
        game.left = false;
        m::clear_move();
        return;
    };
    let (px, py, pz) = (player.position.x, player.position.y, player.position.z);
    let feet = (py + 0.25).floor() as i32;
    let yaw = f64::from(game.yaw).to_radians();
    let (dirx, dirz) = (-yaw.sin(), yaw.cos());
    let tx = (px + dirx * 1.2).floor() as i32;
    let tz = (pz + dirz * 1.2).floor() as i32;

    let foot_state = game.world.block(tx, feet, tz);
    let head_state = game.world.block(tx, feet + 1, tz);
    let foot = game.res.facts().get(foot_state);
    let head = game.res.facts().get(head_state);
    let foot_clear = !foot.full_collision && foot.fluid_level == 0;
    let head_clear = !head.full_collision && head.fluid_level == 0;
    let hazard = foot.fluid_level > 0
        || head.fluid_level > 0
        || foot.name.contains("lava")
        || head.name.contains("lava")
        || foot.name.contains("water")
        || head.name.contains("water");
    if hazard {
        game.left = false;
        m::clear_move();
        let mut cd = HAZARD_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
        if *cd == 0 {
            game.yaw += 90.0;
            *cd = 40;
        } else {
            *cd -= 1;
        }
        return;
    } else if let Ok(mut cd) = HAZARD_COOLDOWN.lock() {
        *cd = 0;
    }
    if !foot_clear || !head_clear {
        let target = if !foot_clear {
            [f64::from(tx) + 0.5, f64::from(feet) + 0.5, f64::from(tz) + 0.5]
        } else {
            [f64::from(tx) + 0.5, f64::from(feet) + 1.5, f64::from(tz) + 0.5]
        };
        aim_at(game, target);
        game.left = true;
        m::note_interaction();
        m::clear_move();
        return;
    }
    game.left = false;
    let ground = game.world.block(tx, feet - 1, tz);
    let ground = game.res.facts().get(ground);
    if ground.full_collision && ground.fluid_level == 0 {
        m::set_move(1.0, 0.0, false, false);
    } else {
        m::clear_move();
    }
}

static IDLE_STATE: Mutex<(i32, bool, f64)> = Mutex::new((0, false, 0.0));

fn idle_wander(game: &mut crate::game::Game<'_>) {
    game.left = false;
    let Some(player) = game.player.as_ref() else {
        m::clear_move();
        return;
    };
    let (px, py, pz) = (player.position.x, player.position.y, player.position.z);
    let by = (py + 0.25).floor() as i32;
    let time = game.world.game_time;
    let mut state = IDLE_STATE.lock().unwrap_or_else(|e| e.into_inner());
    if state.0 <= 0 {
        state.1 = !state.1;
        state.0 = if state.1 { 160 + (time % 120) as i32 } else { 900 + (time % 600) as i32 };
        if state.1 {
            state.2 = ((time % 360) as f64).to_radians();
        }
    }
    state.0 -= 1;
    if !state.1 {
        drop(state);
        m::clear_move();
        return;
    }
    let angle = state.2;
    drop(state);
    game.yaw += wrap_yaw(angle.to_degrees() as f32 - game.yaw);
    let (dx, dz) = (-angle.sin(), angle.cos());
    let nx = px + dx * 1.5;
    let nz = pz + dz * 1.5;
    let below = game.world.block(nx.floor() as i32, by - 1, nz.floor() as i32);
    let below = game.res.facts().get(below);
    if !below.full_collision || below.fluid_level > 0 {
        m::clear_move();
        return;
    }
    m::set_move(1.0, 0.0, false, false);
}
fn home_tick(game: &mut crate::game::Game<'_>, c: &m::Config) {
    let Some(player) = game.player.as_ref() else {
        m::clear_move();
        return;
    };
    let (px, py, pz) = (player.position.x, player.position.y, player.position.z);
    let (hx, hy, hz) = (c.home[0], c.home[1], c.home[2]);
    let dx = hx - px;
    let dy = hy - py;
    let dz = hz - pz;
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    if dist < 1.5 {
        m::set_home_mode(false);
        if c.auto_farm {
            let now = game.world.game_time as f64 / 20.0;
            m::pause_farm(now, 20.0);
        }
        m::clear_move();
        return;
    }
    aim_at(game, [hx, hy + 1.0, hz]);
    let horizontal = (dx * dx + dz * dz).sqrt();
    if horizontal < 1.0e-6 {
        m::clear_move();
        return;
    }
    let nx = px + dx / horizontal * 1.5;
    let nz = pz + dz / horizontal * 1.5;
    let below = game.world.block(nx.floor() as i32, (py + 0.25).floor() as i32 - 1, nz.floor() as i32);
    let below = game.res.facts().get(below);
    if !below.full_collision || below.fluid_level > 0 {
        m::clear_move();
        return;
    }
    m::set_move(1.0, 0.0, dy > 0.6, false);
}

pub fn record_session(game: &mut crate::game::Game<'_>) {
    if !m::recording() || !m::recording_tick() {
        return;
    }
    let Some(p) = game.native_player() else {
        return;
    };
    let dir = game.native_data_dir(m::ID);
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("argusbot-recording.csv");
    let new = !path.exists();
    let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&path) else {
        return;
    };
    use std::io::Write;
    if new {
        let _ = writeln!(file, "tick,x,y,z,yaw,pitch");
    }
    let _ = writeln!(
        file,
        "{},{:.2},{:.2},{:.2},{:.1},{:.1}",
        game.world.game_time, p.x, p.y, p.z, p.yaw, p.pitch
    );
}
fn nearest_warden(game: &crate::game::Game<'_>, max_dist: f64) -> Option<[f64; 3]> {
    let eye = game.eye_position()?;
    let mut best: Option<([f64; 3], f64)> = None;
    for mob in &game.mobs {
        if !mob.alive() || !mob.kind.id.ends_with("warden") {
            continue;
        }
        let centre = mob.bounds().center();
        let target = [centre.x, centre.y, centre.z];
        let d = ((target[0] - eye[0]).powi(2)
            + (target[1] - eye[1]).powi(2)
            + (target[2] - eye[2]).powi(2))
        .sqrt();
        if d <= max_dist && best.is_none_or(|(_, bd)| d < bd) {
            best = Some((target, d));
        }
    }
    best.map(|(target, _)| target)
}

fn warden_tick(game: &mut crate::game::Game<'_>, c: &m::Config) {
    game.left = false;
    m::clear_move();
    let mut teleport = false;
    let mut swing_at = 0;
    let mut attack_target: Option<(usize, [f64; 3], f64)> = None;
    let mut look = false;
    {
        let mut s = WARDEN_STATE.lock().unwrap_or_else(|e| e.into_inner());
        if s.0 == 0 {
            s.1 = m::warden_wait(c.warden_wait_preset);
            s.0 = 1;
            s.2 = 0;
            s.3 = 0;
            s.4 = 0;
            *WARDEN_ARRIVAL.lock().unwrap_or_else(|e| e.into_inner()) = (0, false);
            *WARDEN_POS.lock().unwrap_or_else(|e| e.into_inner()) = (0.0, 0.0, 0);
            *WARDEN_BACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner()) = 0;
            m::debug_log(c, &format!("WARDEN waiting {}t", s.1));
        }
        s.3 += 1;
        {
            let mut cd = WARDEN_BACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
            if *cd > 0 {
                *cd -= 1;
            }
        }
        match s.0 {
            1 => {
                s.1 -= 1;
                if s.1 <= 0 {
                    s.0 = 2;
                    s.1 = 100;
                    teleport = true;
                }
            }
            2 => {
                s.1 -= 1;
                if s.1 <= 0 {
                    s.0 = 5;
                    let ticks = 30 + (m::rng_next() % 31) as i32;
                    let side = m::rng_next() % 2 == 0;
                    if let Ok(mut a) = WARDEN_ARRIVAL.lock() {
                        *a = (ticks, side);
                    }
                }
            }
            5 => {
                look = true;
                let (left, ticks) = {
                    let mut a = WARDEN_ARRIVAL.lock().unwrap_or_else(|e| e.into_inner());
                    a.0 -= 1;
                    (a.1, a.0)
                };
                if ticks <= 0 {
                    s.0 = 6;
                    s.1 = 20 + (m::rng_next() % 81) as i32;
                } else {
                    let mut side = if left { 1.0 } else { -1.0 };
                    let mut safe = false;
                    if let Some(feet) = game
                        .player
                        .as_ref()
                        .map(|p| [p.position.x, p.position.y, p.position.z])
                    {
                        let (_, left_axis) = yaw_axes(game.yaw);
                        let first = [
                            feet[0] + left_axis[0] * f64::from(side) * 1.2,
                            feet[1],
                            feet[2] + left_axis[1] * f64::from(side) * 1.2,
                        ];
                        safe = safe_stand(game, first);
                        if !safe {
                            let second = [
                                feet[0] - left_axis[0] * f64::from(side) * 1.2,
                                feet[1],
                                feet[2] - left_axis[1] * f64::from(side) * 1.2,
                            ];
                            if safe_stand(game, second) {
                                side = -side;
                                safe = true;
                            }
                        }
                    }
                    if safe {
                        m::set_move(0.0, side, false, false);
                    } else {
                        m::clear_move();
                    }
                }
            }
            6 => {
                s.1 -= 1;
                look = true;
                if s.1 <= 0 {
                    s.0 = 3;
                    s.4 = 0;
                }
            }
            3 => {
                let eye = game.eye_position().unwrap_or([0.0; 3]);
                look = true;
                let mut best: Option<(usize, [f64; 3], f64, f32, f32)> = None;
                for (index, mob) in game.mobs.iter().enumerate() {
                    if !mob.alive() || !mob.kind.id.ends_with("warden") {
                        continue;
                    }
                    let max_health = if mob.kind.max_health > 1.0 {
                        mob.kind.max_health
                    } else {
                        500.0
                    };
                    let weakened = mob.health <= max_health * 0.5;
                    let centre = mob.bounds().center();
                    let target = [centre.x, centre.y, centre.z];
                    let d = ((target[0] - eye[0]).powi(2)
                        + (target[1] - eye[1]).powi(2)
                        + (target[2] - eye[2]).powi(2))
                    .sqrt();
                    if c.debug && s.3 % 40 == 0 && d <= 16.0 {
                        m::debug_log(
                            c,
                            &format!(
                                "WARDEN seen id={} dist={:.1} hp={:.1}/{:.1} weakened={weakened}",
                                mob.id, d, mob.health, max_health
                            ),
                        );
                    }
                    if d <= 2.9 && best.is_none_or(|(_, _, bd, _, _)| d < bd) {
                        best = Some((index, target, d, mob.health, max_health));
                    }
                }
                if let Some((index, target, dist, hp, max_hp)) = best {
                    s.4 = 0;
                    let on_ground = game
                        .player
                        .as_ref()
                        .is_some_and(|p| p.ground.on_ground && !p.sprinting);
                    let using = game.using.is_some();
                    let charge = game.hand_strength.scale(0.0, game.main_hand_attack_speed());
                    let cd_ok = s.3 >= s.2;
                    if on_ground && !using && dist <= 2.9 && cd_ok && charge >= 0.95 {
                        attack_target = Some((index, target, dist));
                        swing_at = s.3 + 38;
                    } else if c.debug && s.3 % 20 == 0 {
                        m::debug_log(
                            c,
                            &format!(
                                "WARDEN gate dist={:.1} hp={hp:.1}/{max_hp:.1} ground={on_ground} using={using} cd={cd_ok} charge={charge:.2}",
                                dist
                            ),
                        );
                    }
                } else {
                    let mut approaching = false;
                    if let Some(p) = game.player.as_ref() {
                        if p.ground.on_ground && game.using.is_none() {
                            if let (Some(eye), Some(w)) =
                                (game.eye_position(), nearest_warden(game, 16.0))
                            {
                                let d = ((w[0] - eye[0]).powi(2)
                                    + (w[1] - eye[1]).powi(2)
                                    + (w[2] - eye[2]).powi(2))
                                .sqrt();
                                let feet = [p.position.x, p.position.y, p.position.z];
                                let yaw = f64::from(game.yaw).to_radians();
                                let ahead = [
                                    feet[0] - yaw.sin() * 1.2,
                                    feet[1],
                                    feet[2] + yaw.cos() * 1.2,
                                ];
                                if d > 2.9 && d <= 16.0 && safe_stand(game, ahead) {
                                    m::set_move(0.5, 0.0, false, false);
                                    approaching = true;
                                }
                                s.4 = 0;
                            }
                        }
                    }
                    if !approaching {
                        s.4 += 1;
                        if s.4 >= 60 {
                            s.0 = 4;
                            s.1 = 20 + (m::rng_next() % 41) as i32;
                        }
                    }
                }
            }
            4 => {
                s.1 -= 1;
                if s.1 <= 0 {
                    s.0 = 0;
                    teleport = true;
                    m::debug_log(c, "WARDEN complete; looping");
                }
            }
            _ => {}
        }

    }
    if look && attack_target.is_none() {
        if let Some(target) = nearest_warden(game, 16.0) {
            aim_at(game, target);
        }
    }
    if teleport {
        let mut cd = WARDEN_BACK_COOLDOWN.lock().unwrap_or_else(|e| e.into_inner());
        if *cd == 0 {
            *cd = 100;
            game.click_command("back");
            m::debug_log(c, "WARDEN /back");
        }
    }
    if let Some((index, target, _)) = attack_target {
        aim_at(game, target);
        if send_attack(game, index, c, false, false, -1) {
            if let Ok(mut s) = WARDEN_STATE.lock() {
                s.2 = swing_at;
            }
            m::note_attack();
            m::note_interaction();
            m::debug_log(c, &format!("WARDEN swing index={index}"));
        } else if c.debug && game.world.game_time % 20 == 0 {
            m::debug_log(c, "WARDEN attack rejected: no clear hit");
        }
    }
}






```

## mixins/argusbot/remote_attack.rs

```rust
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
    game.remote_use();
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
```

## mixins/argusbot/movement.rs

```rust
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
```

## mixins/argusbot/tick.rs

```rust
// Per-tick: load settings, track hunger, and run AutoEat while the bot is started.
fn argusbot_tick(game: &mut crate::game::Game<'_>) {
    use crate::game::kit_argusbot as m;
    if !game.native_window() {
        return;
    }
    if !game.native_on(m::ID) {
        if m::started() || m::eat_state().1 {
            m::set_started(false);
            m::set_task("idle");
            crate::game::kit_argusbot_game::reset_state(game);
        }
        return;
    }
    let c = m::ensure_config(|k| game.native_setting(m::ID, k));
    if game.native_player().is_none() {
        crate::game::kit_argusbot_game::reset_state(game);
        m::on_join();
        return;
    }
    if c.debug && game.swing.current.is_some() {
        m::debug_log(
            &c,
            &format!(
                "SWINGTICK ticks={} anim={:.2} hand={:?}",
                game.swing.ticks,
                game.swing.animation,
                game.swing.current.map(|s| s.hand)
            ),
        );
    }
    if m::menu_dirty() {
        let c = m::current();
        m::store_settings(&c, |k, v| game.native_set_setting(m::ID, k, v));
        m::clear_menu_dirty();
    }
    crate::game::kit_argusbot_game::auto_eat_tick(game, &c);
    crate::game::kit_argusbot_game::bot_tick(game, &c);
    crate::game::kit_argusbot_game::record_session(game);
}
```

## mixins/argusbot/key.rs

```rust
// Keys: U shows/hides the HUD, B starts or stops the bot.

fn argusbot_key(game: &mut crate::game::Game<'_>, key: &str, pressed: bool) {
    use crate::game::kit_argusbot as m;
    let cfg = m::current();
    if cfg.debug {
        m::debug_log(&cfg, &format!("KEY {key} pressed={pressed}"));
    }
    if !game.native_on(m::ID) {
        return;
    }
    for [name, _, default] in m::KEYS {
        if key != game.native_mod_key(m::ID, name, default) {
            continue;
        }
        if !pressed {
            continue;
        }
        if *name == "menu" {
            if game.native_mod_screen() == Some(m::ID) {
                game.native_mod_screen_close(m::ID);
            } else if game.native_playing() {
                game.native_mod_screen_open(m::ID);
            }
            continue;
        }
        if !game.native_playing() {
            continue;
        }
        match *name {
            "hud" => {
                let c = m::update_config(|c| c.hud = !c.hud);
                game.native_set_setting(m::ID, "hud", if c.hud { "1" } else { "0" });
                game.native_chat(if c.hud { "ArgusBot HUD shown" } else { "ArgusBot HUD hidden" });
            }
            "start" => {
                if !m::start_key_ready(game.world.game_time) {
                    continue;
                }
                let c = m::ensure_config(|k| game.native_setting(m::ID, k));
                if !c.enabled {
                    game.native_chat("ArgusBot is disabled in Options > Mods.");
                    continue;
                }
                let on = !m::started();
                m::set_home_mode(false);
                if on {
                    m::reset_stats();
                }
                m::set_started(on);
                m::set_task("idle");
                if !on {
                    crate::game::kit_argusbot_game::reset_state(game);
                }
                game.native_chat(if on {
                    "ArgusBot started"
                } else {
                    "ArgusBot stopped"
                });
                if game.native_mod_screen() == Some(m::ID) {
                    game.native_mod_screen_close(m::ID);
                }
            }
            _ => {}
        }
    }
}
```

## mixins/argusbot/command.rs

```rust
// /ab: status, start/stop, feature toggles and the auto-eat threshold.
fn argusbot_command(game: &mut crate::game::Game<'_>, command: &str, ran: &mut bool) {
    use crate::game::kit_argusbot as m;
    if !game.native_on(m::ID) {
        return;
    }
    let mut parts = command.split_whitespace();
    let Some(root) = parts.next() else {
        return;
    };
    if root != "ab" {
        return;
    }
    *ran = true;
    let args: Vec<&str> = parts.collect();
    let mut c = m::ensure_config(|k| game.native_setting(m::ID, k));
    if args.as_slice() == ["sethome"] {
        if let Some(p) = game.native_player() {
            c.has_home = true;
            c.home = [p.x, p.y, p.z];
            m::store_settings(&c, |k, v| game.native_set_setting(m::ID, k, v));
            game.native_chat(&format!("Home set to {:.1} {:.1} {:.1}", p.x, p.y, p.z));
        }
        return;
    }
    if args.as_slice() == ["swing"] {
        let before = game.swing.ticks;
        game.swing_arm();
        let line = format!(
            "ArgusBot swing: before={} after={} anim={:.2} started={}",
            before, game.swing.ticks, game.swing.animation, game.swings_started
        );
        game.native_chat(&line);
        return;
    }
    if args.as_slice() == ["sell"] {
        game.click_command("sellall");
        game.native_chat("ArgusBot: /sellall sent");
        return;
    }
    let result = m::apply_command(&mut c, &args);
    m::store_settings(&c, |k, v| game.native_set_setting(m::ID, k, v));
    match result {
        Ok(line) => game.native_chat(&line),
        Err(line) => game.native_chat(&line),
    }
}
```

## mixins/argusbot/settings.rs

```rust
// The settings page: every feature toggle and the eat threshold.
fn argusbot_settings(
    game: &mut crate::game::Game<'_>,
    mod_id: &str,
    buttons: &mut Vec<String>,
) {
    use crate::game::kit_argusbot as m;
    if mod_id != m::ID {
        return;
    }
    let c = m::ensure_config(|k| game.native_setting(m::ID, k));
    buttons.extend(m::setting_rows(&c));
}
```

## mixins/argusbot/click.rs

```rust
// A settings-row click cycles that option and keeps it.
fn argusbot_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    use crate::game::kit_argusbot as m;
    if mod_id != m::ID || !game.native_on(m::ID) {
        return;
    }
    m::ensure_config(|k| game.native_setting(m::ID, k));
    let c = m::update_config(|c| m::cycle_setting(c, button));
    m::store_settings(&c, |k, v| game.native_set_setting(m::ID, k, v));
}
```

## mixins/argusbot/hud.rs

```rust
// The HUD status box: version, running state, task, hunger and position.
fn argusbot_hud(
    game: &mut crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    corners: &mut horizon_client::extras_hud::Corners,
) {
    use crate::game::kit_argusbot as m;
    if !game.native_on(m::ID) {
        return;
    }
    let c = m::ensure_config(|k| game.native_setting(m::ID, k));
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
    let w = lines.iter().map(|l| game.native_text_width(l)).fold(0.0, f32::max) + 4.0;
    let h = 10.0 * lines.len() as f32 + 2.0;
    let (x, y) = corners.place(corner, w, h);
    if m::HUD_BACKGROUND != 0 {
        game.native_fill(batch, [x, y, w, h], m::HUD_BACKGROUND);
    }
    for (i, line) in lines.iter().enumerate() {
        game.native_text(batch, line, [x + 2.0, y + 2.0 + 10.0 * i as f32], m::HUD_INK, true);
    }
}
```

## mixins/argusbot/menu_render.rs

```rust
// Draws the ArgusBot menu over its own mod screen.
fn argusbot_menu_render(
    game: &crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    screen: &NativeScreenView<'_>,
) {
    use crate::game::kit_argusbot as m;
    if !game.native_on(m::ID) || game.native_mod_screen() != Some(m::ID) {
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
        [ox + m::MENU_PAD + m::MENU_COL_W - 4.0, oy + m::MENU_TOP, 1.0, 8.0 * m::MENU_ROW],
        0xFF38_3838,
    );
    let labels = m::menu_labels(&c);
    let hover = m::menu_hit(screen.rect, screen.mouse);
    for (i, label) in labels.iter().enumerate() {
        let col = i / 8;
        let row = i % 8;
        let x = ox + m::MENU_PAD + col as f32 * m::MENU_COL_W;
        let y = oy + m::MENU_TOP + row as f32 * m::MENU_ROW;
        if hover == Some(i) {
            game.native_fill(batch, [x - 2.0, y - 2.0, m::MENU_COL_W - 6.0, m::MENU_ROW], 0x50_FFFFFF);
        }
        let color = if i == 0 {
            if m::started() { 0xFFFF_7070 } else { 0xFF70FF_70 }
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
```

## mixins/argusbot/menu_click.rs

```rust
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
```

## mixins/argusbot/list.rs

```rust
// The mod's row in Options > Mods, and its keys (name, label, default key).
fn argusbot_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::kit_argusbot as m;
    mods.push(crate::game::native_hooks::NativeMod {
        id: m::ID.into(),
        title: format!("{} {}", m::NAME, m::VERSION),
        description: m::DESCRIPTION.into(),
        keys: m::KEYS.iter().map(|[n, l, d]| [n.to_string(), l.to_string(), d.to_string()]).collect(),
    });
}
```

## mixins/argusbot/client_attack.rs

```rust
// Records the target id of an attack that actually left for the server.
fn argusbot_client_attack(game: &mut crate::game::Game<'_>, target: u32, player: bool) {
    use crate::game::kit_argusbot as m;
    if !game.native_on(m::ID) {
        return;
    }
    m::note_client_attack(target, player);
}
```

## mixins/argusbot/horizon-mixin.toml

```toml
[mod]
id = "argusbot"
version = "0.4.40"
priority = 100

# Made with Horizon Translator's mod kit. It hooks only Horizon's native hook points (hooks API 360 in
# compatibility.json), so the launcher builds it on any Horizon that has them. The .hnmod names the commit it was
# made on.

[[module]]
id = "runtime"
file = "crates/horizon-client/src/game.rs"
name = "kit_argusbot"
source = "runtime.rs"

[[module]]
id = "game_side"
file = "crates/horizon-client/src/game.rs"
name = "kit_argusbot_game"
source = "game_side.rs"

[[injection]]
id = "tick"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_tick"
helper = "tick.rs"
bindings = [
  { name = "game", ty = "&mut crate::game::Game<'_>", value = "&mut *self" },
]

[[injection]]
id = "list"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_mods"
helper = "list.rs"
bindings = [
  { name = "mods", ty = "&mut Vec<crate::game::native_hooks::NativeMod>", value = "&mut *mods" },
]

[[injection]]
id = "hud"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_hud"
helper = "hud.rs"
bindings = [
  { name = "game", ty = "&mut crate::game::Game<'_>", value = "&mut *self" },
  { name = "batch", ty = "&mut horizon_client::hud::HudBatch", value = "&mut *batch" },
  { name = "corners", ty = "&mut horizon_client::extras_hud::Corners", value = "&mut *corners" },
]

[[injection]]
id = "key"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_key"
helper = "key.rs"
bindings = [
  { name = "game", ty = "&mut crate::game::Game<'_>", value = "&mut *self" },
  { name = "key", ty = "&str", value = "key" },
  { name = "pressed", ty = "bool", value = "pressed" },
]

[[injection]]
id = "command"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_command"
helper = "command.rs"
bindings = [
  { name = "game", ty = "&mut crate::game::Game<'_>", value = "&mut *self" },
  { name = "command", ty = "&str", value = "command" },
  { name = "ran", ty = "&mut bool", value = "&mut *ran" },
]

[[injection]]
id = "settings"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_settings"
helper = "settings.rs"
bindings = [
  { name = "game", ty = "&mut crate::game::Game<'_>", value = "&mut *self" },
  { name = "mod_id", ty = "&str", value = "mod_id" },
  { name = "buttons", ty = "&mut Vec<String>", value = "&mut *buttons" },
]

[[injection]]
id = "click"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_settings_click"
helper = "click.rs"
bindings = [
  { name = "game", ty = "&mut crate::game::Game<'_>", value = "&mut *self" },
  { name = "mod_id", ty = "&str", value = "mod_id" },
  { name = "button", ty = "usize", value = "button" },
]

[[injection]]
id = "movement"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_movement_input"
helper = "movement.rs"
bindings = [
  { name = "game", ty = "&crate::game::Game<'_>", value = "&*self" },
  { name = "forward", ty = "&mut f32", value = "&mut *forward" },
  { name = "strafe", ty = "&mut f32", value = "&mut *strafe" },
  { name = "jump", ty = "&mut bool", value = "&mut *jump" },
  { name = "sneak", ty = "&mut bool", value = "&mut *sneak" },
]
[[injection]]
id = "menu-render"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_screen_render_post"
helper = "menu_render.rs"
bindings = [
  { name = "game", ty = "&crate::game::Game<'_>", value = "&*self" },
  { name = "batch", ty = "&mut horizon_client::hud::HudBatch", value = "&mut *batch" },
  { name = "screen", ty = "&NativeScreenView<'_>", value = "screen" },
]

[[injection]]
id = "menu-click"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_screen_mouse_button_pressed_pre"
helper = "menu_click.rs"
bindings = [
  { name = "game", ty = "&crate::game::Game<'_>", value = "&*self" },
  { name = "screen", ty = "&NativeScreenView<'_>", value = "screen" },
  { name = "button", ty = "i32", value = "button" },
  { name = "modifiers", ty = "u32", value = "modifiers" },
  { name = "canceled", ty = "&mut bool", value = "&mut *canceled" },
]
[[injection]]
id = "client-attack"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_client_attack"
helper = "client_attack.rs"
bindings = [
  { name = "game", ty = "&mut crate::game::Game<'_>", value = "&mut *self" },
  { name = "target", ty = "u32", value = "target" },
  { name = "player", ty = "bool", value = "player" },
]
[[module]]
id = "remote_attack"
file = "crates/horizon-client/src/game/remote.rs"
name = "kit_argusbot_remote"
source = "remote_attack.rs"
```

## Cargo.toml

```toml
[package]
name = "horizon-mod-argusbot"
version = "0.4.40"
edition = "2024"
publish = false
description = "ArgusBot: Client-side farming bot for Horizon. No licensing, no Discord."

# The mod's logic and its tests (`cargo test`): the same file the bundle adds to the game.
[lib]
path = "mixins/argusbot/runtime.rs"

# Not part of any other workspace.
[workspace]
```

## compatibility.json

```json
{
    "game":  "26.3",
    "hooks":  360,
    "horizon_repository":  "https://github.com/horizon-rust/horizon",
    "horizon_revision":  "9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0",
    "horizon_mixins_repository":  "https://github.com/horizon-rust/horizon-mixins",
    "horizon_mixins_revision":  "5a64af938ec86b00d53d16a408aabc0038fb3e57"
}
```


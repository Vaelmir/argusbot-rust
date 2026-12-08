# ArgusBot Warden Task Audit (0.4.6)

Audit of `warden_tick()` in `mixins/argusbot/game_side.rs` against Horizon `9f42064c11efe7ef3e5ed2baad7ddc2a3b36eea0`.
No Warden code was changed in 0.4.6. This report is Phase 2 only.

## 1. Current state-machine diagram

```mermaid
stateDiagram-v2
    [*] --> S0
    S0: 0 INIT
    S1: 1 WAIT
    S2: 2 POST_BACK
    S5: 5 SIDE_MOVE
    S6: 6 SETTLE
    S3: 3 DETECT_ATTACK
    S4: 4 RETURN_DONE

    S0 --> S1: set wait = warden_wait(preset)
    S1 --> S2: countdown ends; click "back"
    S2 --> S5: 20 ticks; random 30..60 side ticks
    S5 --> S6: side movement ends; random 20..100 wait
    S6 --> S3: wait ends; reset no-warden counter
    S3 --> S3: warden alive, <=50% HP, <=3.5 m, stationary, charged
    S3 --> S4: no valid warden for 60 ticks
    S4 --> S0: countdown ends; click "back"; stopped
```

## 2. Task behavior in execution order

`WARDEN_STATE` is `(s0, s1, s2, s3, s4, s5)`.

| Field | Actual meaning |
|---|---|
| `s0` | state |
| `s1` | per-state countdown (wait, 20-tick post-back, settle, return) |
| `s2` | absolute next-swing tick (`s3 + 38` after a successful swing) |
| `s3` | free-running tick counter, incremented once per `warden_tick`, reset only in state 0 |
| `s4` | no-warden counter in state 3 |
| `s5` | unused, always 0 |

`WARDEN_ARRIVAL` is `(ticks, left_side)`, set in state 2 and consumed in state 5.
`WARDEN_POS` is `(last_x, last_z, stationary_ticks)`, used only in state 3.

Execution:

1. State 0 sets the random wait from `warden_wait(preset)`:
   - preset 0: 1200..3600 ticks
   - preset 1 (default): 2400..4800
   - preset 2: 6000..8400
   - preset 3: 8400..12000
   Then state 1.
2. State 1 counts down, then `game.click_command("back")` and state 2 for 20 ticks.
3. State 5 strafes left/right (`set_move(0, ±1, false, false)`) for 30..60 ticks, then state 6.
4. State 6 waits 20..100 ticks, then state 3.
5. State 3 scans `game.mobs` for `kind.id.ends_with("warden")`, alive, `health <= max_health * 0.5`, within 3.5 m of the player's eye.
6. A valid warden resets `s4`. The stationary detector compares `player.position.x/z` with `WARDEN_POS`. Movement greater than 0.002 resets the stationary counter; otherwise it increments. It needs 25 ticks.
7. Attack gate: on ground, not sprinting, stationary, distance <= 3.5, `s3 >= s2`, charge >= 0.95. `send_attack()` still performs the normal target-ID, block-occlusion and reach checks.
8. A successful `send_attack` sets `s2 = s3 + 38` and records stats. This is a 38-tick task-specific gate, not `FIGHT_COOLDOWN`.
9. No valid warden for 60 consecutive state-3 ticks -> state 4, random 20..60 wait -> state 0, `click_command("back")`, stop and set task idle.

## 3. Confirmed source-level defects

### VERIFIED

1. **Warden-position state is not reset when the task changes away.**
   `bot_tick()` clears `WARDEN_STATE` when `task != "warden"` but leaves `WARDEN_ARRIVAL` and `WARDEN_POS` untouched. `reset_state()` clears them only on stop, disable, disconnect or death. If a Warden run is interrupted by changing tasks and then restarted without one of those lifecycle events, the stale stationary counter can make the first attack gate pass earlier than the intended 25 stationary ticks.
   Minimal proposed fix: in the existing `if task != "warden"` block, also set `WARDEN_ARRIVAL = (0, false)` and `WARDEN_POS = (0.0, 0.0, 0)`. Low risk. Not applied in 0.4.6.

2. **`s5` is unused.** Dead state field; no functional effect. Remove later or document.

3. **The Warden must already be at or below 50% health before the task attacks.** If the server does not provide that phase, the task never attacks and exits after about 5 seconds in state 3 (60 ticks) plus the state-4 wait. This is intentional in the source but easy to misread as a failed attack.

4. **`s2 = s3 + 38` is a task-specific attack gate, not the 12±2 `FIGHT_COOLDOWN`.** The two cooldowns are independent and must not be conflated in later changes.

### LIKELY

1. **`WARDEN_POS` starts at `(0,0,0)`.** On a first run, the stationary detector sees a "move" (unless the player is at the origin) and resets its counter once. That is a one-tick delay, not a blocker. Initializing it from the player position on entry to state 3 would make the intent explicit.
2. **A warden behind a block is never attacked because `send_attack()` rejects it, but the task has no debug event explaining that rejection.** The task will eventually time out. This is correct behavior with poor observability.
3. **The stationary check only samples x/z and only while a valid warden is within 3.5 m.** External knockback, a fall or a server teleport can change the position between scans; the next scan resets the counter. This is conservative but not a defect.

### UNCONFIRMED

1. **`/back` availability and semantics on the target server.** The task sends `click_command("back")`; no Horizon source establishes that the server accepts it or where it teleports.
2. **Whether the Warden's server-side detection requires exact immobility** beyond the observed x/z delta. The task clears movement every tick but does not zero velocity or cancel knockback.
3. **Whether the target server exposes the Warden's health at the expected 50% phase** and whether `mob.health` is current for the task's scan.

## 4. Attack-gate audit

| Gate | Source | Effect |
|---|---|---|
| `mob.alive()` | Mob list | rejects dead/despawning |
| `kind.id.ends_with("warden")` | registry id | only Wardens |
| `health <= max_health * 0.5` | Mob health | only weakened phase |
| distance <= 3.5 | eye to bounds center | prevents out-of-reach selection |
| `on_ground && !sprinting` | player state | stable attack base |
| stationary >= 25 ticks | `WARDEN_POS` | movement cancels attack |
| `s3 >= s2` | absolute tick gate | 38-tick swing interval |
| `charge >= 0.95` | hand strength | full attack charge |
| `send_attack()` | shared path | target id, block occlusion, reach |

The Warden cannot attack through a wall because `send_attack()` still uses `before_block()` and `held_range_allows()`. It cannot attack a target outside the shared reach even if the 3.5 m prefilter passes.

## 5. Potential causes of unexpected damage or failed attacks

- Warden above 50% health -> no attack, state 4 timeout.
- Warden behind a block -> `send_attack()` returns false, no swing, state 4 timeout.
- Player moving, sprinting, airborne or below 0.95 charge during the scan -> no attack.
- `/back` missing or denied -> the player stays at the destination; states 2/5 still run.
- Stale `WARDEN_POS` after a task change -> early stationary gate (LIKELY).
- Server-side warden mechanics outside the client's knowledge -> UNCONFIRMED.

## 6. Missing debug information

Currently only `WARDEN waiting Nt`, `WARDEN swing index=N` and `WARDEN done` are logged. Missing:
- every state transition with state and countdown;
- warden target id, distance, health/max and health percentage;
- stationary counter and the reason an attack gate failed (airborne, sprinting, charge, cooldown, no target);
- `/back` command dispatch;
- why state 3 ended (timeout vs. task stop).

## 7. Unit tests that should be added

The state machine is currently embedded in `warden_tick()` and cannot be tested without a `Game`. A later refactor should extract a pure `warden_step(state, inputs) -> (state, actions)` helper and add:
- wait -> post-back -> side -> settle transitions with the configured ranges;
- 60-tick no-warden timeout -> return -> done;
- 50% health acceptance boundary;
- stationary tracker reset on movement and 25-tick threshold;
- 38-tick swing gate and charge gate;
- reset of `WARDEN_ARRIVAL`/`WARDEN_POS` on task exit.

These tests were not added in 0.4.6 because Phase 1 must not change the Warden implementation.

## 8. In-game acceptance checklist

1. Preset 0 starts a Warden run and reaches state 3 without manual input.
2. A Warden above 50% health is ignored and the task exits via state 4 without a swing.
3. A Warden at or below 50% within 3.5 m is attacked only after 25 stationary ticks and at full charge.
4. Moving during the 25-tick window prevents the swing; stopping restarts the window.
5. A Warden behind a wall is not attacked and the task exits; add the missing debug line before testing.
6. `/back` executes at the start and at completion and the player returns to the expected position.
7. Toggling the Warden task off and on again does not inherit a stale stationary counter (current expected failure; verify the proposed reset).
8. Stopping ArgusBot or disabling the mod during states 1/3/5 clears movement and Warden state.

## 9. Recommended changes, ranked

| Rank | Change | Risk | Status |
|---|---|---|---|
| High | Reset `WARDEN_ARRIVAL` and `WARDEN_POS` in the `task != "warden"` guard | low | proposed, not applied |
| Medium | Add state/transition and attack-gate-reason debug logs | low | proposed |
| Medium | Initialize `WARDEN_POS` from the player position on state 3 entry | low | proposed |
| Low | Remove or document unused `s5` | low | proposed |
| Hold | Change the 50% health gate or the 38-tick gate | high | needs runtime evidence |

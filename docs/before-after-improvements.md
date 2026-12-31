# Mochi Before vs. After Improvements Log

This log covers the changes in Mochi 5.1.1 and 5.1.2. The measurements come from an Apple M2 MacBook Air. Results depend on the page, hardware and provider.

---

## Headline Summary

| Area | Before | After | Measured Gain / Change |
|---|---:|---:|---|
| Post-click browser CV wait (std, warm) | `224.8 ms` (`61.5` cap + `163.4` poll) | `24.0 ms` settle | **`200.8 ms/click` saved (89.3%)** |
| Post-click browser CV wait (realtime, warm) | `216.1 ms` (`61.5` cap + `154.6` poll) | `24.0 ms` settle | **`192.1 ms/click` saved (88.9%)** |
| Post-click browser CV wait (incl. cold `492.1 ms` cap) | `309.6 ms` std / `302.4 ms` rt | `24.0 ms` settle | **`285.6` / `278.4 ms/click` saved (92.2% / 92.1%)** |
| End-to-end post-click on 90-node macOS page | `~807 ms` (`225` CV + `582` UIA) | `~606 ms` (`24` settle + `582` UIA) | **~25% faster per click** |
| 90-node DOM prompt (unchanged turn) | `2,224 tok` | `22 tok` | **`2,202 tok` saved (99.0%)** |
| 90-node DOM prompt (1 state toggle) | `2,227 tok` | `46 tok` | **`2,181 tok` saved (97.9%)** |
| 90-node DOM prompt (5-turn browser workflow) | `11,153 tok` | `2,391 tok` | **`8,762 tok` saved (78.6%)** |
| Live token usage UI (`model.rs`) | Loud bordered card, nested boxes, green pills | Minimal hairline section (`Rate / Used / Remaining / Saved`) | **`+78 / -157` lines (`-79` net)** |
| Ambient noise rejection (`noise_floor = 0.003`) | Passed 38 Hz rumble, 60 Hz hum, `0.008` distant voice | Rejects all three; keeps nearby `0.035`–`0.080` commands | **3 extra false-trigger classes blocked** |
| Multi-step ("long") tasks | Could stop after step 1 and ask "what next?" | Continues all remaining parts (max 2 auto-retries) | **Stops premature hand-back on multi-step goals** |
| First-launch sign-in (`agy acp`) | Cold background warm-up ran while signed out (`Failed to fetch` timeout) | Skips warm-up unless signed in (`Some(true)` / not `Some(false)`) | **No spurious browser auth timeout** |
| Voice shutdown & mic backoff | Could exit before dropping mic stream; blocked quit/mute for `2s` sleep | Waits up to `1s` on condvar; uses interruptible `recv_timeout(2s)` | **Clean mic release & instant mute/quit** |
| Full unit test suite (7 crates) | — | **`524 passed, 0 failed, 7 ignored`** | All existing + new tests green |

---

## 1. Faster Post-Click Processing (v5.1.2)

**Files:** [`crates/mochi-agent/src/executor.rs`](../crates/mochi-agent/src/executor.rs) (`+92 / -9` lines)

### Small improvements recorded
- Extracted `can_skip_cv_for_targeted_control(tool, args, last_snap)` so the skip policy is explicit and unit-tested.
- Extended CV skip beyond non-browser native UIA apps to **DOM-rich browser/Chromium pages** (`>= 12` interactive nodes) when:
  - `tool` is `"click"`, `"select"`, or `"toggle"`
  - target is **not** raw `(x, y)` coordinates
  - `id` or `name` is provided and resolves via `last_snap.find_node(id, name)`
  - resolved node `role` is an accessible control: `btn`, `link`, `tab`, `menu`, `chk`, `rad`, or `item`.
- Kept CV capture and polling **on** for:
  - raw `(x, y)` clicks
  - `canvas` / `img` / custom elements
  - sparse pages (`< 12` interactive nodes) and zero-UIA GPU processes
  - `open_url`, `open_app`, `open_path`, `scroll`, `drag`, `draw_strokes`, `switch_tab`, `window_control`, `focus_window`, `wait`, and browser `hotkey`.
- Kept `verify_target` (`ProtectedField` / `StaleTarget`), download/popup trigger guards, and `settle_ms = 24 ms` untouched.
- Added unit test `skips_cv_only_for_targeted_accessible_browser_controls` covering button skip, raw `(x, y)`, `canvas`, `hotkey`, and sparse page.

### Measured CV latency (real macOS screen, 5 trials)

| Trial | CV Capture | Standard Poll (`75/135/18`) | Realtime Poll (`45/85/14`) |
|---|---:|---:|---:|
| Trial 0 (cold) | `492.1 ms` | `156.6 ms` | `155.6 ms` |
| Trial 1 (warm) | `59.7 ms` | `165.3 ms` | `161.9 ms` |
| Trial 2 (warm) | `60.3 ms` | `156.6 ms` | `149.7 ms` |
| Trial 3 (warm) | `64.4 ms` | `165.6 ms` | `150.8 ms` |
| Trial 4 (warm) | `61.4 ms` | `165.9 ms` | `155.9 ms` |
| **Warm average (trials 1–4)** | **`61.5 ms`** | **`163.4 ms`** | **`154.6 ms`** |
| **All-trials average (0–4)** | **`147.6 ms`** | **`162.0 ms`** | **`154.8 ms`** |

- Note: even in `realtime` mode (`45/85/14`), each macOS screen capture inside the poll takes `~60 ms`, so the poll still ran `~155 ms`.
- Note: `executor.rs` already discarded CV frames slower than `85 ms` (such as the `492.1 ms` cold capture), but only *after* paying that capture time.

---

## 2. Lossless DOM-Delta Prompt Compression (v5.1.2)

**Files:** [`crates/mochi-uia/src/types.rs`](../crates/mochi-uia/src/types.rs) (`+236 / -62` lines), [`crates/mochi-agent/src/harness.rs`](../crates/mochi-agent/src/harness.rs) (`+165 / -3` total incl. multi-step guard)

### Before
- Every single turn after every click re-serialized and resent the entire `to_compact_prompt(90)` DOM (measured `5,852 chars / ~1,463 tok` on a live 90-node macOS window, `9,188 bytes / 2,224 tok` on a synthetic busy Chrome page).
- Existing `UiSnapshot::diff_from` truncated `added` to 6 items and `changed` to 4 items and hid individual removed nodes, making it unsafe to replace the prompt DOM.

### Small improvements recorded
- Deduplicated node ordering and formatting into shared helpers `UiSnapshot::ordered_prompt_nodes` and `UiSnapshot::format_prompt_node_line`, reused by both `to_compact_prompt` and `prompt_delta_from`.
- Added `UiSnapshot::prompt_delta_from(&self, prev, max_nodes, full_prompt) -> Option<String>` with **no silent 6/4 truncation cap**:
  - Emits a 1-line note when nothing changed (`"DOM unchanged from previous turn (same window, element IDs, states, and coordinates).\n"`).
  - Otherwise emits exact `- <id> <role> "<name>"`, `~ <full line>`, and `+ <full line>` entries.
  - Compares full formatted line **plus** `is_enabled`, so changes to `val`, `state`, `*FOCUS*`, `dlg`, `help`, `@(x,y)`, or `[actions]` are never dropped.
  - Appends `... (+N more)` when total nodes exceed `max_nodes` and total count changed.
- Safety fallbacks (returns `None` → sends full `to_compact_prompt(90)`):
  - `is_excluded_window` on either snapshot
  - `window.hwnd`, `title`, `process_name`, `rect`, or `is_sparse` changed
  - top 8 non-self `open_windows` or top 12 `browser_tabs` (`title`, `is_selected`) changed
  - duplicate element IDs in either snapshot
  - **shifted ID**: same `id` now maps to a different `fingerprint()` (`role|name|automation_id`), `layer`, or `dialog_title`
  - oversize diff: `delta.len() * 100 >= full_prompt.len() * 45` (`>= 45%` of full DOM).
- Added delivery-safe tracking in `harness.rs`:
  - `last_sent_snap: Option<UiSnapshot>` lives alongside `view_baseline`.
  - Runs only on warm persistent sessions (`Antigravity` / `Codex`), never on `reviewing_paint` or `Activity::Verifying` turns.
  - Reuses the single `full_dom` string (no double call to `to_compact_prompt(90)`).
  - Credits saved tokens to `providers.tokens.record_dedup_saved(saved_dom_tokens)` so **Saved** updates live.
  - Resets `last_sent_snap = None` on `view_baseline.clear()`, `reset_visual_session`, `needs_session`, `is_escalated_turn`, `!persistent`, `transition.is_some()`, `reviewing_paint`, and mid-turn model handover (`took_over`).
  - Commits `last_sent_snap = pending_sent_snap` only inside `Some(Ok(_))`, so failed/cancelled/steered turns never corrupt the next delta.
- Added unit test `prompt_delta_from_handles_unchanged_small_diff_shifted_ids_window_change_and_oversize`.

### Measured DOM token savings (90-node Chrome snapshot, `9,188 bytes / 2,224 tok`)

| Scenario | Before | After | Saved | Compute Time (debug) |
|---|---:|---:|---:|---:|
| Unchanged (`0` changes) | `2,224 tok` | `22 tok` | **`2,202 tok` (99.0%)** | `1.52 ms` |
| 1 control state toggle | `2,227 tok` | `46 tok` | **`2,181 tok` (97.9%)** | `1.50 ms` |
| Search edit + 3 dropdown items | `2,232 tok` | `53 tok` | **`2,179 tok` (97.6%)** | `1.38 ms` |
| Filter/focus + 2 removed | `2,182 tok` | `96 tok` | **`2,086 tok` (95.6%)** | `1.34 ms` |
| Shifted ID (safety fallback) | `2,214 tok` | Full (`2,214 tok`) | `0` (safe) | `0.82 ms` |
| Window changed (safety fallback) | `2,224 tok` | Full (`2,224 tok`) | `0` (safe) | `0.39 ms` |
| 45/90 nodes changed (oversize fallback) | `2,488 tok` | Full (`2,488 tok`) | `0` (safe) | `1.47 ms` |
| **5-turn browser workflow total** | **`11,153 tok`** | **`2,391 tok`** | **`8,762 tok` (78.6%)** | — |

---

## 3. Near-Field Surrounding Noise Isolation (v5.1.2)

**Files:** [`crates/mochi-voice/src/silero.rs`](../crates/mochi-voice/src/silero.rs) (`+52 / -24`), [`crates/mochi-voice/src/vad.rs`](../crates/mochi-voice/src/vad.rs) (`+12 / -7`), [`crates/mochi-voice/src/capture.rs`](../crates/mochi-voice/src/capture.rs) (`+2 / -9`)

### Every threshold & filter change (before → after)

| Setting / Behavior | Before | After | Benefit |
|---|---|---|---|
| Gating filter | Broadband RMS | 1-pole high-pass `speech_band_rms` (`HPF_ALPHA = 0.946`, `~140 Hz` at `16 kHz`) | Ignores AC/fan/desk rumble during gating while keeping STT audio untouched |
| High-pass filter state reset | N/A | `hp_prev_x`/`hp_prev_y` cleared in `reset()` and `reset_utterance()` | Prevents stale filter energy bleeding across utterances |
| `SileroVad` `MIN_SPEECH_RMS` | `0.0038` | `0.0065` | Rejects faint distant voices |
| `SileroVad` `MAX_ONSET_RMS` | `0.045` | `0.055` | Higher headroom for close-to-mic speech |
| `SileroVad` `CONTINUE_SPEECH_RMS` | `0.0018` | `0.0028` | Ends tailing background noise cleanly |
| `SileroVad` `SNR_ONSET_MULTIPLIER` | `1.9` | `2.6` | Stronger separation above ambient floor |
| `SileroVad` `ONSET_FRAMES` | `2` (`64 ms`) | `3` (`96 ms`) | Blocks brief bumps/clicks; `448 ms` ring buffer still keeps opening consonants |
| `SileroVad` `dynamic_continue_rms` factor | `1.15` (cap `0.015`) | `1.45` (cap `0.022`) | Cuts room murmur mid-utterance |
| `SileroVad` `update_noise_floor` | rise `0.992/0.008`, cap `0.025` | rise `0.990/0.010`, cap `0.030` | Tracks louder steady room noise slightly faster |
| `SileroVad` `threshold` / initial `noise_floor` | `0.56` / `0.0018` | `0.62` / `0.0020` | Stricter neural speech onset |
| `is_background_audio` SNR gate | `snr_peak < 2.1 && snr_avg < 1.5` | `snr_peak < 2.8 && snr_avg < 2.0` (using HPF RMS) | Rejects distant multi-syllable chatter & rumble |
| `SimpleVad` fallback (`vad.rs`) | `noise_floor = 0.0012`, broadband RMS, `(* 2.1 + 0.0015).clamp(0.0020, 0.025)` | `noise_floor = 0.0020`, reuses `speech_band_rms`, `(* 2.8 + 0.0030).clamp(0.0045, 0.045)` | Matches near-field isolation even without Silero |
| `capture.rs` multi-word bypass | `!(decoded_words >= 2 && voiced_frames >= 6)` skipped `is_background_audio` | Removed bypass (only `!is_cancel_command` bypasses) + deleted unused `voiced_frames` counter | Multi-word TV/background speech can no longer sneak past noise isolation |

### Measured acoustic sweep (`noise_floor = 0.003`)

| Signal | Before | After |
|---|---|---|
| Short click (`64 ms, 0.02`) | `REJECT` | `REJECT` |
| `38 Hz` AC/fan rumble (`0.02`) | `PASS` | **`REJECT`** |
| `60 Hz` mains hum (`0.02`) | `PASS` | **`REJECT`** |
| Distant `1 kHz` murmur (`0.005`) | `REJECT` | `REJECT` |
| Borderline `1 kHz` voice (`0.008`) | `PASS` | **`REJECT`** |
| Nearby `1 kHz` command (`0.035`) | `PASS` | `PASS` |
| Loud close command (`0.080`) | `PASS` | `PASS` |

Live hardware check (`./target/debug/mochi test-mic --ms 600` on MacBook Air Microphone + Silero Neural VAD):
`min_rms=0.00236`, `peak_rms=0.01884`, `peak_speech_prob=0.486`, **`voiced_frames=0/28`** (ambient room noise cleanly rejected).

---

## 4. Multi-Step ("Long") Task Completion (v5.1.2)

**Files:** [`crates/mochi-agent/src/prompt.rs`](../crates/mochi-agent/src/prompt.rs) (`+1 / -1`), [`crates/mochi-agent/src/harness.rs`](../crates/mochi-agent/src/harness.rs)

### Before
- Fast models sometimes completed step 1 of a multi-part request and returned `{"done": "Opened X — what would you like me to do next?"}` instead of continuing.

### Small improvements recorded
- Added one cached line inside `CORE_KERNEL` instructing the model to complete all parts of multi-step requests (`"do X, then Y"`) consecutively without stopping to ask what to do next (except real blockers, ambiguity, or required confirmation).
- Added zero-cost local guard functions:
  - `asks_what_next(summary)` — detects 13 hand-back phrases (`"what next"`, `"should i continue"`, `"ready for the next step"`, `"done with the first"`, etc.).
  - `goal_is_multi_step(goal)` — matches sequential connectors (`" then "`, `" after that "`, `" afterwards "`, `" next, "`) or `>= 2` distinct action verbs with `" and "` / `", "`.
  - `should_reject_what_next_done(goal, summary)` — bypasses immediately if `summary` contains real blocker words (`"could not"`, `"blocked"`, `"not found"`, `"permission"`, `"sign in"`, `"password"`, `"which one"`, `"missing"`, `"error"`, `"failed"`, etc.).
- Wired at both `AgentDecision::Done` and inline batch `done` (using `&final_summary` + `break;`), capped by `premature_done_rejects < 2`.
- Zero speed overhead when the model completes tasks normally.
- Added unit test `rejects_premature_what_next_on_multi_step_tasks_only`.

---

## 5. Minimal Live Token Usage UI (v5.1.2)

**File:** [`crates/mochi-app/src/companion/settings/model.rs`](../crates/mochi-app/src/companion/settings/model.rs) (`+78 / -157` lines, **`-79` net**)

### Before
- First version (`5a36fb4`) rendered a bordered card, loud green badges/pills, and nested KPI boxes that clashed with Mochi's calm settings layout.

### After
- Replaced with a quiet hairline-divided **Token usage** section matching the rest of **Model** settings:
  - Subtle header + status (`Reported`) + plain `Reset` button
  - Flat `Rate / Used / Remaining / Saved` row with no nested boxes or green pills
  - `3 px` neutral progress bar (amber `>= 80%`, red `>= 92%`)
  - Single muted detail line (`Last X in · Y out · Model Z (N turns) · Saved: ...`)
- Verified visually via `./target/debug/mochi snap --tab models` (light, dark, narrow, and latest `models-after.png`).

---

## 6. Live Token Tracking, Startup Auth & Voice Shutdown (`5a36fb4`, released in `v5.1.1`)

**Commits:** `5a36fb4` (`13` files, `+1,635 / -51`), `981715e` (`v5.1.1`, `3` files, `+14 / -8`)

### Small improvements recorded
- New [`crates/mochi-providers/src/tokens.rs`](../crates/mochi-providers/src/tokens.rs) (`741` lines): `TurnUsage`, `ModelTokenTotals`, `TokenSnapshot`, `TokenTracker`, `TurnTokenGuard`, `estimate_tokens`, `estimate_image_tokens`, `estimate_images_tokens`, `estimate_request_input_tokens`, `estimate_context_window`, `format_tokens`.
- `ProviderEngine.tokens` shared via clone across `for_account` instances (`engine.rs`).
- Exact usage extraction wired per provider:
  - **OpenAI BYOK** (`byok.rs`): requests `"stream_options": { "include_usage": true }` + non-stream `usage`.
  - **Anthropic BYOK** (`byok.rs`): `message_start` / `message_delta` (including cache read/create tokens).
  - **Gemini BYOK** (`byok.rs`): `usageMetadata` including `thoughtsTokenCount` and `cachedContentTokenCount`.
  - **Claude stream-json** (`claude_stream.rs`, `cli_runners.rs`): `result.usage`, `modelUsage.*.contextWindow`, `message_start` / `message_delta`.
  - **Codex app-server** (`codex_app.rs`): `thread/tokenUsage/updated` + `modelContextWindow`.
  - **ACP / Antigravity** (`acp.rs`): `usage_update` + `usage` / `_meta.usage`.
- Fixed `TurnUsage::normalized()` so `reasoning_tokens` already included in OpenAI/Codex `output_tokens` are not double-counted (Gemini fallback sums `input + output + reasoning`).
- Tracks all savings sources in **Saved**: prompt cache hits, warm/dedup skips (images + new DOM deltas), local reflex offload, and context compaction.
- Fixed cold background `agy acp` warm-up in `ProviderEngine::warm_up_session`: skips launch when `signed_in != Some(true)`, preventing first-launch `127.0.0.1:50021` `Failed to fetch` 15s browser timeout.
- Fixed `CompanionState::prewarm_selected_provider`: skips prewarm when provider has `signed_in == Some(false)`.
- Fixed `VoiceEngine::shutdown()` (`capture.rs`): added `(Mutex<bool>, Condvar)` wait (up to `1s`) so `mochi-voice-worker` drops the mic stream before exit.
- Fixed mic-error retry backoff (`capture.rs`): replaced blocking `std::thread::sleep(2s)` with `cmd_rx.recv_timeout(2s)` so `Shutdown`, `Reload`, `StopListening`, `FinishListening`, and `SetDevice` respond immediately.
- Bumped workspace version `5.1.0` → `5.1.1` (`Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`) and pushed tag `v5.1.1` so Mochi's updater detects the release.

---

## 7. Full Verification Matrix (Executed on macOS Apple M2)

| Check / Command | Result | Key Details |
|---|---|---|
| `cargo test -p mochi-core --lib` | PASS | `91 passed, 0 failed, 1 ignored` (`0.09s`) |
| `cargo test -p mochi-uia --lib` | PASS | `17 passed, 0 failed` (`0.17s`) |
| `cargo test -p mochi-cursor --lib` | PASS | `38 passed, 0 failed` (`1.55s`) |
| `cargo test -p mochi-voice --lib` | PASS | `58 passed, 0 failed` (`0.02s`) |
| `cargo test -p mochi-providers --lib` | PASS | `78 passed, 0 failed` (`1.42s`) |
| `cargo test -p mochi-agent --lib` | PASS | `169 passed, 0 failed, 2 ignored` (`0.17s`) |
| `cargo test -p mochi-app --bin mochi` | PASS | `73 passed, 0 failed, 4 ignored` (`1.11s`) |
| `cargo check -p mochi-app` | PASS | 0 new warnings (only 5 pre-existing dead-code warnings) |
| `mochi arena --trials 20` | PASS | Stop `0 ms`, local intent `0 ms`, stream dispatch `0 ms`, screen wake `1 ms`, stale/dup `0`, pre-speech-end `100%` |
| `dive4_fixture_bench` (80 trials) | PASS | `0` planner calls, `0` images, `0.0 ms` median intent→dispatch & dispatch→effect |
| `mochi uia-dump --max-nodes 90` | PASS | `6 nodes` Antigravity: `571 chars (~143 tok), 428 ms`; `90 nodes`: `5,852 chars (~1,463 tok), 582 ms` |
| `mochi test-mic --ms 600` | PASS | `min_rms=0.00236`, `peak_rms=0.01884`, `peak_speech_prob=0.486`, `0/28` voiced |
| `mochi test-stt` | PASS | Qwen3-ASR 0.6B loaded in `685 ms`; 100 ms streaming PCM feed in `0 ms` |
| `mochi net-check` | PASS | `Healthy { rtt_ms: 16 }` |
| `mochi providers` | PASS | `Antigravity` installed & `signed_in=Some(true)` |
| `mochi snap --tab models` | PASS | Clean minimal hairline Token usage UI |
| `mochi test-reflex "open chrome"` | Skipped | `dive-reflex-0.6b-Q4_K_M.gguf` not installed |
| `precompact_bench` | Ignored | Requires live Antigravity ACP calls |

---

## 8. Already-Existing Optimizations Preserved (Not Redone)
- `can_quick_click_next` (`plan_guard.rs`): skips intermediate snapshots between consecutive safe targeted clicks in a batch.
- Pre-`done` observation skip when a batch has no write/paste (`harness.rs`).
- Static-canvas intermediate observation skip (`harness.rs`).
- Sparse GPU window UIA walk skip when `nodes.len() <= 8` (`executor.rs`).
- Consecutive identical screenshot dedup via `ImageDeduplicator` (`harness.rs`).

---

## 9. Remaining Bottlenecks & Known Risks

### Next biggest speed win found
- Live macOS Accessibility tree reads (`mochi uia-dump --max-nodes 90`) still take **`428–582 ms`** per click — over twice the old CV wait. Scoping, caching, or incrementally reading that tree is the biggest remaining post-click latency target.

### Risks / Trade-offs
- **Visual-only browser controls:** Buttons that change pixels without changing any UIA node/state will no longer report a CV screen-change signal when CV is skipped.
- **Near-field voice gate:** Very soft or far-away speech (`rms < 0.0065` or low SNR) is intentionally rejected to isolate close-to-mic audio.
- **OpenAI-compatible SSE proxies:** Very old proxies that reject `"stream_options": {"include_usage": true}` may fail streaming usage requests.
- **Persistent DOM deltas scope:** Enabled conservatively for `Antigravity` and `Codex` only (not yet widened to `Claude`).
- **Not yet tested end-to-end:** Live provider task execution (`mochi run` / `test-suite` / `precompact_bench`), multi-speaker real-WAV mic tests, and Windows installer and updater testing.

## 10. Conversation, task continuity and voice interruptions (v5.1.2)

- For standalone questions such as “What is a DFA?”, skip the initial foreground scan, omit the DOM and app recipes, and block local and streamed desktop actions. Direct API providers get a shorter system prompt. A tool response gets one retry as text. Screen references, pending images, drafts and mixed requests still need the normal planner. Routing is conservative and primarily English.
- For multi-step work, send up to six recent tool names, step numbers and verification states on start, session restart, recovery and every fifth round. Checkpoints exclude raw tool output. Execution alone does not establish success. They support the active task and do not guarantee recovery after an application restart.
- Keep existing user-controlled preferences and reply guidance. Codex and Antigravity refresh style hints on new goals, steering, session changes, model escalation and every fifth round instead of repeating them on every turn.
- A task that was active when speech began remains protected even if it ends before transcription. Use “Hey Mochi, what time is it?” for a question during work. Commands such as “Open Chrome” or “YouTube kholo” can interrupt directly. An unaddressed question or a bare “yes” is insufficient to redirect a task. Spoken confirmations use final transcripts, proximity, echo checks and enrolled speaker verification when enabled. Immediate stop is intentionally exempt from proximity filtering.
- Fixed Windows detection of Handy's optional transcribe.dll after the path migration.

### Verification

On macOS, 529 unit tests passed, 0 failed and 7 were ignored. All replay gates passed with 20 trials. A Windows GNU cross-check of the app and its tests passed. These are separate from native installer tests. The earlier Chrome measurements describe browser clicks and DOM payloads only. No live end-to-end chat speedup, task completion rate or multi-speaker rejection rate was measured for this section.

Two additional regression tests on main use a local simulated Gemini endpoint. The first returns a tool plan for a chat question and checks that Mochi requests a text answer without transmitting the desktop tree. The second hands back a task after the first step and checks that Mochi resumes with the same goal, then stops for a permission requirement. The full macOS workspace run including these tests passed 540 tests with 0 failures and 23 ignored entries, including helper tests invoked in isolated child processes.

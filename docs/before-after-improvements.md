# Mochi 5.1.2

- Route standalone questions to chat without an initial screen scan. Block speculative desktop actions in chat and shorten direct API prompts.
- Keep a compact record of recent attempts during multi-step work. Recognize numbered lists and repeated commands while preserving approval and sign-in requirements.
- Ignore more side conversations during tasks. Wait for final speech before accepting an unaddressed interruption or a spoken confirmation. Emergency stop remains available.
- Restore Windows compilation when locating the optional Handy speech runtime.

- Skip redundant screen captures after targeted clicks on accessible browser controls.
- Send only changed accessibility nodes in supported persistent sessions. Send a full snapshot when the window, tab, element identifiers or page structure changes substantially.
- Reduce false microphone triggers from low-frequency noise and distant speech. Very quiet commands may need a closer microphone.
- Continue unfinished steps when a model tries to hand back a multi-step task too early.
- Simplify live token usage in Model settings.

See the [performance measurements and limitations](docs/before-after-improvements.md).

# Mochi 5.1.1

- Add live token usage visibility inside the Model section: live token rate (`tok/s`), tokens in use, remaining context window, per-model/session totals, and tokens saved (prompt cache hits, warm/dedup skipping, local reflex offload, and context compaction).
- Skip cold background `agy acp` warm-up when Antigravity is not signed in so first launch doesn't open a browser sign-in flow that times out with `Failed to fetch`.
- Wait briefly for the voice worker thread to exit and release the microphone on Quit, and stop sleeping through mute/quit during mic-error retry backoff.

# Mochi 5.1.0

Opentalk is now Mochi. The new home screen puts voice and text commands together, with a compact layout for smaller windows.

- Choose from 11 palettes, including Azuki Rose, Washi White and Aizome Indigo. The notch and pointer follow the theme.
- Try the Mochi cat cursor. Its left ear marks the click point and its eyes close on click.
- Review task results, switch models and manage permissions from the redesigned companion.
- Use “Hey Mochi” in wake mode. “Hey Opentalk” still works.
- Get replies that adapt to explicit preferences and conversational cues when learning is enabled.
- Handle invalid scroll requests and out-of-bounds screen targets more reliably.

## Upgrading

Existing settings and model directories are preserved. New profiles start with Azuki Rose and the Mochi cursor.

The macOS updater checks signing continuity before replacing the installed app. Moving from an ad hoc build to a Developer ID signed build may require a one-time permission grant. Use the Mochi disk image for a fresh macOS installation. Updater archives and the Windows installer retain their existing filenames for compatibility.

## 10. Conversation, task continuity and voice interruptions (v5.1.2)

- For standalone questions such as “What is a DFA?”, skip the initial foreground scan, omit the DOM and app recipes, and block local and streamed desktop actions. Direct API providers get a shorter system prompt. A tool response gets one retry as text. Screen references, pending images, drafts and mixed requests still need the normal planner. Routing is conservative and primarily English.
- For multi-step work, send up to six recent tool names, step numbers and verification states on start, session restart, recovery and every fifth round. Checkpoints exclude raw tool output. Execution alone does not establish success. They support the active task and do not guarantee recovery after an application restart.
- Keep existing user-controlled preferences and reply guidance. Codex and Antigravity refresh style hints on new goals, steering, session changes, model escalation and every fifth round instead of repeating them on every turn.
- A task that was active when speech began remains protected even if it ends before transcription. Use “Hey Mochi, what time is it?” for a question during work. Commands such as “Open Chrome” or “YouTube kholo” can interrupt directly. An unaddressed question or a bare “yes” is insufficient to redirect a task. Spoken confirmations use final transcripts, proximity, echo checks and enrolled speaker verification when enabled. Immediate stop is intentionally exempt from proximity filtering.
- Fixed Windows detection of Handy's optional transcribe.dll after the path migration.

### Verification

On macOS, 529 unit tests passed, 0 failed and 7 were ignored. All replay gates passed with 20 trials. A Windows GNU cross-check of the app and its tests passed. These are separate from native installer tests. The earlier Chrome measurements describe browser clicks and DOM payloads only. No live end-to-end chat speedup, task completion rate or multi-speaker rejection rate was measured for this section.

use super::super::*;

pub(super) fn control_settings(s: &CompanionState, k: &Kit, stack: bool) -> El {
    let line = || if stack { col().w_full().gap(8.) } else { row().w_full().items_center().justify_between().gap(12.) };
    let label_column = || if stack { col().w_full() } else { col().grow(1.).shrink().min_w(0.) };
    let active_palette = s.cfg_snapshot.theme_palette;
    let active_cursor = s.cfg_snapshot.cursor_style;

    let mut palette_grid = row().w_full().flex_wrap().gap(8.0);
    for palette in opentalk_core::ThemePalette::ALL {
        let colors = palette.colors();
        let selected = palette == active_palette;
        let card = col()
            .key(format!("theme-combo-{}", palette.to_u8()))
            .role("button")
            .label(palette.label())
            .w(if stack { 290.0 } else { 216.0 })
            .min_h(88.0)
            .px(12.0)
            .py(10.0)
            .gap(6.0)
            .radius(10.0)
            .fill(Color::srgb(colors.surface_2))
            .border(if selected { 1.6 } else { 1.0 }, if selected { Color::srgb(colors.accent) } else { Color::srgb(colors.border_strong) })
            .hover(Color::srgb(colors.elevated))
            .on_press(move |s: &mut CompanionState| {
                s.cfg_snapshot.theme_palette = palette;
                crate::theme::set_palette(palette);
                if let Some(deps) = &s.deps {
                    if let Some(ref cursor) = deps.harness.executor.cursor {
                        cursor.set_style(s.cfg_snapshot.cursor_style, palette);
                    }
                }
                s.commit_config(true);
                crate::notch::wake();
            })
            .child(
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .child(
                        row()
                            .gap(5.0)
                            .items_center()
                            .child(el().size(15.0, 15.0).radius(7.5).fill(Color::srgb(colors.accent)))
                            .child(el().size(15.0, 15.0).radius(7.5).fill(Color::srgb(colors.accent_alt)))
                            .child(el().size(15.0, 15.0).radius(7.5).fill(Color::srgb(colors.highlight))),
                    )
                    .children(selected.then(|| {
                        pill_badge("Active", Color::srgb(colors.accent))
                    })),
            )
            .child(
                text(palette.label())
                    .font(inter_style(12.5, 600.0).lh(16.0))
                    .color(Color::srgb(colors.text_primary)),
            )
            .child(
                text(palette.subtitle())
                    .w_full()
                    .wrap()
                    .font(inter_style(10.5, 430.0).lh(14.0))
                    .color(Color::srgb(colors.text_secondary)),
            );
        palette_grid = palette_grid.child(card);
    }

    let style_theme = section_card(
        "Theme & cursor",
        col()
            .w_full()
            .gap(12.0)
            .child(
                col()
                    .w_full()
                    .gap(4.0)
                    .child(
                        text("Color combinations")
                            .font(inter_style(13.0, 500.0).lh(16.0))
                            .color(text_primary()),
                    )
                    .child(
                        text("Warm cozy palettes curated from Sanzo Wada’s A Dictionary of Color Combinations.")
                            .font(inter_style(11.5, 400.0).lh(15.0))
                            .color(text_dim())
                            .wrap(),
                    ),
            )
            .child(palette_grid)
            .child(el().w_full().h(1.0).fill(border_subtle()))
            .child(
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(12.0)
                    .child(
                        col()
                            .grow(1.0)
                            .shrink()
                            .min_w(0.0)
                            .gap(2.0)
                            .child(
                                text("AI cursor type")
                                    .font(inter_style(13.0, 500.0).lh(16.0))
                                    .color(text_primary()),
                            )
                            .child(
                                text(active_cursor.description())
                                    .font(inter_style(11.5, 400.0).lh(15.0))
                                    .color(text_dim())
                                    .wrap(),
                            ),
                    )
                    .child(
                        Button::new("Preview cursor")
                            .variant(ButtonVariant::Neutral)
                            .control_size(ControlSize::Small)
                            .on_press(|s: &mut CompanionState| {
                                if let Some(deps) = &s.deps {
                                    if let Some(ref cursor) = deps.harness.executor.cursor {
                                        cursor.set_style(s.cfg_snapshot.cursor_style, s.cfg_snapshot.theme_palette);
                                        cursor.glide_to(520, 320, 220, opentalk_core::branding::APP_NAME, true);
                                    }
                                }
                            })
                            .build(k)
                            .key("btn-preview-cursor"),
                    ),
            )
            .child(
                SegmentedControl::new(
                    &["Rounded", "Classic", "Ring", "Diamond"],
                    Some(active_cursor.to_index()),
                )
                .key("seg-cursor-style")
                .fit()
                .on_pick(|s: &mut CompanionState, idx: usize, _| {
                    let style = opentalk_core::CursorStyle::from_index(idx);
                    s.cfg_snapshot.cursor_style = style;
                    if let Some(deps) = &s.deps {
                        if let Some(ref cursor) = deps.harness.executor.cursor {
                            cursor.set_style(style, s.cfg_snapshot.theme_palette);
                            cursor.glide_to(520, 320, 220, opentalk_core::branding::APP_NAME, true);
                        }
                    }
                    s.commit_config(true);
                })
                .build(k),
            ),
    );

    let notch_mode_idx = match s.cfg_snapshot.notch_mode {
        NotchMode::Compact => 0,
        NotchMode::Detailed => 1,
    };
    let appearance = section_card(
        "Window and startup",
        col()
            .w_full()
            .gap(10.0)
            .child(
                line()
                    .child(
                        label_column()
                            .gap(2.0)
                            .child(
                                text("Notch style")
                                    .font(inter_style(13.0, 500.0).lh(16.0))
                                    .color(text_primary()),
                            )
                            .child(
                                text("Choose how much detail to show. Click the notch to switch views.")
                                    .font(inter_style(11.5, 400.0).lh(15.0))
                                    .color(text_dim())
                                    .wrap(),
                            ),
                    )
                    .child(
                        SegmentedControl::new(&["Compact", "Detailed"], Some(notch_mode_idx))
                            .key("seg-notch-mode")
                            .fit()
                            .on_pick(|s: &mut CompanionState, idx: usize, _| {
                                s.cfg_snapshot.notch_mode = if idx == 0 {
                                    NotchMode::Compact
                                } else {
                                    NotchMode::Detailed
                                };
                                s.commit_config(true);
                                crate::notch::wake();
                            })
                            .build(k),
                    ),
            )
            .child(toggle_row(
                "Show notch at bottom",
                "Keep browser tabs clear. The panel floats above the bottom edge and expands upward.",
                s.cfg_snapshot.bottom_notch,
                "sw-bottom-notch",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.bottom_notch = !s.cfg_snapshot.bottom_notch;
                    s.commit_config(true);
                    crate::notch::wake();
                },
                k,
            ))
            .children((!s.cfg_snapshot.bottom_notch).then(|| toggle_row(
                "Floating notch",
                "Show a rounded panel with a gap at the top of the screen.",
                s.cfg_snapshot.floating_notch,
                "sw-floating-notch",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.floating_notch = !s.cfg_snapshot.floating_notch;
                    s.commit_config(true);
                    crate::notch::wake();
                },
                k,
            )))
            .child(toggle_row(
                "Hide notch",
                &format!("Keep the notch off screen. Shortcuts, the {TRAY} icon and Esc to stop still work."),
                s.cfg_snapshot.hide_notch,
                "sw-hide-notch",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.hide_notch = !s.cfg_snapshot.hide_notch;
                    s.commit_config(true);
                },
                k,
            ))
            .children(cfg!(unix).then(|| toggle_row(
                "Answers on screen",
                "Show replies on the display with your pointer instead of in the notch. Replies follow the pointer between displays. Skip confirmations of visible actions. Esc hides the reply.",
                s.cfg_snapshot.answers_on_screen,
                "sw-answers-on-screen",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.answers_on_screen = !s.cfg_snapshot.answers_on_screen;
                    s.commit_config(true);
                    crate::notch::wake();
                },
                k,
            )))
            .child(toggle_row(
                &format!("Close to {TRAY}"),
                &format!("Closing the window hides it to the {TRAY} while keeping the Dynamic Notch and shortcuts active."),
                s.cfg_snapshot.close_to_tray,
                "sw-close-tray",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.close_to_tray = !s.cfg_snapshot.close_to_tray;
                    s.commit_config(true);
                },
                k,
            ))
            .child(toggle_row(
                if cfg!(target_os = "linux") { "Start at login" } else { "Start with Windows" },
                if cfg!(target_os = "linux") { "Launch quietly in the background (notch + tray) when you sign in." } else { "Launch quietly in the background (notch + tray) when you sign in to Windows." },
                s.cfg_snapshot.launch_at_startup,
                "sw-launch-startup",
                |s: &mut CompanionState| {
                    let next = !s.cfg_snapshot.launch_at_startup;
                    match crate::startup::set_launch_at_startup(next) {
                        Ok(()) => {
                            s.cfg_snapshot.launch_at_startup = next;
                            s.commit_config(true);
                            s.toast = Some(if next {
                                (if cfg!(target_os = "linux") { "Will launch quietly in the background at login" } else { "Will launch quietly in the background when Windows starts" }).into()
                            } else {
                                (if cfg!(target_os = "linux") { "Removed from startup" } else { "Removed from Windows startup" }).into()
                            });
                        }
                        Err(e) => {
                            s.toast = Some(format!("Startup setting failed: {e:#}"));
                        }
                    }
                },
                k,
            )),
    );
    let tasks = section_card("Task execution", col().w_full().gap(10.)
            .child(toggle_row("Live typing", "Start after three words while typing", s.live_word_steer,
                "sw-3word", |s| s.live_word_steer = !s.live_word_steer, k))
            .child(toggle_row(
                "Show agent cursor",
                "Follow clicks and gestures on screen. The notch shows what Opentalk is doing.",
                s.cfg_snapshot.animate_cursor,
                "sw-cursor",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.animate_cursor = !s.cfg_snapshot.animate_cursor;
                    s.commit_config(true);
                },
                k,
            ))
            .child(toggle_row(
                "Follow screen changes",
                "Watch for changes during a task.",
                s.cfg_snapshot.dom_event_steering,
                "sw-dom",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.dom_event_steering = !s.cfg_snapshot.dom_event_steering;
                    s.commit_config(true);
                },
                k,
            ))
            .child(toggle_row(
                "Mouse override",
                "Cancel when you move the mouse quickly during a glide.",
                s.cfg_snapshot.human_override_enabled,
                "sw-override",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.human_override_enabled = !s.cfg_snapshot.human_override_enabled;
                    s.commit_config(true);
                },
                k,
            ))
            .child(toggle_row(
                "Stream actions incrementally",
                "Dispatch validated actions as tokens arrive instead of waiting for full replies.",
                s.cfg_snapshot.streaming_execution,
                "sw-stream-exec",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.streaming_execution = !s.cfg_snapshot.streaming_execution;
                    s.commit_config(true);
                },
                k,
            ))
            .child(toggle_row(
                "Keep my mouse free",
                if cfg!(target_os = "linux") { "Use accessible controls or independent touch taps on Hyprland. Block gestures that need your mouse." } else { "Use accessible controls and skip mouse gestures. Apps can still take keyboard focus." },
                s.cfg_snapshot.pointer_independent_mode,
                "sw-ptr-indep",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.pointer_independent_mode = !s.cfg_snapshot.pointer_independent_mode;
                    s.commit_config(true);
                },
                k,
            ))
            .child(toggle_row(
                "Number controls in screenshots",
                "Label up to 48 targets to help the model click the right control.",
                s.cfg_snapshot.set_of_mark_enabled,
                "sw-som",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.set_of_mark_enabled = !s.cfg_snapshot.set_of_mark_enabled;
                    s.commit_config(true);
                },
                k,
            )),
    );
    let safety = section_card("Permissions and network", col().w_full().gap(10.)
            .child(toggle_row(
                "Bypass action permissions",
                "Allow sending, posting, commenting and deleting without asking first.",
                !s.cfg_snapshot.confirm_dialog_enabled,
                "sw-confirm-dlg",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.confirm_dialog_enabled = !s.cfg_snapshot.confirm_dialog_enabled;
                    s.commit_config(true);
                },
                k,
            ))
            .child(toggle_row(
                "Track network health",
                "Detect weak or offline internet and distinguish it from slow AI providers.",
                s.cfg_snapshot.network_health_monitoring,
                "sw-net-health",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.network_health_monitoring = !s.cfg_snapshot.network_health_monitoring;
                    s.commit_config(true);
                },
                k,
            ))
            .child(
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(12.0)
                    .child(
                        text(
                            s.network_summary
                                .clone()
                                .or_else(|| s.live_status.network_badge.clone())
                                .unwrap_or_else(|| "Internet health · ready to check".into()),
                        )
                        .font(inter_style(11.5, 450.0).lh(15.0))
                        .color(if s.live_status.network_badge.is_some() {
                            Color::srgb(0xFBBF24)
                        } else {
                            text_muted()
                        }),
                    )
                    .child(
                        Button::new(if s.network_checking { "Checking…" } else { "Check network" })
                            .disabled(s.network_checking)
                            .variant(ButtonVariant::Neutral)
                            .control_size(ControlSize::Small)
                            .on_press(|s: &mut CompanionState| s.check_network_now())
                            .build(k)
                            .key("btn-check-network"),
                    ),
            ),
    );
    let other = section_card("Voice and memory", col().w_full().gap(10.)
            .children(cfg!(windows).then(|| toggle_row(
                "Hold to talk",
                "Hold the microphone shortcut to speak. Release to finish without stopping the task.",
                s.cfg_snapshot.hotkeys.hold_to_talk,
                "sw-hold-to-talk",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.hotkeys.hold_to_talk = !s.cfg_snapshot.hotkeys.hold_to_talk;
                    s.commit_config(true);
                },
                k,
            )))
            .children(cfg!(windows).then(|| toggle_row(
                "Unfiltered microphone",
                "Skips the noise removal of the audio driver, which can cut the first sounds of words.",
                s.cfg_snapshot.voice.raw_microphone,
                "sw-raw-mic",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.voice.raw_microphone = !s.cfg_snapshot.voice.raw_microphone;
                    s.commit_config(true);
                    if let Some(ref deps) = s.deps {
                        deps.voice.reload(s.cfg_snapshot.voice.clone());
                    }
                },
                k,
            )))
            .child(toggle_row(
                "Context speech correction",
                "Normalize app & channel names from screen context without changing dictated text.",
                s.cfg_snapshot.voice.contextual_correction,
                "sw-ctx-corr",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.voice.contextual_correction =
                        !s.cfg_snapshot.voice.contextual_correction;
                    s.commit_config(true);
                },
                k,
            ))
            .child(
                line().pt(8.)
                    .child(
                        col()
                            .grow(1.0)
                            .shrink()
                            .min_w(0.0)
                            .gap(2.0)
                            .child(
                                text("Saved memory & history")
                                    .font(inter_style(13.0, 500.0).lh(16.0))
                                    .color(text_primary()),
                            )
                            .child(
                                text("Wipe local scratchpad, long-term memory, recent tabs, and session logs, and start a fresh context.")
                                    .font(inter_style(11.5, 400.0).lh(15.0))
                                    .color(text_dim())
                                    .wrap(),
                            ),
                    )
                    .child(
                        Button::new("Clear memory")
                            .variant(ButtonVariant::Neutral)
                            .control_size(ControlSize::Small)
                            .on_press(|s: &mut CompanionState| s.clear_memory())
                            .build(k)
                            .key("btn-clear-memory"),
                    ),
            )
            .child(
                line().pt(8.)
                    .child(
                        col()
                            .grow(1.0)
                            .shrink()
                            .min_w(0.0)
                            .gap(2.0)
                            .child(
                                text("Microphone shortcut")
                                    .font(inter_style(13.0, 500.0).lh(16.0))
                                    .color(text_primary()),
                            )
                            .child(
                                text(
                                    s.hotkey_error
                                        .clone()
                                        .unwrap_or_else(|| {
                                            if s.recording_hotkey {
                                                if cfg!(target_os = "macos") {
                                                    "Press a combination with Cmd, Ctrl, Option or Shift. Esc cancels.".into()
                                                } else {
                                                    "Press Ctrl/Alt/Shift + key now (Esc to cancel)".into()
                                                }
                                            } else if s.deps.is_some() && !crate::notch::registered() {
                                                "Current shortcut unavailable — record a new one".into()
                                            } else {
                                                "You can also change this from the sidebar.".into()
                                            }
                                        }),
                                )
                                .font(inter_style(11.5, 400.0).lh(15.0))
                                .color(text_dim()),
                            ),
                    )
                    .child(
                        row()
                            .gap(8.0)
                            .items_center()
                            .flex_wrap()
                            .child(pill_badge(
                                if s.recording_hotkey {
                                    "Listening for keys…"
                                } else {
                                    &s.cfg_snapshot.hotkeys.toggle_notch
                                },
                                text_primary(),
                            ))
                            .child(
                                Button::new(if s.recording_hotkey { "Cancel" } else { "Record shortcut" })
                                    .variant(if s.recording_hotkey {
                                        ButtonVariant::Contrast
                                    } else {
                                        ButtonVariant::Neutral
                                    })
                                    .control_size(ControlSize::Regular)
                                    .on_press(|s: &mut CompanionState| s.start_recording_hotkey())
                                    .build(k)
                                    .key("btn-record-hotkey"),
                            ),
                    ),
            )
            .child(if cfg!(target_os = "macos") && !s.recording_hotkey {
                line()
                    .child(col().grow(1.).shrink().min_w(0.).child(
                        TextInput::new(&s.hotkey_edit)
                            .width(None)
                            .on_edit(|s: &mut CompanionState| &mut s.hotkey_edit)
                            .on_submit(|s: &mut CompanionState, _| s.apply_typed_hotkey())
                            .label("Type a shortcut, e.g. Cmd+Shift+K")
                            .build(k)
                            .key("manual-mic-shortcut"),
                    ))
                    .child(Button::new("Apply shortcut")
                        .variant(ButtonVariant::Neutral)
                        .control_size(ControlSize::Regular)
                        .on_press(|s: &mut CompanionState| s.apply_typed_hotkey())
                        .build(k)
                        .key("apply-mic-shortcut"))
            } else { col() }),
    );

    let evo = opentalk_core::UserEvolutionStore::load();
    let mut evo_col = col()
        .w_full()
        .gap(10.)
        .child(toggle_row(
            "Learn & adapt automatically",
            "Adapts language, answer style, frequent apps, explicit rules, and failure lessons locally on this device.",
            evo.enabled,
            "sw-self-improve",
            |s: &mut CompanionState| {
                let mut store = opentalk_core::UserEvolutionStore::load();
                store.enabled = !store.enabled;
                if let Err(e) = store.save() {
                    s.toast = Some(format!("Could not update profile: {e:#}"));
                } else {
                    s.toast = Some(
                        if store.enabled {
                            "Self-improvement enabled"
                        } else {
                            "Self-improvement paused"
                        }
                        .into(),
                    );
                }
            },
            k,
        ))
        .child(field_label(&evo.summary_line()));
    for item in evo
        .custom_rules
        .iter()
        .rev()
        .take(2)
        .chain(evo.lessons.iter().rev().take(2))
    {
        evo_col = evo_col.child(
            text(format!("• {item}"))
                .font(inter_style(12., 430.).lh(17.))
                .color(text_dim())
                .wrap(),
        );
    }
    evo_col = evo_col.child(
        row().child(
            Button::new("Reset learned profile")
                .variant(ButtonVariant::GhostMuted)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut CompanionState| {
                    let mut store = opentalk_core::UserEvolutionStore::load();
                    store.reset();
                    if let Err(e) = store.save() {
                        s.toast = Some(format!("Could not reset profile: {e:#}"));
                    } else {
                        s.toast = Some("Learned profile cleared".into());
                    }
                })
                .build(k)
                .key("btn-reset-evo"),
        ),
    );
    let self_improve = section_card("Self-improvement", evo_col);

    col().w_full().gap(16.).child(style_theme).child(appearance).child(tasks).child(safety).child(self_improve).child(other)
}

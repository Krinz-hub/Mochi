use super::super::*;

pub(crate) fn navigation(s: &CompanionState, vertical: bool, stack: bool) -> El {
    let mut tabs = if vertical {
        col().key("settings-section").w_full().gap(2.)
    } else {
        row().key("settings-section").w_full().flex_wrap().gap(4.)
            .pb(10.).border_sides([0., 0., 1., 0.], border_subtle())
    };
    for (page_id, label) in [(0, "Model"), (3, "Accounts"), (1, "Voice"), (2, if vertical { "Appearance & controls" } else { "Controls" }), (6, "Shortcuts")]
        .into_iter()
        .chain(cfg!(target_os = "macos").then_some((5, "Permissions")))
        .chain([(4, "Updates"), (7, "About")])
    {
        let active = s.settings_page == page_id;
        let entry = if vertical { row().w_full().h(36.).items_center() } else { row().h(32.).center() };
        tabs = tabs.child(entry.key(format!("settings-page-{page_id}")).role("button").label(label)
            .px(if stack { 8. } else { 12. }).radius(crate::theme::R_MD)
            .fill(if active { accent().alpha(0.11) } else { Color::TRANSPARENT })
            .border(1., if active { accent().alpha(0.2) } else { Color::TRANSPARENT })
            .hover(if active { accent().alpha(0.22) } else { bg_hover().alpha(0.6) })
            .on_press(move |s: &mut CompanionState| {
                s.settings_page = page_id;
                #[cfg(target_os = "macos")]
                if page_id == 5 && s.deps.is_some() { s.permissions = super::permissions::Permissions::check(); }
            })
            .child(text(label).font(inter_style(if stack { 11.5 } else { 13. }, if active { 600. } else { 470. }))
                .color(if active { crate::theme::purple_alt() } else { text_muted() })));
    }
    tabs
}

pub(crate) fn build_models_pane(s: &CompanionState, k: &Kit, stack: bool, compact: bool) -> El {
    let inset = if stack { 16. } else { 32. };
    let mut actions = row().gap(8.).items_center();
    if matches!(s.settings_page, 0 | 3) {
        actions = actions.child(Button::new(if s.discovering_providers { "Refreshing…" } else { "Refresh models" })
            .disabled(s.discovering_providers).variant(ButtonVariant::GhostMuted)
            .on_press(|s: &mut CompanionState| s.trigger_provider_discovery(true))
            .build(k).key("btn-discover"));
    }
    actions = actions.child(Button::new("Save").variant(ButtonVariant::Contrast)
        .control_size(ControlSize::Large)
        .on_press(|s: &mut CompanionState| {
            if cfg!(target_os = "macos") && s.settings_page == 2 && !s.recording_hotkey
                && s.hotkey_edit.text != s.cfg_snapshot.hotkeys.toggle_notch
            {
                s.apply_typed_hotkey();
                return;
            }
            s.commit_config(true);
            if s.toast.is_none() {
                s.toast = Some("Saved settings".into());
            }
        })
        .build(k).key("btn-save"));
    let header = row().w_full().items_center().justify_between().flex_wrap().gap(8.)
        .child(text(match s.settings_page { 1 => "Voice", 2 => "Appearance & controls", 3 => "Accounts", 4 => "Updates", 5 => "Permissions", 6 => "Shortcuts", 7 => "About Mochi", _ => "AI model" }).font(inter_style(25., 590.).lh(32.)).color(text_primary()))
        .children((s.settings_page < 4).then_some(actions));

    let mut overlays = Vec::new();
    let page = match s.settings_page {
            1 => col().w_full().gap(16.).child(super::voice::voice_settings(s, k, stack, &mut overlays)).child(super::super::welcome::voice_setup(s,k))
                .child(Button::new("Review setup").variant(ButtonVariant::GhostMuted)
                    .on_press(|s: &mut CompanionState| {s.intro_seconds = 3.; s.setup_page = Some(0);})
                    .build(k).key("review-setup")),
            2 => super::controls::control_settings(s, k, stack),
            3 => super::super::providers::provider_settings(s, k, stack),
            4 => {
                let ready = crate::updates::ready();
                let busy = s.live_status.running || s.voice_ui.listening || s.test_running || s.connecting.is_some() || s.installing.is_some() || s.onejev_installing.is_some() || s.reflex_installing.is_some() || s.ultra_fast_installing.is_some();
                section_card("App updates", col().w_full().gap(16.)
                    .child(row().w_full().items_center().gap(12.)
                        .child(crate::art::sidebar_mark(32.))
                        .child(col().gap(2.)
                            .child(row().gap(8.).items_center()
                                .child(text(mochi_core::branding::APP_NAME).font(inter_style(17., 640.)).color(text_primary()))
                                .child(pill_badge(concat!("v", env!("CARGO_PKG_VERSION")), crate::theme::purple_alt())))
                            .child(text("Installed version").font(inter_style(12., 480.)).color(text_dim()))))
                    .child(field_label(if s.checking { "Checking for updates…" } else { &s.update_status }))
                    .child(field_label(if ready && busy { "Finish your task and turn off the microphone to restart." }
                        else { "Mochi checks every six hours and installs updates when you quit." }))
                    .child(row().child(Button::new(if ready { "Install and restart" } else { "Check now" })
                        .disabled(s.checking || (ready && busy)).variant(ButtonVariant::Contrast)
                        .on_press(|s: &mut CompanionState| if crate::updates::ready() {s.restart_for_update()} else {s.check_updates()})
                        .build(k).key("check-updates"))))
            }
            #[cfg(target_os = "macos")]
            5 => super::permissions::permission_settings(s, k, stack),
            6 => shortcuts_page(s, k),
            7 => about_page(),
            _ => model_settings(s, k, stack, &mut overlays),
        };
    let body = col().key(format!("settings-content-{}", s.settings_page)).w_full()
        .grow(1.).shrink().min_h(0.).scroll(ScrollSpec::default()).clip_rounded(0.).px(inset).py(20.)
        .items_center().child(page.w_full().max_w(960.));
    col().grow(1.).shrink().min_h(0.).w_full()
        .child(col().px(inset).pt(12.).gap(12.).w_full().child(header).children(compact.then(|| navigation(s,false,stack))))
        .child(body)
        .children(s.toast.as_ref().map(|t| text(t.clone()).font(inter_style(13., 450.)).color(text_muted())
            .px(inset).py(10.).w_full().truncate().help(t.clone())))
        .children(overlays)
}

pub(super) fn model_settings(s: &CompanionState, k: &Kit, stack: bool, overlays: &mut Vec<El>) -> El {
    let label_column = || if stack { col().w_full() } else { col().grow(1.).shrink().min_w(0.) };
    let active_provider = s.providers.iter().find(|p| p.kind == s.cfg_snapshot.provider);
    let provider_models: Vec<ModelInfo> = active_provider
        .map(|p| p.models.clone())
        .filter(|m| !m.is_empty())
        .unwrap_or_else(|| fallback_models(&s.cfg_snapshot.provider));
    let mut supported_efforts: Vec<ReasoningEffort> = if matches!(
        s.cfg_snapshot.provider,
        ProviderKind::AnthropicByok | ProviderKind::FreebuffByok
    ) {
        Vec::new()
    } else {
        let model_efforts = provider_models
            .iter()
            .find(|m| m.id == s.cfg_snapshot.model)
            .map(|m| {
                m.supported_efforts
                    .iter()
                    .filter_map(|e| ReasoningEffort::from_str_loose(e))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if !model_efforts.is_empty() {
            model_efforts
        } else if s.cfg_snapshot.provider.is_byok() {
            active_provider
                .map(|p| {
                    p.effort_levels
                        .iter()
                        .filter_map(|e| ReasoningEffort::from_str_loose(e))
                        .collect()
                })
                .unwrap_or_else(|| {
                    vec![
                        ReasoningEffort::None,
                        ReasoningEffort::Low,
                        ReasoningEffort::Medium,
                        ReasoningEffort::High,
                        ReasoningEffort::XHigh,
                    ]
                })
        } else if provider_models.iter().any(|m| m.id == s.cfg_snapshot.model) {
            Vec::new()
        } else {
            active_provider
                .map(|p| {
                    p.effort_levels
                        .iter()
                        .filter_map(|e| ReasoningEffort::from_str_loose(e))
                        .collect()
                })
                .unwrap_or_else(|| {
                    vec![
                        ReasoningEffort::None,
                        ReasoningEffort::Low,
                        ReasoningEffort::Medium,
                        ReasoningEffort::High,
                        ReasoningEffort::XHigh,
                    ]
                })
        }
    };
    if !supported_efforts.is_empty() && !supported_efforts.contains(&ReasoningEffort::None) {
        supported_efforts.insert(0, ReasoningEffort::None);
    }
    let effort_labels: Vec<&'static str> = supported_efforts.iter().map(|e| e.label()).collect();
    let effort_idx = supported_efforts
        .iter()
        .position(|e| *e == s.cfg_snapshot.reasoning_effort)
        .unwrap_or(0);

    let providers = Select::options("provider-picker", ProviderKind::all().iter()
        .map(|p| SelectOption::new(p.id(), p.short_name())))
        .label("Provider").current(Some(s.cfg_snapshot.provider.id()))
        .appearance(SelectAppearance::Field).fill().match_trigger_width().control_size(ControlSize::Large)
        .open_state(&s.provider_picker, |s: &mut CompanionState| &mut s.provider_picker)
        .on_choose(|s: &mut CompanionState, value, _| {
            if let Some(kind) = ProviderKind::all().iter().find(|p| p.id() == value) {
                s.choose_account(kind.clone(), s.cfg_snapshot.account_id(kind));
            }
        })
        .build(k, overlays);

    let models = Select::options("model-picker", provider_models.iter()
        .map(|m| SelectOption::new(m.id.clone(), m.name.clone())))
        .label("Model").placeholder("Custom model").current(Some(&s.cfg_snapshot.model))
        .appearance(SelectAppearance::Field).fill().match_trigger_width().control_size(ControlSize::Large)
        .open_state(&s.model_picker, |s: &mut CompanionState| &mut s.model_picker)
        .on_choose(move |s: &mut CompanionState, value, _| {
            let Some(model) = provider_models.iter().find(|m| m.id == value) else { return };
            s.cfg_snapshot.model = model.id.clone();
            s.model_edit = TextEdit::new(&model.id);
            let effort = s.cfg_snapshot.reasoning_effort;
            if effort != ReasoningEffort::None
                && !model.supported_efforts.iter().any(|e| e.eq_ignore_ascii_case(effort.as_str()))
            {
                if let Some(first) = model.supported_efforts.iter().find_map(|e| ReasoningEffort::from_str_loose(e)) {
                    s.cfg_snapshot.reasoning_effort = first;
                }
            }
            s.commit_config(true);
            s.prewarm_selected_provider();
        }).build(k, overlays);

    let reflex_status = mochi_providers::discover_local_reflex();
    let onejev_status = mochi_providers::discover_onejev();
    let tokens = token_usage_card(s, k, stack);
    let speed = ultra_fast_card(s, k, stack, &reflex_status, &onejev_status);

    let (execution, local_models) = {
        let mut options = col().w_full().gap(12.0);
        if s.cfg_snapshot.provider == ProviderKind::Codex {
            options = options.child(toggle_row(
                "Codex Fast mode",
                "Request priority processing for supported models. This uses more credits. Turn off to follow your terminal settings.",
                s.cfg_snapshot.codex_fast,
                "sw-codex-fast",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.codex_fast = !s.cfg_snapshot.codex_fast;
                    s.commit_config(true);
                },
                k,
            ));
        }
        if s.cfg_snapshot.provider.supports_cli_isolation() {
            options = options.child(toggle_row(
                "Skip personal extensions",
                "Skip skills, connected tools and hooks in Codex or use Claude Code safe mode. Terminal settings stay unchanged.",
                s.cfg_snapshot.cli_isolation,
                "sw-cli-isolation",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.cli_isolation = !s.cfg_snapshot.cli_isolation;
                    s.commit_config(true);
                    s.reset_session();
                },
                k,
            ));
        }
        let reflex_row = if let Some(p) = s.reflex_installing {
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(12.0)
                .child(
                    text(format!("Installing Local Reflex 0.6B · {p}%"))
                        .font(inter_style(12.5, 500.0).lh(16.0))
                        .color(text_primary()),
                )
                .child(
                    row()
                        .w(140.0)
                        .h(5.0)
                        .radius(2.5)
                        .fill(bg_hover())
                        .child(el().w(1.4 * p as f32).h(5.0).radius(2.5).fill(text_primary())),
                )
        } else if reflex_status.model_path.is_none() {
            let sub = s.reflex_error.clone().unwrap_or_else(|| {
                format!(
                    "Guarded offline CPU reflex for instant routine desktop commands. Download size is {} MB.",
                    crate::install::reflex_download_mb()
                )
            });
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
                            text("Local Reflex 0.6B")
                                .font(inter_style(12.5, 500.0).lh(16.0))
                                .color(text_primary()),
                        )
                        .child(
                            text(sub)
                                .font(inter_style(11.5, 400.0).lh(15.0))
                                .color(text_muted())
                                .wrap(),
                        ),
                )
                .child(
                    Button::new("Install Reflex")
                        .variant(ButtonVariant::Contrast)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut CompanionState| s.install_reflex())
                        .build(k)
                        .key("btn-install-reflex"),
                )
        } else {
            let summary = reflex_status.summary();
            toggle_row(
                "Local Reflex 0.6B",
                &summary,
                s.cfg_snapshot.local_reflex_enabled,
                "sw-local-reflex",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.local_reflex_enabled = !s.cfg_snapshot.local_reflex_enabled;
                    s.commit_config(true);
                },
                k,
            )
        };
        let onejev_row = if let Some(p) = s.onejev_installing {
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(12.0)
                .child(
                    text(format!("Installing OneJev-0.8B (Vision + Text) · {p}%"))
                        .font(inter_style(12.5, 500.0).lh(16.0))
                        .color(text_primary()),
                )
                .child(
                    row()
                        .w(140.0)
                        .h(5.0)
                        .radius(2.5)
                        .fill(bg_hover())
                        .child(el().w(1.4 * p as f32).h(5.0).radius(2.5).fill(text_primary())),
                )
        } else if !onejev_status.is_installed() {
            let sub = s.onejev_error.clone().unwrap_or_else(|| {
                format!(
                    "Filter side conversations and verify screenshots locally. Download size is {} MB.",
                    crate::install::onejev_download_mb()
                )
            });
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
                            text("OneJev 0.8B")
                                .font(inter_style(12.5, 500.0).lh(16.0))
                                .color(text_primary()),
                        )
                        .child(
                            text(sub)
                                .font(inter_style(11.5, 400.0).lh(15.0))
                                .color(text_muted())
                                .wrap(),
                        ),
                )
                .child(
                    Button::new("Install OneJev")
                        .variant(ButtonVariant::Contrast)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut CompanionState| s.install_onejev())
                        .build(k)
                        .key("btn-install-onejev"),
                )
        } else {
            let summary = onejev_status.summary();
            toggle_row(
                "OneJev 0.8B",
                &summary,
                s.cfg_snapshot.onejev_enabled,
                "sw-onejev-enabled",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.onejev_enabled = !s.cfg_snapshot.onejev_enabled;
                    s.commit_config(true);
                },
                k,
            )
        };
        let local_models = if onejev_status.is_unified_vision && onejev_status.is_installed() {
            let summary = onejev_status.summary();
            let enabled = s.cfg_snapshot.local_reflex_enabled || s.cfg_snapshot.onejev_enabled;
            col().w_full().gap(12.).child(toggle_row(
                "Local Vision 0.8B (Unified)",
                &summary,
                enabled,
                "sw-dive-vision",
                |s: &mut CompanionState| {
                    let next = !(s.cfg_snapshot.local_reflex_enabled || s.cfg_snapshot.onejev_enabled);
                    s.cfg_snapshot.local_reflex_enabled = next;
                    s.cfg_snapshot.onejev_enabled = next;
                    s.commit_config(true);
                },
                k,
            ))
        } else if reflex_status.model_path.is_none() && !onejev_status.is_installed() {
            let vision_row = if let Some(p) = s.ultra_fast_installing {
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(12.0)
                    .child(
                        text(format!("Installing Local Vision 0.8B · {p}%"))
                            .font(inter_style(12.5, 500.0).lh(16.0))
                            .color(text_primary()),
                    )
                    .child(
                        row()
                            .w(140.0)
                            .h(5.0)
                            .radius(2.5)
                            .fill(bg_hover())
                            .child(el().w(1.4 * p as f32).h(5.0).radius(2.5).fill(text_primary())),
                    )
            } else {
                let sub = s.ultra_fast_error.clone().unwrap_or_else(|| {
                    format!(
                        "Unified offline desktop reflex, voice filter, and visual verifier. Download size is {} MB.",
                        crate::install::vision_download_mb()
                    )
                });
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
                                text("Local Vision 0.8B (Unified)")
                                    .font(inter_style(12.5, 500.0).lh(16.0))
                                    .color(text_primary()),
                            )
                            .child(
                                text(sub)
                                    .font(inter_style(11.5, 400.0).lh(15.0))
                                    .color(text_muted())
                                    .wrap(),
                            ),
                    )
                    .child(
                        Button::new("Install Local Vision")
                            .variant(ButtonVariant::Contrast)
                            .control_size(ControlSize::Small)
                            .on_press(|s: &mut CompanionState| s.install_ultra_fast_packs(true))
                            .build(k)
                            .key("btn-install-dive-vision"),
                    )
            };
            col().w_full().gap(12.).child(vision_row)
        } else {
            col().w_full().gap(12.)
                .child(reflex_row)
                .child(onejev_row)
        };
        options = options.child(toggle_row(
                "Real-time mode",
                "Skip cursor glide and start actions as the model replies.",
                s.cfg_snapshot.realtime_mode,
                "sw-realtime-mode",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.realtime_mode = !s.cfg_snapshot.realtime_mode;
                    s.commit_config(true);
                },
                k,
            ))
            .child(toggle_row(
                "Early navigation",
                "Allow the model to open links or switch tabs before it finishes its reply.",
                s.cfg_snapshot.speculative_thought_nav,
                "sw-spec-thought-nav",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.speculative_thought_nav = !s.cfg_snapshot.speculative_thought_nav;
                    s.commit_config(true);
                },
                k,
            ));
        (options, local_models)
    };

    let active_card = section_card(
        "Connection",
        col()
            .w_full()
            .gap(12.0)
            .child((if stack { col() } else { row() }).w_full().gap(14.)
                .child(label_column().gap(6.).child(field_label("Provider")).child(providers))
                .child(label_column().gap(6.).child(field_label("Model")).child(models)))
            .children(s.cfg_snapshot.accounts.iter().any(|a| a.kind == s.cfg_snapshot.provider)
                .then(|| accounts::picker(s, k, &s.cfg_snapshot.provider, "model")))
            .child(
                (if stack { col().w_full().gap(8.) } else { row().w_full().gap(12.).items_center() })
                    .child(
                        label_column()
                            .gap(4.0)
                            .child(field_label("Model identifier"))
                            .child(
                                TextInput::new(&s.model_edit)
                                    .width(None)
                                    .on_edit(|s: &mut CompanionState| &mut s.model_edit)
                                    .on_blur(|s: &mut CompanionState, _| {
                                        s.commit_config(true);
                                        s.prewarm_selected_provider();
                                    })
                                    .label("Model ID")
                                    .build(k),
                            ),
                    )
                    .child(if !effort_labels.is_empty() {
                        let choices = supported_efforts.clone();
                        col()
                            .gap(4.0)
                            .child(field_label("Reasoning effort"))
                            .child(if stack {
                                let mut buttons = row().key("seg-effort").w_full().gap(5.).flex_wrap();
                                for (idx, &effort) in choices.iter().enumerate() {
                                    buttons = buttons.child(Button::new(effort.label())
                                        .variant(if idx == effort_idx { ButtonVariant::Contrast } else { ButtonVariant::Neutral })
                                        .on_press(move |s: &mut CompanionState| s.select_effort(effort))
                                        .build(k).key(format!("effort-{idx}")));
                                }
                                buttons
                            } else {
                                SegmentedControl::new(&effort_labels, Some(effort_idx))
                                    .key("seg-effort").fit()
                                    .on_pick(move |s: &mut CompanionState, idx: usize, _| {
                                        if let Some(&effort) = choices.get(idx) { s.select_effort(effort); }
                                    }).build(k)
                            })
                    } else {
                        el()
                    }),
            )
            .child(if s.cfg_snapshot.provider.is_byok() {
                super::super::providers::build_byok_config_section(s, k, stack)
            } else if let Some(p) = active_provider {
                let update = p.needs_update().map(|old| old.message(p.kind.short_name()));
                let note = s.connection_note.as_deref().or(update.as_deref()).unwrap_or_else(|| {
                    if p.signed_in == Some(true) { p.account_email.as_deref().unwrap_or("Signed in on this computer") }
                    else if p.signed_in == Some(false) { "Sign in to connect your account." }
                    else if p.installed { "Manage access in the provider window." }
                    else if crate::dependencies::can_auto_install(&p.kind) { crate::dependencies::INSTALL_NOTE }
                    else { "Follow the setup guide, then refresh models." }
                });
                let info = row().items_center().gap(8.)
                    .children((p.signed_in == Some(true)).then(|| el().size(6., 6.).radius(3.).fill(success_color())))
                    .child(field_label(note).grow(1.).shrink().min_w(0.));
                let actions = accounts::controls(s, p, k, "selected");
                if stack {
                    col().w_full().gap(10.).child(info.w_full()).child(actions)
                } else {
                    row().w_full().items_center().gap(16.).child(info.grow(1.).shrink().min_w(0.)).child(actions)
                }
            } else {el()}),
    );
    col().gap(16.)
        .child(active_card)
        .child(tokens)
        .child(speed)
        .child(row().child(Button::new(if s.advanced_model { "Hide advanced settings" } else { "Advanced settings" })
            .variant(ButtonVariant::Neutral)
            .on_press(|s: &mut CompanionState| s.advanced_model = !s.advanced_model)
            .build(k).key("toggle-advanced-model")))
        .children(s.advanced_model.then(|| section_card("Execution", execution)))
        .children(s.advanced_model.then(|| section_card("Local models", local_models)))
}

pub(super) fn token_usage_card(s: &CompanionState, k: &Kit, stack: bool) -> El {
    let snap = &s.token_snapshot;
    let selected_model = s.cfg_snapshot.model.trim();
    let (used, window, remaining, win_exact) =
        snap.for_selected_model(&s.cfg_snapshot.provider, selected_model);
    let ratio = if window > 0 {
        (used as f64 / window as f64).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let bar_color = if ratio >= 0.90 {
        warning_color()
    } else if ratio >= 0.75 {
        crate::theme::warning()
    } else {
        accent()
    };
    let saved_total = snap.total_saved_tokens();
    let has_data = snap.session_turns > 0 || saved_total > 0 || snap.in_flight;
    let status_pill = if snap.in_flight {
        pill_badge(&format!("Live · {:.1} tok/s", snap.rate_tps), success_color())
    } else if snap.session_turns > 0 {
        pill_badge(
            if snap.exact_turns == snap.session_turns {
                "Reported"
            } else if snap.exact_turns > 0 {
                "Mixed"
            } else {
                "Estimated"
            },
            if snap.exact_turns == snap.session_turns {
                info_color()
            } else {
                text_muted()
            },
        )
    } else {
        pill_badge("Idle", text_dim())
    };

    let rate_value = if snap.rate_tps > 0.0 {
        format!("{:.1} tok/s", snap.rate_tps)
    } else {
        "—".into()
    };
    let rate_sub = if snap.in_flight {
        format!("Avg {:.1} tok/s", snap.avg_rate_tps)
    } else if snap.session_turns > 0 {
        format!("Last · avg {:.1}", snap.avg_rate_tps)
    } else {
        "No output yet".into()
    };
    let used_pct = ratio * 100.0;
    let used_sub = format!("{used_pct:.1}% of {}", format_tokens(window));
    let rem_sub = format!("{} window", if win_exact { "reported" } else { "est." });
    let saved_sub = if snap.local_turns_saved > 0 {
        format!("{} local turn{}", snap.local_turns_saved, if snap.local_turns_saved == 1 { "" } else { "s" })
    } else if snap.saved_cache_tokens > 0 {
        "Cache hits".into()
    } else if snap.saved_dedup_tokens > 0 || snap.saved_compaction_tokens > 0 {
        "Warm + dedup".into()
    } else {
        "None yet".into()
    };

    let tile = |key: &'static str, title: &str, value: String, sub: String, val_color: Color| {
        col().key(key).grow(1.).shrink().min_w(0.).px(12.).py(10.).gap(3.)
            .radius(crate::theme::R_MD)
            .fill(bg_code())
            .border(1., border_subtle())
            .child(text(title.to_owned()).font(inter_style(11.5, 480.).lh(15.)).color(text_dim()))
            .child(text(value).font(inter_style(19., 640.).lh(24.)).color(val_color).truncate())
            .child(text(sub).font(inter_style(11., 440.).lh(14.)).color(text_muted()).truncate())
    };
    let t_rate = tile("tok-rate", "Token rate", rate_value, rate_sub, if snap.in_flight { success_color() } else { text_primary() });
    let t_used = tile("tok-used", "In use", format_tokens(used), used_sub, text_primary());
    let t_rem = tile("tok-remaining", "Remaining", format_tokens(remaining), rem_sub, text_primary());
    let t_saved = tile("tok-saved", "Tokens saved", format_tokens(saved_total), saved_sub, if saved_total > 0 { success_color() } else { text_primary() });
    let tiles = if stack {
        col().w_full().gap(8.)
            .child(row().w_full().gap(8.).child(t_rate).child(t_used))
            .child(row().w_full().gap(8.).child(t_rem).child(t_saved))
    } else {
        row().w_full().gap(10.).child(t_rate).child(t_used).child(t_rem).child(t_saved)
    };

    let usage_bar = col().w_full().gap(6.)
        .child(row().w_full().items_center().justify_between().gap(8.)
            .child(text(format!("Context · {}", if selected_model.is_empty() { "No model" } else { selected_model }))
                .font(inter_style(12., 500.).lh(16.)).color(text_primary()).truncate())
            .child(text(format!("{} / {} ({used_pct:.1}%)", format_tokens(used), format_tokens(window)))
                .font(inter_style(11.5, 460.).lh(15.)).color(text_muted())))
        .child(row().w_full().h(6.).radius(3.).fill(bg_hover())
            .child(el().w_frac(if used > 0 { ratio.max(0.01) } else { 0.0 }).h_full().radius(3.).fill(bar_color)));

    let model_entry = (!selected_model.is_empty())
        .then(|| snap.by_model.get(selected_model))
        .flatten();
    let model_summary = if let Some(m) = model_entry {
        let mut parts = vec![
            format!("{} in", format_tokens(m.input_tokens)),
            format!("{} out", format_tokens(m.output_tokens)),
        ];
        if m.reasoning_tokens > 0 {
            parts.push(format!("{} think", format_tokens(m.reasoning_tokens)));
        }
        format!("{} · {} turn{}", parts.join(" · "), m.turns, if m.turns == 1 { "" } else { "s" })
    } else {
        "0 turns on this model".into()
    };
    let turn_summary = if snap.in_flight || snap.session_turns > 0 {
        let src_tag = if snap.in_flight {
            "live"
        } else if snap.last_turn_exact {
            "exact"
        } else {
            "est."
        };
        let mut parts = vec![
            format!("{} in", format_tokens(snap.last_turn_input)),
            format!("{} out", format_tokens(snap.last_turn_output)),
        ];
        if snap.last_turn_reasoning > 0 {
            parts.push(format!("{} think", format_tokens(snap.last_turn_reasoning)));
        }
        if !snap.in_flight && snap.last_turn_ms > 0 {
            parts.push(format!("{} ms", snap.last_turn_ms));
        }
        format!("{} ({src_tag})", parts.join(" · "))
    } else {
        "—".into()
    };
    let saved_breakdown = format!(
        "Cache {} · Warm/dedup {} · Local {} · Compacted {}",
        format_tokens(snap.saved_cache_tokens),
        format_tokens(snap.saved_dedup_tokens),
        format_tokens(snap.saved_local_tokens),
        format_tokens(snap.saved_compaction_tokens),
    );

    let detail_row = |label: &str, value: String| {
        (if stack { col().w_full().gap(2.) } else { row().w_full().items_center().justify_between().gap(12.) })
            .py(6.)
            .border_sides([1., 0., 0., 0.], border_subtle())
            .child(text(label.to_owned()).font(inter_style(12., 470.).lh(16.)).color(text_muted()))
            .child(text(value).font(inter_style(12., 540.).lh(16.)).color(text_primary()).wrap())
    };
    let mut details = col().w_full().px(12.).py(4.).radius(crate::theme::R_MD)
        .fill(bg_code()).border(1., border_subtle())
        .child((if stack { col().w_full().gap(2.) } else { row().w_full().items_center().justify_between().gap(12.) })
            .py(6.)
            .child(text(if snap.in_flight { "Current turn" } else { "Last turn" })
                .font(inter_style(12., 470.).lh(16.)).color(text_muted()))
            .child(text(turn_summary).font(inter_style(12., 540.).lh(16.)).color(text_primary()).wrap()))
        .child(detail_row("This model total", model_summary));
    if snap.session_turns > 0 && model_entry.is_none_or(|m| m.turns < snap.session_turns) {
        details = details.child(detail_row(
            "Session total",
            format!(
                "{} ({} turns · {} in / {} out)",
                format_tokens(snap.session_total_tokens),
                snap.session_turns,
                format_tokens(snap.session_input_tokens),
                format_tokens(snap.session_output_tokens),
            ),
        ));
    }
    details = details.child(detail_row("Savings breakdown", saved_breakdown));

    let header = row().w_full().items_center().justify_between().flex_wrap().gap(10.)
        .child(row().items_center().gap(8.).flex_wrap()
            .child(text("Live token usage").font(inter_style(16., 570.).lh(22.)).color(text_primary()))
            .child(status_pill))
        .child(Button::new("Reset")
            .variant(ButtonVariant::GhostMuted)
            .control_size(ControlSize::Small)
            .disabled(!has_data)
            .on_press(|s: &mut CompanionState| s.reset_token_usage())
            .build(k)
            .key("btn-reset-tokens"));

    col().key("token-usage-card").w_full().gap(14.)
        .px(22.).py(20.).radius(16.).fill(bg_surface())
        .border(1., if snap.in_flight { accent().alpha(0.28) } else { border_subtle() })
        .child(header)
        .child(tiles)
        .child(usage_bar)
        .child(details)
}

pub(super) fn ultra_fast_card(
    s: &CompanionState,
    k: &Kit,
    stack: bool,
    reflex_status: &mochi_providers::LocalReflexStatus,
    onejev_status: &mochi_providers::OneJevStatus,
) -> El {
    let active = s.cfg_snapshot.ultra_fast_mode;
    let runtime_ready = reflex_status.server_exe.is_some() && onejev_status.server_exe.is_some();
    let all_ready = reflex_status.is_ready() && onejev_status.has_vision();

    let description = if s.cfg_snapshot.provider == ProviderKind::Codex {
        "Reduces reasoning and skips cursor glide. Codex Fast can use more credits."
    } else {
        "Reduces reasoning, skips cursor glide and starts navigation early."
    };
    let heading = col().grow(1.).shrink().min_w(0.).gap(5.)
        .child(text("Ultra-fast mode").font(inter_style(16., 570.).lh(22.)).color(text_primary()))
        .child(text(description).w_full().wrap().font(inter_style(13., 430.).lh(18.)).color(text_muted()));
    let mut card = col().key("ultra-fast-settings").w_full().gap(14.)
        .px(22.).py(20.).radius(16.).fill(bg_surface()).border(1., if active { accent().alpha(0.2) } else { border_subtle() })
        .child(row().w_full().gap(18.).items_center()
            .child(heading)
            .child(super::super::shell::ultra_fast_switch(s, k, "sw-ultra-fast")));

    if let Some(p) = s.ultra_fast_installing {
        let progress = p.min(100);
        card = card.child(col().w_full().gap(8.)
            .child(row().w_full().items_center().justify_between()
                .child(field_label("Downloading local models"))
                .child(field_label(&format!("{progress}%"))))
            .child(row().w_full().h(4.).radius(2.).fill(bg_hover())
                .child(el().w_frac(f32::from(progress) / 100.).h_full().radius(2.).fill(accent()))));
    } else if active && !all_ready {
        let missing_mb = crate::install::ultra_fast_missing_mb();
        let needs_pack = missing_mb > 0;
        let mut info = col().gap(4.).min_w(0.);
        if let Some(error) = &s.ultra_fast_error {
            info = info.child(field_label(error).color(warning_color()).w_full());
        } else if needs_pack && !runtime_ready {
            info = info.child(field_label("Install Local Vision 0.8B and llama.cpp for local processing.").w_full());
        } else if needs_pack {
            info = info.child(field_label("Download Local Vision 0.8B for local processing.").w_full());
        } else if !runtime_ready {
            info = info.child(field_label("Install llama.cpp runtime to run local models.").w_full());
        }
        let mut setup = if stack {
            col().child(info.w_full())
        } else {
            row().items_center().child(info.grow(1.).shrink())
        };
        if needs_pack || !runtime_ready {
            let label = if s.ultra_fast_error.is_some() {
                if needs_pack { format!("Retry · {missing_mb} MB") } else { "Retry install".into() }
            } else if needs_pack && !runtime_ready {
                format!("Install · {missing_mb} MB")
            } else if needs_pack {
                format!("Download · {missing_mb} MB")
            } else {
                "Install runtime".into()
            };
            setup = setup.child(Button::new(&label)
                .variant(ButtonVariant::Neutral)
                .disabled(s.reflex_installing.is_some() || s.onejev_installing.is_some())
                .on_press(|s: &mut CompanionState| s.install_ultra_fast_packs(false))
                .build(k).key("btn-install-ultra-fast"));
        }
        card = card.child(setup.key("ultra-fast-setup").w_full().pt(13.).gap(12.)
            .border_sides([1., 0., 0., 0.], border_subtle()));
    }
    card
}

fn shortcut_item(keys: &str, desc: &str) -> El {
    row()
        .w_full()
        .py(8.)
        .px(12.)
        .items_center()
        .justify_between()
        .radius(crate::theme::R_MD)
        .fill(bg_code())
        .border(1., border_subtle())
        .child(
            text(desc.to_owned())
                .font(inter_style(13., 480.))
                .color(text_primary()),
        )
        .child(
            row()
                .px(8.)
                .py(3.)
                .radius(crate::theme::R_SM)
                .fill(bg_elevated())
                .border(1., border_strong())
                .child(
                    text(keys.to_owned())
                        .font(inter_style(11.5, 560.))
                        .color(crate::theme::purple_alt()),
                ),
        )
}

fn shortcuts_page(s: &CompanionState, k: &Kit) -> El {
    let mic_key = s.cfg_snapshot.hotkeys.toggle_notch.replace('+', " + ");
    let mut card = section_card(
        "Keyboard shortcuts",
        col()
            .w_full()
            .gap(8.)
            .child(shortcut_item(&mic_key, "Toggle voice & command bar"))
            .child(shortcut_item("Esc", "Emergency stop current task"))
            .child(shortcut_item("Enter", "Submit task or follow-up")),
    );
    card = card.child(
        row()
            .pt(6.)
            .child(
                Button::new("Change shortcut")
                    .variant(ButtonVariant::Neutral)
                    .on_press(|s: &mut CompanionState| s.settings_page = 2)
                    .build(k)
                    .key("btn-goto-controls"),
            ),
    );
    col().w_full().gap(16.).child(card)
}

fn about_page() -> El {
    let info = |label: &str, value: &str| {
        row()
            .w_full()
            .py(8.)
            .items_center()
            .justify_between()
            .border_sides([1., 0., 0., 0.], border_subtle())
            .child(text(label.to_owned()).font(inter_style(13., 480.)).color(text_muted()))
            .child(text(value.to_owned()).font(inter_style(13., 550.)).color(text_primary()))
    };
    col().w_full().max_w(560.).items_center().gap(12.).pt(18.)
            .child(crate::art::portrait(102.,true))
            .child(text("Mochi").font(inter_style(30.,700.)).color(text_primary()))
            .child(text(mochi_core::branding::APP_TAGLINE).w_full().wrap().align(rune::Align::Center)
                .font(inter_style(14.,450.)).color(text_muted()).pb(16.))
            .child(info("Version", concat!("v", env!("CARGO_PKG_VERSION"))))
            .child(info("Developer", mochi_core::branding::DEVELOPER))
            .child(info("License", mochi_core::branding::LICENSE_NAME))
            .child(row().key("source-link").role("button").label("View source on GitHub")
                .px(14.).py(9.).radius(9.).hover(bg_hover()).items_center().gap(8.)
                .on_press(|s: &mut CompanionState| {
                    if let Err(error) = mochi_cursor::AppCatalog::open_url(mochi_core::branding::REPO_URL) {
                        s.toast = Some(format!("Could not open GitHub. {error}"));
                    }
                })
                .child(text("View source on GitHub").font(inter_style(13.,570.)).color(accent()))
                .child(icon(&ICON_NEXT,12.).color(accent())))
            .child(field_label("Open-source desktop assistant built in Rust."))
}

use super::*;

pub(super) fn build_custom_titlebar(s: &CompanionState, leading: f32, trailing: f32) -> El {
    #[cfg(not(target_os = "macos"))]
    let win_btn = |key: &'static str, ic: &'static Icon, hover_bg: Color, label: &'static str| {
        row()
            .key(key)
            .w(42.0)
            .h(34.0)
            .center()
            .fill(Color::TRANSPARENT)
            .hover(hover_bg)
            .role("button")
            .label(label)
            .child(icon(ic, 12.5).color(text_muted()))
    };

    let status_pill = if s.recording_hotkey {
        row()
            .px(8.0)
            .py(2.0)
            .radius(5.0)
            .fill(text_primary().alpha(0.14))
            .border(1.0, text_primary().alpha(0.55))
            .child(
                text("Recording shortcut · Press keys (Esc to cancel)")
                    .font(inter_style(10.5, 500.0).lh(13.0))
                    .color(text_primary()),
            )
    } else {
        el()
    };

    let kill_switch = if s.live_status.running || s.voice_ui.listening {
        row()
            .key("titlebar-kill-switch")
            .h(26.)
            .px(11.)
            .mr(8.0)
            .gap(6.0)
            .items_center()
            .radius(999.)
            .fill(warning_color().alpha(0.14))
            .border(1., warning_color().alpha(0.3))
            .hover(warning_color().alpha(0.24))
            .role("button")
            .label("Stop execution and mic")
            .on_press(|s: &mut CompanionState| s.stop_active())
            .child(icon(&ICON_STOP, 10.5).color(warning_color()))
            .child(
                text("Stop")
                    .font(inter_style(12., 580.).lh(15.))
                    .color(warning_color()),
            )
    } else {
        el()
    };

    let bar = row()
        .key("custom-titlebar")
        .pl(leading).pr(trailing)
        .w_full()
        .h(34.0)
        .fill(bg_void())
        .items_center()
        .child(
            row()
                .grow(1.0)
                .h_full()
                .px(12.0)
                .gap(8.0)
                .items_center()
                .window_drag()
                .child(status_pill)
                .child(el().grow(1.0)),
        )
        .child(kill_switch);

    #[cfg(target_os = "macos")]
    return bar;

    #[cfg(not(target_os = "macos"))]
    bar
        .child(
            win_btn("win-min", &ICON_WIN_MIN, bg_hover(), "Minimize")
                .on_press(|_: &mut CompanionState, tx: &mut Tx| tx.minimize()),
        )
        .child(
            win_btn("win-max", &ICON_WIN_MAX, bg_hover(), "Maximize")
                .on_press(|_: &mut CompanionState, tx: &mut Tx| tx.toggle_maximized()),
        )
        .child(
            win_btn("win-close", &ICON_WIN_CLOSE, Color::srgb(0xB91C1C), "Close")
                .on_press(|s: &mut CompanionState, tx: &mut Tx| {
                    // `close_window` skips the close-request hook, so check here as well.
                    if !s.hide_to_tray(crate::notch::tray_ready()) {
                        tx.close_window();
                    }
                }),
        )
}

pub(super) fn build_sidebar(s: &CompanionState, k: &Kit, blurred: bool, has_titlebar: bool) -> El {
    let titlebar = has_titlebar.then(|| {
        row().key("sidebar-titlebar").w_full().h(34.).window_drag()
    });
    let brand = row().key("sidebar-brand").w_full().px(18.).gap(10.).items_center()
        .child(crate::art::sidebar_mark(30.))
        .child(col().gap(1.)
            .child(row().gap(6.).items_center()
                .child(text(openagent_core::branding::APP_NAME).font(inter_style(16.5, 650.).lh(20.)).color(text_primary()))
                .child(pill_badge(APP_SHORT_VERSION, crate::theme::purple_alt())))
            .child(text(format!("by {}", openagent_core::branding::DEVELOPER)).font(inter_style(11., 450.).lh(13.)).color(text_dim())));
    let brand = if has_titlebar {
        // Preserve the logo center and navigation position below the 34-point strip.
        brand.h(64.).pb(8.)
    } else {
        brand.h(72.).window_drag()
    };

    let model = row().key("sidebar-model").w_full().h(54.).px(12.).gap(9.)
        .items_center().radius(12.)
        .fill(bg_elevated().alpha(0.65)).border(1., border_subtle())
        .hover(bg_hover()).role("button").label("Change model")
        .on_press(|s: &mut CompanionState| {
            s.menu_open = false;
            s.tab = ActiveTab::Models;
            s.settings_page = 0;
        })
        .child(el().size(7., 7.).radius(3.5).fill(accent()))
        .child(col().grow(1.).shrink().min_w(0.).gap(2.)
            .child(text(s.cfg_snapshot.model_effort_label()).truncate()
                .font(inter_style(13., 560.).lh(16.)).color(text_primary()))
            .child(text(s.cfg_snapshot.provider.short_name()).truncate()
                .font(inter_style(11.5, 450.).lh(15.)).color(text_dim())))
        .child(icon(&ICON_NEXT, 13.5).color(text_dim()));

    let nav_item = |label: &'static str, ic: &'static Icon, tab: ActiveTab, key: &'static str| {
        let active = s.tab == tab;
        row()
            .key(key).role("button").label(label)
            .w_full().h(38.).px(12.).gap(10.).items_center().radius(10.)
            .fill(if active { accent().alpha(0.11) } else { Color::TRANSPARENT })
            .border(1., if active { accent().alpha(0.24) } else { Color::TRANSPARENT })
            .hover(if active { accent().alpha(0.16) } else { bg_hover().alpha(0.8) })
            .on_press(move |s: &mut CompanionState| {
                { s.menu_open = false; }
                if tab == ActiveTab::Timeline { s.fresh_session = false; }
                s.tab = tab;
            })
            .child(el().w(3.).h(16.).radius(1.5).fill(if active { accent() } else { Color::TRANSPARENT }))
            .child(icon(ic, 16.5).color(if active { accent() } else { text_muted() }))
            .child(
                text(label)
                    .font(inter_style(13.5, if active { 600. } else { 460. }).lh(18.))
                    .color(if active { text_primary() } else { text_muted() }),
            )
    };

    let new_session = row().key("new-session-btn").role("button").label("New session")
        .w_full().h(40.).px(14.).gap(9.).radius(12.).center()
        .fill(accent()).hover(accent().alpha(0.88))
        .on_press(|s: &mut CompanionState| {
            s.menu_open = false;
            s.tab = ActiveTab::Timeline;
            if let Some(d) = &s.deps {
                d.new_session_signal.store(true, Ordering::SeqCst);
            }
            s.fresh_session = true;
            s.details = false;
            s.toast = Some("Next command starts a new session. Saved memory stays available.".into());
        })
        .child(icon(&ICON_NEW, 16.).color(contrast_ink()))
        .child(text("New task").font(inter_style(13.5, 640.)).color(contrast_ink()));

    let nav = col()
        .w_full()
        .px(12.)
        .gap(3.)
        .child(new_session.mb(6.))
        .child(nav_item("Timeline", &ICON_TIMELINE, ActiveTab::Timeline, "nav-timeline"))
        .child(nav_item("Settings", &ICON_MODELS, ActiveTab::Models, "nav-models"));

    let mut runs_list = col().w_full().gap(4.);
    if s.runs.is_empty() {
        runs_list = runs_list.child(text("Your tasks will appear here.")
            .font(inter_style(13., 420.).lh(18.)).color(text_dim()).wrap().px(11.).py(6.));
    }
    for run in s.runs.iter().rev().take(24) {
        let id = run.run_id.clone();
        let selected = !s.fresh_session && s.tab == ActiveTab::Timeline && s.selected_run_id.as_ref() == Some(&id);
        let count = run.events.iter().filter(|e| e.kind == TraceEventKind::RunStarted).count();
        let label = if count > 1 { format!("{count} commands") } else { short_model(&run.model) };
        let status = match run.success { Some(true) => "Completed", Some(false) => "Stopped", None => "Running" };
        let duration = run.total_ms.map(|ms| format!("{:.1} s", ms as f64 / 1000.))
            .unwrap_or_else(|| status.into());
        runs_list = runs_list.child(
            row().key(format!("run-{id}")).role("button").label(format!("{status} · {}", run.goal))
                .w_full().px(11.).py(10.).gap(10.).radius(10.)
                .fill(if selected { bg_elevated() } else { Color::TRANSPARENT })
                .border(1., if selected { border_strong() } else { Color::TRANSPARENT })
                .hover(bg_hover().alpha(0.75))
                .on_press(move |s: &mut CompanionState| {
                    s.menu_open = false;
                    s.fresh_session = false;
                    s.selected_run_id = Some(id.clone());
                    s.tab = ActiveTab::Timeline;
                })
                .child(el().size(7., 7.).mt(5.5).radius(3.5).fill(run_color(run.success)))
                .child(col().grow(1.).shrink().min_w(0.).gap(3.)
                    .child(text(run.goal.clone()).truncate().font(inter_style(13., 520.).lh(17.))
                        .color(if selected { text_primary() } else { text_muted() }))
                    .child(text(format!("{label}  ·  {duration}")).truncate()
                        .font(inter_style(11.5, 430.).lh(15.)).color(text_dim()))),
        );
    }

    let shortcut = if s.recording_hotkey {
        "Press keys…".to_string()
    } else {
        s.cfg_snapshot.hotkeys.toggle_notch.replace('+', " + ")
    };
    let shortcut_button = row().key("footer-hotkey-recorder").w_full()
        .h(40.).px(10.).gap(10.).radius(9.).items_center().hover(bg_hover())
        .role("button").label("Change microphone shortcut")
        .help("Record a new shortcut. Press Esc to cancel.")
        .on_press(|s: &mut CompanionState| s.start_recording_hotkey())
        .child(icon(&ICON_MIC, 17.).color(if s.voice_ui.listening { accent() } else { text_muted() }))
        .child(text("Voice").font(inter_style(13., 500.)).color(text_muted()))
        .child(el().grow(1.))
        .child(row().px(7.).py(4.).radius(6.).shrink().min_w(0.)
            .fill(text_primary().alpha(0.055)).border(1., text_primary().alpha(0.08))
            .child(text(shortcut).font(inter_style(11.5, 500.).lh(14.)).truncate()
                .color(if s.recording_hotkey { accent() } else { text_muted() })));

    let ultra_button = ultra_shortcut(s, k, "sidebar-ultra-fast").w_full();

    let dev_badge = row().key("sidebar-developer").w_full()
        .h(34.).px(11.).gap(8.).radius(9.).items_center().hover(bg_hover().alpha(0.6))
        .role("button").label("About Open Agent")
        .help("Open Agent — developed by dev")
        .on_press(|s: &mut CompanionState| {
            s.menu_open = false;
            s.toast = Some(format!("{} {} · Developed by {}", openagent_core::branding::APP_NAME, APP_SHORT_VERSION, openagent_core::branding::DEVELOPER));
        })
        .child(icon(&ICON_DEV, 14.5).color(crate::theme::purple_alt()))
        .child(text(format!("Built by {}", openagent_core::branding::DEVELOPER)).truncate().font(inter_style(12., 500.).lh(16.)).color(text_muted()))
        .child(el().grow(1.))
        .child(text(APP_SHORT_VERSION).font(inter_style(11., 500.)).color(text_dim()));

    let mut footer = col().w_full().px(12.).pt(10.).pb(12.).gap(6.)
        .border_sides([1., 0., 0., 0.], border_subtle());
    if crate::updates::ready() {
        footer = footer.child(Button::new("Update ready")
            .on_press(|s: &mut CompanionState| {
                s.menu_open = false;
                s.tab = ActiveTab::Models;
                s.settings_page = 4;
            }).build(k).key("show-updates"));
    }
    let footer = footer.child(ultra_button).child(shortcut_button).child(model).child(dev_badge);

    let sidebar = if blurred && cfg!(target_os = "macos") {
        col().fill(bg_sidebar().alpha(0.92)).system_material(rune::SystemMaterial::Sidebar)
    } else if blurred {
        col().fill(bg_sidebar().alpha(0.92))
    } else {
        col().gradient(bg_sidebar(), bg_void())
    };
    sidebar
        .key("sidebar")
        .w(layout::SIDEBAR)
        .h_full()
        .border_sides([0., 1., 0., 0.], border_subtle())
        .children(titlebar)
        .child(brand)
        .child(nav)
        .child(text("RECENT TASKS").px(22.).pt(22.).pb(8.)
            .font(inter_style(10.5, 620.).lh(14.)).color(text_dim()))
        .child(
            runs_list
                .px(12.)
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(ScrollSpec::default()).clip_rounded(0.),
        )
        .child(footer)
}

pub(super) fn ultra_fast_switch(s: &CompanionState, k: &Kit, key: &'static str) -> El {
    Switch::new(s.cfg_snapshot.ultra_fast_mode)
        .key(key)
        .label("Ultra-fast mode")
        .hide_label()
        .track_on_color(accent())
        .on_toggle(CompanionState::toggle_ultra_fast)
        .build(k)
}

pub(super) fn ultra_shortcut(s: &CompanionState, k: &Kit, key: &'static str) -> El {
    let ink = if s.cfg_snapshot.ultra_fast_mode { accent() } else { text_muted() };
    // Keep the entire row inside the switch's keyboard and pointer target.
    ultra_fast_switch(s, k, key)
        .h(38.).px(10.).justify_end().items_center()
        .radius(10.).hover(bg_hover().alpha(0.8))
        .child(row().pin(Some(10.), Some(0.), None, Some(0.)).items_center().gap(9.)
            .a11y_hidden()
            .child(icon(&ICON_BOLT, 16.).color(ink))
            .child(text("Ultra-fast").font(inter_style(13., 520.)).color(ink)))
}

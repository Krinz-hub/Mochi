use super::*;

static ICON_SHIELD: Icon = Icon {
    name: "opentalk-shield",
    view: 16.0,
    body: r#"<path d="M8 1.8 13 3.7v3.9c0 3.1-2.1 5.6-5 6.6-2.9-1-5-3.5-5-6.6V3.7L8 1.8Z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" fill="none"/><path d="m5.8 8.1 1.5 1.5 3.1-3.3" stroke="currentColor" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
#[cfg(target_os = "macos")]
static ICON_SCREEN: Icon = Icon {
    name: "opentalk-screen",
    view: 16.0,
    body: r#"<rect x="2" y="2.8" width="12" height="8.4" rx="1.6" stroke="currentColor" stroke-width="1.3" fill="none"/><path d="M5.5 13.5h5M8 11.2v2.3" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>"#,
};
static ICON_CURSOR: Icon = Icon {
    name: "opentalk-cursor",
    view: 16.0,
    body: r#"<path d="M3.6 2.5 12.6 7.8l-3.9 1-1.6 3.8-3.5-10.1Z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" fill="none"/>"#,
};
#[cfg(target_os = "macos")]
static ICON_CHECK: Icon = Icon {
    name: "opentalk-check",
    view: 16.0,
    body: r#"<path d="m3.5 8.3 3 3 6-6.2" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

const PERMISSIONS_PAGE: usize = 1;
const VOICE_PAGE: usize = 2;
const FINISH_PAGE: usize = 3;

fn visible_pages() -> &'static [usize] {
    if cfg!(target_os = "macos") {
        &[0, PERMISSIONS_PAGE, VOICE_PAGE, FINISH_PAGE]
    } else {
        &[0, VOICE_PAGE, FINISH_PAGE]
    }
}

fn next_page(page: usize) -> usize {
    let pages = visible_pages();
    let idx = pages.iter().position(|&p| p == page).unwrap_or(0);
    pages.get(idx + 1).copied().unwrap_or(FINISH_PAGE)
}

fn prev_page(page: usize) -> usize {
    let pages = visible_pages();
    let idx = pages.iter().position(|&p| p == page).unwrap_or(0);
    if idx == 0 { 0 } else { pages[idx - 1] }
}

pub(super) fn speech_label(model: SpeechModel) -> &'static str {
    model.display_name()
}

pub(super) fn speech_help(model: SpeechModel) -> &'static str {
    match model {
        SpeechModel::Cohere2Nano => "Recommended main model · 14 languages, runs locally",
        SpeechModel::GigaAm => "Russian + English, runs locally",
        SpeechModel::Qwen3Asr => "Indonesian + English, runs locally",
        SpeechModel::WhisperUrdu => "Urdu (Pakistan), runs locally",
        SpeechModel::ParakeetUltra => "Romanian + 24 European languages, runs locally",
        SpeechModel::Moonshine => "Legacy English model (retired — Cohere 2 Nano recommended)",
    }
}

pub(super) fn speech_options(s: &CompanionState, k: &Kit, id: &'static str, compact: bool) -> El {
    let mut choices = row().key(id).w_full().flex_wrap().gap(6.);
    if compact || s.setup_page.is_some() {
        choices = choices.justify_center();
    }
    for model in SpeechModel::PRIMARY {
        let skin = if model == s.speech_model { ButtonVariant::Contrast } else { ButtonVariant::Neutral };
        choices = choices.child(Button::new(speech_label(model)).help(speech_help(model))
            .control_size(ControlSize::Regular).variant(skin)
            .on_press(move |s: &mut CompanionState| s.choose_speech_model(model))
            .build(k).key(format!("speech-{}", model.languages())));
    }
    choices
}

fn showcase_card(
    step: &'static str,
    glyph: &'static Icon,
    title: &'static str,
    detail: &'static str,
    small: bool,
    fade: f32,
) -> El {
    col()
        .w(if small { 290. } else { 238. })
        .min_h(if small { 116. } else { 132. })
        .px(15.)
        .py(13.)
        .gap(8.)
        .radius(12.)
        .fill(bg_surface())
        .border(1., border_subtle())
        .opacity(fade)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    row()
                        .size(30., 30.)
                        .radius(8.)
                        .center()
                        .fill(accent().alpha(0.14))
                        .border(1., accent().alpha(0.28))
                        .child(icon(glyph, 16.).color(crate::theme::purple_alt())),
                )
                .child(
                    text(step)
                        .font(inter_style(11., 600.).lh(14.))
                        .color(text_dim()),
                ),
        )
        .child(
            text(title)
                .font(inter_style(13.5, 600.).lh(18.))
                .color(text_primary()),
        )
        .child(
            text(detail)
                .w_full()
                .wrap()
                .font(inter_style(12., 420.).lh(17.))
                .color(text_muted()),
        )
}

fn setup_showcase(small: bool, fade: f32) -> El {
    let cards = if small { col().items_center() } else { row().justify_center() }.gap(10.);
    if cfg!(target_os = "macos") {
        cards
            .child(showcase_card(
                "STEP 1",
                &ICON_SHIELD,
                "Grant macOS access",
                "Allow Screen Recording, Accessibility & Mic so Opentalk can see and act safely.",
                small,
                fade,
            ))
            .child(showcase_card(
                "STEP 2",
                &ICON_MIC,
                "On-device voice",
                "Pick Hindi, English, or auto language with fast local transcription.",
                small,
                fade,
            ))
            .child(showcase_card(
                "STEP 3",
                &ICON_BOLT,
                "Floating notch",
                "Connect your AI editor in one click. Launch straight to the notch next time.",
                small,
                fade,
            ))
    } else {
        cards
            .child(showcase_card(
                "STEP 1",
                &ICON_MIC,
                "On-device voice",
                "Pick a local speech model or continue cleanly with typed tasks.",
                small,
                fade,
            ))
            .child(showcase_card(
                "STEP 2",
                &ICON_CURSOR,
                "Visible AI cursor",
                "Watch Opentalk move, click, and validate steps on screen like a human.",
                small,
                fade,
            ))
            .child(showcase_card(
                "STEP 3",
                &ICON_BOLT,
                "One-click connect",
                "Link your AI editor once and run everything from the floating notch.",
                small,
                fade,
            ))
    }
}

#[cfg(target_os = "macos")]
fn mock_toggle(on: bool) -> El {
    let track = if on { accent() } else { bg_hover() };
    row()
        .w(28.)
        .h(16.)
        .px(2.)
        .radius(8.)
        .fill(track)
        .border(1., if on { crate::theme::purple_alt().alpha(0.5) } else { border_strong() })
        .items_center()
        .justify_between()
        .child(if on { el().w(8.) } else { el().size(11., 11.).radius(5.5).fill(text_muted()) })
        .child(if on { el().size(11., 11.).radius(5.5).fill(text_primary()) } else { el().w(8.) })
}

#[cfg(target_os = "macos")]
fn permission_step_card(
    step: &'static str,
    glyph: &'static Icon,
    item: &'static settings::permissions::Item,
    access: settings::permissions::Access,
    bundled: bool,
    k: &Kit,
    stack: bool,
) -> El {
    use settings::permissions::Access;
    let allowed = access == Access::Allowed;
    let (badge, badge_color) = match access {
        Access::Allowed => ("Allowed", success_color()),
        Access::NotAsked => ("Not asked", text_muted()),
        Access::Off => ("Turn on", warning_color()),
    };
    let guide = match access {
        Access::Allowed => "Ready to use.",
        Access::NotAsked => "Click Allow below to show the macOS prompt.",
        Access::Off => {
            if bundled {
                "System Settings → Privacy & Security → toggle Opentalk ON"
            } else {
                "System Settings → Privacy & Security → toggle your terminal ON"
            }
        }
    };

    let info = col()
        .grow(1.)
        .shrink()
        .min_w(0.)
        .gap(5.)
        .child(
            row()
                .gap(8.)
                .items_center()
                .flex_wrap()
                .child(
                    text(step)
                        .font(inter_style(10.5, 650.).lh(14.))
                        .color(if allowed { success_color() } else { crate::theme::purple_alt() }),
                )
                .child(
                    text(item.title)
                        .font(inter_style(14., 600.).lh(18.))
                        .color(text_primary()),
                )
                .child(pill_badge(badge, badge_color).key(format!("setup-perm-{}", item.service))),
        )
        .child(
            text(item.purpose)
                .w_full()
                .wrap()
                .font(inter_style(12.5, 420.).lh(17.))
                .color(text_muted()),
        )
        .child(
            row()
                .gap(8.)
                .items_center()
                .flex_wrap()
                .child(mock_toggle(allowed))
                .child(
                    text(guide)
                        .font(inter_style(11.5, 480.).lh(16.))
                        .color(if allowed { success_color() } else { text_dim() }),
                ),
        );

    let mut actions = row().gap(8.).items_center();
    match access {
        Access::Allowed => {
            actions = actions.child(
                row()
                    .size(28., 28.)
                    .radius(14.)
                    .center()
                    .fill(success_color().alpha(0.16))
                    .border(1., success_color().alpha(0.35))
                    .child(icon(&ICON_CHECK, 14.).color(success_color())),
            );
        }
        Access::NotAsked => {
            actions = actions.child(
                Button::new("Allow")
                    .variant(ButtonVariant::Contrast)
                    .control_size(ControlSize::Regular)
                    .on_press(move |s: &mut CompanionState| settings::permissions::request_access(s, item))
                    .build(k)
                    .key(format!("setup-perm-allow-{}", item.service)),
            );
        }
        Access::Off => {
            if bundled {
                actions = actions.child(
                    Button::new("Reset")
                        .variant(ButtonVariant::GhostMuted)
                        .control_size(ControlSize::Small)
                        .on_press(move |s: &mut CompanionState| settings::permissions::reset(s, item))
                        .build(k)
                        .key(format!("setup-perm-reset-{}", item.service)),
                );
            }
            actions = actions
                .child(
                    Button::new("Open Settings")
                        .variant(ButtonVariant::Neutral)
                        .control_size(ControlSize::Regular)
                        .on_press(move |s: &mut CompanionState| settings::permissions::open_settings(s, item))
                        .build(k)
                        .key(format!("setup-perm-open-{}", item.service)),
                )
                .child(
                    Button::new("Enable")
                        .variant(ButtonVariant::Contrast)
                        .control_size(ControlSize::Regular)
                        .on_press(move |s: &mut CompanionState| settings::permissions::request_access(s, item))
                        .build(k)
                        .key(format!("setup-perm-enable-{}", item.service)),
                );
        }
    }

    let leading_icon = row()
        .size(34., 34.)
        .radius(9.)
        .center()
        .fill(if allowed { success_color().alpha(0.12) } else { accent().alpha(0.12) })
        .border(1., if allowed { success_color().alpha(0.32) } else { accent().alpha(0.28) })
        .child(icon(glyph, 16.).color(if allowed { success_color() } else { crate::theme::purple_alt() }));

    let body = if stack {
        col().w_full().gap(10.).child(row().w_full().gap(12.).items_center().child(leading_icon).child(info)).child(actions)
    } else {
        row().w_full().gap(14.).items_center().justify_between()
            .child(leading_icon)
            .child(info)
            .child(actions)
    };

    col()
        .w_full()
        .max_w(752.)
        .px(16.)
        .py(13.)
        .radius(12.)
        .fill(bg_surface())
        .border(1., if allowed { success_color().alpha(0.28) } else { border_subtle() })
        .child(body)
}

pub(super) fn welcome(s: &CompanionState, page: usize, k: &Kit, window: (f32, f32)) -> El {
    let content_width = (window.0 - 40.).max(0.);
    let small = window.0 < 620.;
    let wrap = |label: El| if content_width < 810. {
        label.w(content_width).wrap().align(rune::Align::Center)
    } else { label };
    let mut center = col().w_full().grow(1.).center().gap(if small { 9. } else { 10. });
    let heading = |title: &str| wrap(text(title.to_owned())
        .font(if small { inter_style(24., 600.).lh(29.) } else { inter_style(32., 600.).lh(42.) }).color(text_primary()));
    let note = |line: &str| wrap(text(line.to_owned()).font(inter_style(14., 420.).lh(21.)).color(text_muted()));
    let next = |label: &'static str, id: &'static str, target: usize, strong: bool| Button::new(label)
        .control_size(ControlSize::Large)
        .variant(if strong { ButtonVariant::Contrast } else { ButtonVariant::GhostMuted })
        .on_press(move |s: &mut CompanionState| {
            #[cfg(target_os = "macos")]
            if target == PERMISSIONS_PAGE && s.deps.is_some() {
                s.permissions = settings::permissions::Permissions::check();
            }
            s.setup_page = Some(target);
        })
        .build(k)
        .key(id);

    match page {
        0 => {
            let t = s.intro_seconds;
            let light = 1. - (1. - (t / 1.25).clamp(0., 1.)).powi(4);
            let write = ((t - 0.16) / 1.18).clamp(0., 1.);
            let fade = ((t - 0.84) / 0.52).clamp(0., 1.);
            center = center
                .child(crate::art::light(content_width.min(620.), light))
                .child(crate::art::signature(write))
                .child(text(opentalk_core::branding::APP_NAME)
                    .font(inter_style(if small { 38. } else { 48. }, 650.).lh(56.))
                    .color(text_primary())
                    .opacity(fade))
                .child(note(&format!("{} · Developed by {}", opentalk_core::branding::APP_TAGLINE, opentalk_core::branding::DEVELOPER)).opacity(fade))
                .child(el().h(2.))
                .child(setup_showcase(small, fade))
                .child(el().h(4.))
                .child(next("Get started", "intro-go", next_page(0), true));
        }
        #[cfg(target_os = "macos")]
        PERMISSIONS_PAGE => {
            let p = s.permissions;
            let granted = p.granted_count();
            let required_ready = p.missing() == 0;
            let status_color = if granted == 3 {
                success_color()
            } else if required_ready {
                crate::theme::purple_alt()
            } else {
                warning_color()
            };
            let status_text = if granted == 3 {
                "All 3 permissions granted"
            } else if required_ready {
                "Required access ready · Mic optional"
            } else if p.missing() == 1 {
                "1 required permission left"
            } else {
                "2 required permissions left"
            };
            center = center
                .px(20.)
                .gap(11.)
                .child(heading("Quick macOS setup"))
                .child(note("Flip each switch on when prompted. Status updates automatically."))
                .child(
                    row()
                        .gap(10.)
                        .items_center()
                        .child(pill_badge(status_text, status_color).key("setup-perm-summary"))
                        .child(
                            text("Checking live…")
                                .font(inter_style(11.5, 450.).lh(15.))
                                .color(text_dim()),
                        ),
                )
                .child(permission_step_card("1", &ICON_SCREEN, &settings::permissions::SCREEN, p.screen, p.bundled, k, small))
                .child(permission_step_card("2", &ICON_CURSOR, &settings::permissions::ACCESSIBILITY, p.accessibility, p.bundled, k, small))
                .child(permission_step_card("3", &ICON_MIC, &settings::permissions::MICROPHONE, p.microphone, p.bundled, k, small))
                .child(
                    text("Note: macOS applies Screen Recording changes after restarting Opentalk once.")
                        .w(content_width.min(620.))
                        .wrap()
                        .align(rune::Align::Center)
                        .font(inter_style(11.5, 420.).lh(16.))
                        .color(text_dim()),
                )
                .child(
                    row()
                        .gap(10.)
                        .items_center()
                        .child(
                            Button::new("Check again")
                                .variant(ButtonVariant::GhostMuted)
                                .control_size(ControlSize::Regular)
                                .on_press(|s: &mut CompanionState| {
                                    s.permissions = settings::permissions::Permissions::check();
                                })
                                .build(k)
                                .key("setup-perm-check"),
                        )
                        .child(next(
                            if required_ready { "Continue" } else { "Continue for now" },
                            "permissions-next",
                            VOICE_PAGE,
                            required_ready,
                        )),
                );
        }
        VOICE_PAGE => {
            center = center
                .child(crate::art::light(content_width.min(470.), 1.))
                .child(heading("Set up voice input"))
                .child(note("Choose a language for local transcription. You can also continue with text."))
                .child(note("Your chosen model receives commands and screen context."))
                .child(el().h(6.))
                .child(speech_options(s, k, "welcome-speech-model", small))
                .child(el().h(6.))
                .child(voice_setup(s, k))
                .child(el().h(8.))
                .child(next(
                    if s.voice_ui.ready { "Continue" } else { "Continue with text" },
                    "voice-next",
                    FINISH_PAGE,
                    s.voice_ui.ready,
                ));
        }
        _ => {
            let mut choices = if small { col() } else { row() }.gap(10.).items_center();
            for provider in s.providers.iter().filter(|p| matches!(p.kind, ProviderKind::Antigravity | ProviderKind::Codex)) {
                choices = choices.child(providers::provider_button(s, provider, k, "welcome"));
            }
            let selected = s.providers.iter().find(|p| p.kind == s.cfg_snapshot.provider && p.installed);
            center = center
                .child(logo(80.))
                .child(heading("You’re in control."))
                .child(note(&format!("{} toggles the microphone. {} ends the task.", s.cfg_snapshot.hotkeys.toggle_notch,
                    if s.cfg_snapshot.hide_notch { "Esc" } else { "Stop on the notch" })))
                .child(note("After setup, Opentalk launches silently to the floating notch."))
                .child(el().h(10.))
                .child(note(&format!("{}  ·  {}", s.cfg_snapshot.model_pill_label(),
                    match selected {
                        Some(p) if p.needs_update().is_some() => "Update needed",
                        Some(_) => "Provider detected",
                        None => "Choose one provider to get started",
                    })))
                .child(choices)
                .child(text(s.connection_note.clone().unwrap_or_else(|| welcome_note(&s.providers)))
                    .w(content_width.min(560.)).wrap().align(rune::Align::Center)
                    .font(inter_style(13., 420.).lh(19.)).color(text_muted()))
                .child(row().w_full().flex_wrap().gap(12.).center()
                    .child(Button::new("Choose model").variant(ButtonVariant::Neutral).control_size(ControlSize::Large)
                        .on_press(|s: &mut CompanionState| s.finish_setup(true)).build(k).key("choose-model"))
                    .child(Button::new("Open Opentalk").variant(ButtonVariant::Contrast).control_size(ControlSize::Large)
                        .on_press(|s: &mut CompanionState| s.finish_setup(false)).build(k).key("finish")));
        }
    }
    if window.1 < 680. || small {
        center = col().grow(1.).shrink().min_h(0.).w_full()
            .scroll(ScrollSpec::default()).clip_rounded(0.).child(center.py(10.));
    }
    let mut dots = row().w_full().h(if small { 36. } else { 48. }).center().gap(6.);
    for &p in visible_pages() {
        dots = dots.child(el().size(if page == p { 22. } else { 6. }, 6.).radius(3.)
            .fill(if page == p { accent() } else { border_strong() }));
    }
    col().w_full().h_full().fill(bg_void())
        .child(row().w_full().h(if small { 44. } else { 52. }).px(24.).justify_between().items_center()
            .child(Button::new("Back").variant(ButtonVariant::GhostMuted).disabled(page == 0)
                .on_press(move |s: &mut CompanionState| s.setup_page = Some(prev_page(page)))
                .build(k).key("intro-back").opacity(if page == 0 { 0. } else { 1. }))
            .child(Button::new("Skip setup").variant(ButtonVariant::GhostMuted)
                .on_press(|s: &mut CompanionState| s.finish_setup(false)).build(k).key("intro-skip")))
        .child(center).child(dots)
}

/// Explains the provider buttons on the welcome screen.
pub(super) fn welcome_note(providers: &[ProviderStatus]) -> String {
    let offered = || providers.iter().filter(|p| matches!(p.kind, ProviderKind::Antigravity | ProviderKind::Codex));
    let updates: Vec<_> = offered()
        .filter_map(|p| Some(p.needs_update()?.message(p.kind.short_name())))
        .collect();
    if !updates.is_empty() {
        updates.join("\n")
    } else if offered().all(|p| p.installed) {
        "Sign in with your own account.".into()
    } else {
        format!("{} Sign in with your own account.", crate::dependencies::INSTALL_NOTE)
    }
}

pub(super) fn speech_model_banner(s: &CompanionState, k: &Kit) -> Option<El> {
    if s.speech_installed && s.installing.is_none() {
        return None;
    }
    let model = s.speech_model.label();
    let content = if let Some(p) = s.installing {
        row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(12.0)
            .child(
                text(format!("Installing {model} · {p}%"))
                    .font(inter_style(12.0, 500.0).lh(15.0))
                    .color(text_primary()),
            )
            .child(
                row()
                    .w(160.0)
                    .h(5.0)
                    .radius(2.5)
                    .fill(bg_hover())
                    .child(el().w(1.6 * p as f32).h(5.0).radius(2.5).fill(text_primary())),
            )
    } else {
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
                        text(format!("{model} voice model not installed"))
                            .font(inter_style(12.5, 600.0).lh(16.0))
                            .color(text_primary()),
                    )
                    .child(
                        text(
                            s.setup_error
                                .clone()
                                .unwrap_or_else(|| format!("{} speech recognition on this computer ({} MB).",
                                    s.speech_model.language_summary(), crate::install::download_mb(s.speech_model, true))),
                        )
                        .font(inter_style(11.5, 400.0).lh(15.0))
                        .color(text_muted())
                        .truncate(),
                    ),
            )
            .child(
                Button::new(&format!("Install {model}"))
                    .variant(ButtonVariant::Contrast)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut CompanionState| s.install_voice())
                    .build(k)
                    .key("banner-install-speech"),
            )
    };

    Some(
        row()
            .key("speech-model-banner")
            .w_full()
            .px(24.0)
            .pt(12.0)
            .child(
                row()
                    .w_full()
                    .px(14.0)
                    .py(10.0)
                    .radius(10.0)
                    .fill(bg_surface())
                    .border(1.0, border_strong())
                    .child(content),
            ),
    )
}

pub(super) fn startup_notice(provider: &ProviderKind, (width, height): (f32, f32)) -> El {
    let compact = height < 440. || width < 340.;
    let inset = if compact { 10. } else { 18. };
    let title = format!("Starting {} CLI", provider.short_name());
    let mut copy = col().grow(1.).shrink().min_w(0.).gap(2.)
        .child(text(title.clone()).truncate().font(inter_style(13.5, 560.).lh(18.)).color(text_primary()));
    if !compact {
        copy = copy.child(text("The first launch can take a few seconds.")
            .truncate().font(inter_style(12.5, 430.).lh(17.)).color(text_muted()));
    }
    row().key("cli-startup").role("status").label(title)
        .pin(None, None, Some(inset), Some(inset))
        .w((width - 2. * inset).clamp(0., if compact { 228. } else { 290. }))
        .items_center().gap(12.).px(14.).py(if compact { 9. } else { 13. })
        .fill(bg_elevated()).border(1., border_strong()).radius(13.)
        .shadow(5., 18., bg_void().alpha(0.4))
        .children((height >= 270.).then(|| row().size(30., 30.).radius(8.).center().fill(bg_hover())
            .child(icon(&ICON_TERMINAL, 16.).color(accent()))))
        .child(copy)
}

pub(super) fn voice_setup(s: &CompanionState, k: &Kit) -> El {
    let mut panel = col().w_full().gap(12.).items_center();
    let model = s.speech_model.label();
    if let Some(p) = s.installing {
        return panel.child(field_label(&format!("Installing {model}  ·  {p}%")))
            .child(row().w(280.).h(5.).radius(2.5).fill(bg_hover())
                .child(el().w(2.8 * p as f32).h(5.).radius(2.5).fill(text_primary())));
    }
    if s.voice_ui.ready && s.speech_installed {
        panel = panel.child(field_label(&format!("{} is ready on this computer.", s.voice_ui.backend_label)));
        // Give existing Dive 2 users on Moonshine a direct 1-click upgrade button to Cohere Transcribe 2 Nano!
        if s.speech_model == SpeechModel::Moonshine && SpeechModel::Cohere2Nano.installed_path().is_none() {
            let dll_ok = s.cfg_snapshot.voice.transcribe_dll_path.contains("voice-0.6")
                || s.voice_ui.backend_label.contains("0.6.");
            let runtime_ready = std::path::Path::new(&s.cfg_snapshot.voice.transcribe_dll_path).is_file()
                && std::path::Path::new(&s.cfg_snapshot.voice.vad_model_path).is_file()
                && dll_ok;
            let mb = crate::install::download_mb(SpeechModel::Cohere2Nano, runtime_ready);
            panel = panel
                .child(
                    Button::new(&format!("Install Cohere 2 Nano  ·  {mb} MB"))
                        .variant(ButtonVariant::Contrast)
                        .control_size(ControlSize::Regular)
                        .on_press(|s: &mut CompanionState| {
                            s.choose_speech_model(SpeechModel::Cohere2Nano);
                            s.install_voice();
                        })
                        .build(k)
                        .key("upgrade-cohere2"),
                )
                .child(field_label("Cohere supports 14 languages and runs locally."));
        }
        return panel;
    }
    if s.voice_ui.last_error.is_none() && (s.voice_ui.backend_label.starts_with("Initializing")
        || s.voice_ui.backend_label.starts_with("Loading")) {
        return panel.child(field_label("Checking speech files…"));
    }
    if let Some(error) = &s.setup_error {
        panel = panel.child(text(error.clone()).w_full().max_w(440.).wrap().color(warning_color()));
    }
    let runtime_ready = std::path::Path::new(&s.cfg_snapshot.voice.transcribe_dll_path).is_file()
        && std::path::Path::new(&s.cfg_snapshot.voice.vad_model_path).is_file();
    let label = if s.setup_error.is_some() {
        format!("Retry {model} download")
    } else {
        format!("Download  ·  {} MB", crate::install::download_mb(s.speech_model, runtime_ready))
    };
    panel.child(Button::new(&label)
        .variant(ButtonVariant::Contrast).control_size(ControlSize::Large)
        .on_press(|s: &mut CompanionState| s.install_voice()).build(k).key("install-voice"))
        .child(field_label(&format!(
            "{model} ({}) with voice detection and speech libraries",
            s.speech_model.quant_label()
        )))
}

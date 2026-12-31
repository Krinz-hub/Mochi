//! Development-only component library showcase mirroring the Mochi design system.
//!
//! Rendered via `opentalk snap --out showcase.png --tab showcase`. Never shown in the
//! production companion navigation.

use super::*;
use crate::theme;

fn card(title: &str, body: El) -> El {
    col()
        .gap(10.)
        .px(14.)
        .py(12.)
        .radius(theme::R_PANEL)
        .fill(theme::surface())
        .border(1., theme::border())
        .child(
            text(title.to_owned())
                .font(theme::inter(12.5, 600.).lh(16.))
                .color(theme::text_primary()),
        )
        .child(body)
}

fn swatch(name: &str, value: u32) -> El {
    let color = Color::srgb(value);
    col()
        .gap(4.)
        .grow(1.)
        .shrink()
        .min_w(0.)
        .child(
            el().w_full()
                .h(26.)
                .radius(theme::R_SM)
                .fill(color)
                .border(1., theme::border()),
        )
        .child(
            text(name.to_owned())
                .font(theme::inter(10., 500.).lh(12.))
                .color(theme::text_primary())
                .truncate(),
        )
        .child(
            text(format!("#{value:06X}"))
                .font(theme::inter(9.5, 400.).lh(11.))
                .color(theme::text_muted())
                .truncate(),
        )
}

fn state_chip(label: &str, sub: &str, color: Color, filled: bool) -> El {
    row()
        .grow(1.)
        .shrink()
        .min_w(0.)
        .px(9.)
        .py(7.)
        .gap(7.)
        .items_center()
        .radius(theme::R_MD)
        .fill(theme::surface_2())
        .border(1., if filled { color.alpha(0.45) } else { theme::border() })
        .child(el().size(9., 9.).radius(4.5).fill(color))
        .child(
            col()
                .gap(1.)
                .min_w(0.)
                .child(
                    text(label.to_owned())
                        .font(theme::inter(11., 600.).lh(13.))
                        .color(theme::text_primary())
                        .truncate(),
                )
                .child(
                    text(sub.to_owned())
                        .font(theme::inter(9.5, 400.).lh(11.))
                        .color(theme::text_muted())
                        .truncate(),
                ),
        )
}

fn mini_wave(color: Color, active: bool) -> El {
    let heights = if active {
        [5., 9., 14., 8., 16., 11., 13., 6., 10., 5.]
    } else {
        [4., 4., 5., 4., 5., 4., 5., 4., 4., 4.]
    };
    let mut r = row().gap(2.5).items_center().h(18.);
    for h in heights {
        r = r.child(el().w(2.2).h(h).radius(1.1).fill(color));
    }
    r
}

fn kbd(keys: &str) -> El {
    row()
        .px(6.)
        .py(2.)
        .radius(5.)
        .fill(theme::elevated())
        .border(1., theme::border())
        .child(
            text(keys.to_owned())
                .font(theme::inter(10., 500.).lh(13.))
                .color(theme::text_secondary()),
        )
}

fn toast_row(badge_color: Color, symbol: &str, msg: &str) -> El {
    row()
        .w_full()
        .px(10.)
        .py(7.)
        .gap(8.)
        .items_center()
        .radius(theme::R_MD)
        .fill(theme::surface_2())
        .border(1., badge_color.alpha(0.32))
        .child(
            row()
                .size(16., 16.)
                .radius(8.)
                .center()
                .fill(badge_color)
                .child(
                    text(symbol.to_owned())
                        .font(theme::inter(10., 700.).lh(10.))
                        .color(theme::bg()),
                ),
        )
        .child(
            text(msg.to_owned())
                .grow(1.)
                .shrink()
                .min_w(0.)
                .truncate()
                .font(theme::inter(11., 500.).lh(14.))
                .color(theme::text_primary()),
        )
        .child(
            text("×")
                .font(theme::inter(12., 500.).lh(12.))
                .color(theme::text_muted()),
        )
}

pub(super) fn build_showcase(s: &CompanionState, k: &Kit) -> El {
    let header = row()
        .w_full()
        .items_center()
        .justify_between()
        .px(20.)
        .py(12.)
        .fill(theme::surface())
        .border_sides([0., 0., 1., 0.], theme::border())
        .child(
            row()
                .gap(10.)
                .items_center()
                .child(crate::art::sidebar_mark(28.))
                .child(
                    col()
                        .gap(1.)
                        .child(
                            text(format!("{}  ·  Design System & Component Showcase", opentalk_core::branding::APP_NAME))
                                .font(theme::inter(16., 650.).lh(20.))
                                .color(theme::text_primary()),
                        )
                        .child(
                            text("Development-only visual reference · Plus Jakarta Sans")
                                .font(theme::inter(11., 400.).lh(14.))
                                .color(theme::text_secondary()),
                        ),
                ),
        )
        .child(pill_badge("DEV SHOWCASE", theme::purple_alt()));

    // Row 1: Brand & Identity | Color Palette | Typography
    let brand_card = card(
        "Brand & Identity",
        row()
            .w_full()
            .gap(10.)
            .child(
                col()
                    .grow(1.)
                    .gap(5.)
                    .items_center()
                    .child(
                        row()
                            .size(56., 56.)
                            .radius(14.)
                            .center()
                            .fill(theme::bg())
                            .border(1., theme::purple().alpha(0.35))
                            .child(crate::art::app_icon(46.)),
                    )
                    .child(
                        text("Main Icon")
                            .font(theme::inter(10., 500.))
                            .color(theme::text_secondary()),
                    ),
            )
            .child(
                col()
                    .grow(1.)
                    .gap(5.)
                    .items_center()
                    .child(
                        row()
                            .size(56., 56.)
                            .radius(14.)
                            .center()
                            .fill(Color::srgb(0xFFF8E8))
                            .border(1., theme::border())
                            .child(crate::art::mono_mark(36.)),
                    )
                    .child(
                        text("Mono Icon")
                            .font(theme::inter(10., 500.))
                            .color(theme::text_secondary()),
                    ),
            )
            .child(
                col()
                    .grow(1.)
                    .gap(5.)
                    .items_center()
                    .child(
                        row()
                            .size(56., 56.)
                            .radius(14.)
                            .center()
                            .fill(theme::surface_2())
                            .border(1., theme::border())
                            .child(crate::art::sidebar_mark(30.)),
                    )
                    .child(
                        text("Logo Mark")
                            .font(theme::inter(10., 500.))
                            .color(theme::text_secondary()),
                    ),
            ),
    )
    .grow(1.)
    .shrink()
    .min_w(0.);

    let colors = theme::palette().colors();
    let palette_card = card(
        "Color Palette",
        col()
            .w_full()
            .gap(8.)
            .child(
                row()
                    .w_full()
                    .gap(6.)
                    .child(swatch("Primary", colors.accent))
                    .child(swatch("Secondary", colors.accent_alt))
                    .child(swatch("Highlight", colors.highlight))
                    .child(swatch("Surface", colors.surface_1))
                    .child(swatch("Surface 2", colors.surface_2)),
            )
            .child(
                row()
                    .w_full()
                    .gap(6.)
                    .child(swatch("BG", colors.bg))
                    .child(swatch("Border", colors.border))
                    .child(swatch("Success", if theme::light() { 0x137349 } else { theme::SUCCESS }))
                    .child(swatch("Warning", if theme::light() { 0x8D5200 } else { theme::WARNING }))
                    .child(swatch("Error", if theme::light() { 0xB42934 } else { theme::ERROR })),
            ),
    )
    .grow(1.6)
    .shrink()
    .min_w(0.);

    let type_card = card(
        "Typography",
        row()
            .w_full()
            .gap(14.)
            .items_center()
            .child(
                col()
                    .items_center()
                    .gap(2.)
                    .child(
                        text("Aa")
                            .font(theme::inter(40., 600.).lh(44.))
                            .color(theme::text_primary()),
                    )
                    .child(
                        text("Plus Jakarta Sans")
                            .font(theme::inter(11., 500.))
                            .color(theme::text_secondary()),
                    ),
            )
            .child(
                col()
                    .grow(1.)
                    .gap(3.)
                    .child(text("Display / Semibold   32 / 40").font(theme::inter(11., 600.)).color(theme::text_primary()))
                    .child(text("Heading / Semibold   24 / 32").font(theme::inter(11., 500.)).color(theme::text_primary()))
                    .child(text("Section / Medium     18 / 28").font(theme::inter(11., 500.)).color(theme::text_secondary()))
                    .child(text("Body / Regular       14 / 22").font(theme::inter(11., 400.)).color(theme::text_secondary()))
                    .child(text("Caption / Regular    12 / 18").font(theme::inter(11., 400.)).color(theme::text_muted())),
            ),
    )
    .grow(1.1)
    .shrink()
    .min_w(0.);

    // Row 2: Floating Command Bar | Agent States
    let cmd_bar = card(
        "Command Bar (Floating · 620×58px)",
        row()
            .w_full()
            .h(46.)
            .px(12.)
            .gap(10.)
            .items_center()
            .radius(theme::R_OVERLAY)
            .fill(theme::surface_2())
            .border(1., theme::border_strong())
            .child(crate::art::sidebar_mark(22.))
            .child(
                text("Tell me what to do...")
                    .grow(1.)
                    .font(theme::inter(13., 400.))
                    .color(theme::text_muted()),
            )
            .child(icon(&ICON_MIC, 15.).color(theme::text_secondary()))
            .child(mini_wave(theme::purple_alt(), true))
            .child(
                row()
                    .size(28., 28.)
                    .radius(theme::R_MD)
                    .center()
                    .fill(theme::purple())
                    .child(icon(&ICON_RUN, 13.).color(theme::contrast_ink())),
            ),
    )
    .grow(1.0)
    .shrink()
    .min_w(0.);

    let states = card(
        "Agent States",
        row()
            .w_full()
            .gap(6.)
            .child(state_chip("Idle", "Ready", theme::text_muted(), false))
            .child(state_chip("Listening", "Audio...", theme::purple(), true))
            .child(state_chip("Thinking", "Planning...", theme::purple_alt(), true))
            .child(state_chip("Acting", "Running", theme::cyan(), true))
            .child(state_chip("Paused", "Resume?", theme::warning(), false))
            .child(state_chip("Done", "Complete", theme::success(), false)),
    )
    .grow(1.45)
    .shrink()
    .min_w(0.);

    // Row 3: Permissions | Allow this action? | Component Library
    let perm_row = |label: &str, desc: &str, on: bool| {
        row()
            .w_full()
            .px(10.)
            .py(7.)
            .radius(theme::R_MD)
            .fill(theme::surface_2())
            .border(1., theme::border())
            .items_center()
            .justify_between()
            .child(
                col()
                    .gap(1.)
                    .child(text(label.to_owned()).font(theme::inter(11.5, 550.)).color(theme::text_primary()))
                    .child(text(desc.to_owned()).font(theme::inter(10., 400.)).color(theme::text_muted())),
            )
            .child(
                Switch::new(on)
                    .label(label)
                    .hide_label()
                    .track_on_color(theme::purple())
                    .build(k),
            )
    };
    let perms_card = card(
        "Permissions",
        col()
            .w_full()
            .gap(6.)
            .child(perm_row("Screen Access", "See and interact with your screen", true))
            .child(perm_row("Microphone Access", "Voice input and live conversation", true))
            .child(perm_row("Accessibility", "Control mouse and keyboard", false)),
    )
    .grow(1.)
    .shrink()
    .min_w(0.);

    let approval_card = card(
        "Allow this action?",
        col()
            .w_full()
            .gap(8.)
            .child(
                row()
                    .w_full()
                    .px(10.)
                    .py(8.)
                    .gap(8.)
                    .items_center()
                    .radius(theme::R_MD)
                    .fill(theme::surface_2())
                    .border(1., theme::border())
                    .child(
                        col()
                            .grow(1.)
                            .gap(1.)
                            .child(text("Click \"Run\" button").font(theme::inter(11.5, 560.)).color(theme::text_primary()))
                            .child(text("In Visual Studio Code").font(theme::inter(10., 400.)).color(theme::text_muted())),
                    )
                    .child(pill_badge("Run", theme::text_primary())),
            )
            .child(
                row()
                    .w_full()
                    .gap(8.)
                    .justify_end()
                    .child(Button::new("Deny").variant(ButtonVariant::Neutral).control_size(ControlSize::Small).build(k))
                    .child(Button::new("Allow").variant(ButtonVariant::Contrast).control_size(ControlSize::Small).build(k)),
            ),
    )
    .grow(1.)
    .shrink()
    .min_w(0.);

    let lib_card = card(
        "Component Library",
        col()
            .w_full()
            .gap(8.)
            .child(
                row()
                    .w_full()
                    .gap(6.)
                    .flex_wrap()
                    .child(Button::new("Primary").variant(ButtonVariant::Contrast).control_size(ControlSize::Small).build(k))
                    .child(Button::new("Secondary").variant(ButtonVariant::Neutral).control_size(ControlSize::Small).build(k))
                    .child(Button::new("Ghost").variant(ButtonVariant::GhostMuted).control_size(ControlSize::Small).build(k))
                    .child(
                        row()
                            .px(9.)
                            .h(24.)
                            .radius(theme::R_SM)
                            .center()
                            .fill(theme::error().alpha(0.14))
                            .border(1., theme::error().alpha(0.45))
                            .child(text("Danger").font(theme::inter(11., 560.)).color(theme::error())),
                    ),
            )
            .child(
                row()
                    .w_full()
                    .gap(6.)
                    .child(
                        row()
                            .grow(1.)
                            .h(28.)
                            .px(9.)
                            .items_center()
                            .radius(theme::R_MD)
                            .fill(theme::surface_2())
                            .border(1., theme::purple())
                            .child(text("Type something...").font(theme::inter(11., 400.)).color(theme::text_muted())),
                    )
                    .child(
                        row()
                            .grow(0.8)
                            .h(28.)
                            .px(9.)
                            .items_center()
                            .radius(theme::R_MD)
                            .fill(theme::surface_2())
                            .border(1., theme::border())
                            .child(text("Search...").font(theme::inter(11., 400.)).color(theme::text_muted())),
                    ),
            )
            .child(
                row()
                    .w_full()
                    .gap(8.)
                    .items_center()
                    .child(pill_badge("Dropdown ▾", theme::text_secondary()))
                    .child(Switch::new(true).label("Active").hide_label().track_on_color(theme::purple()).build(k))
                    .child(Switch::new(false).label("Off").hide_label().track_on_color(theme::purple()).build(k))
                    .child(pill_badge("Tooltip", theme::purple_alt())),
            ),
    )
    .grow(1.15)
    .shrink()
    .min_w(0.);

    // Row 4: Keyboard Shortcuts | Agent Activity | Toast Notifications | Cursor & Interaction
    let shortcuts_card = card(
        "Keyboard Shortcuts",
        col()
            .w_full()
            .gap(6.)
            .child(row().gap(8.).items_center().child(kbd("⌘ K")).child(text("Open command bar").font(theme::inter(11., 450.)).color(theme::text_secondary())))
            .child(row().gap(8.).items_center().child(kbd("⌘ ⇧ A")).child(text("Pause / Resume agent").font(theme::inter(11., 450.)).color(theme::text_secondary())))
            .child(row().gap(8.).items_center().child(kbd("⌘ ⇧ S")).child(text("Stop current task").font(theme::inter(11., 450.)).color(theme::text_secondary())))
            .child(row().gap(8.).items_center().child(kbd("⌘ ,")).child(text("Open settings").font(theme::inter(11., 450.)).color(theme::text_secondary()))),
    )
    .grow(0.95)
    .shrink()
    .min_w(0.);

    let activity_card = card(
        "Agent Activity (Task View)",
        col()
            .w_full()
            .gap(6.)
            .child(row().gap(7.).items_center().child(el().size(8., 8.).radius(4.).fill(theme::success())).child(text("Opened the project").grow(1.).font(theme::inter(11., 500.)).color(theme::text_primary())).child(text("10:20").font(theme::inter(10., 400.)).color(theme::text_muted())))
            .child(row().gap(7.).items_center().child(el().size(8., 8.).radius(4.).fill(theme::success())).child(text("Read the README").grow(1.).font(theme::inter(11., 500.)).color(theme::text_primary())).child(text("10:20").font(theme::inter(10., 400.)).color(theme::text_muted())))
            .child(row().gap(7.).items_center().child(el().size(8., 8.).radius(4.).fill(theme::purple())).child(text("Finding setup steps…").grow(1.).font(theme::inter(11., 500.)).color(theme::purple_alt())).child(text("10:21").font(theme::inter(10., 400.)).color(theme::text_muted())))
            .child(row().gap(7.).items_center().child(el().size(8., 8.).radius(4.).border(1., theme::border_strong())).child(text("Run the project").grow(1.).font(theme::inter(11., 450.)).color(theme::text_muted())).child(text("—").font(theme::inter(10., 400.)).color(theme::text_muted()))),
    )
    .grow(1.1)
    .shrink()
    .min_w(0.);

    let toasts_card = card(
        "Toast Notifications",
        col()
            .w_full()
            .gap(6.)
            .child(toast_row(theme::success(), "✓", "Task completed successfully."))
            .child(toast_row(theme::cyan(), "i", "Model switched cleanly."))
            .child(toast_row(theme::error(), "!", "Action failed: element not found.")),
    )
    .grow(1.15)
    .shrink()
    .min_w(0.);

    let cursor_card = card(
        "Cursor & Interaction",
        row()
            .w_full()
            .gap(12.)
            .items_center()
            .child(
                col()
                    .items_center()
                    .gap(4.)
                    .child(
                        row()
                            .size(46., 46.)
                            .radius(23.)
                            .center()
                            .fill(theme::purple().alpha(0.22))
                            .border(1.5, theme::purple_alt())
                            .child(crate::art::cursor_thumbnail(opentalk_core::CursorStyle::Mochi,theme::palette())),
                    )
                    .child(
                        row()
                            .px(7.)
                            .py(2.)
                            .radius(theme::R_SM)
                            .fill(theme::purple())
                            .child(
                                text("Mochi")
                                    .font(theme::inter(9.5, 600.))
                                    .color(theme::contrast_ink()),
                            ),
                    ),
            )
            .child(
                col()
                    .grow(1.)
                    .h(62.)
                    .center()
                    .radius(theme::R_MD)
                    .fill(theme::purple().alpha(0.08))
                    .border(1.5, theme::purple_alt())
                    .child(
                        text("UI Element (Targeted)")
                            .font(theme::inter(10.5, 500.))
                            .color(theme::text_primary()),
                    ),
            ),
    )
    .grow(1.1)
    .shrink()
    .min_w(0.);

    let _ = s;

    col()
        .w_full()
        .h_full()
        .fill(theme::bg())
        .child(header)
        .child(
            col()
                .w_full()
                .grow(1.)
                .shrink()
                .min_h(0.)
                .px(18.)
                .py(14.)
                .gap(12.)
                .child(row().w_full().gap(12.).child(brand_card).child(palette_card).child(type_card))
                .child(row().w_full().gap(12.).child(cmd_bar).child(states))
                .child(row().w_full().gap(12.).child(perms_card).child(approval_card).child(lib_card))
                .child(row().w_full().gap(12.).child(shortcuts_card).child(activity_card).child(toasts_card).child(cursor_card)),
        )
}

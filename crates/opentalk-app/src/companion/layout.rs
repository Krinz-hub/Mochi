//! Responsive companion layout in logical points.
use super::*;

pub(super) const SIDEBAR: f32 = 252.;
const BAR: f32 = 46.;

#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub compact: bool,
    pub stack: bool,
    width: f32,
    height: f32,
}

impl Layout {
    pub fn new((width, height): (f32, f32)) -> Self {
        let compact = width < 800. || height < 400.;
        let width = (width - if compact { 0. } else { SIDEBAR }).max(0.);
        Self {
            compact,
            stack: width < 500.,
            width,
            height: (height - 34. - if compact { BAR } else { 0. }).max(0.),
        }
    }

    pub fn home(self, s: &CompanionState, k: &Kit, motion: bool, composer: El) -> El {
        let mut pane = col()
            .key("home")
            .grow(1.)
            .shrink()
            .min_h(0.)
            .min_w(0.)
            .w_full()
            .center()
            .gap(12.)
            .clip_rounded(0.);
        let small = self.width < 430.;
        if self.height < 232. {
            pane = pane.pb(36.);
        } else {
            if self.height >= 510. {
                let h = if self.height < 520. || small { 74. } else { 112. };
                pane = pane.child(crate::art::portrait(h, s.voice_ui.listening));
            }
            pane = pane.child(
                text(if s.voice_ui.listening { "Listening…" } else { "How can I help?" })
                    .key("home-heading")
                    .font(inter_style(if self.height < 360. { 19. } else if small { 24. } else { 32. }, 680.))
                    .color(text_primary())
                    .truncate(),
            );
            if self.height > 275. {
                let shortcut = &s.cfg_snapshot.hotkeys.toggle_notch;
                let tip = if s.voice_ui.listening {
                    "Speak naturally or type below".to_owned()
                } else if s.voice_ui.monitoring && s.cfg_snapshot.voice.wake_on_hey_dive {
                    format!("Say “{}” or press {shortcut} to speak", opentalk_core::branding::WAKE_PHRASE)
                } else if small {
                    format!("{shortcut} to speak")
                } else {
                    format!("Press {} to speak", shortcut.replace('+', " + "))
                };
                let mut hint = row().key("home-hint").h(19.).gap(7.).items_center();
                if s.voice_ui.listening {
                    let mut meter = row().key("voice-level").h_full().items_center().gap(3.);
                    for (i, sample) in s
                        .voice_ui
                        .waveform
                        .iter()
                        .rev()
                        .step_by(3)
                        .take(5)
                        .enumerate()
                    {
                        let amplitude = if motion {
                            (sample - 0.12).clamp(0., 0.88)
                        } else {
                            0.
                        };
                        meter = meter.child(
                            el().size(4., 4.)
                                .radius(2.)
                                .fill([accent(), crate::theme::purple_alt(), info_color(), crate::theme::purple_alt(), accent()][i])
                                .scale(0.65 + 0.85 * amplitude)
                                .scale_motion(rune::Spring::new(0.16, 0.)),
                        );
                    }
                    hint = hint.child(meter);
                }
                pane = pane.child(hint.child(text(tip).font(inter_style(14., 430.).lh(19.)).color(text_muted()).truncate()));
            }
        }
        let mut pane = pane.child(composer.max_w(650.).mt(if self.height >= 510. { 12. } else { 0. }));
        if !self.compact && self.height > 570. && !s.voice_ui.listening {
            let mut chips = col().key("home-suggestions").w_full().max_w(614.).gap(1.).px(10.);
            for (label, prompt) in [
                ("Open Calculator", "Open Calculator"),
                ("Summarize this page", "Summarize the page on my screen in three short points."),
                ("Explain what’s on my screen", "What is on my screen right now?"),
            ] {
                let prompt = prompt.to_owned();
                chips = chips.child(
                    row()
                        .key(format!("chip-{label}"))
                        .role("button")
                        .label(label)
                        .px(12.)
                        .w_full().h(37.).items_center().justify_between()
                        .radius(9.)
                        .hover(bg_hover())
                        .on_press(move |s: &mut CompanionState| {
                            s.goal_edit = TextEdit::new(&prompt);
                        })
                        .child(text(label).font(inter_style(13., 530.).lh(18.)).color(crate::theme::text_secondary()))
                        .child(icon(&ICON_NEXT,13.).color(text_muted())),
                );
            }
            pane = pane.child(chips);
        }
        if self.compact && self.height > 420. {
            pane = pane.child(super::shell::ultra_shortcut(s, k, "home-ultra-fast").w(164.));
        }
        pane
    }
}

// Quantization suppresses background noise and unnecessary visual updates.
#[cfg(target_os = "linux")]
pub fn level(voice: &VoiceUiState) -> f32 {
    let peak = voice
        .waveform
        .iter()
        .rev()
        .take(4)
        .copied()
        .fold(0., f32::max);
    ((peak - 0.12).max(0.) * 12.).round().min(10.) / 10.
}

pub fn navigation(s: &CompanionState) -> El {
    let item = |key: &'static str, label: &'static str, active: bool| {
        row()
            .key(key)
            .role("button")
            .label(label)
            .px(10.)
            .h(30.)
            .center()
            .radius(7.)
            .fill(if active {
                bg_hover()
            } else {
                Color::TRANSPARENT
            })
            .hover(bg_elevated())
            .press_scale(0.96)
            .child(text(label).font(inter_style(12., 550.)).color(if active {
                text_primary()
            } else {
                text_muted()
            }))
    };
    row()
        .key("compact-navigation")
        .w_full()
        .h(BAR)
        .px(10.)
        .gap(2.)
        .items_center()
        .fill(bg_sidebar())
        .border_sides([0., 0., 1., 0.], border_subtle())
        .child(
            item(
                "mobile-timeline",
                "Timeline",
                !s.menu_open && s.tab == ActiveTab::Timeline,
            )
            .on_press(|s: &mut CompanionState| {
                s.menu_open = false;
                s.fresh_session = false;
                s.tab = ActiveTab::Timeline;
            }),
        )
        .child(
            item(
                "mobile-settings",
                "Settings",
                !s.menu_open && s.tab == ActiveTab::Models,
            )
            .on_press(|s: &mut CompanionState| {
                s.menu_open = false;
                s.tab = ActiveTab::Models;
            }),
        )
        .child(
            item("mobile-recent", "Recent", s.menu_open)
                .on_press(|s: &mut CompanionState| s.menu_open = !s.menu_open),
        )
        .child(
            text(s.cfg_snapshot.model_effort_label())
                .pl(6.)
                .grow(1.)
                .min_w(0.)
                .shrink()
                .truncate()
                .font(inter_style(11., 450.))
                .color(text_dim()),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_and_fields_adapt_to_window_size() {
        assert!(Layout::new((799., 720.)).compact);
        assert!(!Layout::new((800., 720.)).compact);
        assert!(Layout::new((900., 399.)).compact);
        assert!(Layout::new((499., 720.)).stack);
        assert!(!Layout::new((500., 720.)).stack);
    }
}

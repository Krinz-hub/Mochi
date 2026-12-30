//! macOS access that Opentalk needs, with ways to fix what is missing.
use super::super::*;
use std::process::Command;

/// Matches `CFBundleIdentifier` in `scripts/Info.plist`.
const BUNDLE_ID: &str = opentalk_core::branding::BUNDLE_ID;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::companion) enum Access {
    Allowed,
    NotAsked,
    Off,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Permissions {
    pub(in crate::companion) screen: Access,
    pub(in crate::companion) accessibility: Access,
    pub(in crate::companion) microphone: Access,
    /// Access belongs to the terminal when the bare binary runs, so only the app can reset its own.
    pub(in crate::companion) bundled: bool,
}

impl Permissions {
    /// Reads the current state without showing a system prompt.
    pub(crate) fn check() -> Self {
        let on = |allowed| if allowed { Access::Allowed } else { Access::Off };
        Self {
            screen: on(opentalk_cursor::screenshot::can_record_screen()),
            accessibility: on(opentalk_uia::ax::trusted()),
            microphone: opentalk_voice::microphone_access().map_or(Access::NotAsked, on),
            bundled: crate::package::installed_path().is_ok(),
        }
    }

    pub(crate) fn preview(screen: bool) -> Self {
        Self {
            screen: if screen { Access::Allowed } else { Access::Off },
            accessibility: Access::Allowed,
            microphone: Access::Allowed,
            bundled: true,
        }
    }

    #[allow(dead_code)]
    pub(crate) fn preview_setup() -> Self {
        Self {
            screen: Access::Off,
            accessibility: Access::Off,
            microphone: Access::NotAsked,
            bundled: true,
        }
    }

    /// The microphone is left out because typed tasks work without it.
    pub(in crate::companion) fn missing(&self) -> usize {
        [self.screen, self.accessibility].iter().filter(|a| **a != Access::Allowed).count()
    }

    pub(in crate::companion) fn granted_count(&self) -> usize {
        [self.screen, self.accessibility, self.microphone]
            .iter()
            .filter(|a| **a == Access::Allowed)
            .count()
    }
}

pub(in crate::companion) struct Item {
    pub(in crate::companion) title: &'static str,
    pub(in crate::companion) purpose: &'static str,
    /// Service name for `tccutil`.
    pub(in crate::companion) service: &'static str,
    /// Section of Privacy & Security in System Settings.
    pub(in crate::companion) pane: &'static str,
}

pub(in crate::companion) const SCREEN: Item = Item {
    title: "Screen Recording",
    purpose: "Required to see the screen and take screenshots.",
    service: "ScreenCapture",
    pane: "Privacy_ScreenCapture",
};
pub(in crate::companion) const ACCESSIBILITY: Item = Item {
    title: "Accessibility",
    purpose: "Required to read apps, click and type.",
    service: "Accessibility",
    pane: "Privacy_Accessibility",
};
pub(in crate::companion) const MICROPHONE: Item = Item {
    title: "Microphone",
    purpose: "Only needed for spoken commands.",
    service: "Microphone",
    pane: "Privacy_Microphone",
};

fn run(command: &mut Command) -> Result<(), String> {
    match command.output() {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => Err(String::from_utf8_lossy(&out.stderr).trim().to_owned()),
        Err(e) => Err(e.to_string()),
    }
}

pub(in crate::companion) fn open_settings(s: &mut CompanionState, item: &Item) {
    let url = format!("x-apple.systempreferences:com.apple.preference.security?{}", item.pane);
    if let Err(e) = run(Command::new("/usr/bin/open").arg(url)) {
        s.toast = Some(format!("System Settings did not open: {e}"));
    }
}

/// Triggers the native macOS permission request without blocking the UI thread, and opens
/// the matching System Settings pane when manual toggling is needed.
pub(in crate::companion) fn request_access(s: &mut CompanionState, item: &'static Item) {
    let handle = s.app_handle.clone();
    let runtime = s.deps.as_ref().map(|d| d.runtime.clone());
    let service = item.service;
    let pane = item.pane;

    if let Some(rt) = runtime {
        rt.spawn_blocking(move || {
            let needs_settings = match service {
                "ScreenCapture" => !opentalk_cursor::screenshot::request_screen_recording(),
                "Accessibility" => !opentalk_uia::ax::request_access(),
                "Microphone" => {
                    if opentalk_voice::microphone_access().is_none() {
                        opentalk_voice::ask_for_microphone();
                    }
                    opentalk_voice::microphone_access() == Some(false)
                }
                _ => true,
            };
            let fresh = Permissions::check();
            if needs_settings {
                let url = format!("x-apple.systempreferences:com.apple.preference.security?{pane}");
                let _ = run(Command::new("/usr/bin/open").arg(url));
            }
            if let Some(h) = handle {
                h.update(move |st, _| st.permissions = fresh);
            }
        });
    } else {
        open_settings(s, item);
    }
}

/// Forgets the saved choice, which macOS keeps for an older build even when the switch looks on.
pub(in crate::companion) fn reset(s: &mut CompanionState, item: &Item) {
    s.toast = Some(match run(Command::new("/usr/bin/tccutil").args(["reset", item.service, BUNDLE_ID])) {
        Ok(()) => format!("{} was reset. Quit and reopen Opentalk, then allow access.", item.title),
        Err(e) => format!("{} could not be reset: {e}", item.title),
    });
    s.permissions = Permissions::check();
}

fn permission_row(item: &'static Item, access: Access, bundled: bool, k: &Kit, stack: bool) -> El {
    let (label, color) = match access {
        Access::Allowed => ("Allowed", success_color()),
        Access::NotAsked => ("Not asked yet", text_muted()),
        Access::Off => ("Not allowed", warning_color()),
    };
    let details = col().gap(4.)
        .child(row().gap(10.).items_center()
            .child(text(item.title).font(inter_style(14., 510.).lh(19.)).color(text_primary()))
            .child(pill_badge(label, color).key(format!("permission-{}", item.service))))
        .child(text(item.purpose).w_full().wrap().font(inter_style(12.5, 420.).lh(18.)).color(text_dim()));
    let mut actions = row().gap(8.).items_center();
    if access == Access::Off {
        if bundled {
            actions = actions.child(Button::new("Reset").variant(ButtonVariant::GhostMuted)
                .on_press(|s: &mut CompanionState| reset(s, item))
                .build(k).key(format!("permission-reset-{}", item.service)));
        }
        actions = actions.child(Button::new("Open System Settings")
            .on_press(|s: &mut CompanionState| open_settings(s, item))
            .build(k).key(format!("permission-open-{}", item.service)));
    }
    if stack {
        col().w_full().py(6.).gap(8.).child(details.w_full()).child(actions)
    } else {
        row().w_full().py(6.).gap(18.).items_center().justify_between()
            .child(details.grow(1.).shrink().min_w(0.)).child(actions)
    }
}

pub(super) fn permission_settings(s: &CompanionState, k: &Kit, stack: bool) -> El {
    let p = s.permissions;
    let summary = match p.missing() {
        0 => "Opentalk has the access it needs to control this Mac.",
        1 => "One required permission is missing.",
        _ => "Two required permissions are missing.",
    };
    let any_off = [p.screen, p.accessibility, p.microphone].contains(&Access::Off);
    let help = if p.bundled {
        "Turn on Opentalk in System Settings, then quit and reopen it. If it is already on there, that access may belong to an older build. Press Reset, reopen Opentalk and allow access again."
    } else {
        "Turn on the terminal that runs Opentalk in System Settings, then restart that terminal."
    };
    section_card("Permissions", col().w_full().gap(10.)
        .child(field_label(summary))
        .child(permission_row(&SCREEN, p.screen, p.bundled, k, stack))
        .child(permission_row(&ACCESSIBILITY, p.accessibility, p.bundled, k, stack))
        .child(permission_row(&MICROPHONE, p.microphone, p.bundled, k, stack))
        .children(any_off.then(|| field_label(help)))
        .child(row().child(Button::new("Check again").variant(ButtonVariant::GhostMuted)
            .on_press(|s: &mut CompanionState| s.permissions = Permissions::check())
            .build(k).key("permissions-check"))))
}

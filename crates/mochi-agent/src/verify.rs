//! Workflow verification predicates and non-blocking background verification tracker
//! with strict scene-generation fencing (DIVE2.md §Desktop / MiniMochi).

use mochi_core::VerificationState;
use mochi_uia::UiSnapshot;
use parking_lot::RwLock;
use std::sync::Arc;
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationCheck {
    pub state: VerificationState,
    pub evidence: String,
    pub needs_escalation: bool,
}

impl VerificationCheck {
    pub fn verified(evidence: impl Into<String>) -> Self {
        Self {
            state: VerificationState::Verified,
            evidence: evidence.into(),
            needs_escalation: false,
        }
    }

    pub fn checking(evidence: impl Into<String>) -> Self {
        Self {
            state: VerificationState::Checking,
            evidence: evidence.into(),
            needs_escalation: true,
        }
    }

    pub fn uncertain(evidence: impl Into<String>) -> Self {
        Self {
            state: VerificationState::Uncertain,
            evidence: evidence.into(),
            needs_escalation: true,
        }
    }

    pub fn blocked(evidence: impl Into<String>) -> Self {
        Self {
            state: VerificationState::Blocked,
            evidence: evidence.into(),
            needs_escalation: false,
        }
    }
}

/// Strict D4.4 evidence ladder ordered from cheapest local check to full-scene fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EvidenceLevel {
    LocalState = 0,
    TargetedSubtree = 1,
    LocalTargetRegionCv = 2,
    DirtyCrop = 3,
    FullScene = 4,
}

/// Expected post-action effect declared before dispatch (D4.4 §1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpectedEffect {
    NewDocument { hint: String },
    ToggleState { target_name: String, expect_checked: bool },
    PanelRowsChanged { direction: String },
    DraftTextPresent { editor_id: String, expected_text: String },
    MetricValueVisible { range_hint: String, metric_hint: String },
    ControlTransition { description: String },
}

impl ExpectedEffect {
    pub fn label(&self) -> String {
        match self {
            Self::NewDocument { hint } => format!("document '{hint}'"),
            Self::ToggleState {
                target_name,
                expect_checked,
            } => format!(
                "toggle '{target_name}' {}",
                if *expect_checked { "checked" } else { "unchecked" }
            ),
            Self::PanelRowsChanged { direction } => format!("panel rows shifted {direction}"),
            Self::DraftTextPresent { editor_id, .. } => format!("draft text in {editor_id}"),
            Self::MetricValueVisible {
                range_hint,
                metric_hint,
            } => format!("{range_hint} {metric_hint} visible"),
            Self::ControlTransition { description } => description.clone(),
        }
    }
}

/// FlashCUA-inspired elapsed-time observation tag stamped onto UIA diffs and visual frames (D4.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionObservationTag {
    pub action_id: u64,
    pub tool: String,
    pub target: String,
    pub dt_ms: u64,
    pub expected: String,
    pub state: VerificationState,
}

impl ActionObservationTag {
    pub fn format_prompt_tag(&self) -> String {
        let target_part = if self.target.trim().is_empty() {
            String::new()
        } else {
            format!(" \"{}\"", self.target.trim())
        };
        let exp_part = if self.expected.trim().is_empty() {
            String::new()
        } else {
            format!(" expected=\"{}\"", self.expected.trim())
        };
        format!(
            "[OBS action=#{} {}{} dt={}ms state={}{}]",
            self.action_id,
            self.tool,
            target_part,
            self.dt_ms,
            self.state.label(),
            exp_part
        )
    }
}

/// Verifies a toggle control with elapsed-time awareness (D4.4 §2):
/// - If already checked/unchecked as expected -> `Verified`.
/// - If unchanged while `dt_ms < settle_budget_ms` (e.g. a 90ms unchanged frame on a 600ms
///   heart/like animation) -> `Checking` (pending, DO NOT auto-reclick!).
/// - Once `dt_ms >= settle_budget_ms` with still no state change -> `Uncertain`.
pub fn verify_delayed_toggle(
    snap: &UiSnapshot,
    target_name: &str,
    expect_checked: bool,
    dt_ms: u64,
    settle_budget_ms: u64,
) -> VerificationCheck {
    let want = target_name.trim().to_ascii_lowercase();
    let Some(node) = snap.nodes.iter().find(|n| {
        matches!(n.role.as_str(), "chk" | "btn" | "rad")
            && n.name.trim().eq_ignore_ascii_case(&want)
    }) else {
        return if dt_ms < settle_budget_ms {
            VerificationCheck::checking(format!(
                "Toggle '{target_name}' still transitioning (dt={dt_ms}ms); pending, do not re-click."
            ))
        } else {
            VerificationCheck::uncertain(format!(
                "Toggle '{target_name}' not visible after {dt_ms}ms."
            ))
        };
    };
    let st = node.state.as_deref().unwrap_or("").to_ascii_lowercase();
    let Some(is_checked) = checked_value(&st) else {
        return VerificationCheck::uncertain("Toggle state is unavailable. Do not re-click.");
    };
    if is_checked == expect_checked {
        VerificationCheck::verified(format!(
            "Toggle '{}' confirmed {} at dt={}ms.",
            node.name,
            if expect_checked { "checked" } else { "unchecked" },
            dt_ms
        ))
    } else if dt_ms < settle_budget_ms {
        VerificationCheck::checking(format!(
            "Toggle '{}' unchanged at dt={}ms (within {}ms animation budget) — pending, do NOT re-click.",
            node.name, dt_ms, settle_budget_ms
        ))
    } else {
        VerificationCheck::uncertain(format!(
            "Toggle '{}' still not {} after dt={}ms.",
            node.name,
            if expect_checked { "checked" } else { "unchecked" },
            dt_ms
        ))
    }
}

/// Reads BOTH the selected date/filter range (e.g. `"Lifetime"`) and the corresponding numeric
/// analytics metric from UIA in one local pass so no extra screenshot or confirmation turn is needed (D4.4 §4).
pub fn verify_analytics_metric_present(
    snap: &UiSnapshot,
    range_hint: &str,
    metric_label: &str,
) -> VerificationCheck {
    let range_q = range_hint.trim().to_ascii_lowercase();
    let metric_q = metric_label.trim().to_ascii_lowercase();

    let range_selected = range_q.is_empty()
        || snap.nodes.iter().any(|n| {
            let nl = n.name.to_ascii_lowercase();
            let vl = n.value.as_deref().unwrap_or("").to_ascii_lowercase();
            let matches_range = nl.contains(&range_q) || vl.contains(&range_q);
            let active_state = matches!(n.role.as_str(), "combo" | "btn" | "tab" | "text" | "heading" | "item")
                && (n.state.as_deref().is_none_or(|s| {
                    let sl = s.to_ascii_lowercase();
                    sl.contains("selected") || sl.contains("checked") || sl.is_empty()
                }));
            matches_range && active_state
        });
    if !range_selected {
        return VerificationCheck::checking(format!(
            "Date range '{range_hint}' is not confirmed selected yet."
        ));
    }

    let metric_hit = snap.nodes.iter().find_map(|n| {
        let combined = format!("{} {}", n.name, n.value.as_deref().unwrap_or(""));
        let low = combined.to_ascii_lowercase();
        let has_digit = combined.chars().any(|c| c.is_ascii_digit());
        if has_digit && (metric_q.is_empty() || low.contains(&metric_q)) {
            Some(combined.trim().to_string())
        } else {
            None
        }
    });

    match metric_hit {
        Some(val) => VerificationCheck::verified(format!(
            "Verified '{range_hint}' range with metric '{val}' directly from UIA (0 screenshots)."
        )),
        None => VerificationCheck::checking(format!(
            "Range '{range_hint}' active, but numeric value for '{metric_label}' is not visible yet."
        )),
    }
}

/// Selects the cheapest next verification tier along the D4.4 evidence ladder.
pub fn select_evidence_level(
    local_state_answered: bool,
    targeted_uia_available: bool,
    local_cv_region_available: bool,
    dirty_crop_available: bool,
    widespread_or_new_document: bool,
) -> EvidenceLevel {
    if local_state_answered {
        EvidenceLevel::LocalState
    } else if targeted_uia_available {
        EvidenceLevel::TargetedSubtree
    } else if local_cv_region_available {
        EvidenceLevel::LocalTargetRegionCv
    } else if dirty_crop_available && !widespread_or_new_document {
        EvidenceLevel::DirtyCrop
    } else {
        EvidenceLevel::FullScene
    }
}

/// Prevents sending the exact same image twice in one unchanged context and rejects reusing
/// cached crops across different provider/user accounts (D4.4 §5).
#[derive(Debug, Default, Clone)]
pub struct ImageDeduplicator {
    last_account_scope: String,
    last_context_hash: u64,
    last_image_hash: u64,
}

impl ImageDeduplicator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` if this image should be delivered to the provider, or `false` if the exact
    /// same image was already sent for the same account & unchanged DOM context.
    pub fn should_send(&mut self, account_scope: &str, context_hash: u64, image_hash: u64) -> bool {
        if self.last_image_hash != 0
            && self.last_account_scope == account_scope
            && self.last_context_hash == context_hash
            && self.last_image_hash == image_hash
        {
            return false;
        }
        self.last_account_scope = account_scope.to_string();
        self.last_context_hash = context_hash;
        self.last_image_hash = image_hash;
        true
    }

    /// True only when a previously cached crop belongs to the exact active `account_scope`.
    pub fn can_reuse_crop_for_account(&self, crop_account_scope: &str, active_account_scope: &str) -> bool {
        !crop_account_scope.is_empty() && crop_account_scope == active_account_scope
    }
}

/// Panel-scoped scroll verification outcome (D4.3 §3):
/// Strictly inspects visible rows inside `panel_rect` while ignoring background feeds or videos!
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PanelScrollOutcome {
    Moved {
        before_rows: Vec<String>,
        after_rows: Vec<String>,
        detail: String,
    },
    AtBoundary {
        detail: String,
    },
    MissedTarget {
        detail: String,
    },
}

/// Extracts ordered visible row signatures inside `panel_rect`, completely ignoring controls,
/// ads, or animated feeds outside the target panel.
pub fn visible_panel_rows(snap: &UiSnapshot, panel_rect: mochi_uia::Rect) -> Vec<(String, i32)> {
    let mut rows: Vec<(String, i32)> = snap
        .nodes
        .iter()
        .filter(|n| {
            !n.rect.is_empty()
                && !n.name.trim().is_empty()
                && matches!(n.role.as_str(), "item" | "menu" | "link" | "btn" | "text" | "heading" | "tab")
                && {
                    let (cx, cy) = n.center();
                    cx >= panel_rect.left
                        && cx <= panel_rect.right
                        && cy >= panel_rect.top
                        && cy <= panel_rect.bottom
                }
        })
        .map(|n| (n.name.trim().to_string(), n.rect.top))
        .collect();
    rows.sort_by_key(|(_, top)| *top);
    rows
}

/// Verifies whether a scroll actually changed the rows inside `panel_rect` (D4.3 §3).
/// Unrelated background feed/video changes outside `panel_rect` NEVER count as a scroll effect.
/// Distinguishes a confirmed scroll boundary (e.g. second unchanged scroll at end of list or
/// native ScrollPattern boundary) from a missed target (zero movement on a fresh panel).
pub fn verify_panel_scroll(
    before: &UiSnapshot,
    after: &UiSnapshot,
    panel_rect: mochi_uia::Rect,
    direction: &str,
    panel_was_already_verified: bool,
    prior_unchanged: usize,
) -> PanelScrollOutcome {
    let before_rows = visible_panel_rows(before, panel_rect);
    let after_rows = visible_panel_rows(after, panel_rect);
    let before_names: Vec<String> = before_rows.iter().map(|(n, _)| n.clone()).collect();
    let after_names: Vec<String> = after_rows.iter().map(|(n, _)| n.clone()).collect();

    // Tooltips, clocks and single animated rows must not complete a wheel command.
    // Prefer shared, unambiguous anchors. Virtual lists can replace a whole page.
    let mut forward = 0;
    let mut backward = 0;
    for (name, y) in &before_rows {
        if before_names.iter().filter(|n| *n == name).count() != 1 { continue; }
        let mut matches = after_rows.iter().filter(|(label, _)| label == name);
        let Some((_, next_y)) = matches.next() else { continue };
        if matches.next().is_some() { continue; }
        let dy = if direction == "up" { next_y - y } else { y - next_y };
        if dy >= 12 { forward += 1; }
        if dy <= -12 { backward += 1; }
    }
    let removed = before_names.iter().filter(|n| !after_names.contains(n)).count();
    let added = after_names.iter().filter(|n| !before_names.contains(n)).count();
    let changed_page = removed >= 2 && added >= 2;
    if before.window.hwnd == after.window.hwnd && backward == 0
        && (forward >= 2 || changed_page || (forward == 1 && removed > 0 && added > 0))
    {
        return PanelScrollOutcome::Moved {
            before_rows: before_names,
            after_rows: after_names,
            detail: format!("Panel rows moved after scrolling {direction}."),
        };
    }
    // Unchanged rows inside the panel: distinguish confirmed boundary vs missed target!
    if panel_was_already_verified && prior_unchanged >= 1 && before_rows == after_rows && !before_rows.is_empty() {
        PanelScrollOutcome::AtBoundary {
            detail: format!(
                "Verified panel rows stayed identical scrolling {direction}; reached scroll boundary."
            ),
        }
    } else {
        PanelScrollOutcome::MissedTarget {
            detail: format!(
                "Target panel rows did not move after scrolling {direction} (possible missed target or non-scrollable area)."
            ),
        }
    }
}

/// Verifies YouTube channel's Popular tab is actively selected and results belong to `channel_hint`.
pub fn verify_youtube_popular(snap: &UiSnapshot, channel_hint: &str) -> VerificationCheck {
    let ch = channel_hint.trim().to_ascii_lowercase();
    let title_low = snap.window.title.to_ascii_lowercase();
    let channel_present = ch.is_empty()
        || title_low.contains(&ch)
        || snap
            .nodes
            .iter()
            .any(|n| n.name.to_ascii_lowercase().contains(&ch));

    let popular_selected = snap.nodes.iter().any(|n| {
        let name = n.name.trim().to_ascii_lowercase();
        (name == "popular" || name.starts_with("popular "))
            && n.state
                .as_deref()
                .is_some_and(|st| st.contains("selected") || st.contains("checked"))
    });

    if channel_present && popular_selected {
        VerificationCheck::verified(format!(
            "Popular tab selected on {} channel.",
            if channel_hint.is_empty() {
                "YouTube"
            } else {
                channel_hint
            }
        ))
    } else if !channel_present {
        VerificationCheck::checking(format!(
            "Channel '{}' not yet visible on current YouTube page.",
            channel_hint
        ))
    } else {
        VerificationCheck::checking(
            "Popular sort chip is not selected yet (do not substitute Latest).",
        )
    }
}

/// Verifies WhatsApp displays BOTH the expected chat header AND a writable message composer
/// (never mistaking the sidebar chat-search box for the message composer!).
pub fn verify_whatsapp_chat_ready(snap: &UiSnapshot, contact_hint: &str) -> VerificationCheck {
    let contact = contact_hint.trim().to_ascii_lowercase();
    let win_h = snap.window.rect.height().max(1);
    let win_top = snap.window.rect.top;

    let composer = snap.nodes.iter().find(|n| {
        if !n.is_enabled || !matches!(n.role.as_str(), "edit" | "combo") {
            return false;
        }
        let low = n.name.to_ascii_lowercase();
        let is_search = low.contains("search") || low.contains("address");
        if is_search {
            return false;
        }
        let (_, cy) = n.center();
        let lower_half = (cy - win_top) as f32 / win_h as f32 >= 0.55;
        low.contains("type a message") || low.contains("message") || lower_half
    });

    let header_ok = contact.is_empty()
        || snap.nodes.iter().any(|n| {
            let low = n.name.to_ascii_lowercase();
            let (_, cy) = n.center();
            let upper_content = (cy - win_top) as f32 / win_h as f32 <= 0.35;
            low.contains(&contact) && upper_content
        });

    match (header_ok, composer) {
        (true, Some(c)) => VerificationCheck::verified(format!(
            "WhatsApp chat '{}' header and writable composer ({}) are both ready.",
            contact_hint, c.id
        )),
        (false, _) => VerificationCheck::checking(format!(
            "Expected WhatsApp chat header '{}' not confirmed yet.",
            contact_hint
        )),
        (true, None) => VerificationCheck::checking(
            "Chat header visible, but writable message composer is missing; run targeted UIA query.",
        ),
    }
}

/// Verifies that an input field holds the intended value directly from UIA (0 screenshots!).
pub fn verify_field_value(
    snap: &UiSnapshot,
    id: Option<&str>,
    name: Option<&str>,
    expected: &str,
) -> VerificationCheck {
    let Some(node) = snap.find_node(id, name) else {
        return VerificationCheck::uncertain("Target input control is no longer visible in UIA.");
    };
    let want = expected.trim();
    if let Some(ref val) = node.value {
        if val.contains(want) {
            return VerificationCheck::verified(format!(
                "Verified field '{}' contains expected text ({} chars).",
                node.name,
                want.chars().count()
            ));
        }
        return VerificationCheck::checking(format!(
            "Field '{}' value '{}' does not yet match expected '{}'.",
            node.name, val, want
        ));
    }
    if node.name.contains(want) {
        return VerificationCheck::verified(format!("Verified control text contains '{}'.", want));
    }
    VerificationCheck::uncertain(format!(
        "Control '{}' does not expose ValuePattern readback; inspect region if confirmation is required.",
        node.name
    ))
}

/// Verifies an app or URL launch by inspecting process name, window title, or browser document URL.
pub fn verify_launch_effect(snap: &UiSnapshot, expected_needle: &str) -> VerificationCheck {
    let needle = expected_needle.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return VerificationCheck::verified("Window observed.");
    }
    let title_ok = snap.window.title.to_ascii_lowercase().contains(&needle);
    let proc_ok = snap.window.process_name.to_ascii_lowercase().contains(&needle);
    let doc_ok = snap.nodes.iter().any(|n| {
        n.role == "doc"
            && n.value
                .as_deref()
                .is_some_and(|u| u.to_ascii_lowercase().contains(&needle))
    });
    if title_ok || proc_ok || doc_ok {
        VerificationCheck::verified(format!(
            "Verified active destination '{}' ({}).",
            snap.window.title, snap.window.process_name
        ))
    } else {
        VerificationCheck::checking(format!(
            "Destination '{}' not active yet (currently '{}').",
            expected_needle, snap.window.title
        ))
    }
}

/// Fast local geometric verification for Excalidraw/Paint drawings separating input delivery
/// from expensive aesthetic visual review (DIVE2.md §Why start here / §Desktop).
pub fn verify_canvas_geometry_delta(changed_tiles: usize, global_mad: f32) -> VerificationCheck {
    if changed_tiles >= 2 || global_mad >= 2.8 {
        VerificationCheck::verified(format!(
            "Canvas geometry changed ({changed_tiles} tiles, MAD={global_mad:.1}); eligible for async quality review."
        ))
    } else {
        VerificationCheck::uncertain(format!(
            "Minimal canvas pixel delta ({changed_tiles} tiles, MAD={global_mad:.1}); verify focus/tool selection."
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewApplyResult {
    Accepted,
    DiscardedStale {
        review_gen: u64,
        current_gen: u64,
    },
}

#[derive(Debug, Clone)]
struct VerificationInner {
    target_hwnd: isize,
    scene_generation: u64,
    state: VerificationState,
    last_evidence: String,
    execution_ms: u64,
    verification_ms: u64,
    started_check_at: Option<Instant>,
}

/// Tracks asynchronous verification state & scene generations so expensive visual checks
/// run without blocking unrelated tasks, and stale reviews from an older generation can
/// NEVER amend a newer drawing or approve a different target!
#[derive(Clone)]
pub struct VerificationTracker {
    inner: Arc<RwLock<VerificationInner>>,
}

impl Default for VerificationTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl VerificationTracker {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(VerificationInner {
                target_hwnd: 0,
                scene_generation: 0,
                state: VerificationState::Executed,
                last_evidence: String::new(),
                execution_ms: 0,
                verification_ms: 0,
                started_check_at: None,
            })),
        }
    }

    /// Bumps the scene generation whenever a mutating action runs on `target_hwnd`, immediately
    /// invalidating any older in-flight background review.
    pub fn note_scene_mutated(&self, target_hwnd: isize, exec_ms: u64) -> u64 {
        let mut g = self.inner.write();
        g.target_hwnd = target_hwnd;
        g.scene_generation = g.scene_generation.saturating_add(1);
        g.state = VerificationState::Executed;
        g.execution_ms = g.execution_ms.saturating_add(exec_ms);
        g.scene_generation
    }

    /// Marks background visual verification as in progress for `(target_hwnd, scene_gen)`.
    pub fn begin_background_check(&self, target_hwnd: isize) -> (isize, u64) {
        let mut g = self.inner.write();
        g.target_hwnd = target_hwnd;
        g.state = VerificationState::Checking;
        g.started_check_at = Some(Instant::now());
        (g.target_hwnd, g.scene_generation)
    }

    /// Applies the result of a background visual review ONLY if both `target_hwnd` and
    /// `scene_generation` still match the live scene!
    pub fn complete_background_check(
        &self,
        review_hwnd: isize,
        review_gen: u64,
        state: VerificationState,
        evidence: impl Into<String>,
        elapsed_ms: u64,
    ) -> ReviewApplyResult {
        let mut g = self.inner.write();
        if review_gen != g.scene_generation || (review_hwnd != 0 && review_hwnd != g.target_hwnd) {
            return ReviewApplyResult::DiscardedStale {
                review_gen,
                current_gen: g.scene_generation,
            };
        }
        g.state = state;
        g.last_evidence = evidence.into();
        g.verification_ms = g.verification_ms.saturating_add(elapsed_ms);
        g.started_check_at = None;
        ReviewApplyResult::Accepted
    }

    pub fn snapshot(&self) -> (VerificationState, u64, u64, String) {
        let g = self.inner.read();
        (g.state, g.execution_ms, g.verification_ms, g.last_evidence.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mochi_uia::{Rect, UiNode, WindowInfo};

    fn node(id: &str, role: &str, name: &str, state: Option<&str>, rect: Rect) -> UiNode {
        UiNode {
            id: id.into(),
            role: role.into(),
            name: name.into(),
            automation_id: String::new(),
            value: None,
            state: state.map(str::to_string),
            rect,
            actions: vec![],
            has_focus: false,
            is_enabled: true,
            runtime_id: vec![],
            ..Default::default()
        }
    }

    #[test]
    fn verifies_youtube_popular_and_whatsapp_header_composer_copresence() {
        let mut yt = UiSnapshot::default();
        yt.window = WindowInfo {
            hwnd: 1,
            title: "Niko Omilana - YouTube".into(),
            ..Default::default()
        };
        yt.nodes.push(node("e1", "btn", "Popular", None, Rect { left: 100, top: 200, right: 180, bottom: 230 }));
        assert_eq!(verify_youtube_popular(&yt, "Niko Omilana").state, VerificationState::Checking);

        yt.nodes[0].state = Some("selected".into());
        assert_eq!(verify_youtube_popular(&yt, "Niko Omilana").state, VerificationState::Verified);

        let mut wa = UiSnapshot::default();
        wa.window = WindowInfo {
            hwnd: 2,
            title: "WhatsApp".into(),
            rect: Rect { left: 0, top: 0, right: 1920, bottom: 1080 },
            ..Default::default()
        };
        wa.nodes.push(node("e10", "text", "Ahmed", None, Rect { left: 520, top: 60, right: 640, bottom: 90 }));
        wa.nodes.push(node("e11", "edit", "Search or start a new chat", None, Rect { left: 40, top: 110, right: 380, bottom: 145 }));
        // Missing composer -> Checking, NOT Verified!
        assert_eq!(verify_whatsapp_chat_ready(&wa, "Ahmed").state, VerificationState::Checking);

        wa.nodes.push(node("e68", "edit", "Type a message", None, Rect { left: 500, top: 980, right: 1700, bottom: 1020 }));
        assert_eq!(verify_whatsapp_chat_ready(&wa, "Ahmed").state, VerificationState::Verified);
    }

    #[test]
    fn background_verifier_fences_stale_reviews_when_scene_mutates() {
        let tracker = VerificationTracker::new();
        let gen1 = tracker.note_scene_mutated(500, 5900);
        let (hwnd, rev_gen) = tracker.begin_background_check(500);
        assert_eq!(rev_gen, gen1);

        // User starts a new drawing mutation before the slow visual check finishes!
        let gen2 = tracker.note_scene_mutated(500, 1200);
        assert!(gen2 > gen1);

        // Late visual check from gen1 MUST be discarded!
        assert_eq!(
            tracker.complete_background_check(hwnd, rev_gen, VerificationState::Verified, "old roof ok", 34000),
            ReviewApplyResult::DiscardedStale {
                review_gen: gen1,
                current_gen: gen2,
            }
        );

        // Fresh check on gen2 succeeds and keeps execution_ms separate from verification_ms!
        assert_eq!(
            tracker.complete_background_check(500, gen2, VerificationState::Verified, "new house ok", 420),
            ReviewApplyResult::Accepted
        );
        let (state, exec_ms, verify_ms, evidence) = tracker.snapshot();
        assert_eq!(state, VerificationState::Verified);
        assert_eq!(exec_ms, 7100);
        assert_eq!(verify_ms, 420);
        assert_eq!(evidence, "new house ok");
    }
}

#[test]
fn wheel_proof_rejects_tooltips_and_opposite_motion() {
    use mochi_uia::{Rect, UiNode};
    let r = Rect { left:0, right:600, top:0, bottom:600 };
    let mut before = UiSnapshot::default();
    for i in 1..4 {
        before.nodes.push(UiNode { role:"item".into(), name:format!("item {i}"),
            rect:Rect { top:100*i, bottom:100*i+40, ..r }, ..Default::default() });
    }
    let mut after = before.clone();
    after.nodes.push(UiNode {role:"text".into(),name:"Graph tooltip".into(), rect:r, ..Default::default()});
    let moved = |snap: &UiSnapshot, dir: &str| matches!(verify_panel_scroll(&before,snap,r,dir,false,0), PanelScrollOutcome::Moved{..});
    assert!(!moved(&after,"down"));
    for n in &mut after.nodes { n.rect.top -= 26; n.rect.bottom -= 26; }
    assert!(moved(&after,"down"));
    assert!(!moved(&after,"up"));
}

pub(crate) fn can_crop_recheck(args: &serde_json::Value, goal: &str) -> bool {
    let lower = goal.to_ascii_lowercase();
    args.is_object()
        && args.get("scope").is_none_or(|s| s == "window")
        && args.get("resolution").is_none_or(|s| s == "240p" || s == "360p")
        && ["region","x","y","id","name","save_path","copy_to_clipboard"].iter()
            .all(|k| args.get(*k).is_none())
        && !["screenshot","screen shot","capture","full screen","entire window","whole screen",
            "draw ","annotate","highlight","point out","where is"].iter().any(|s| lower.contains(s))
}

pub(crate) fn recheck_region(
    before: &mochi_cursor::cv_watch::LumaFrame,
    after: &mochi_cursor::cv_watch::LumaFrame,
) -> Option<(i32,i32,i32,i32)> {
    if before.hwnd == 0 || before.hwnd != after.hwnd || before.bounds != after.bounds { return None; }
    let delta = before.diff(after);
    if select_evidence_level(false, false, false, delta.is_visual_change(), delta.is_widespread())
        != EvidenceLevel::DirtyCrop { return None; }
    let r = delta.dirty_bbox_screen(after.bounds, 48, None)?;
    let area = |w: i32, h: i32| i64::from(w) * i64::from(h);
    (area(r.2,r.3) < area(after.bounds.2, after.bounds.3) / 2).then_some(r)
}

#[test]
fn repeat_vision_crops_only_small_changes_in_the_same_window() {
    use mochi_cursor::cv_watch::{CV_W,CV_H,LumaFrame};
    let make = |id,data| LumaFrame::from_luma(id,(-600,50,1600,900),data);
    let baseline = make(1,vec![0;CV_W*CV_H]);
    let mut patch = vec![0;CV_W*CV_H];
    for y in 10..24 { patch[y*CV_W+28..y*CV_W+44].fill(225); }
    let area = recheck_region(&baseline,&make(1,patch.clone())).unwrap();
    assert!(area.0 < 0 && area.2 < 1600);
    assert!(recheck_region(&baseline,&make(2,patch)).is_none());
    assert!(recheck_region(&baseline,&make(1,vec![255;CV_W*CV_H])).is_none());
    assert!(!can_crop_recheck(&serde_json::json!({"resolution":"480p"}), "inspect"));
    assert!(!can_crop_recheck(&serde_json::json!({}), "Take a screenshot"));
}

pub(crate) fn checked_value(state: &str) -> Option<bool> {
    let mut explicit = None;
    let mut selected = None;
    for raw in state.split(',') {
        let token = raw.trim().to_ascii_lowercase();
        match token.as_str() {
            "indeterminate" | "mixed" => return None,
            "checked" | "pressed" | "on" => {
                if explicit == Some(false) {
                    return None;
                }
                explicit = Some(true);
            }
            "unchecked" | "unpressed" | "off" => {
                if explicit == Some(true) {
                    return None;
                }
                explicit = Some(false);
            }
            "selected" => {
                if selected == Some(false) {
                    return None;
                }
                selected = Some(true);
            }
            "unselected" => {
                if selected == Some(true) {
                    return None;
                }
                selected = Some(false);
            }
            _ => {}
        }
    }
    explicit.or(selected)
}

#[test]
fn checked_value_parses_multi_token_uia_states() {
    assert_eq!(checked_value("checked"), Some(true));
    assert_eq!(checked_value("checked,selected"), Some(true));
    assert_eq!(checked_value("unchecked,collapsed"), Some(false));
    assert_eq!(checked_value("unchecked,selected"), Some(false));
    assert_eq!(checked_value("disabled, checked"), Some(true));
    assert_eq!(checked_value("selected"), Some(true));
    assert_eq!(checked_value("disabled"), None);
    assert_eq!(checked_value("indeterminate"), None);
    assert_eq!(checked_value("checked,unchecked"), None);
}

/// Returns true for copy/cut hotkeys that overwrite the OS clipboard.
pub fn is_copy_or_cut_hotkey(keys: &str) -> bool {
    let parts: Vec<String> = keys
        .split('+')
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() < 2 {
        return false;
    }
    let last = parts.last().map(String::as_str).unwrap_or("");
    if !matches!(last, "c" | "x") {
        return false;
    }
    parts[..parts.len() - 1]
        .iter()
        .any(|m| matches!(m.as_str(), "cmd" | "command" | "meta" | "ctrl" | "control"))
        && !parts[..parts.len() - 1]
            .iter()
            .any(|m| matches!(m.as_str(), "alt" | "option" | "opt"))
}

/// True only when the user explicitly asked to place/leave content on the clipboard.
pub fn goal_requests_clipboard(goal: &str) -> bool {
    let low = goal.trim().to_ascii_lowercase();
    if [
        "to clipboard",
        "to the clipboard",
        "to my clipboard",
        "on clipboard",
        "on the clipboard",
        "on my clipboard",
        "into clipboard",
        "into the clipboard",
        "in the clipboard",
        "in my clipboard",
        "leave on clipboard",
        "put on clipboard",
        "save to clipboard",
        "save to the clipboard",
    ]
    .iter()
    .any(|p| low.contains(p))
    {
        return true;
    }
    if low.contains("copy") && !low.contains("clipboard") {
        // Transfer goals ("copy X into TextEdit", "copy and paste into Docs") use clipboard transiently.
        let transient_dest = [
            "into ",
            "to textedit",
            "to notepad",
            "to docs",
            "to google docs",
            "to notes",
            "to word",
            "to chat",
            "to whatsapp",
            "to slack",
            "to email",
            "to file",
            "and paste",
            "then paste",
            "and append",
            "then append",
            "and write",
            "then write",
            "to the document",
            "to this document",
        ]
        .iter()
        .any(|d| low.contains(d));
        if !transient_dest {
            return low
                .split(|c: char| !c.is_ascii_alphanumeric())
                .any(|w| w == "copy");
        }
    }
    false
}

/// True when the user asked for a page/document heading (`<h1>`, `heading`, `subheading`),
/// distinct from asking only for the window/tab/page `<title>`.
pub fn goal_requests_heading(goal: &str) -> bool {
    let low = goal.to_ascii_lowercase();
    if low.contains("<h1") || low.contains("<h2") {
        return true;
    }
    low.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|w| matches!(w, "heading" | "headings" | "subheading" | "h1" | "h2"))
}

/// True when a summary honestly reports missing, unconfirmed, or contradictory evidence
/// instead of asserting a verified result.
pub fn summary_reports_missing_or_uncertain(summary: &str) -> bool {
    let low = summary.to_ascii_lowercase().replace('’', "'");
    [
        "unable to verify",
        "cannot verify",
        "could not verify",
        "couldn't verify",
        "could not confirm",
        "couldn't confirm",
        "cannot confirm",
        "can't confirm",
        "not confirmed",
        "not verified",
        "unconfirmed",
        "unverified",
        "not found",
        "could not find",
        "couldn't find",
        "cannot find",
        "can't find",
        "no heading",
        "no visible heading",
        "no <h1>",
        "no <h1",
        "no h1",
        "0 matches",
        "zero matches",
        "no matches",
        "0 results",
        "only saw the page title",
        "only the page title",
        "only the tab title",
        "title, not a heading",
        "title rather than a heading",
        "not observed",
        "not present",
        "is missing",
        "was missing",
        "are missing",
        "still missing",
        "missing heading",
        "missing element",
        "missing value",
        "missing text",
        "missing required",
        "is uncertain",
        "remains uncertain",
        "still uncertain",
        "uncertain whether",
        "uncertain about",
    ]
    .iter()
    .any(|p| low.contains(p))
}

/// Returns true when a review note or summary reports an unresolved defect (gap, overlap,
/// unfilled region, wrong color, misalignment, etc.), ignoring negated statements like `"no gap"`.
pub fn summary_reports_defect(text: &str) -> bool {
    let low = text.to_ascii_lowercase().replace('’', "'");
    let phrases = [
        "pixel gap",
        "distinct gap",
        "visible gap",
        "small gap",
        "remaining gap",
        "still has a gap",
        "gap remains",
        "gap between",
        "not connected",
        "not joined",
        "disconnected",
        "discontinuity",
        "vertical separation",
        "still uncolored",
        "remains uncolored",
        "not yet colored",
        "still unfilled",
        "unfilled white",
        "wrong color",
        "leaked fill",
        "leaked bucket",
        "misaligned",
        "cut off",
        "still missing",
        "not finished",
        "incomplete",
    ];
    for p in phrases {
        let mut start = 0usize;
        while let Some(rel) = low[start..].find(p) {
            let idx = start + rel;
            let mut p_start = idx.saturating_sub(14);
            while !low.is_char_boundary(p_start) {
                p_start += 1;
            }
            let prefix = &low[p_start..idx];
            let negated = prefix.contains("no ")
                || prefix.contains("without ")
                || prefix.contains("not ")
                || prefix.contains("zero ")
                || prefix.contains("fixed ")
                || prefix.contains("closed ");
            if !negated {
                return true;
            }
            start = idx + p.len();
        }
    }
    false
}

fn contains_exact_span(haystack: &str, needle: &str) -> bool {
    let mut start = 0usize;
    let first_alnum = needle.chars().next().is_some_and(|c| c.is_ascii_alphanumeric());
    let last_alnum = needle.chars().last().is_some_and(|c| c.is_ascii_alphanumeric());
    while let Some(rel) = haystack[start..].find(needle) {
        let idx = start + rel;
        let end = idx + needle.len();
        let left_ok = !first_alnum
            || haystack[..idx]
                .chars()
                .last()
                .is_none_or(|c| !c.is_ascii_alphanumeric());
        let right_ok = !last_alnum
            || haystack[end..]
                .chars()
                .next()
                .is_none_or(|c| !c.is_ascii_alphanumeric());
        if left_ok && right_ok {
            return true;
        }
        start = idx + needle.len().max(1);
    }
    false
}

/// Computes a padded, window-clamped ROI region `(left, top, width, height)` around edited coords
/// when the region is meaningfully smaller than the whole window (for focused visual verification).
pub fn pad_edit_bbox(
    bbox: (i32, i32, i32, i32),
    win_rect: &mochi_uia::Rect,
    pad: i32,
) -> Option<(i32, i32, i32, i32)> {
    let win_w = (win_rect.right - win_rect.left).max(0);
    let win_h = (win_rect.bottom - win_rect.top).max(0);
    if win_w < 120 || win_h < 120 {
        return None;
    }
    let left = (bbox.0 - pad).max(win_rect.left);
    let top = (bbox.1 - pad).max(win_rect.top);
    let right = (bbox.2 + pad).min(win_rect.right);
    let bottom = (bbox.3 + pad).min(win_rect.bottom);
    let w = right - left;
    let h = bottom - top;
    if w < 80 || h < 80 {
        return None;
    }
    // Skip cropping when the edited region already covers most of the window.
    if (w as i64) * (h as i64) * 100 >= (win_w as i64) * (win_h as i64) * 65 {
        return None;
    }
    Some((left, top, w, h))
}

fn contains_zero_match_signal(text: &str) -> bool {
    let low = text.to_ascii_lowercase();
    [
        "0 matches",
        "zero matches",
        "no matches",
        "0 results",
        "no results",
        "0 of 0",
        "0/0",
        "not found",
    ]
    .iter()
    .any(|p| low.contains(p))
}

fn mentions_heading_term(text: &str) -> bool {
    let low = text.to_ascii_lowercase();
    low.contains("<h1")
        || low.contains("<h2")
        || low
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|w| matches!(w, "heading" | "headings" | "h1" | "h2"))
}

fn strip_title_suffix(title: &str) -> String {
    let mut best = title.trim();
    for sep in [" - ", " — ", " | ", " · "] {
        if let Some((head, _)) = best.split_once(sep) {
            let h = head.trim();
            if h.len() >= 3 {
                best = h;
            }
        }
    }
    best.to_string()
}

/// Extracts exact heading text from literal HTML `<h1...>...</h1>` or `<h2...>...</h2>` snippets
/// only when a closing tag is present in observed text.
fn extract_html_headings(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let filtered: String = text
        .lines()
        .filter(|line| {
            let t = line.trim_start();
            !t.starts_with("//") && !t.starts_with("/*") && !t.starts_with('*')
        })
        .collect::<Vec<_>>()
        .join("\n");
    let text = filtered.as_str();
    let low = text.to_ascii_lowercase();
    for tag in ["h1", "h2"] {
        let open_pat = format!("<{tag}");
        let close_pat = format!("</{tag}>");
        let mut start = 0usize;
        while let Some(rel) = low[start..].find(&open_pat) {
            let open_idx = start + rel;
            let after_name = open_idx + open_pat.len();
            let next_ch = low.as_bytes().get(after_name).copied();
            if !matches!(next_ch, Some(b'>' | b' ' | b'\t' | b'\n' | b'\r')) {
                start = after_name;
                continue;
            }
            let Some(gt_rel) = low[after_name..].find('>') else {
                break;
            };
            let body_start = after_name + gt_rel + 1;
            let Some(close_rel) = low[body_start..].find(&close_pat) else {
                break;
            };
            let body = text[body_start..body_start + close_rel].trim();
            // Reject raw markup inside heading check unless plain text remains after removing tags.
            let mut plain = String::with_capacity(body.len());
            let mut in_tag = false;
            for ch in body.chars() {
                match ch {
                    '<' => in_tag = true,
                    '>' => in_tag = false,
                    _ if !in_tag => plain.push(ch),
                    _ => {}
                }
            }
            let clean = plain.split_whitespace().collect::<Vec<_>>().join(" ");
            if !clean.is_empty()
                && !out
                    .iter()
                    .any(|(h, l): &(String, String)| h.eq_ignore_ascii_case(&clean) && l == tag)
            {
                out.push((clean, tag.to_string()));
            }
            start = body_start + close_rel + close_pat.len();
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenText {
    pub text: String,
    pub press_enter: bool,
    pub hwnd: Option<isize>,
}

/// Tracks directly observed evidence versus inference across a single task so missing
/// headings/elements cannot be silently substituted, writes are verified in their target window,
/// and unresolved visual defects cannot be silently marked `Verified`.
#[derive(Debug, Default, Clone)]
pub struct RunEvidence {
    pub observed_headings: Vec<(String, Option<String>)>,
    pub observed_titles: Vec<String>,
    pub heading_search_zero_matches: bool,
    pub saw_source_view: bool,
    pub saw_visual_on_page: bool,
    pub current_hwnd: Option<isize>,
    pub written_texts: Vec<WrittenText>,
    pub last_hotkey: Option<String>,
    pub clipboard_whole_page_copy: bool,
    pub saw_visual_defect: bool,
    pub visual_defect_note: Option<String>,
    pub visual_defect_hash: Option<u64>,
    pub last_visual_verify_hash: Option<u64>,
    pub edit_bbox: Option<(i32, i32, i32, i32)>,
    heading_query_active: bool,
}

impl RunEvidence {
    pub fn clear_for_new_task(&mut self, snap: Option<&UiSnapshot>) {
        *self = Self::default();
        if let Some(s) = snap {
            self.record_snapshot(s);
        }
    }

    pub fn record_visual_defect(&mut self, img_hash: Option<u64>, note: &str) {
        self.saw_visual_defect = true;
        self.visual_defect_note = Some(note.chars().take(180).collect());
        self.visual_defect_hash = img_hash.or(self.last_visual_verify_hash);
    }

    pub fn note_visual_verify_frame(&mut self, img_hash: u64) {
        self.last_visual_verify_hash = Some(img_hash);
    }

    /// Clears a previously observed visual defect ONLY when reviewing a strictly newer image
    /// whose hash differs from the defect frame and whose note asserts no remaining defect.
    pub fn try_clear_visual_defect(&mut self, img_hash: u64, summary: &str) -> bool {
        if !self.saw_visual_defect {
            return true;
        }
        if self.visual_defect_hash == Some(img_hash) || summary_reports_defect(summary) {
            return false;
        }
        self.saw_visual_defect = false;
        self.visual_defect_note = None;
        self.visual_defect_hash = None;
        true
    }

    pub fn merge_edit_point(&mut self, x: i32, y: i32) {
        self.edit_bbox = Some(match self.edit_bbox {
            Some((l, t, r, b)) => (l.min(x), t.min(y), r.max(x), b.max(y)),
            None => (x, y, x, y),
        });
    }

    pub fn record_snapshot(&mut self, snap: &UiSnapshot) {
        if snap.window.hwnd != 0 {
            self.current_hwnd = Some(snap.window.hwnd);
        }
        let title = snap.window.title.trim();
        if !title.is_empty() && !title.eq_ignore_ascii_case("textedit") && !title.eq_ignore_ascii_case("calculator") {
            let core = strip_title_suffix(title);
            self.push_title(&core);
            if title.to_ascii_lowercase().contains("view-source") {
                self.saw_source_view = true;
            }
        }
        for tab in &snap.browser_tabs {
            let core = strip_title_suffix(&tab.title);
            self.push_title(&core);
        }
        let mut snap_has_zero_find = false;
        let mut snap_has_heading_query = false;
        for node in &snap.nodes {
            if node.role == "doc" {
                if let Some(url) = node.value.as_deref() {
                    if url.to_ascii_lowercase().starts_with("view-source:") {
                        self.saw_source_view = true;
                    }
                }
            }
            if node.role == "heading" {
                let text = node.name.trim();
                let level = node.state.as_deref().and_then(|st| {
                    st.split(',')
                        .map(str::trim)
                        .find(|p| matches!(*p, "h1" | "h2" | "h3" | "h4" | "h5" | "h6"))
                        .map(str::to_string)
                });
                if !text.is_empty() {
                    self.push_heading(text, level);
                }
            }
            let combined = format!("{} {}", node.name, node.value.as_deref().unwrap_or(""));
            if mentions_heading_term(&combined) && matches!(node.role.as_str(), "edit" | "combo") {
                snap_has_heading_query = true;
            }
            if self.saw_source_view && matches!(node.role.as_str(), "text" | "doc") {
                for (h, lvl) in extract_html_headings(&combined) {
                    self.push_heading(&h, Some(lvl));
                }
            }
            if matches!(node.role.as_str(), "text" | "edit") && contains_zero_match_signal(&combined) {
                snap_has_zero_find = true;
            }
        }
        if snap_has_heading_query {
            self.heading_query_active = true;
        }
        if snap_has_zero_find && (self.heading_query_active || self.saw_source_view) {
            self.heading_search_zero_matches = true;
        }
    }

    pub fn record_thought(&mut self, thought: &str) {
        if mentions_heading_term(thought) && contains_zero_match_signal(thought) {
            self.heading_search_zero_matches = true;
        }
        let low = thought.to_ascii_lowercase();
        if [
            "no visible heading found",
            "no visible heading was",
            "found no visible heading",
            "no heading found",
            "found no heading",
            "no heading on",
        ]
        .iter()
        .any(|p| low.contains(p))
        {
            self.heading_search_zero_matches = true;
        }
        if summary_reports_defect(thought) && self.last_visual_verify_hash.is_some() {
            self.record_visual_defect(self.last_visual_verify_hash, thought);
        }
    }

    pub fn record_tool_outcome(&mut self, tool: &str, args: &serde_json::Value, output: &str, in_browser: bool) {
        match tool {
            "open_app" | "open_url" | "switch_tab" | "window_control" | "focus_window" => {
                self.last_hotkey = None;
                if tool == "open_url" {
                    if let Some(url) = args.get("url").and_then(|v| v.as_str()) {
                        if url.to_ascii_lowercase().starts_with("view-source:") {
                            self.saw_source_view = true;
                        }
                    }
                }
            }
            "screenshot" | "snippet" => {
                if in_browser && !self.saw_source_view {
                    self.saw_visual_on_page = true;
                }
            }
            "drag" => {
                for (kx, ky) in [("from_x", "from_y"), ("to_x", "to_y")] {
                    if let (Some(x), Some(y)) = (
                        args.get(kx).and_then(|v| v.as_i64()),
                        args.get(ky).and_then(|v| v.as_i64()),
                    ) {
                        self.merge_edit_point(x as i32, y as i32);
                    }
                }
            }
            "draw_strokes" => {
                if let Some(strokes) = args.get("strokes").and_then(|v| v.as_array()) {
                    for stroke in strokes {
                        if let Some(pts) = stroke.as_array() {
                            for pt in pts {
                                if let (Some(x), Some(y)) = (
                                    pt.get(0).and_then(|v| v.as_i64()),
                                    pt.get(1).and_then(|v| v.as_i64()),
                                ) {
                                    self.merge_edit_point(x as i32, y as i32);
                                }
                            }
                        }
                    }
                }
            }
            "type_text" => {
                if let Some(text) = args.get("text").and_then(|v| v.as_str()) {
                    let press_enter = args
                        .get("press_enter")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    if mentions_heading_term(text) {
                        self.heading_query_active = true;
                    }
                    if !text.trim().is_empty() && !press_enter {
                        self.push_written_text(text, false);
                    }
                }
            }
            "clipboard_write" => {
                if args.get("paste").and_then(|v| v.as_bool()).unwrap_or(false) {
                    if let Some(text) = args.get("text").and_then(|v| v.as_str()) {
                        if !text.trim().is_empty() {
                            self.push_written_text(text, false);
                        }
                    }
                }
            }
            "hotkey" | "press" | "press_key" | "keypress" | "key" => {
                let keys = args
                    .get("keys")
                    .or_else(|| args.get("combo"))
                    .or_else(|| args.get("key"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_ascii_lowercase();
                let prev_select_all = self
                    .last_hotkey
                    .as_deref()
                    .is_some_and(|k| matches!(k, "cmd+a" | "ctrl+a" | "command+a" | "control+a"));
                if prev_select_all && is_copy_or_cut_hotkey(&keys) && (in_browser || self.saw_source_view) {
                    self.clipboard_whole_page_copy = true;
                }
                self.last_hotkey = Some(keys);
            }
            "read_file" | "clipboard_read" => {
                for (h, lvl) in extract_html_headings(output) {
                    self.push_heading(&h, Some(lvl));
                }
                if mentions_heading_term(output) && contains_zero_match_signal(output) {
                    self.heading_search_zero_matches = true;
                }
            }
            _ => {}
        }
        if mentions_heading_term(output) && contains_zero_match_signal(output) {
            self.heading_search_zero_matches = true;
        }
    }

    fn push_written_text(&mut self, text: &str, press_enter: bool) {
        let entry = WrittenText {
            text: text.to_string(),
            press_enter,
            hwnd: self.current_hwnd,
        };
        if self.written_texts.last().is_some_and(|prev| prev == &entry) {
            return;
        }
        self.written_texts.push(entry);
        if self.written_texts.len() > 8 {
            let drop_n = self.written_texts.len() - 8;
            self.written_texts.drain(..drop_n);
        }
    }

    fn push_heading(&mut self, text: &str, level: Option<String>) {
        let clean = text.trim();
        if clean.len() < 2 {
            return;
        }
        if let Some(existing) = self
            .observed_headings
            .iter_mut()
            .find(|(h, _)| h.eq_ignore_ascii_case(clean))
        {
            if existing.1.is_none() && level.is_some() {
                existing.1 = level;
            }
            return;
        }
        self.observed_headings.push((clean.to_string(), level));
    }

    fn push_title(&mut self, text: &str) {
        let clean = text.trim();
        if clean.len() >= 3 && !self.observed_titles.iter().any(|t| t.eq_ignore_ascii_case(clean)) {
            self.observed_titles.push(clean.to_string());
        }
    }

    fn required_heading_level(goal: &str) -> Option<&'static str> {
        let low = goal.to_ascii_lowercase();
        if low.contains("<h1")
            || low.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == "h1")
        {
            return Some("h1");
        }
        if low.contains("<h2")
            || low.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == "h2")
        {
            return Some("h2");
        }
        None
    }

    fn has_matching_observed_heading(&self, goal: &str, summary: &str) -> bool {
        let low = summary.to_ascii_lowercase();
        let req_level = Self::required_heading_level(goal);
        self.observed_headings.iter().any(|(h, lvl)| {
            let level_ok = match (req_level, lvl.as_deref()) {
                (Some(req), Some(actual)) => req == actual,
                _ => true,
            };
            level_ok && low.contains(&h.to_ascii_lowercase())
        })
    }

    fn summary_mentions_observed_title(&self, summary: &str) -> Option<&str> {
        let low = summary.to_ascii_lowercase();
        self.observed_titles
            .iter()
            .map(String::as_str)
            .find(|t| t.len() >= 3 && low.contains(&t.to_ascii_lowercase()))
    }

    /// Rejects `done` summaries that claim a heading was found/written when heading evidence was
    /// missing, contradicted by a 0-match source search, wrong level, or substituted from a title.
    pub fn check_unsupported_heading_claim(&self, goal: &str, summary: &str) -> Option<String> {
        if !goal_requests_heading(goal) {
            return None;
        }
        let low = summary.to_ascii_lowercase();
        let claims_wrote_substitute = (low.contains("wrote ") || low.contains("appended "))
            && (low.contains("from the page")
                || low.contains("page title")
                || low.contains("tab title")
                || low.contains("<title>")
                || low.contains("as the heading")
                || low.contains("as heading")
                || low.contains("for the heading"))
            && !low.contains("not as the heading")
            && !low.contains("not as a heading")
            && !low.contains("did not write")
            && !low.contains("didn't write");
        if claims_wrote_substitute && !self.has_matching_observed_heading(goal, summary) {
            return Some(
                "[UNVERIFIED SUBSTITUTION]: A page/tab title or fallback is NOT observed evidence of a heading (<h1>). Report plainly what was observed (e.g. title only / 0 <h1 matches) and state that the heading could not be verified instead of writing or reporting a fallback as the heading.".into(),
            );
        }
        if summary_reports_missing_or_uncertain(summary) {
            return None;
        }
        if (low.contains("page title") || low.contains("tab title") || low.contains("<title>"))
            && low.contains("heading")
        {
            return Some(
                "[UNVERIFIED SUBSTITUTION]: A page/tab title is NOT observed evidence of a heading (<h1>). Report plainly what was observed (e.g. title only / 0 <h1 matches) and state that the heading could not be verified instead of reporting the title as the heading.".into(),
            );
        }
        if self.heading_search_zero_matches && !self.has_matching_observed_heading(goal, summary) {
            return Some(
                "[UNVERIFIED HEADING]: A heading/<h1> search returned 0 matches or no visible heading was observed. Do NOT substitute a page title or guess; state plainly that the heading was not found/verified and distinguish any observed page title from a heading.".into(),
            );
        }
        if let Some(req_level) = Self::required_heading_level(goal) {
            if !self.has_matching_observed_heading(goal, summary) {
                if let Some((h, Some(actual))) = self.observed_headings.iter().find(|(h, lvl)| {
                    low.contains(&h.to_ascii_lowercase()) && lvl.as_deref().is_some_and(|a| a != req_level)
                }) {
                    return Some(format!(
                        "[UNVERIFIED HEADING LEVEL]: Observed heading '{}' is <{actual}>, not <{req_level}>. Report plainly that no <{req_level}> match was verified instead of presenting <{actual}> as <{req_level}>.",
                        h
                    ));
                }
            }
        }
        if !self.has_matching_observed_heading(goal, summary) && !self.saw_visual_on_page {
            if let Some(title) = self.summary_mentions_observed_title(summary) {
                return Some(format!(
                    "[UNVERIFIED HEADING]: No matching `heading` node or confirmed <h1>/<h2> match was observed — '{}' was only seen as a window/page title. Check for an actual heading node/source match or report plainly that no heading was verified (do not substitute the page title).",
                    title
                ));
            }
        }
        None
    }

    /// Verifies ALL tracked literal writes in the current run against their target window readback.
    pub fn verify_all_writes(&self, snap: &UiSnapshot) -> Option<VerificationCheck> {
        if self.written_texts.is_empty() {
            return None;
        }
        let mut saw_uncertain = None;
        for w in &self.written_texts {
            if w.press_enter {
                continue;
            }
            let check = verify_written_text_for_window(snap, &w.text, w.hwnd);
            match check.state {
                VerificationState::Checking => return Some(check),
                VerificationState::Uncertain => saw_uncertain = Some(check),
                _ => {}
            }
        }
        if let Some(u) = saw_uncertain {
            Some(u)
        } else {
            Some(VerificationCheck::verified(format!(
                "Verified all {} written text segment(s) in target editor readback.",
                self.written_texts.len()
            )))
        }
    }
}

/// Verifies whether literal text written to an editor is present in the latest UIA snapshot,
/// checking target window identity and exact token boundaries for short values.
pub fn verify_written_text_outcome(snap: &UiSnapshot, expected: &str) -> VerificationCheck {
    verify_written_text_for_window(snap, expected, None)
}

pub fn verify_written_text_for_window(
    snap: &UiSnapshot,
    expected: &str,
    target_hwnd: Option<isize>,
) -> VerificationCheck {
    let want = expected.trim();
    if want.is_empty() {
        return VerificationCheck::uncertain("No expected text recorded for write verification.");
    }
    if let Some(h) = target_hwnd {
        if h != 0 && snap.window.hwnd != 0 && snap.window.hwnd != h {
            return VerificationCheck::uncertain(
                "Active window differs from the target write window; cannot verify exact written text.",
            );
        }
    }
    let mut saw_editable_readback = false;
    for node in &snap.nodes {
        if !matches!(node.role.as_str(), "edit" | "doc") {
            continue;
        }
        if let Some(val) = node.value.as_deref() {
            if contains_exact_span(val, want) {
                return VerificationCheck::verified(format!(
                    "Verified written text ({} chars) in '{}'.",
                    want.chars().count(),
                    node.name
                ));
            }
            if node.role == "edit" && (node.has_focus || !val.trim().is_empty()) {
                saw_editable_readback = true;
            }
        }
    }
    if snap.nodes.iter().any(|n| {
        matches!(n.role.as_str(), "text" | "heading") && contains_exact_span(&n.name, want)
    }) {
        return VerificationCheck::verified(format!(
            "Verified written text ({} chars) visible in UIA text.",
            want.chars().count()
        ));
    }
    if saw_editable_readback {
        VerificationCheck::checking(format!(
            "Editable field readback does not yet contain expected text ({} chars).",
            want.chars().count()
        ))
    } else {
        VerificationCheck::uncertain(
            "Target editor does not expose readable Value/AXValue to verify the exact written text.",
        )
    }
}

/// Abstraction over OS clipboard operations so `ClipboardGuard` is deterministically testable
/// without mutating the host machine's clipboard.
pub trait ClipboardOps {
    fn capture(&self) -> mochi_cursor::ClipboardSnapshot;
    fn restore(&self, snapshot: &mochi_cursor::ClipboardSnapshot) -> anyhow::Result<bool>;
    fn change_count(&self) -> Option<isize>;
}

pub struct OsClipboard;

impl ClipboardOps for OsClipboard {
    fn capture(&self) -> mochi_cursor::ClipboardSnapshot {
        mochi_cursor::clipboard_capture_snapshot()
    }

    fn restore(&self, snapshot: &mochi_cursor::ClipboardSnapshot) -> anyhow::Result<bool> {
        mochi_cursor::clipboard_restore_snapshot(snapshot)
    }

    fn change_count(&self) -> Option<isize> {
        mochi_cursor::clipboard_change_count()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardRestoreOutcome {
    Skipped,
    Restored,
    UserModified,
    Unrestorable(String),
    Failed(String),
}

/// Preserves and restores the user's clipboard when the agent transiently touches it (e.g.
/// `clipboard_write(paste:true)`, `cmd+c`, `ctrl+c`, or `snippet(copy_to_clipboard:true)`)
/// for a task that did NOT ask to leave content on the clipboard.
pub struct ClipboardGuard<O: ClipboardOps = OsClipboard> {
    preserve: bool,
    ops: O,
    saved: Option<mochi_cursor::ClipboardSnapshot>,
    baseline_change_count: Option<isize>,
    agent_change_count: Option<isize>,
    pending_async_hotkey: bool,
    restored: bool,
}

impl<O: ClipboardOps> ClipboardGuard<O> {
    pub fn new(preserve: bool, ops: O) -> Self {
        Self {
            preserve,
            ops,
            saved: None,
            baseline_change_count: None,
            agent_change_count: None,
            pending_async_hotkey: false,
            restored: false,
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.saved.is_some()
    }

    /// Updates preservation intent on mid-run task redirects (e.g. user now explicitly asks to copy).
    pub fn set_preserve(&mut self, preserve: bool) {
        self.preserve = preserve;
    }

    pub fn unrestorable_reason(&self) -> Option<&str> {
        match self.saved.as_ref()? {
            mochi_cursor::ClipboardSnapshot::Unrestorable { reason } => Some(reason.as_str()),
            _ => None,
        }
    }

    pub fn tool_mutates_clipboard(tool: &str, args: &serde_json::Value) -> bool {
        match tool {
            "clipboard_write" | "clipboard_copy_files" => true,
            "snippet" => args
                .get("copy_to_clipboard")
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
            "screenshot" => args
                .get("copy_to_clipboard")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            "hotkey" | "press" | "press_key" | "keypress" | "key" => {
                let keys = args
                    .get("keys")
                    .or_else(|| args.get("combo"))
                    .or_else(|| args.get("key"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                is_copy_or_cut_hotkey(keys)
            }
            _ => false,
        }
    }

    /// Snapshots the clipboard once right before the first agent-initiated mutation.
    /// Returns an optional note when the original clipboard format cannot be safely restored.
    pub fn before_tool(&mut self, tool: &str, args: &serde_json::Value) -> Option<String> {
        if !self.preserve || !Self::tool_mutates_clipboard(tool, args) {
            return None;
        }
        if self.saved.is_none() {
            self.baseline_change_count = self.ops.change_count();
            self.saved = Some(self.ops.capture());
        }
        if matches!(tool, "hotkey" | "press" | "press_key" | "keypress" | "key") {
            self.pending_async_hotkey = true;
        }
        self.unrestorable_reason().map(|r| {
            format!("[CLIPBOARD WARNING]: Prior clipboard could not be snapshotted ({r}); avoid overwriting it unnecessarily.")
        })
    }

    /// Records the post-action clipboard revision so concurrent user copies are never clobbered.
    pub fn after_tool(&mut self, tool: &str, args: &serde_json::Value) {
        if !self.preserve || !self.is_dirty() || !Self::tool_mutates_clipboard(tool, args) {
            return;
        }
        if let Some(count) = self.ops.change_count() {
            self.agent_change_count = Some(count);
            if matches!(tool, "hotkey" | "press" | "press_key" | "keypress" | "key") {
                if self.baseline_change_count != Some(count) {
                    self.pending_async_hotkey = false;
                }
            } else {
                self.pending_async_hotkey = false;
            }
        }
    }

    pub fn restore(&mut self) -> ClipboardRestoreOutcome {
        if self.restored || !self.preserve {
            return ClipboardRestoreOutcome::Skipped;
        }
        let Some(ref snapshot) = self.saved else {
            return ClipboardRestoreOutcome::Skipped;
        };
        self.restored = true;
        if let mochi_cursor::ClipboardSnapshot::Unrestorable { reason } = snapshot {
            return ClipboardRestoreOutcome::Unrestorable(reason.clone());
        }
        if let Some(curr) = self.ops.change_count() {
            if self.pending_async_hotkey && self.baseline_change_count == Some(curr) {
                return ClipboardRestoreOutcome::Skipped;
            }
            if let Some(after_agent) = self.agent_change_count {
                if curr != after_agent {
                    // Allow async hotkey copy finishing right after step return only when revision
                    // advanced by exactly +1 from baseline (never clobber concurrent user copies at +2).
                    let single_async_copy = self.pending_async_hotkey
                        && self
                            .baseline_change_count
                            .is_some_and(|base| after_agent == base && curr == base.saturating_add(1));
                    if !single_async_copy {
                        return ClipboardRestoreOutcome::UserModified;
                    }
                }
            }
        }
        match self.ops.restore(snapshot) {
            Ok(true) => ClipboardRestoreOutcome::Restored,
            Ok(false) => ClipboardRestoreOutcome::Unrestorable("unsupported format".into()),
            Err(e) => ClipboardRestoreOutcome::Failed(format!("{e:#}")),
        }
    }
}

impl<O: ClipboardOps> Drop for ClipboardGuard<O> {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

#[cfg(test)]
mod evidence_and_clipboard_tests {
    use super::*;
    use mochi_cursor::ClipboardSnapshot;
    use mochi_uia::{Rect, UiNode, WindowInfo};
    use serde_json::json;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Clone)]
    struct MockClipboardState {
        snap: ClipboardSnapshot,
        count: Option<isize>,
        restores: usize,
    }

    struct MockClipboard(Rc<RefCell<MockClipboardState>>);

    impl ClipboardOps for MockClipboard {
        fn capture(&self) -> ClipboardSnapshot {
            self.0.borrow().snap.clone()
        }
        fn restore(&self, snapshot: &ClipboardSnapshot) -> anyhow::Result<bool> {
            let mut st = self.0.borrow_mut();
            st.restores += 1;
            if matches!(snapshot, ClipboardSnapshot::Unrestorable { .. }) {
                return Ok(false);
            }
            st.snap = snapshot.clone();
            if let Some(c) = st.count.as_mut() {
                *c += 1;
            }
            Ok(true)
        }
        fn change_count(&self) -> Option<isize> {
            self.0.borrow().count
        }
    }

    #[test]
    fn rejects_title_substituted_for_missing_heading_after_zero_match_source_search() {
        let mut ev = RunEvidence::default();
        let mut page = UiSnapshot::default();
        page.window = WindowInfo {
            hwnd: 1,
            title: "Example Domain - Safari".into(),
            process_name: "Safari".into(),
            ..Default::default()
        };
        page.nodes.push(UiNode {
            id: "e1".into(),
            role: "doc".into(),
            value: Some("https://example.com".into()),
            ..Default::default()
        });
        ev.record_snapshot(&page);
        ev.record_tool_outcome(
            "type_text",
            &json!({"text": "<h1", "press_enter": true}),
            "Typed 3 chars + Enter",
            true,
        );
        let mut source_find = page.clone();
        source_find.window.title = "view-source:https://example.com".into();
        source_find.nodes.push(UiNode {
            id: "e2".into(),
            role: "text".into(),
            name: "0 matches".into(),
            ..Default::default()
        });
        ev.record_snapshot(&source_find);

        let goal = "Append the heading of example.com to TextEdit";
        // Claiming page title as heading MUST be rejected.
        assert!(ev
            .check_unsupported_heading_claim(goal, "Appended the heading \"Example Domain\" to TextEdit.")
            .is_some());
        assert!(ev
            .check_unsupported_heading_claim(
                goal,
                "No visible heading was found; wrote the page title \"Example Domain\" as the heading."
            )
            .is_some());
        // Honest uncertainty report MUST be allowed (and flagged uncertain by summary_reports_missing_or_uncertain).
        let honest = "Could not confirm the heading of example.com (0 matches for <h1 in source). Observed page title is \"Example Domain\", not verified as a heading.";
        assert!(ev.check_unsupported_heading_claim(goal, honest).is_none());
        assert!(summary_reports_missing_or_uncertain(honest));
    }

    #[test]
    fn allows_heading_claim_when_heading_node_or_h1_tag_was_actually_observed() {
        let mut ev = RunEvidence::default();
        let mut page = UiSnapshot::default();
        page.window.title = "Example Domain".into();
        page.nodes.push(UiNode {
            id: "e7".into(),
            role: "heading".into(),
            name: "Example Domain".into(),
            state: Some("h1".into()),
            rect: Rect { left: 20, top: 40, right: 300, bottom: 80 },
            ..Default::default()
        });
        ev.record_snapshot(&page);
        let goal = "Append the heading of example.com";
        assert!(ev
            .check_unsupported_heading_claim(goal, "Appended heading \"Example Domain\".")
            .is_none());

        // Verified literal <h1>...</h1> from read_file also qualifies as observed heading evidence.
        let mut ev_html = RunEvidence::default();
        ev_html.record_tool_outcome("read_file", &json!({}), "<html><body><h1>Example Domain</h1></body></html>", false);
        assert!(ev_html
            .check_unsupported_heading_claim(goal, "Appended heading \"Example Domain\".")
            .is_none());

        // Goal asking only for page title never triggers heading rejection.
        let ev_title = RunEvidence::default();
        assert!(ev_title
            .check_unsupported_heading_claim("Write the page title of example.com", "Wrote Example Domain.")
            .is_none());
    }

    #[test]
    fn verifies_exact_written_text_outcome_in_editable_control() {
        let mut snap = UiSnapshot::default();
        snap.nodes.push(UiNode {
            id: "e3".into(),
            role: "edit".into(),
            name: "Untitled.txt".into(),
            value: Some("336 > 300 -> 286".into()),
            has_focus: true,
            ..Default::default()
        });
        assert_eq!(verify_written_text_outcome(&snap, "286").state, VerificationState::Verified);
        assert_eq!(verify_written_text_outcome(&snap, "Example Domain").state, VerificationState::Checking);
        snap.nodes[0].value = None;
        assert_eq!(verify_written_text_outcome(&snap, "286").state, VerificationState::Uncertain);
    }

    #[test]
    fn clipboard_guard_preserves_restores_and_respects_user_copies_and_unrestorable_items() {
        assert!(is_copy_or_cut_hotkey("cmd+c"));
        assert!(is_copy_or_cut_hotkey("ctrl+x"));
        assert!(!is_copy_or_cut_hotkey("cmd+a"));
        assert!(!is_copy_or_cut_hotkey("cmd+v"));
        assert!(!goal_requests_clipboard("Append the heading of example.com to TextEdit"));
        assert!(!goal_requests_clipboard("Copy the heading into TextEdit"));
        assert!(goal_requests_clipboard("Copy the URL to my clipboard"));

        // 1. Transient whole-page Cmd+C overwrites clipboard -> guard restores original text.
        let st = Rc::new(RefCell::new(MockClipboardState {
            snap: ClipboardSnapshot::Text("user-original".into()),
            count: Some(10),
            restores: 0,
        }));
        {
            let mut guard = ClipboardGuard::new(true, MockClipboard(st.clone()));
            assert!(guard.before_tool("hotkey", &json!({"keys": "cmd+c"})).is_none());
            st.borrow_mut().snap = ClipboardSnapshot::Text("<html>all page source</html>".into());
            st.borrow_mut().count = Some(11);
            guard.after_tool("hotkey", &json!({"keys": "cmd+c"}));
            assert_eq!(guard.restore(), ClipboardRestoreOutcome::Restored);
        }
        assert_eq!(st.borrow().snap, ClipboardSnapshot::Text("user-original".into()));
        assert_eq!(st.borrow().restores, 1);

        // 2. If the user copies something new mid-run, restore MUST NOT overwrite it.
        let st2 = Rc::new(RefCell::new(MockClipboardState {
            snap: ClipboardSnapshot::Text("old".into()),
            count: Some(20),
            restores: 0,
        }));
        {
            let mut guard = ClipboardGuard::new(true, MockClipboard(st2.clone()));
            guard.before_tool("clipboard_write", &json!({"text": "temp", "paste": true}));
            st2.borrow_mut().snap = ClipboardSnapshot::Text("temp".into());
            st2.borrow_mut().count = Some(21);
            guard.after_tool("clipboard_write", &json!({"text": "temp", "paste": true}));
            // User copies something else before run ends.
            st2.borrow_mut().snap = ClipboardSnapshot::Text("user-new-copy".into());
            st2.borrow_mut().count = Some(22);
            assert_eq!(guard.restore(), ClipboardRestoreOutcome::UserModified);
        }
        assert_eq!(st2.borrow().snap, ClipboardSnapshot::Text("user-new-copy".into()));

        // 3. Unrestorable clipboard items warn instead of clobbering.
        let st3 = Rc::new(RefCell::new(MockClipboardState {
            snap: ClipboardSnapshot::Unrestorable { reason: "file items".into() },
            count: Some(30),
            restores: 0,
        }));
        {
            let mut guard = ClipboardGuard::new(true, MockClipboard(st3.clone()));
            assert!(guard
                .before_tool("hotkey", &json!({"keys": "cmd+c"}))
                .is_some_and(|w| w.contains("file items")));
            assert!(matches!(guard.restore(), ClipboardRestoreOutcome::Unrestorable(_)));
        }
        assert_eq!(st3.borrow().restores, 0);

        // 4. Explicit clipboard request skips restore.
        let st4 = Rc::new(RefCell::new(MockClipboardState {
            snap: ClipboardSnapshot::Text("before".into()),
            count: Some(40),
            restores: 0,
        }));
        {
            let mut guard = ClipboardGuard::new(false, MockClipboard(st4.clone()));
            guard.before_tool("clipboard_write", &json!({"text": "requested", "paste": false}));
            st4.borrow_mut().snap = ClipboardSnapshot::Text("requested".into());
            assert_eq!(guard.restore(), ClipboardRestoreOutcome::Skipped);
        }
        assert_eq!(st4.borrow().snap, ClipboardSnapshot::Text("requested".into()));

        // 5. Redirect into explicit clipboard goal flips preserve=false and leaves requested copy.
        let st5 = Rc::new(RefCell::new(MockClipboardState {
            snap: ClipboardSnapshot::Text("old".into()),
            count: Some(50),
            restores: 0,
        }));
        {
            let mut guard = ClipboardGuard::new(true, MockClipboard(st5.clone()));
            guard.before_tool("clipboard_write", &json!({"text": "temp", "paste": true}));
            st5.borrow_mut().snap = ClipboardSnapshot::Text("https://example.com".into());
            st5.borrow_mut().count = Some(51);
            guard.after_tool("clipboard_write", &json!({"text": "https://example.com", "paste": false}));
            guard.set_preserve(false);
            assert_eq!(guard.restore(), ClipboardRestoreOutcome::Skipped);
        }
        assert_eq!(st5.borrow().snap, ClipboardSnapshot::Text("https://example.com".into()));

        // 6. Concurrent user copy (+2 after pending async cmd+c) must NOT be clobbered.
        let st6 = Rc::new(RefCell::new(MockClipboardState {
            snap: ClipboardSnapshot::Text("orig".into()),
            count: Some(60),
            restores: 0,
        }));
        {
            let mut guard = ClipboardGuard::new(true, MockClipboard(st6.clone()));
            guard.before_tool("hotkey", &json!({"keys": "cmd+c"}));
            guard.after_tool("hotkey", &json!({"keys": "cmd+c"})); // still 60
            st6.borrow_mut().snap = ClipboardSnapshot::Text("user-newer-copy".into());
            st6.borrow_mut().count = Some(62);
            assert_eq!(guard.restore(), ClipboardRestoreOutcome::UserModified);
        }
        assert_eq!(st6.borrow().snap, ClipboardSnapshot::Text("user-newer-copy".into()));
    }

    #[test]
    fn enforces_unrelated_summaries_heading_levels_exact_tokens_and_visual_defect_clearance() {
        // Unrelated successful tasks mentioning "missing" or "uncertain" must NOT fail.
        assert!(!summary_reports_missing_or_uncertain("Fixed the missing semicolon in main.rs."));
        assert!(!summary_reports_missing_or_uncertain("Confirmed there are no missing items."));
        // Multi-byte UTF-8 before defect phrase must not panic when slicing negation window.
        assert!(summary_reports_defect("यहाँ अभी भी दिख रहा है — small gap remains."));
        assert!(!summary_reports_defect("सब ठीक है — no visible gap."));
        assert!(summary_reports_missing_or_uncertain("The requested heading is missing on the page."));
        assert!(summary_reports_missing_or_uncertain("Result remains uncertain after 0 matches."));

        // Heading substitution caught even without literal "page title" wording; h2 != h1.
        let mut ev = RunEvidence::default();
        let mut snap = UiSnapshot::default();
        snap.window.hwnd = 10;
        snap.window.title = "Example Domain - Safari".into();
        snap.nodes.push(UiNode {
            id: "h2".into(),
            role: "heading".into(),
            name: "Subhead".into(),
            state: Some("h2".into()),
            ..Default::default()
        });
        ev.record_snapshot(&snap);
        ev.record_thought("Checking whether there is no heading yet");
        assert!(!ev.heading_search_zero_matches);
        assert!(ev
            .check_unsupported_heading_claim(
                "Append the heading of example.com",
                "No visible heading; wrote \"Example Domain\" from the page."
            )
            .is_some());
        assert!(ev
            .check_unsupported_heading_claim("Read the h1 heading", "The h1 heading is Subhead.")
            .is_some());
        assert!(ev
            .check_unsupported_heading_claim("Read the h2 heading", "The h2 heading is Subhead.")
            .is_none());

        // Exact token boundary + window binding for write readback (286 must NOT match 1286).
        let mut calc = UiSnapshot::default();
        calc.window.hwnd = 22;
        calc.nodes.push(UiNode {
            id: "e1".into(),
            role: "edit".into(),
            name: "Output".into(),
            value: Some("1286".into()),
            has_focus: true,
            ..Default::default()
        });
        assert_eq!(verify_written_text_for_window(&calc, "286", Some(22)).state, VerificationState::Checking);
        calc.nodes[0].value = Some("336 - 50 = 286".into());
        assert_eq!(verify_written_text_for_window(&calc, "286", Some(22)).state, VerificationState::Verified);
        assert_eq!(verify_written_text_for_window(&calc, "286", Some(99)).state, VerificationState::Uncertain);

        // Multi-write verification catches earlier missing line.
        let mut ev_w = RunEvidence::default();
        ev_w.current_hwnd = Some(5);
        ev_w.record_tool_outcome("type_text", &json!({"text": "48*7 = 336"}), "ok", false);
        ev_w.record_tool_outcome("type_text", &json!({"text": "result: 286"}), "ok", false);
        let mut editor = UiSnapshot::default();
        editor.window.hwnd = 5;
        editor.nodes.push(UiNode {
            id: "e1".into(),
            role: "edit".into(),
            value: Some("result: 286".into()),
            has_focus: true,
            ..Default::default()
        });
        assert_eq!(ev_w.verify_all_writes(&editor).unwrap().state, VerificationState::Checking);
        editor.nodes[0].value = Some("48*7 = 336\nresult: 286".into());
        assert_eq!(ev_w.verify_all_writes(&editor).unwrap().state, VerificationState::Verified);

        // Visual defect cannot clear on the same image hash, only on a newer hash with no defect.
        let mut ev_v = RunEvidence::default();
        ev_v.note_visual_verify_frame(111);
        ev_v.record_thought("Visual inspection shows a distinct pixel gap between two elements.");
        assert!(ev_v.saw_visual_defect);
        assert!(!ev_v.try_clear_visual_defect(111, "Looks good now."));
        assert!(!ev_v.try_clear_visual_defect(222, "Small gap remains."));
        assert!(ev_v.try_clear_visual_defect(222, "Aligned with no visible gap."));

        // Reset clears stale task evidence and window switch clears last_hotkey.
        ev_v.record_tool_outcome("hotkey", &json!({"keys": "cmd+a"}), "ok", false);
        ev_v.record_tool_outcome("open_app", &json!({"app": "Safari"}), "ok", false);
        ev_v.record_tool_outcome("hotkey", &json!({"keys": "cmd+c"}), "ok", true);
        assert!(!ev_v.clipboard_whole_page_copy);
        ev_v.clear_for_new_task(None);
        assert!(!ev_v.saw_visual_defect);
        assert!(ev_v.written_texts.is_empty());
        assert!(!ev_v.heading_search_zero_matches);

        // ROI crop padding clamps to window bounds and skips near-fullscreen regions.
        let wr = Rect { left: 0, top: 40, right: 1710, bottom: 1112 };
        assert_eq!(pad_edit_bbox((400, 500, 540, 750), &wr, 50), Some((350, 450, 240, 350)));
        assert_eq!(pad_edit_bbox((50, 50, 1650, 1050), &wr, 50), None);
    }
}

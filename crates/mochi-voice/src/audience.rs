//! Route continuous microphone input before it can steer a task or trigger a local action.
//! While a task is running, both partial and final transcripts need evidence of
//! a request. Unrelated speech must never reach the interruption queue.
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric()
        || matches!(c, '\'' | '’')
        // Keep Devanagari vowel signs (matras), virama, nukta, anusvara & chandrabindu intact inside words.
        || matches!(c, '\u{0900}'..='\u{0903}' | '\u{093A}'..='\u{094F}' | '\u{0951}'..='\u{0957}' | '\u{0962}'..='\u{0963}')
}

fn words(raw: &str) -> String {
    raw.split(|c: char| !is_word_char(c))
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
        .replace('’', "'")
}

pub fn addressed(raw: &str) -> bool {
    payload(&words(raw)).is_some()
}

pub fn follow_up(raw: &str) -> bool {
    let line = words(raw);
    if !instruction(&line) {
        return false;
    }
    [
        "actually ",
        "i meant ",
        "i mean ",
        "i said ",
        "no ",
        "wait ",
        "rather ",
        "instead ",
        "also ",
        "then ",
        "and ",
        "but ",
        "with ",
        "plus ",
        "except ",
        "one more thing ",
        "make it ",
        "make that ",
        "change it ",
        "use ",
        "add ",
        "nej ",
        "jeg mente ",
        "jeg sagde ",
        "i stedet ",
        "og ",
        "også ",
        "med ",
        "brug ",
        "tilføj ",
        "gør den ",
        "gør det ",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
}

pub fn can_steer_early(raw: &str, active: bool) -> bool {
    let line = words(raw);
    if let Some(request) = payload(&line) {
        return request.split_whitespace().count() >= 2;
    }
    let eligible = if active { instruction(&line) } else { site_clause(&line).is_some() };
    eligible && !side_conversation(raw)
}

// Display an intended request even when its destination is incomplete or
// the action must wait for final speech. Never display a bystander's aside.
pub(crate) fn show_partial(raw: &str, active: bool, user_activated: bool) -> bool {
    addressed(raw) || ((active || user_activated) && instruction(&words(raw)) && !side_conversation(raw))
}

/// Check the final text independently. A rejected partial can otherwise
/// interrupt a task as soon as the recognizer finishes the same sentence.
pub(crate) fn accept_final(raw: &str, active: bool) -> bool {
    if !active {
        return !side_conversation(raw);
    }
    if addressed(raw) || mochi_core::app_command::parse(raw).is_some()
        || mochi_core::to_english(raw).is_some()
    {
        return true;
    }
    !side_conversation(raw) && instruction(&words(raw))
}

/// An unaddressed question can be a conversation in the room. During a task,
/// accept only an explicit address, command, or concrete correction.
pub(crate) fn directed_interrupt(raw: &str) -> bool {
    if addressed(raw) { return true; }
    if side_conversation(raw) || is_hindi_side_talk(raw) { return false; }
    let line = words(raw);
    if matches!(line.as_str(), "yes" | "no" | "okay" | "thanks" | "haan" | "nahi") {
        return false;
    }
    if accept_final(raw, true) { return true; }
    // Avoid treating a question marker or a noun such as "video" as intent.
    let last = line.split_whitespace().rev()
        .find(|word| !matches!(*word, "please" | "na" | "do" | "de" | "dena" | "दो"));
    matches!(last, Some("kholo" | "karo" | "chalao" | "bhejo" | "likho" | "dikhao"
        | "roko" | "ruko" | "badlo" | "samjhao" | "खोलो" | "करो" | "चलाओ"
        | "दिखाओ" | "लिखो" | "रुको" | "बदलो" | "भेजो"))
}

#[test]
fn distinguish_live_commands_from_conversation_during_work() {
    for text in ["What did he say?", "Hey Sam, open the window", "haan", "this video is great",
                 "What is the time?", "he told me to close it", "We should open Chrome"] {
        assert!(!directed_interrupt(text), "{text}");
    }
    for text in ["Hey Mochi, what time is it?", "Open Chrome", "actually make it blue",
                 "Can you please move it left?", "YouTube kholo", "इसे बंद करो", "keep going"] {
        assert!(directed_interrupt(text), "{text}");
    }
}

/// Distinguishes a real voice command or question (English, Hindi, Hinglish)
/// from ambient room chatter, TV/video dialogue, or bare filler words.
pub(crate) fn is_command_or_question(raw: &str, active: bool) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    if addressed(trimmed)
        || mochi_core::app_command::parse(trimmed).is_some()
        || mochi_core::to_english(trimmed).is_some()
        || mochi_core::steer::pointing_question(trimmed)
    {
        return true;
    }
    if side_conversation(trimmed) || is_hindi_side_talk(trimmed) {
        return false;
    }
    let line = words(trimmed);
    if active
        && matches!(
            line.as_str(),
            "yes" | "no" | "next" | "previous" | "back" | "retry" | "continue"
                | "skip" | "done" | "cancel" | "stop" | "haan" | "nahi" | "aage"
                | "peeche" | "ruko" | "रुक" | "रुको" | "आगे" | "पीछे" | "नहीं" | "हाँ"
        )
    {
        return true;
    }
    if is_chatter_filler(&line) {
        return false;
    }
    trimmed.contains('?')
        || instruction(&line)
        || is_hindi_or_hinglish_intent(&line)
        || is_english_question(&line)
}

fn is_chatter_filler(line: &str) -> bool {
    matches!(
        line,
        "" | "hi" | "hello" | "hey" | "ok" | "okay" | "yeah" | "yes" | "yep" | "yup"
            | "no" | "nah" | "hmm" | "hm" | "uh" | "um" | "oh" | "ah" | "huh"
            | "cool" | "nice" | "great" | "wow" | "bye" | "thanks" | "thank you"
            | "bro" | "dude" | "yaar" | "bhai" | "accha" | "acha" | "theek" | "thik"
            | "haan" | "han" | "hanji" | "ji" | "matlab" | "are" | "arre" | "bas"
            | "chalo" | "achha" | "sahi" | "samajh"
            | "हाँ" | "हां" | "हाँ जी" | "जी" | "अच्छा" | "ठीक" | "ठीक है" | "मतलब"
            | "अरे" | "बस" | "चलो" | "ओह" | "हम्म" | "सही है" | "अरे यार" | "भाई"
            | "यहाँ" | "वहाँ" | "वही" | "तो" | "पर" | "और" | "लेकिन"
    )
}

pub(crate) fn is_hindi_side_talk(raw: &str) -> bool {
    let line = words(raw);
    [
        "उसने कहा", "वह बोल", "वो बोल", "वे कह", "मम्मी", "पापा", "यार सुनो",
        "मैंने बोला", "मैंने कहा", "किसी ने कहा",
        "usne kaha", "usne bola", "woh bol", "wo bol", "maine kaha", "maine bola",
        "mummy", "papa", "yaar sun", "bhai sun",
    ]
    .iter()
    .any(|p| line.starts_with(p))
}

fn is_english_question(line: &str) -> bool {
    [
        "what ", "whats ", "what's ", "why ", "how ", "who ", "when ", "where ", "which ",
        "define ", "explain ", "describe ", "compare ", "translate ", "calculate ",
        "convert ", "summarize ", "is ", "are ", "can ", "could ", "would ", "will ",
        "do ", "does ", "did ", "tell ", "show ", "list ", "give ", "help ", "find ",
        "meaning of ", "difference between ",
    ]
    .iter()
    .any(|p| line.starts_with(p))
}

fn is_hindi_or_hinglish_intent(line: &str) -> bool {
    const INDIC_INTENT_MARKERS: &[&str] = &[
        // Hindi Devanagari verbs / command words
        "खोलो", "खोल", "खोलना", "बंद", "चलाओ", "चला", "रोको", "रुको", "रुक",
        "दिखाओ", "दिखा", "बताओ", "बता", "लिखो", "लिख", "बनाओ", "बना",
        "सर्च", "खोजो", "ढूंढो", "क्लिक", "दबाओ", "स्क्रॉल", "नीचे", "ऊपर",
        "कॉपी", "पेस्ट", "डिलीट", "हटाओ", "भेजो", "बदलो", "करो", "करदो",
        "समझाओ", "समझा", "पढ़ो", "पढ़", "सेव", "चुनो", "लगाओ", "हटा",
        "चेक", "स्टार्ट", "स्टॉप", "पॉज़", "रिज्यूम", "सुनो", "रिप्लाई", "जवाब",
        "मिनिमाइज़", "मैक्सिमाइज़", "फ़ोल्डर", "फ़ाइल", "ब्राउज़र", "वीडियो", "गाना",
        // Hindi Devanagari question words
        "क्या", "कैसे", "क्यों", "कौन", "कब", "कहाँ", "कहां", "कितना", "कितने",
        "कितनी", "किधर", "किसने", "किसे", "मतलब",
        // Hinglish (Romanized Hindi) verbs / question words
        "kholo", "khol", "band", "chalao", "roko", "ruko", "dikhao", "batao",
        "btao", "likho", "banao", "dhundo", "dhoondo", "dabao", "hatao", "bhejo",
        "badlo", "karo", "kardo", "samjhao", "padho", "chuno", "lagao", "suno",
        "kya", "kaise", "kyun", "kyu", "kaun", "kab", "kahan", "kaha", "kitna",
        "kitne", "kitni", "kidhar", "kisne", "matlab", "bataiye", "dijiye", "kijiye",
    ];
    line.split_whitespace()
        .any(|tok| INDIC_INTENT_MARKERS.contains(&tok))
}

fn instruction(mut line: &str) -> bool {
    // A connective only joins clauses. "And he tried..." needs to stay
    // silent, whereas "and then open the browser" has its own instruction.
    while let Some(rest) = [
        "uh ", "um ", "hey ", "ok ", "okay ", "now ", "please ", "just ",
        "and ", "also ", "then ", "but ", "one more thing ", "go ahead and ",
        "can you ", "could you ", "would you ", "will you ", "i want you to ",
        "i need you to ", "i'd like you to ", "i would like you to ",
        "hej ", "og ", "også ", "så ", "men ", "kan du ", "vil du ", "kunne du ",
        "lige ", "venligst ", "jeg vil gerne have dig til at ",
    ].iter().find_map(|prefix| line.strip_prefix(prefix)) {
        line = rest;
    }
    if imperative(line) || matches!(line, "pause" | "resume" | "continue" | "keep going"
        | "go ahead" | "undo" | "redo" | "try again" | "start over" | "skip" | "go back"
        | "faster" | "slower" | "fortsæt" | "fortryd" | "prøv igen" | "start forfra"
        | "hurtigere" | "langsommere" | "gå tilbage" | "vent" | "hold on")
    {
        return true;
    }
    if [
        "start ", "play ", "give it ", "give me ", "include ", "put ", "keep ", "pause ", "resume ", "continue ", "switch back ", "focus ",
        "navigate ", "return to ", "select ", "choose ", "enter ", "write ", "create ",
        "save ", "copy ", "paste ", "delete ", "remove ", "send ", "edit ", "read ",
        "look up ", "tell me ", "help me ", "summarize ", "explain ", "check ", "set ",
        "turn ", "run ", "use ", "add ", "make ", "change ", "replace ", "undo ",
        "skip ", "don't ", "do not ", "why did you ", "what are you doing",
        "åbn ", "åbne ", "luk ", "lukke ", "skift ", "skifte ", "gå til ", "flyt ",
        "flytte ", "tryk ", "trykke ", "klik ", "klikke ", "rul ", "søg ", "søge ",
        "vis ", "vise ", "skriv ", "skrive ", "vælg ", "brug ", "bruge ", "gør ",
        "gøre ", "lav ", "lave ", "tilføj ", "tilføje ", "ændr ", "ændre ", "spil ",
        "afspil ", "sæt ", "slet ", "gem ", "fortsæt ", "hvad laver du",
    ].iter().any(|prefix| line.starts_with(prefix)) {
        return true;
    }

    // An explicitly marked correction or constraint can have a bare noun,
    // number or color as its entire payload. Exclude reports and reactions.
    let Some(rest) = [
        "actually ", "i meant ", "i mean ", "i said ", "no ", "wait ", "rather ",
        "instead ", "with ", "plus ", "except ", "not the ", "nej ", "vent ",
        "jeg mente ", "jeg sagde ", "i stedet ", "med ", "uden ", "det skal være ",
    ].iter().find_map(|prefix| line.strip_prefix(prefix)) else {
        return false;
    };
    let rest = ["i meant ", "i said ", "i mean ", "jeg mente ", "jeg sagde "]
        .iter().find_map(|prefix| rest.strip_prefix(prefix)).unwrap_or(rest);
    let first = rest.split_whitespace().next().unwrap_or("");
    !matches!(first, "" | "he" | "she" | "they" | "we" | "i" | "him" | "her" | "them"
        | "it's" | "that's" | "it" | "what" | "why" | "how" | "han" | "hun" | "de"
        | "vi" | "jeg" | "ham" | "hende" | "hvad" | "hvorfor" | "hvordan")
        && !matches!(rest, "the" | "a" | "an" | "uh" | "um" | "den" | "det" | "en" | "et")
        && !["this is ", "that is ", "det er ", "den er "].iter().any(|p| rest.starts_with(p))
}

fn imperative(line: &str) -> bool {
    [
        "open ", "launch ", "switch ", "go to ", "search ", "find ", "show ", "close ", "click ",
        "scroll ", "move ", "resize ", "draw ", "type ", "press ",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
}

/// A clear imperative can stream the first planned action. Ambiguous speech
/// waits for the full audience decision, even during a conversation.
pub fn direct_request(raw: &str) -> bool {
    imperative(&words(raw)) && !side_conversation(raw)
}

// Two-word, fixed destinations only. In particular, "Open YouTube" alone
// may still become "Open YouTube Music". Never stream the search terms.
fn site_clause(line: &str) -> Option<&str> {
    let (head, rest) = line.split_once(" and").or_else(|| line.split_once(" then"))?;
    if !matches!(head, "open youtube" | "launch youtube" | "open github" | "launch github") {
        return None;
    }
    if rest.is_empty() {
        return Some(head);
    }
    let tail = rest.strip_prefix(' ')?;
    let tail = tail.strip_prefix("then ").unwrap_or(tail);
    matches!(tail.split_whitespace().next(), Some("search" | "find" | "show")).then_some(head)
}

/// Require agreement across distinct recognizer updates and an explicit
/// clause break. Only the first clause may be dispatched before finalization.
pub(crate) fn navigation_head(previous: &str, current: &str, user_activated: bool) -> Option<String> {
    if current.contains(['-', '+']) || previous.contains(['-', '+']) {
        return None; // Never normalize a relative workspace number to an absolute one.
    }
    let line = words(current);
    let before = words(previous);
    if let Some(head) = site_clause(&line) {
        return (user_activated && can_steer_early(current, false) && direct_request(previous) && before != line
            && (before == head || site_clause(&before) == Some(head)))
            .then(|| head.to_string());
    }
    let (head, next) = line.split_once(" and ").or_else(|| line.split_once(" then "))?;
    let next = next.strip_prefix("then ").unwrap_or(next);
    if !imperative(next) || !direct_request(current)
        || !["switch to workspace ", "go to workspace "].iter().any(|p| head.starts_with(p))
    {
        return None;
    }
    let old_tail = before.strip_prefix(head)?;
    if !matches!(old_tail.split_whitespace().next(), None | Some("and" | "then")) {
        return None;
    }
    Some(head.to_string())
}

fn payload(clean: &str) -> Option<&str> {
    let mut rest = clean;
    while let Some(tail) = ["uh ", "um ", "hey ", "ok ", "okay ", "hi ", "hello ", "yo ", "hej "]
        .iter()
        .find_map(|prefix| rest.strip_prefix(prefix))
    {
        rest = tail;
    }
    ["mochi", "opentalk", "dive"]
        .iter()
        .find_map(|name| {
            let tail = rest.strip_prefix(name)?;
            if tail.is_empty() {
                Some("")
            } else {
                tail.strip_prefix(' ')
            }
        })
}

pub fn side_conversation(raw: &str) -> bool {
    if addressed(raw) {
        return false;
    }
    let text = words(raw);
    let mut line = text.as_str();
    while let Some(tail) = [
        "uh ",
        "um ",
        "yeah ",
        "well ",
        "so ",
        "like ",
        "and ",
        "but ",
        "then ",
        "actually ",
        "also ",
        "no ",
        "wait ",
        "okay ",
        "ok ",
        "og ",
        "så ",
        "men ",
        "nej ",
        "også ",
    ]
    .iter()
    .find_map(|prefix| line.strip_prefix(prefix))
    {
        line = tail;
    }
    // A report, quotation, or a request directed at another person can
    // contain a perfectly valid desktop command.
    let starts = |prefix: &str| {
        line == prefix
            || line
                .strip_prefix(prefix)
                .is_some_and(|s| s.starts_with(' '))
    };
    if [
        "i was saying",
        "i told",
        "he said",
        "she said",
        "they said",
        "he told",
        "she told",
        "they told",
        "he",
        "she",
        "they",
        "han",
        "hun",
        "de sagde",
        "jeg fortalte",
        "we were",
        "i'm talking to",
        "i am talking to",
        "are you coming",
        "how was your",
        "how are you doing",
        "what are you doing tonight",
        "see you",
        "i'll call",
        "call you back",
        "nice to meet you",
        "talk to you",
        "pass me",
        "can you pass me",
        "can you hear me on the call",
        "mom",
        "mum",
        "dad",
        "honey",
        "babe",
        "bro",
        "dude",
    ]
    .iter()
    .any(|s| starts(s))
    {
        return true;
    }
    if follow_up(raw) {
        return false;
    }
    // Do not mistake a noun in dictated text or a search string for an addressee.
    let Some((first, rest)) = line.split_once(' ') else {
        return false;
    };
    let other = if matches!(first, "hey" | "hi" | "hello") {
        rest
    } else if raw.split_once(',').is_some_and(|(s, _)| words(s) == first)
        && !matches!(
            first,
            "okay"
                | "ok"
                | "please"
                | "actually"
                | "now"
                | "wait"
                | "no"
                | "yes"
                | "then"
                | "next"
                | "first"
                | "instead"
                | "sure"
                | "nej"
                | "vent"
                | "og"
                | "også"
                | "med"
        )
    {
        line
    } else {
        return false;
    };
    let name = other.split_whitespace().next().unwrap_or("");
    !matches!(
        name,
        "can"
            | "could"
            | "would"
            | "will"
            | "please"
            | "what"
            | "how"
            | "why"
            | "where"
            | "when"
            | "who"
            | "is"
            | "do"
            | "show"
            | "open"
            | "go"
            | "find"
            | "play"
            | "switch"
            | "close"
            | "start"
            | "stop"
            | "click"
            | "type"
            | "search"
            | "move"
            | "resize"
            | "launch"
            | "tell"
            | "help"
            | "set"
            | "turn"
            | "write"
            | "read"
            | "explain"
            | "take"
            | "scroll"
            | "kan"
            | "vil"
            | "kunne"
            | "åbn"
            | "skift"
            | "flyt"
    )
}

#[test]
fn distinguishes_hindi_hinglish_english_commands_from_background_chatter() {
    // Real commands & questions pass.
    assert!(is_command_or_question("यूट्यूब खोलो और गाना चलाओ", false));
    assert!(is_command_or_question("ऑटोमेटा क्या होता है", false));
    assert!(is_command_or_question("browser kholo", false));
    assert!(is_command_or_question("bhai youtube kholo", false) || is_command_or_question("youtube kholo", false));
    assert!(is_command_or_question("Open Chrome and search Rust", false));
    assert!(is_command_or_question("What is recursion?", false));
    assert!(is_command_or_question("Mochi, pause", false));

    // Ambient chatter, fillers & third-person side talk are blocked.
    assert!(!is_command_or_question("अच्छा", false));
    assert!(!is_command_or_question("हाँ ठीक है", false));
    assert!(!is_command_or_question("मतलब", false));
    assert!(!is_command_or_question("अरे यार", false));
    assert!(!is_command_or_question("उसने कहा कल मिलेंगे", false));
    assert!(!is_command_or_question("he said wait for me", false));
    assert!(!is_command_or_question("yeah okay nice", false));
    assert!(!is_command_or_question("usne bola kholo darwaza", false));
    // Short confirmation allowed only during an active task.
    assert!(!is_command_or_question("हाँ", false));
    assert!(is_command_or_question("हाँ", true));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_sites_require_distinct_matching_updates_and_a_boundary() {
        let boundary = "Open YouTube and";
        let full = "Open YouTube and search for cats";
        for active in [false, true] {
            assert!(can_steer_early(boundary, active));
            assert!(can_steer_early(full, active));
            assert!(!can_steer_early("I told him to open YouTube", active));
            assert!(!show_partial("Hey Sam, open YouTube", active, true));
        }
        assert_eq!(navigation_head(boundary, full, true).as_deref(), Some("open youtube"));
        assert_eq!(navigation_head("Launch GitHub", "Launch GitHub then find a project", true)
            .as_deref(), Some("launch github"));
        for prev in ["", "Open GitHub", "Open YouTube Music", boundary, "I told him to open YouTube"] {
            assert!(navigation_head(prev, boundary, true).is_none(), "{prev}");
        }
        for text in ["Open YouTube", "Open YouTube Studio and", "Open YouTube and actually no",
            "Open YouTube and then delete a video", "Open Docs and", "Open YouTube and send it",
            "Buy a subscription and", "Open a link and", "Open YouTube or GitHub"]
        {
            assert!(!can_steer_early(text, false), "{text}");
            assert!(navigation_head("Open YouTube", text, true).is_none(), "{text}");
        }
    }

    #[test]
    fn early_navigation_needs_stability_and_a_real_next_clause() {
        let prior = "Go to workspace two.";
        let next = "Go to workspace two and open Firefox";
        assert_eq!(navigation_head(prior, next, false).as_deref(), Some("go to workspace two"));
        assert!(navigation_head("Go to workspace three", next, true).is_none());
        assert!(navigation_head("Go to workspace twenty", next, true).is_none());
        assert!(navigation_head("Go to workspace -2", "Go to workspace -2 and open mail", true).is_none());
        for text in ["Go to workspace two", "Go to workspace two and", "Go to workspace two or four",
            "Go to workspace two and actually no", "I told him to go to workspace two and open mail",
            "Switch to next workspace and open mail", "Move this window to workspace two and open mail"]
        {
            assert!(navigation_head(prior, text, true).is_none(), "{text}");
        }
    }

    #[test]
    fn reactions_and_fragments_do_not_preempt_active_work() {
        for text in [
            "The Orden", "the other thing", "on the", "what the fuck is it doing?",
            "Hvad fanden laver den?", "hvorfor gør den det", "det ser sjovt ud",
            "And he tried to open a terminal", "and he", "and then she asked me",
            "And I think that looks better", "Also, the other guy agreed", "Og hun åbnede den",
            "Actually this is funny", "No, I don't think so", "With him", "and then please",
            "Can you believe it?", "Please pass me the salt", "Can you grab my bag?",
        ] {
            assert!(!can_steer_early(text, true), "partial: {text}");
            assert!(!accept_final(text, true), "final: {text}");
            assert!(!follow_up(text), "follow-up: {text}");
        }
        assert!(accept_final("What is that on the screen?", false));
    }

    #[test]
    fn keep_natural_corrections_commands_and_explicit_addresses() {
        for text in [
            "Okay, I want you to go to workspace two", "Can you please move it to the left?",
            "Actually make it green", "No, I meant three", "And then open a terminal",
            "Also, add a title", "With two rows", "Keep going", "Nej, jeg mente tre",
            "Jeg sagde blå", "Og tilføj en overskrift", "Kan du lige åbne Firefox?",
            "Skift til skrivebord to", "Hej Mochi, hvad sker der?", "Hey Mochi, what's that?",
        ] {
            assert!(can_steer_early(text, true), "partial: {text}");
            assert!(accept_final(text, true), "final: {text}");
        }
        for text in ["Открой браузер", "افتح المتصفح", "Tunggu sebentar", "Hide the notch", "Fortsæt"] {
            assert!(accept_final(text, true), "{text}");
        }
    }

    #[test]
    fn speech_routing() {
        for s in [
            "Hey Sam, open the window",
            "I told him to click send",
            "And I told him to open mail",
            "No, Mom, can you pass me the salt?",
            "Actually, he said close it",
            "Sarah, could you open Firefox?",
            "Yeah, she said close it",
            "Can you pass me the salt?",
            "Dad, look at that",
        ] {
            assert!(side_conversation(s), "{s}");
            assert!(!can_steer_early(s, true), "{s}");
        }
        for s in [
            "Can you open Firefox?",
            "Open a terminal",
            "Hey, what time is it?",
            "Type 'hey Sam, please call'",
            "Hey Mochi",
            "Okay, close it",
            "Switch to workspace three",
            "Hey Mochi, help",
            "Search for she said",
            "Go back",
        ] {
            assert!(!side_conversation(s), "{s}");
        }
        for text in [
            "Actually, make it blue",
            "I said red",
            "Also, open mail",
            "and add a header",
            "Also, give it a roof",
            "No, the second one",
            "With, uh, two tabs",
            "Open the first link",
        ] {
            assert!(can_steer_early(text, true), "{text}");
        }
        assert!(!can_steer_early("I told him to open mail", true));
        assert!(direct_request("Draw me a two-story house."));
        assert!(!direct_request("Could you grab my bag?"));
        assert!(!direct_request("I told him to scroll down."));
        assert!(addressed("Uh, hey Mochi!"));
        assert!(!addressed("We talked about Mochi"));
        assert!(!can_steer_early("Okay, Mochi. Star.", true));
        assert!(!can_steer_early("Hey Mochi, stop", true));
        assert!(!can_steer_early("Open the first link", false));
        assert!(can_steer_early("Hey Mochi, open Firefox", false));
    }
}

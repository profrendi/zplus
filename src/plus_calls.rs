//! ZFPlus: "Disable calls", WA Web Plus's privacy switch that keeps calls off
//! WhatsApp on the computer.
//!
//! While it is on (`PlusSettings::no_calls`) the chat header offers no call
//! buttons, nothing is placed or joined from here, and an incoming call rings
//! on the phone only: the worker keeps it as ZapFast keeps a group call it
//! cannot join (`backend/worker/calls/plus_calls.rs`), so WhatsApp hears
//! nothing back and the phone keeps ringing, and the window shows a
//! notification saying who is calling. Nothing runs while it is off.

use crate::i18n::{Locale, gettext};
use crate::model::ChatKind;

/// What a refused call button says.
pub fn off_text(locale: Locale) -> String {
    gettext(
        locale,
        "Calls are off on this computer (Settings > Enhancements > Disable calls).",
    )
    .into_owned()
}

/// The words for a call ringing on the phone only while calls are off here,
/// or `None` for ZapFast's own words (a group call it cannot join yet).
/// `roster` is whether the call carries a group roster.
pub fn phone_only_text(
    locale: Locale,
    chat: &str,
    roster: bool,
    caller: &str,
    group_title: impl FnOnce() -> String,
) -> Option<String> {
    words(
        locale,
        chat,
        roster,
        caller,
        group_title,
        crate::plus::get().no_calls(),
    )
}

fn words(
    locale: Locale,
    chat: &str,
    roster: bool,
    caller: &str,
    group_title: impl FnOnce() -> String,
    calls_off: bool,
) -> Option<String> {
    if roster && !calls_off {
        return None;
    }
    let text = match ChatKind::from_id(chat) {
        ChatKind::Group => gettext(
            locale,
            "{caller} is calling {group}. Calls are off on this computer: answer on your phone.",
        )
        .replace("{group}", &group_title()),
        _ if roster => gettext(
            locale,
            "{caller} is calling you and others. Calls are off on this computer: answer on your phone.",
        )
        .into_owned(),
        _ => gettext(
            locale,
            "{caller} is calling you. Calls are off on this computer: answer on your phone.",
        )
        .into_owned(),
    };
    Some(text.replace("{caller}", caller))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_needs_the_privacy_group() {
        let mut settings = crate::plus::PlusSettings {
            disable_calls: true,
            ..Default::default()
        };
        assert!(settings.no_calls());
        settings.privacy_tricks = false;
        assert!(!settings.no_calls());
        assert!(!crate::plus::PlusSettings::default().no_calls());
    }

    #[test]
    fn old_settings_keep_calls_on() {
        let settings: crate::plus::PlusSettings = serde_json::from_str("{}").unwrap();
        assert!(!settings.disable_calls);
    }

    #[test]
    fn a_persons_call_names_only_them() {
        let text = words(
            Locale::default(),
            "15550001@s.whatsapp.net",
            false,
            "Ada",
            || unreachable!(),
            true,
        )
        .unwrap();
        assert!(text.starts_with("Ada is calling you."), "{text}");
    }

    #[test]
    fn a_group_call_keeps_zapfasts_words_while_calls_are_on() {
        let group = |off| {
            words(
                Locale::default(),
                "1203630@g.us",
                true,
                "Ada",
                || "Team".into(),
                off,
            )
        };
        assert!(group(false).is_none());
        let text = group(true).unwrap();
        assert!(text.starts_with("Ada is calling Team."), "{text}");
    }
}

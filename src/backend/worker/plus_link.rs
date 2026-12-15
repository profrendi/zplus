//! ZFPlus: why WhatsApp ended a link, and connecting again at once.

use std::sync::Arc;

use whatsapp_rust::Client;

/// Why WhatsApp ended a link: a line for the log and one for the window.
pub(super) struct LogoutCause {
    pub(super) log: String,
    /// WhatsApp's own explanation, shown as it wrote it.
    pub(super) explained: Option<String>,
    /// Ours, to translate, when WhatsApp gave none.
    pub(super) fallback: &'static str,
}

impl LogoutCause {
    /// What the window says, untranslated.
    #[cfg(test)]
    pub(super) fn shown(&self) -> String {
        self.explained
            .clone()
            .unwrap_or_else(|| self.fallback.to_owned())
    }
}

/// Reads a logout's reason and the stanza behind it. The log line names the
/// reason, whether it came while connecting, the stanza's tag, its `code`,
/// and each child's tag and `type` (such as `conflict type=device_removed`):
/// enough to tell a removal from the phone from a server-side logout, and
/// nothing private. WhatsApp's own explanation, when it sent one, is shown.
pub(super) fn logout_cause(
    logged_out: &whatsapp_rust::wacore::types::events::LoggedOut,
) -> LogoutCause {
    let mut stanza = String::new();
    let mut conflict = None;
    if let Some(raw) = &logged_out.raw {
        stanza.push_str(&raw.tag);
        if let Some(code) = raw.attrs().optional_string("code") {
            stanza.push_str(&format!(" code={code}"));
        }
        for child in raw.children().unwrap_or_default() {
            stanza.push_str(&format!(" <{}", child.tag));
            if let Some(kind) = child.attrs().optional_string("type") {
                stanza.push_str(&format!(" type={kind}"));
                if child.tag == "conflict" {
                    conflict = Some(kind.into_owned());
                }
            }
            stanza.push('>');
        }
    } else {
        stanza.push_str("none");
    }
    let log = format!(
        "reason {:?}, while connecting {}, stanza {stanza}",
        logged_out.reason, logged_out.on_connect
    );
    use whatsapp_rust::wacore::types::events::ConnectFailureReason as Reason;
    let explained = logged_out.logout_message.as_ref().and_then(|message| {
        let text = [message.header.as_deref(), message.subtext.as_deref()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(": ");
        (!text.is_empty()).then_some(text)
    });
    let fallback = match (conflict.as_deref(), &logged_out.reason) {
        (Some("device_removed"), _) => {
            "WhatsApp removed this device from Linked devices (from the phone, or by WhatsApp itself)"
        }
        (Some("replaced"), _) => "Another copy signed in as this device and replaced it",
        (_, Reason::AccountLocked) => "WhatsApp locked this account",
        (_, Reason::TempBanned) => "WhatsApp has temporarily banned this account",
        (_, Reason::ClientOutdated) => "WhatsApp says this version is too old",
        _ => "WhatsApp ended this device's session",
    };
    LogoutCause {
        log,
        explained,
        fallback,
    }
}

/// Connects `client` now, without waiting out the library's backoff.
///
/// `reconnect_immediately` drops a live socket and skips the wait that would
/// follow, but a client already between attempts has no socket to drop: it
/// sleeps out its backoff, up to 15 minutes, whatever is asked of it. A pause
/// ends that sleep and a resume connects at once with the backoff reset, so
/// that is what a waiting client gets.
pub(super) async fn connect_now(client: Arc<Client>) {
    if client.is_socket_connected() {
        client.reconnect_immediately().await;
    } else if !client.is_paused() {
        client.pause().await;
        client.resume();
    }
}

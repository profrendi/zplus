//! ZFPlus: the worker's side of "Disable calls" (`crate::plus_calls`).
//!
//! With calls off on this computer, an offer is kept as a call ringing on the
//! phone only, as ZapFast keeps a group call it cannot join: nothing goes back
//! to WhatsApp, so the phone keeps ringing, and the window only says who is
//! calling. Nothing is placed from here either.

use super::*;

impl Worker {
    /// Lets an offer ring on the phone alone, a person's call as a group's.
    pub(super) fn plus_ring_on_phone_only(&mut self, incoming: &IncomingCall, group: bool) {
        if group {
            self.ring_on_phone_only(incoming);
            return;
        }
        let chat = self.offer_chat(incoming, false);
        if !rings_in(&chat, false) {
            log::warn!("[CALL] ignored an offer from a chat that cannot be called");
            return;
        }
        let video = calls::offer_is_video(&incoming.action);
        let call = Call::ringing(chat, Box::new(incoming.clone()), video);
        crate::plus_info!(
            target: "plus:calls",
            "a call rings on the phone only, calls are off here call_id={}",
            call.call_id()
        );
        let update = self.canonical_call(call.update());
        if self.phone_only_calls.len() >= MAX_PHONE_ONLY_CALLS {
            self.phone_only_calls.remove(0);
        }
        self.phone_only_calls.push(call);
        self.emit(Event::PhoneOnlyCall(Box::new(update)));
    }

    /// Answers a call the window asked to place, or a call link to join, as
    /// not placed while calls are off here. The window refuses first; the
    /// worker is the boundary all the same. Returns whether it refused.
    pub(super) fn plus_refuse_placing(&mut self, placing: CallUpdate) -> bool {
        if !crate::plus::get().no_calls() {
            return false;
        }
        crate::plus_warn!(target: "plus:calls", "not placing a call: calls are off here");
        self.emit_call(placing.not_placed());
        true
    }
}

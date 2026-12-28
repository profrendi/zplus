//! ZFPlus: the photo editor's place in the window: the picture open in it,
//! what waits on the worker, and where each edited picture came from. Apart
//! from ZapFast's own editor, whose state stays in [`App`].

use std::collections::HashMap;

use super::{App, AttachmentId, Pending, Staged};
use crate::backend::Command;
use crate::model::{Action, PictureSource};
use crate::plus_picture::{
    EditorAction, PictureAnswer, PictureEdit, PictureOrigin, PictureRequest, StampImage,
};

/// The photo editor, open or not.
#[derive(Default)]
pub struct Editor {
    /// The staged picture being edited, over the whole window.
    pub edit: Option<PictureEdit>,
    /// The attachment whose size is being read before the editor can open.
    pub inspecting: Option<AttachmentId>,
    /// Whether the control that asked for the editor follows focus, noted as
    /// it was asked: a file opens it frames later, once its size is read.
    pub followed: Option<bool>,
    /// The origins of edits still being written, by the attachment they
    /// replace, so two in flight cannot swap theirs.
    pub applying: HashMap<AttachmentId, PictureOrigin>,
    /// Where each edited picture came from, so editing it again starts from
    /// the original, with everything drawn on it still its own object.
    pub origins: HashMap<AttachmentId, PictureOrigin>,
    /// Edits that could not be written. They wait to be tried again or
    /// cancelled, and the picture without them is not sent meanwhile.
    pub unsaved: HashMap<AttachmentId, PictureOrigin>,
    /// An edit asked for while the last one was still being written.
    reopen: Option<AttachmentId>,
    /// A pasted picture's pixels once an edited file took its place, by the
    /// buffer they came from.
    pub texture: Option<(usize, egui::TextureHandle)>,
}

impl Editor {
    /// Forgets attachments that are no longer staged anywhere.
    pub(super) fn keep(&mut self, live: &[AttachmentId]) {
        self.origins.retain(|id, _| live.contains(id));
        self.applying.retain(|id, _| live.contains(id));
        self.unsaved.retain(|id, _| live.contains(id));
        self.reopen = self.reopen.filter(|id| live.contains(id));
    }
}

impl App {
    /// Does what the editor, or a button that opens it, asked.
    pub(super) fn plus_editor_action(&mut self, action: EditorAction, ctx: &egui::Context) {
        match action {
            EditorAction::Open(target) => self.plus_edit_picture(target, ctx),
            EditorAction::Apply => {
                if let Some(mut edit) = self.plus_editor.edit.take() {
                    // Text still being typed goes on the picture too.
                    edit.commit_writing();
                    let target = edit.target;
                    let origin = edit.into_origin();
                    // Held against the attachment until the file lands, so a
                    // second edit started meanwhile cannot take its origin.
                    self.plus_editor.unsaved.remove(&target);
                    self.plus_editor.applying.insert(target, origin.clone());
                    self.backend
                        .send(Command::PlusPicture(PictureRequest::Apply {
                            target,
                            origin,
                        }));
                }
            }
            EditorAction::Cancel => {
                if let Some(edit) = self.plus_editor.edit.take() {
                    self.plus_editor.unsaved.remove(&edit.target);
                }
                self.plus_editor.inspecting = None;
                self.plus_editor.reopen = None;
            }
            EditorAction::LoadStamps => {
                if self.stickers.is_empty() && self.stickers_saved.is_empty() {
                    self.stickers_pending = true;
                }
                self.backend.send(Command::RecentStickers);
                if self.gif_results.is_empty() && !self.gif_pending {
                    self.actions.push(Action::SearchGifs(String::new()));
                }
            }
        }
    }

    /// Opens the editor on a staged picture: at once on a pasted one or one
    /// edited before, and on a file once its size is read.
    fn plus_edit_picture(&mut self, target: AttachmentId, ctx: &egui::Context) {
        // Whatever was being waited for is not what is wanted now.
        self.plus_editor.inspecting = None;
        self.plus_editor.reopen = None;
        self.plus_editor.followed = Some(crate::ui::overlay::followed(ctx));
        if self.plus_editor.applying.contains_key(&target) {
            // The last edit is still being written; it opens on that one.
            self.plus_editor.reopen = Some(target);
            return;
        }
        // An edit that could not be written, or the original with everything
        // drawn on it, so editing again never stacks another lossy pass.
        if let Some(origin) = self
            .plus_editor
            .unsaved
            .get(&target)
            .or_else(|| self.plus_editor.origins.get(&target))
            .cloned()
        {
            self.plus_editor.edit = Some(PictureEdit::reopened(target, origin));
            return;
        }
        let Some(at) = self.staged_at(target) else {
            return;
        };
        match &self.pending[at].item {
            Pending::Picture {
                width,
                height,
                rgba,
                ..
            } => {
                self.plus_editor.edit = Some(PictureEdit::new(
                    target,
                    PictureSource::Pasted(rgba.clone()),
                    *width as u32,
                    *height as u32,
                ));
            }
            Pending::File(path) if Pending::is_picture_file(path) => {
                let path = path.clone();
                self.plus_editor.inspecting = Some(target);
                self.backend
                    .send(Command::PlusPicture(PictureRequest::Inspect {
                        target,
                        path,
                    }));
            }
            Pending::File(_) | Pending::Document(_) => {}
        }
    }

    /// Takes what the worker found or wrote for the editor.
    pub(crate) fn plus_picture_answer(&mut self, answer: PictureAnswer) {
        match answer {
            PictureAnswer::Inspected { target, result } => {
                // Only the picture still being waited for may open the
                // editor: anything else was cancelled or overtaken.
                if self.plus_editor.inspecting != Some(target) {
                    return;
                }
                self.plus_editor.inspecting = None;
                match result {
                    Ok((width, height)) => {
                        // Found by name: another attachment may have gone.
                        if let Some(at) = self.staged_at(target)
                            && let Pending::File(path) = &self.pending[at].item
                        {
                            self.plus_editor.edit = Some(PictureEdit::new(
                                target,
                                PictureSource::File(path.clone()),
                                width,
                                height,
                            ));
                        }
                    }
                    Err(error) => self.toast_error(error),
                }
            }
            PictureAnswer::Edited { target, result } => {
                // An editor open here belongs to another picture, since
                // keeping an edit closes its own.
                let kept = self.plus_editor.applying.remove(&target);
                let asked = self
                    .plus_editor
                    .reopen
                    .take_if(|id| *id == target)
                    .is_some();
                let reopen = match result {
                    // One waiting in another chat's or account's draft is
                    // replaced too: left as it was, it would go out without
                    // what was pixelated.
                    Ok(path) => match self.plus_staged_anywhere(target) {
                        Some(staged) => {
                            staged.item = Pending::File(path);
                            staged.preview = None;
                            if let Some(origin) = &kept {
                                self.plus_editor.origins.insert(target, origin.clone());
                            }
                            kept.filter(|_| asked)
                        }
                        None => None,
                    },
                    Err(error) => {
                        self.toast_error(error);
                        if let Some(origin) = &kept
                            && self.plus_staged_anywhere(target).is_some()
                        {
                            self.plus_editor.unsaved.insert(target, origin.clone());
                        }
                        kept
                    }
                };
                if let Some(origin) = reopen
                    && self.plus_editor.edit.is_none()
                    && self.plus_editor.inspecting.is_none()
                    && self.staged_at(target).is_some()
                {
                    self.plus_editor.edit = Some(PictureEdit::reopened(target, origin));
                }
            }
        }
    }

    /// A staged attachment by name, in the composer or parked with the draft
    /// of any chat in any account.
    fn plus_staged_anywhere(&mut self, id: AttachmentId) -> Option<&mut Staged> {
        let parked = self
            .accounts
            .iter_mut()
            .flat_map(|account| account.attachment_drafts.values_mut())
            .flat_map(|draft| &mut draft.pending);
        self.pending
            .iter_mut()
            .chain(parked)
            .find(|staged| staged.id == id)
    }

    /// Why what is staged cannot go out yet: until an edit is written, what
    /// is staged is the picture without it, so a name just pixelated would
    /// go out readable.
    pub(super) fn plus_picture_unfinished(&self) -> Option<&'static str> {
        let any = |edits: &HashMap<AttachmentId, PictureOrigin>| {
            self.pending
                .iter()
                .any(|staged| edits.contains_key(&staged.id))
        };
        if any(&self.plus_editor.applying) {
            Some("Not sent: the edited picture is still being saved. Try again in a moment.")
        } else if any(&self.plus_editor.unsaved) {
            Some(
                "Not sent: the changes to a picture could not be saved. Edit it again to save or discard them.",
            )
        } else {
            None
        }
    }

    /// While the editor is open, a pasted picture goes into the photo, into a
    /// picked grid box or free to move, instead of the composer.
    pub(super) fn plus_paste_in_editor(
        &mut self,
        width: usize,
        height: usize,
        rgba: Vec<u8>,
    ) -> Result<(), Vec<u8>> {
        let Some(edit) = self.plus_editor.edit.as_mut() else {
            return Err(rgba);
        };
        edit.commit_writing();
        edit.insert_picture(StampImage {
            width: width as u32,
            height: height as u32,
            rgba,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::AttachmentDraft;
    use crate::backend::{Backend, Event};
    use crate::paths::AppDirs;
    use crate::settings::Settings;

    /// An app with a recording worker, and one staged picture file.
    fn editing(
        root: &std::path::Path,
    ) -> (
        App,
        tokio::sync::mpsc::UnboundedReceiver<Command>,
        AttachmentId,
    ) {
        let (backend, commands, _) = Backend::recording_with_events();
        let mut app = App::headless(AppDirs::under(root), Settings::default()).0;
        app.account_mut().backend = backend;
        let target = app.stage(Pending::File("/fixture/one.png".into()));
        (app, commands, target)
    }

    fn open(app: &mut App, target: AttachmentId) {
        app.apply(
            Action::PlusEditor(EditorAction::Open(target)),
            &egui::Context::default(),
        );
    }

    fn keep(app: &mut App) {
        app.apply(
            Action::PlusEditor(EditorAction::Apply),
            &egui::Context::default(),
        );
    }

    fn answer(app: &mut App, answer: PictureAnswer) {
        app.apply_backend_event(Event::PlusPicture(answer), true);
    }

    /// The editor opens on a file once its size is read, only while that
    /// answer is still wanted, and never lands on another picture.
    #[test]
    fn a_size_opens_the_editor_only_while_it_is_waited_for() {
        let root = tempfile::tempdir().unwrap();
        let (mut app, mut commands, target) = editing(root.path());
        open(&mut app, target);
        assert!(matches!(
            commands.try_recv(),
            Ok(Command::PlusPicture(PictureRequest::Inspect { target: asked, .. })) if asked == target
        ));
        let read = || PictureAnswer::Inspected {
            target,
            result: Ok((8, 6)),
        };
        answer(&mut app, read());
        assert!(app.plus_editor.edit.is_some());
        app.apply(
            Action::PlusEditor(EditorAction::Cancel),
            &egui::Context::default(),
        );
        answer(&mut app, read());
        assert!(app.plus_editor.edit.is_none(), "cancelled, it stays closed");
    }

    /// Until an edit is written the picture without it does not go out; it
    /// lands also on a draft waiting in another chat; and one edited again
    /// meanwhile opens on what was kept.
    #[test]
    fn a_kept_edit_lands_wherever_its_picture_waits() {
        let root = tempfile::tempdir().unwrap();
        let (mut app, _commands, target) = editing(root.path());
        app.plus_editor.edit = Some(PictureEdit::new(
            target,
            PictureSource::File("/fixture/one.png".into()),
            8,
            6,
        ));
        keep(&mut app);
        assert!(app.plus_editor.edit.is_none());
        assert!(app.plus_picture_unfinished().is_some());
        open(&mut app, target);
        assert!(app.plus_editor.edit.is_none(), "waits for the file");
        answer(
            &mut app,
            PictureAnswer::Edited {
                target,
                result: Ok("/fixture/edited.jpg".into()),
            },
        );
        assert!(app.plus_picture_unfinished().is_none());
        assert_eq!(app.plus_editor.edit.as_ref().unwrap().target, target);
        // Kept again, then parked with another chat's draft.
        keep(&mut app);
        let pending = std::mem::take(&mut app.pending);
        app.account_mut().attachment_drafts.insert(
            "parked".into(),
            AttachmentDraft {
                pending,
                ..Default::default()
            },
        );
        answer(
            &mut app,
            PictureAnswer::Edited {
                target,
                result: Ok("/fixture/again.jpg".into()),
            },
        );
        let staged = &app.account().attachment_drafts["parked"].pending[0];
        assert!(matches!(
            &staged.item,
            Pending::File(path) if path == std::path::Path::new("/fixture/again.jpg")
        ));
        assert!(app.plus_editor.edit.is_none(), "another chat is on screen");
    }

    /// An edit that could not be written opens again with everything on it,
    /// and the picture without it does not go out until it is cancelled.
    #[test]
    fn an_edit_that_could_not_be_written_is_not_lost_or_sent_without() {
        let root = tempfile::tempdir().unwrap();
        let (mut app, _commands, target) = editing(root.path());
        let mut edit =
            PictureEdit::new(target, PictureSource::File("/fixture/one.png".into()), 8, 6);
        edit.change(|marks| marks.push(Default::default()));
        app.plus_editor.edit = Some(edit);
        keep(&mut app);
        answer(
            &mut app,
            PictureAnswer::Edited {
                target,
                result: Err("no room left".into()),
            },
        );
        let edit = app.plus_editor.edit.as_ref().expect("it opens again");
        assert_eq!(edit.marks.len(), 1);
        assert!(app.plus_picture_unfinished().is_some());
        app.apply(
            Action::PlusEditor(EditorAction::Cancel),
            &egui::Context::default(),
        );
        assert!(app.plus_picture_unfinished().is_none());
    }

    /// Removing the attachment forgets everything kept for it.
    #[test]
    fn nothing_is_kept_for_a_removed_attachment() {
        let root = tempfile::tempdir().unwrap();
        let (mut app, _commands, target) = editing(root.path());
        app.plus_editor.edit = Some(PictureEdit::new(
            target,
            PictureSource::File("/fixture/one.png".into()),
            8,
            6,
        ));
        keep(&mut app);
        assert_eq!(app.plus_editor.applying.len(), 1);
        app.apply(Action::RemovePending(0), &egui::Context::default());
        assert!(app.plus_editor.applying.is_empty());
    }
}

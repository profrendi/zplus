//! ZFPlus: focus in its own photo editor, as in ZapFast's.

use super::*;
use crate::plus_picture::EditorAction;

/// The cropper over a staged photo, as the keys or a screen reader open it:
/// the demo's "photo-editor" page, set up after the message list has focus.
fn open_editor(trace: &mut Trace, target: crate::app::AttachmentId, photo: &std::path::Path) {
    let (width, height) = image::image_dimensions(photo).unwrap_or((4, 3));
    trace.app.plus_editor.edit = Some(crate::plus_picture::PictureEdit::new(
        target,
        crate::model::PictureSource::File(photo.to_owned()),
        width,
        height,
    ));
    trace.action += 1;
    trace.settle("open the cropper", 4);
}

/// The cropper, opened from the keys, takes focus on "Keep this crop" and
/// keeps Tab among its own controls, never the chat under it. Enter presses
/// the focused button: Cancel leaves the picture as it was and gives focus
/// back to the attachment review, Turn left turns it, and Keep keeps the crop.
/// Before, the cropper took no focus and Enter kept the crop whatever was
/// focused.
#[test]
fn the_photo_editor_takes_focus_and_enter_presses_the_focused_button() {
    let mut app = app();
    let (photo, _) = super::super::sample_files(&app);
    let target = app.stage(crate::app::Pending::File(photo.clone()));
    let mut trace = Trace::new(app);
    focus_stop(&mut trace, Stop::ReviewEdit);
    let row = trace.last().clone();
    let editor = crate::ui::plus_editor::area_id();
    let from = trace.mark();
    open_editor(&mut trace, target, &photo);
    trace.assert_clean(from, "the cropper opened");
    assert_eq!(
        trace.last().name,
        "Button \"Keep this crop\"",
        "{}",
        trace.dump(from)
    );
    // The editor also has Undo, Redo, six colours, three widths and
    // seven tools, so the walk is longer.
    for _ in 0..24 {
        trace.press("Tab", egui::Key::Tab, egui::Modifiers::NONE);
        assert_eq!(
            trace.last().layer,
            Some(editor),
            "Tab stays in the cropper\n{}",
            trace.dump(from)
        );
        // The drag areas take the pointer only: no nameless stop.
        assert!(
            !trace.last().name.ends_with("\"\""),
            "a named control\n{}",
            trace.dump(from)
        );
    }
    // Enter on Cancel cancels: nothing is kept, and the reader is back on
    // the attachment review.
    for _ in 0..32 {
        if trace.last().name.contains("Cancel") {
            break;
        }
        trace.press("Tab", egui::Key::Tab, egui::Modifiers::NONE);
    }
    let from = tap(&mut trace, "Enter", egui::Key::Enter, egui::Modifiers::NONE);
    assert!(
        trace.app.plus_editor.edit.is_none(),
        "Cancel closed the cropper"
    );
    assert!(
        trace.app.plus_editor.applying.is_empty(),
        "Enter on Cancel keeps nothing"
    );
    trace.assert_clean(from, "the cropper cancelled");
    assert_eq!(
        trace.last().effective,
        row.effective,
        "back on the attachment review"
    );
    // Enter on Turn left turns the picture and stays.
    open_editor(&mut trace, target, &photo);
    for _ in 0..32 {
        if trace.last().name.contains("Turn left") {
            break;
        }
        trace.press("Tab", egui::Key::Tab, egui::Modifiers::NONE);
    }
    tap(&mut trace, "Enter", egui::Key::Enter, egui::Modifiers::NONE);
    assert_eq!(
        trace.app.plus_editor.edit.as_ref().map(|edit| edit.turns),
        Some(3),
        "turned a quarter to the left, still open"
    );
    // Enter on Keep, where focus enters, keeps the crop.
    trace.app.plus_editor.edit = None;
    trace.settle("closed", 2);
    open_editor(&mut trace, target, &photo);
    tap(&mut trace, "Enter", egui::Key::Enter, egui::Modifiers::NONE);
    assert!(trace.app.plus_editor.edit.is_none());
    assert!(
        trace.app.plus_editor.applying.contains_key(&target),
        "Enter on Keep keeps the crop"
    );
}

/// A file's cropper opens frames after it was asked for, once the
/// picture's size is read. Asked for with the pointer, it leaves focus
/// where it was even with a screen reader attached; asked for from the
/// keys, it takes it on "Keep this crop".
#[test]
fn the_photo_editor_follows_focus_as_it_was_asked_for() {
    for pointer in [true, false] {
        let mut app = app();
        let (photo, _) = super::super::sample_files(&app);
        let target = app.stage(crate::app::Pending::File(photo.clone()));
        let mut trace = Trace::new(app);
        focus_stop(&mut trace, Stop::ReviewEdit);
        trace
            .app
            .actions
            .push(Action::PlusEditor(EditorAction::Open(target)));
        trace.action += 1;
        if pointer {
            // The click is applied before this frame's UI, which would note
            // the pointer: noted already, as the frame of a real click does
            // before its UI asks for the cropper.
            trace
                .ctx
                .data_mut(|data| data.insert_temp(crate::theme::keyboard_focus_id(), false));
            let at = egui::pos2(600.0, 400.0);
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            trace.frame("ask with the pointer", vec![button(true), button(false)]);
        } else {
            trace.frame("ask from the keys", Vec::new());
        }
        assert!(
            trace.app.plus_editor.edit.is_none(),
            "a file waits for its size"
        );
        let before = trace.last().egui;
        // The size arrives: the cropper opens, as `Event::PlusPicture`
        // opens it.
        open_editor(&mut trace, target, &photo);
        if pointer {
            assert_eq!(trace.last().egui, before, "focus left alone");
        } else {
            assert_eq!(
                trace.last().name,
                "Button \"Keep this crop\"",
                "{}",
                trace.dump(1)
            );
        }
    }
}

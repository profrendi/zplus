//! ZFPlus: the people New chat, New call and New group offer, and the
//! chats Forward offers, prepared once rather than on every frame.
//!
//! An account can know twelve thousand numbers. Working out each one's name,
//! number and search key on every frame, and finding its chat by walking the
//! whole chat list, took New chat a fifth of a second a frame and almost
//! half a second a typed letter. Here everyone is listed once while a picker
//! is open (names and keys worked out once, chats found through an index), a
//! search only filters that list, and the pickers draw the rows in view.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::app::App;
use crate::model::{Action, Chat, ChatKind, Contact};

/// One person a picker offers, with what its row shows worked out once.
pub(crate) struct Person {
    pub(crate) id: String,
    /// The name, or `None` for a number with no name: that is written out
    /// only for the rows in view, as formatting twelve thousand numbers
    /// took a large part of a second.
    named: Option<String>,
    /// `name` as searches compare it.
    key: String,
    /// The number's digits.
    digits: String,
    /// Saved with a name in the phone's contacts.
    saved: bool,
}

impl Person {
    /// The name shown: the person's, or their number as WhatsApp writes it.
    pub(crate) fn name(&self) -> String {
        self.named
            .clone()
            .unwrap_or_else(|| crate::util::phone(&self.digits))
    }
}

/// A list unused this long is built afresh, so a contact renamed while no
/// picker was open shows the next time one opens. Tests, which make many
/// apps alike on one thread, never keep one, unless they measure keeping.
fn idle() -> Duration {
    if cfg!(test) && !KEEP_IN_TESTS.with(std::cell::Cell::get) {
        Duration::ZERO
    } else {
        Duration::from_secs(5)
    }
}

struct Everyone {
    people: Rc<Vec<Person>>,
    /// What it was built from: a change to any of them builds it again.
    account: crate::model::AccountId,
    contacts: usize,
    chats: usize,
    me: Option<String>,
    used: Instant,
    serial: usize,
}

/// The rows of `everyone` a picker shows for one search and filter.
type ViewKey = (usize, String, u8, usize);

struct Forwardable {
    account: crate::model::AccountId,
    needle: String,
    chats: usize,
    used: Instant,
    list: Rc<Vec<(String, Option<String>)>>,
}

thread_local! {
    static EVERYONE: RefCell<Option<Everyone>> = const { RefCell::new(None) };
    static SERIAL: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static ASKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static VIEWS: RefCell<Vec<(ViewKey, Rc<Vec<u32>>)>> = const { RefCell::new(Vec::new()) };
    static CHOICES: RefCell<Vec<(ViewKey, Rc<Vec<Contact>>)>> = const { RefCell::new(Vec::new()) };
    static FORWARD: RefCell<Option<Forwardable>> = const { RefCell::new(None) };
    static KEEP_IN_TESTS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Everyone a picker may offer, sorted by name, and the list's serial.
fn everyone(app: &App) -> (Rc<Vec<Person>>, usize) {
    EVERYONE.with(|everyone| {
        let mut everyone = everyone.borrow_mut();
        if let Some(kept) = everyone.as_mut().filter(|kept| {
            kept.account == app.id
                && kept.contacts == app.contacts.len()
                && kept.chats == app.chats.len()
                && kept.me == app.me
                && kept.used.elapsed() < idle()
        }) {
            kept.used = Instant::now();
            return (Rc::clone(&kept.people), kept.serial);
        }
        let started = Instant::now();
        let people = Rc::new(build(app));
        let serial = SERIAL.with(|serial| {
            serial.set(serial.get() + 1);
            serial.get()
        });
        crate::plus_detail!(
            target: "plus:timing",
            "{} people listed for the pickers in {} ms",
            people.len(),
            started.elapsed().as_millis()
        );
        *everyone = Some(Everyone {
            people: Rc::clone(&people),
            account: app.id.clone(),
            contacts: app.contacts.len(),
            chats: app.chats.len(),
            me: app.me.clone(),
            used: Instant::now(),
            serial,
        });
        (people, serial)
    })
}

/// The name WhatsApp shows for a person, as `App::display_name` has it,
/// without the number it falls back to: the saved name, else the profile
/// name with a tilde, else a name their chat was filed with that is not
/// just a number. `None` means the number is the name.
fn name_of(contact: Option<&Contact>, chat: Option<&Chat>) -> Option<String> {
    if let Some(saved) = contact
        .and_then(|contact| contact.full_name.as_deref())
        .filter(|name| !name.is_empty())
    {
        return Some(saved.to_owned());
    }
    if let Some(called) = contact
        .and_then(|contact| contact.push_name.as_deref())
        .filter(|name| !name.is_empty())
    {
        return Some(format!("~{called}"));
    }
    let number =
        |c: char| c.is_ascii_digit() || matches!(c, '+' | ' ' | '(' | ')' | '-' | '\u{2219}');
    chat.map(|chat| chat.name.as_str())
        .filter(|name| !name.is_empty() && !name.chars().all(number))
        .map(str::to_owned)
}

fn build(app: &App) -> Vec<Person> {
    let chats: HashMap<&str, &Chat> = app
        .chats
        .iter()
        .map(|chat| (chat.id.as_str(), chat))
        .collect();
    let direct = app
        .chats
        .iter()
        .filter(|chat| chat.kind == ChatKind::Direct)
        .map(|chat| chat.id.as_str());
    let mut seen = HashSet::new();
    let mut people = Vec::with_capacity(app.contacts.len());
    for id in app.contacts.keys().map(String::as_str).chain(direct) {
        let Some(digits) = crate::model::phone_of(id) else {
            continue;
        };
        if app.me.as_deref() == Some(id) || !seen.insert(id) {
            continue;
        }
        let chat = chats.get(id).copied();
        if chat.is_some_and(|chat| chat.locked) {
            continue;
        }
        let named = name_of(app.contacts.get(id), chat);
        people.push(Person {
            id: id.to_owned(),
            key: match &named {
                Some(name) => crate::util::search_key(name),
                None => format!("+{digits}"),
            },
            named,
            digits: digits.to_owned(),
            saved: super::dialogs::is_saved(app, id),
        });
    }
    people.sort_by(|a, b| a.key.cmp(&b.key).then_with(|| a.id.cmp(&b.id)));
    people
}

/// The people a picker shows for `needle` (a `util::search_key`) and
/// `filter` (0 everyone, 1 saved contacts, 2 numbers not saved), leaving
/// out numbers WhatsApp says have no account.
pub(crate) struct Listed {
    people: Rc<Vec<Person>>,
    rows: Rc<Vec<u32>>,
}

impl Listed {
    pub(crate) fn len(&self) -> usize {
        self.rows.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub(crate) fn get(&self, index: usize) -> Option<&Person> {
        self.rows.get(index).map(|&row| &self.people[row as usize])
    }

    pub(crate) fn first(&self) -> Option<&Person> {
        self.get(0)
    }
}

pub(crate) fn listed(app: &App, needle: &str, filter: u8) -> Listed {
    let (people, serial) = everyone(app);
    let key: ViewKey = (serial, needle.to_owned(), filter, app.registered.len());
    let kept = VIEWS.with(|views| {
        views
            .borrow()
            .iter()
            .find(|(kept, _)| *kept == key)
            .map(|(_, rows)| Rc::clone(rows))
    });
    let rows = kept.unwrap_or_else(|| {
        let rows: Rc<Vec<u32>> = Rc::new(
            people
                .iter()
                .enumerate()
                .filter(|(_, person)| {
                    app.registered.get(&person.digits) != Some(&false)
                        && (filter == 0 || person.saved == (filter == 1))
                        && (needle.is_empty()
                            || crate::util::search_matches(&person.key, needle)
                            || person.digits.contains(needle))
                })
                .map(|(row, _)| row as u32)
                .collect(),
        );
        VIEWS.with(|views| {
            let mut views = views.borrow_mut();
            views.retain(|(kept, _)| kept.0 == serial);
            if views.len() >= 6 {
                views.remove(0);
            }
            views.push((key, Rc::clone(&rows)));
        });
        rows
    });
    Listed { people, rows }
}

/// How many people New chat's All and saved chips count.
pub(crate) fn counts(app: &App) -> (usize, usize) {
    let everyone = listed(app, "", 0);
    let saved = listed(app, "", 1);
    (everyone.len(), saved.len())
}

/// Asks WhatsApp, once for each list built, about the numbers it has not
/// been asked about yet, so a number without WhatsApp drops out.
pub(crate) fn ask_unknown(app: &mut App) {
    let (people, serial) = everyone(app);
    if ASKED.with(std::cell::Cell::get) == serial || !app.link.is_connected() {
        return;
    }
    ASKED.with(|asked| asked.set(serial));
    let unknown: Vec<String> = people
        .iter()
        .map(|person| person.digits.as_str())
        .filter(|digits| {
            !app.registered.contains_key(*digits) && !app.registered_asked.contains(*digits)
        })
        .map(str::to_owned)
        .collect();
    if !unknown.is_empty() {
        app.actions.push(Action::CheckRegistered(unknown));
    }
}

/// New call's and New group's list, as contacts.
pub(crate) fn choices(app: &App, needle: &str, filter: u8) -> Rc<Vec<Contact>> {
    let listed = listed(app, needle, filter);
    let (_, serial) = everyone(app);
    let key: ViewKey = (serial, needle.to_owned(), filter, app.registered.len());
    if let Some(kept) = CHOICES.with(|choices| {
        choices
            .borrow()
            .iter()
            .find(|(kept, _)| *kept == key)
            .map(|(_, list)| Rc::clone(list))
    }) {
        return kept;
    }
    let list: Rc<Vec<Contact>> = Rc::new(
        (0..listed.len())
            .filter_map(|index| listed.get(index))
            .map(|person| {
                app.contacts
                    .get(&person.id)
                    .cloned()
                    .unwrap_or_else(|| Contact {
                        id: person.id.clone(),
                        full_name: Some(person.name()),
                        ..Default::default()
                    })
            })
            .collect(),
    );
    CHOICES.with(|choices| {
        let mut choices = choices.borrow_mut();
        choices.retain(|(kept, _)| kept.0 == serial);
        if choices.len() >= 4 {
            choices.remove(0);
        }
        choices.push((key, Rc::clone(&list)));
    });
    list
}

/// A person's row in New chat: their picture, name and number (written
/// out for the rows in view only). A click opens their chat.
pub(crate) fn row(app: &mut App, ui: &mut egui::Ui, person: &Person, selected: bool) {
    let detail = crate::util::phone(&person.digits);
    let name = person.name();
    if super::chats::person_row(app, ui, &person.id, &name, Some(&detail), selected).clicked() {
        app.actions.push(Action::StartChat {
            id: person.id.clone(),
            name,
            dismiss_dialog: true,
        });
    }
}

/// Forward's chats for `needle`, newest first, as (id, title) pairs, the
/// title `None` for a number with no name (`shown_title` writes it out for
/// the rows in view): those `offered` accepts given the chat and its title
/// (a nameless number's as `+digits`). Worked out once for each search,
/// not on every frame.
pub(crate) fn forward_chats(
    app: &App,
    needle: &str,
    offered: impl Fn(&Chat, &str) -> bool,
) -> Rc<Vec<(String, Option<String>)>> {
    FORWARD.with(|forward| {
        let mut forward = forward.borrow_mut();
        if let Some(kept) = forward.as_mut().filter(|kept| {
            kept.account == app.id
                && kept.needle == needle
                && kept.chats == app.chats.len()
                && kept.used.elapsed() < idle()
        }) {
            kept.used = Instant::now();
            return Rc::clone(&kept.list);
        }
        let mut chats: Vec<(&Chat, Option<String>)> = app
            .chats
            .iter()
            .map(|chat| {
                let person = chat.kind == ChatKind::Direct
                    && app.me.as_deref() != Some(chat.id.as_str())
                    && crate::model::phone_of(&chat.id).is_some();
                let title = if person {
                    name_of(app.contacts.get(&chat.id), Some(chat))
                } else {
                    Some(app.chat_title(chat))
                };
                (chat, title)
            })
            .filter(|(chat, title)| match title {
                Some(title) => offered(chat, title),
                None => offered(
                    chat,
                    &format!("+{}", crate::model::phone_of(&chat.id).unwrap_or_default()),
                ),
            })
            .collect();
        chats.sort_by_key(|(chat, _)| std::cmp::Reverse(chat.last_activity));
        let list = Rc::new(
            chats
                .into_iter()
                .map(|(chat, title)| (chat.id.clone(), title))
                .collect::<Vec<_>>(),
        );
        *forward = Some(Forwardable {
            account: app.id.clone(),
            needle: needle.to_owned(),
            chats: app.chats.len(),
            used: Instant::now(),
            list: Rc::clone(&list),
        });
        list
    })
}

/// A Forward row's title: the chat's, or its number written out.
pub(crate) fn shown_title(id: &str, title: &Option<String>) -> String {
    title.clone().unwrap_or_else(|| {
        crate::model::phone_of(id)
            .map(crate::util::phone)
            .unwrap_or_default()
    })
}

#[cfg(test)]
mod bench {
    use crate::app::App;
    use crate::model::{Chat, ChatKind, Contact, Dialog};

    /// An account the size of a busy WhatsApp Business one: 12,418 numbers
    /// (747 of them saved), 1,500 chats with people and 300 groups.
    pub(super) fn busy_app() -> (tempfile::TempDir, App) {
        let root = tempfile::tempdir().unwrap();
        let mut app = App::headless(
            crate::paths::AppDirs::under(root.path()),
            crate::settings::Settings::default(),
        )
        .0;
        for index in 0..12_418_u32 {
            let id = format!("62812{index:07}@s.whatsapp.net");
            let contact = Contact {
                id: id.clone(),
                full_name: (index % 17 == 0).then(|| format!("Saved Person {index}")),
                first_name: None,
                push_name: (index % 3 == 0).then(|| format!("Profile {index}")),
                saved: index % 17 == 0,
            };
            app.contacts.insert(id, contact);
        }
        for index in 0..1_500_u32 {
            let id = format!("62812{:07}@s.whatsapp.net", index * 7);
            let mut chat = Chat::new(id, String::new());
            chat.last_activity = i64::from(index);
            app.chats.push(chat);
        }
        for index in 0..300_u32 {
            let mut chat = Chat::new(format!("1203630{index:05}@g.us"), format!("Group {index}"));
            chat.kind = ChatKind::Group;
            chat.participants = (0..50)
                .map(|member| format!("62812{:07}@s.whatsapp.net", index * 31 + member))
                .collect();
            chat.last_activity = i64::from(index) * 3;
            app.chats.push(chat);
        }
        (root, app)
    }

    pub(super) fn frame(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                app.background_frame(&ctx);
                app.frame_ui(ui);
            },
        );
        output.textures_delta.clear();
    }

    /// Milliseconds the first frame, then the average of the next frames,
    /// then the average of frames that type into the search.
    fn measure(app: &mut App, ctx: &egui::Context, typed: &str) -> (f64, f64, f64) {
        let started = std::time::Instant::now();
        frame(app, ctx, Vec::new());
        let first = started.elapsed().as_secs_f64() * 1000.0;
        let started = std::time::Instant::now();
        for _ in 0..10 {
            frame(app, ctx, Vec::new());
        }
        let idle = started.elapsed().as_secs_f64() * 100.0;
        let started = std::time::Instant::now();
        for letter in typed.chars() {
            frame(app, ctx, vec![egui::Event::Text(letter.to_string())]);
        }
        let typing = started.elapsed().as_secs_f64() * 1000.0 / typed.chars().count() as f64;
        (first, idle, typing)
    }

    /// Prints how long New chat and Forward take with that many people.
    /// `cargo test --release --lib plus_contacts::bench -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn pickers_with_twelve_thousand_people() {
        super::KEEP_IN_TESTS.with(|keep| keep.set(true));
        let (_root, mut app) = busy_app();
        let ctx = egui::Context::default();
        app.attach(&ctx);
        frame(&mut app, &ctx, Vec::new());
        let started = std::time::Instant::now();
        for _ in 0..10 {
            frame(&mut app, &ctx, Vec::new());
        }
        let alone = started.elapsed().as_secs_f64() * 100.0;
        println!("No dialog: {alone:.1} ms a frame");
        app.dialog = Some(Dialog::NewChat);
        let (first, idle, typing) = measure(&mut app, &ctx, "per");
        println!(
            "New chat: first frame {first:.1} ms, then {idle:.1} ms a frame, typing {typing:.1} ms a letter"
        );
        app.dialog = None;
        app.new_chat_search.clear();
        frame(&mut app, &ctx, Vec::new());
        let chat = app.chats[0].id.clone();
        app.dialog = Some(Dialog::Forward {
            chat,
            messages: vec!["message".to_owned()],
        });
        let (first, idle, typing) = measure(&mut app, &ctx, "gro");
        println!(
            "Forward: first frame {first:.1} ms, then {idle:.1} ms a frame, typing {typing:.1} ms a letter"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::bench::busy_app;
    use crate::model::Chat;

    #[test]
    fn the_list_leaves_out_ourselves_locked_chats_and_numbers_without_whatsapp() {
        let (_root, mut app) = busy_app();
        let me = "628120000017@s.whatsapp.net".to_owned();
        app.me = Some(me.clone());
        let mut locked = Chat::new("628120000034@s.whatsapp.net".to_owned(), String::new());
        locked.locked = true;
        app.chats.push(locked);
        app.registered.insert("628120000051".to_owned(), false);
        let everyone = super::listed(&app, "", 0);
        let ids: Vec<&str> = (0..everyone.len())
            .filter_map(|index| everyone.get(index))
            .map(|person| person.id.as_str())
            .collect();
        assert!(!ids.contains(&me.as_str()), "not ourselves");
        assert!(
            !ids.contains(&"628120000034@s.whatsapp.net"),
            "not a locked chat"
        );
        assert!(
            !ids.contains(&"628120000051@s.whatsapp.net"),
            "not a number without WhatsApp"
        );
        assert_eq!(everyone.len(), 12_418 - 3);
        let keys: Vec<String> = ids
            .iter()
            .map(|id| crate::util::search_key(&app.display_name(id)))
            .collect();
        assert!(
            keys.windows(2).all(|pair| pair[0] <= pair[1]),
            "sorted by name"
        );
    }

    #[test]
    fn a_search_finds_names_and_numbers_and_the_chips_split_saved_from_not() {
        let (_root, app) = busy_app();
        let found = super::listed(&app, &crate::util::search_key("Saved Person 34"), 0);
        assert!(
            (0..found.len())
                .filter_map(|index| found.get(index))
                .any(|person| person.id == "628120000034@s.whatsapp.net"),
        );
        let by_number = super::listed(&app, "0000035", 0);
        assert_eq!(
            by_number.first().map(|person| person.id.as_str()),
            Some("628120000035@s.whatsapp.net")
        );
        let (everyone, saved) = super::counts(&app);
        // Every 17th number is saved with a name.
        assert_eq!(saved, 12_418_usize.div_ceil(17));
        assert_eq!(super::listed(&app, "", 2).len(), everyone - saved);
        // A profile name wears a tilde, an unnamed number is written out.
        let profile = super::listed(&app, &crate::util::search_key("Profile 3"), 0);
        assert!(
            (0..profile.len())
                .filter_map(|index| profile.get(index))
                .any(|person| person.name() == "~Profile 3")
        );
    }

    #[test]
    fn forward_lists_chats_newest_first_and_follows_the_search() {
        let (_root, app) = busy_app();
        let every = super::forward_chats(&app, "", |_, _| true);
        assert_eq!(every.len(), app.chats.len());
        let newest = app
            .chats
            .iter()
            .max_by_key(|chat| chat.last_activity)
            .map(|chat| chat.id.clone());
        assert_eq!(every.first().map(|(id, _)| id.clone()), newest);
        let groups = super::forward_chats(&app, "group 29", |_, title| {
            title.to_lowercase().contains("group 29")
        });
        assert!(
            groups
                .iter()
                .all(|(id, title)| super::shown_title(id, title).starts_with("Group 29"))
        );
        assert_eq!(groups.len(), 11, "Group 29 and Group 290 to 299");
    }
}

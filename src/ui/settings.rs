//! The settings page.

use std::borrow::Cow;

use egui::{Align, CornerRadius, Frame, Layout, Margin, Rect, Sense, Stroke, Vec2, pos2, vec2};

use crate::app::App;
use crate::calls::DeviceKind;
use crate::i18n::Locale;
use crate::model::{Action, Dialog, Page};
use crate::privacy::{PrivacyChoice, PrivacyKind};
use crate::settings::{Settings, ThemeChoice, WallpaperColor};
use crate::theme::{self, Icon, Palette};
use crate::wallpaper;

use super::widgets;

/// The settings search field, which Ctrl+F focuses on this page.
pub const SEARCH_ID: &str = "settings-search";

/// A settings string with its English source, so the search finds a
/// translated setting by either wording.
#[derive(Clone, Debug, Default)]
struct Text {
    shown: Cow<'static, str>,
    source: Cow<'static, str>,
}

impl From<&'static str> for Text {
    fn from(text: &'static str) -> Self {
        Self {
            shown: text.into(),
            source: text.into(),
        }
    }
}

impl From<String> for Text {
    fn from(text: String) -> Self {
        Self {
            source: text.clone().into(),
            shown: text.into(),
        }
    }
}

/// Translates a settings string and keeps its English source for the search.
fn translated(locale: Locale, source: &'static str) -> Text {
    Text {
        shown: crate::i18n::gettext(locale, source),
        source: source.into(),
    }
}

/// The words a settings row is found by: its title and description, and for
/// rows that draw themselves, the labels of what they contain.
#[derive(Debug, Default)]
struct Row {
    title: Text,
    description: Text,
    keywords: Vec<Text>,
}

/// The settings search, folded like chat search so case and accents do not
/// matter.
struct Filter {
    needle: String,
}

impl Filter {
    fn new(query: &str) -> Self {
        Self {
            needle: crate::util::search_key(query.trim()),
        }
    }

    fn is_empty(&self) -> bool {
        self.needle.is_empty()
    }

    fn finds(&self, text: &Text) -> bool {
        crate::util::search_key(&text.shown).contains(&self.needle)
            || crate::util::search_key(&text.source).contains(&self.needle)
    }

    /// Whether a row shows. A match on the section title keeps the whole
    /// section, as a match on the row keeps the row.
    fn shows(&self, section: &Text, row: &Row) -> bool {
        self.is_empty()
            || self.finds(section)
            || self.finds(&row.title)
            || self.finds(&row.description)
            || row.keywords.iter().any(|keyword| self.finds(keyword))
    }
}

type Draw = Box<dyn FnOnce(&mut egui::Ui, &mut App)>;

enum Control {
    /// The control beside a titled row.
    Row(Draw),
    /// A switch bound to a setting.
    Toggle(fn(&mut Settings) -> &mut bool),
    /// A switch bound to the active WhatsApp account.
    AccountToggle(fn(&mut crate::settings::AccountSettings) -> &mut bool),
    /// Something that lays itself out, like the account card.
    Block(Draw),
}

/// A titled card of settings, drawn only when the search leaves a row in it.
struct Section {
    title: Text,
    entries: Vec<(Row, Control)>,
}

impl Section {
    fn new(title: Text) -> Self {
        Self {
            title,
            entries: Vec::new(),
        }
    }

    fn row(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        control: impl FnOnce(&mut egui::Ui, &mut App) + 'static,
    ) {
        let row = Row {
            title: title.into(),
            description: description.into(),
            keywords: Vec::new(),
        };
        self.entries.push((row, Control::Row(Box::new(control))));
    }

    fn toggle(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        field: fn(&mut Settings) -> &mut bool,
    ) {
        let row = Row {
            title: title.into(),
            description: description.into(),
            keywords: Vec::new(),
        };
        self.entries.push((row, Control::Toggle(field)));
    }

    fn account_toggle(
        &mut self,
        title: impl Into<Text>,
        description: impl Into<Text>,
        field: fn(&mut crate::settings::AccountSettings) -> &mut bool,
    ) {
        let row = Row {
            title: title.into(),
            description: description.into(),
            keywords: Vec::new(),
        };
        self.entries.push((row, Control::AccountToggle(field)));
    }

    fn block(&mut self, keywords: Vec<Text>, draw: impl FnOnce(&mut egui::Ui, &mut App) + 'static) {
        let row = Row {
            keywords,
            ..Row::default()
        };
        self.entries.push((row, Control::Block(Box::new(draw))));
    }

    /// The rows the search leaves, in order.
    fn visible(self, filter: &Filter) -> (Text, Vec<(Row, Control)>) {
        let entries = self
            .entries
            .into_iter()
            .filter(|(row, _)| filter.shows(&self.title, row))
            .collect();
        (self.title, entries)
    }

    /// Draws the section, returning whether anything in it matched.
    fn show(self, ui: &mut egui::Ui, app: &mut App, filter: &Filter) -> bool {
        let (title, entries) = self.visible(filter);
        if entries.is_empty() {
            return false;
        }
        let palette = app.palette;
        section(ui, &palette, &title.shown, |ui| {
            for (row, control) in entries {
                match control {
                    Control::Row(control) => widgets::setting_row(
                        ui,
                        &palette,
                        &row.title.shown,
                        &row.description.shown,
                        |ui| control(ui, app),
                    ),
                    Control::Toggle(field) => {
                        toggle(ui, app, &row.title.shown, &row.description.shown, field);
                    }
                    Control::AccountToggle(field) => {
                        account_toggle(ui, app, &row.title.shown, &row.description.shown, field);
                    }
                    Control::Block(draw) => draw(ui, app),
                }
            }
        });
        true
    }
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    super::banner(app, ui);
    let palette = app.palette;
    let locale = app.locale;
    // The caption buttons ZapFast draws, beside the column's title row when
    // it reaches the top-right corner, or above it when the window is narrow.
    // Measured where the row stands unscrolled, so scrolling moves it away.
    let page = ui.max_rect();
    let column_width = (page.width() - 2.0 * SIDE_MARGIN).clamp(0.0, COLUMN_WIDTH);
    let room = super::caption_room(
        ui.ctx(),
        Rect::from_min_size(
            pos2(
                page.center().x - column_width / 2.0,
                page.top() + TOP_MARGIN,
            ),
            vec2(column_width, 32.0),
        ),
        TITLE_MIN_CONTENT,
    );
    egui::ScrollArea::vertical()
        .id_salt("settings")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // The column keeps a readable width and sits in the middle of a
            // wide window instead of leaving the space on its right empty.
            let full = ui.available_width();
            let width = (full - 2.0 * SIDE_MARGIN).clamp(0.0, COLUMN_WIDTH);
            let column = Rect::from_min_size(
                ui.cursor().min + vec2((full - width) / 2.0, TOP_MARGIN),
                vec2(width, ui.available_height()),
            );
            ui.ctx()
                .data_mut(|data| data.insert_temp(column_id(), column.x_range()));
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(column)
                    .layout(Layout::top_down(Align::Min)),
                |ui| {
                    ui.set_width(width);
                    ui.add_space(room.top);
                    ui.horizontal(|ui| {
                        ui.add_space(room.left);
                        if theme::icon_button(
                            ui,
                            Icon::ArrowLeft,
                            20.0,
                            palette.secondary,
                            palette.text,
                            crate::i18n::gettext(app.locale, "Back (Esc)").as_ref(),
                        )
                        .clicked()
                        {
                            app.actions.push(Action::Open(Page::Chats));
                        }
                        theme::text(
                            ui,
                            crate::i18n::gettext(locale, "Settings"),
                            theme::bold(24.0),
                            palette.text,
                        );
                    });
                    ui.add_space(14.0);
                    search(app, ui);
                    ui.add_space(6.0);
                    let filter = Filter::new(&app.settings_search);
                    let mut found = false;
                    for section in sections(app) {
                        found |= section.show(ui, app, &filter);
                    }
                    if !found {
                        ui.add_space(24.0);
                        theme::paragraph(
                            ui,
                            crate::i18n::gettext(locale, "No settings match “{query}”.")
                                .replace("{query}", app.settings_search.trim()),
                            theme::regular(14.0),
                            palette.secondary,
                        );
                    }
                },
            );
            ui.add_space(TOP_MARGIN);
        });
}

/// Widest the settings column grows.
const COLUMN_WIDTH: f32 = 640.0;
/// Least space beside the settings column.
const SIDE_MARGIN: f32 = 32.0;
/// Space above and below the settings column.
const TOP_MARGIN: f32 = 24.0;
/// What the title row needs beside the caption buttons ZapFast draws: Back
/// and the title.
const TITLE_MIN_CONTENT: f32 = 220.0;

/// Where the settings column was laid out, for layout tests.
pub fn column_id() -> egui::Id {
    egui::Id::unique("settings-column")
}

/// The search field above the settings. Ctrl+F focuses it.
fn search(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let mut text = app.settings_search.clone();
    let response = widgets::search_field(
        ui,
        app.locale,
        &palette,
        egui::Id::unique(SEARCH_ID),
        &mut text,
        &crate::i18n::gettext(app.locale, "Search settings"),
        ui.available_width(),
    );
    if text != app.settings_search {
        app.actions.push(Action::SearchSettings(text));
    }
    if app.focus_settings_search {
        app.focus_settings_search = false;
        response.request_focus();
        response.scroll_to_me(Some(Align::Min));
    }
}

/// What the theme setting says under it while the catalogue loads or when
/// something went wrong. Each message is asked for by itself, so every
/// language can say it its own way, and through `translated`, so that the
/// search keeps its English words.
fn theme_status(locale: Locale, status: fastframe_theme::Status) -> Text {
    use fastframe_theme::{Problem, Status};
    match status {
        Status::Loading => translated(locale, "Loading local themes…"),
        Status::SelectedUnavailable => translated(
            locale,
            "The selected theme is unavailable. Keeping the last usable appearance. See the log for details.",
        ),
        Status::Problem(Problem::Unreadable) => translated(
            locale,
            "The themes folder could not be read. See the log for details.",
        ),
        Status::Problem(Problem::TooManyEntries) => translated(
            locale,
            "The themes folder has more than 512 entries. Keep fewer files there to list the custom palettes.",
        ),
        Status::Problem(Problem::TooManyThemes) => translated(
            locale,
            "Only 128 custom palettes can be listed. Keep fewer JSON files in the themes folder to see the rest.",
        ),
        Status::Problem(Problem::OmarchyUnreadable) => translated(
            locale,
            "The Omarchy palette could not be loaded. Keeping the last usable appearance. See the log for details.",
        ),
        Status::Problem(Problem::LoaderFailed | _) => translated(
            locale,
            "Custom themes could not be loaded. Run zapfast reload-themes to try again.",
        ),
    }
}

/// Every settings section, in page order, with the rows this setup offers.
fn sections(app: &App) -> Vec<Section> {
    let locale = app.locale;
    let palette = app.palette;

    let mut appearance = Section::new(translated(locale, "Appearance"));
    let status = app
        .custom_themes
        .status(app.settings.custom_theme.as_deref());
    let detail = if let Some(status) = status {
        theme_status(locale, status)
    } else if app.custom_themes.follows_omarchy() {
        translated(locale, "Follow system uses your Omarchy colours.")
    } else {
        Text::default()
    };
    appearance.row(translated(locale, "Theme"), detail, theme_picker);
    appearance.row(
        translated(locale, "Font"),
        translated(
            locale,
            "System is your desktop's interface font. Inter looks the same on every computer.",
        ),
        font_picker,
    );
    appearance.row(
        translated(locale, "Wallpaper"),
        Text::default(),
        move |ui, app| {
            let label = if app.account().settings.wallpaper_image.is_some() {
                crate::i18n::gettext(app.locale, "Image").into_owned()
            } else {
                wallpaper_label(app.locale, app.settings.wallpaper_color_for(palette.dark))
            };
            if theme::soft_button(ui, &palette, Some(Icon::ChevronRight), &label, false).clicked() {
                app.actions.push(Action::Open(Page::Wallpaper));
            }
        },
    );
    appearance.row(
        translated(locale, "Zoom"),
        keyed(translated(
            locale,
            "Ctrl+Plus and Ctrl+Minus work anywhere, and Ctrl+0 resets it.",
        )),
        move |ui, app| {
            if theme::icon_button(
                ui,
                Icon::Plus,
                16.0,
                palette.secondary,
                palette.text,
                &crate::i18n::gettext(app.locale, "Larger"),
            )
            .clicked()
            {
                app.actions.push(Action::ZoomBy(0.1));
            }
            theme::text(
                ui,
                format!("{:.0}%", app.settings.zoom * 100.0),
                theme::medium(13.5),
                palette.text,
            );
            if theme::icon_button(
                ui,
                Icon::Minus,
                16.0,
                palette.secondary,
                palette.text,
                &crate::i18n::gettext(app.locale, "Smaller"),
            )
            .clicked()
            {
                app.actions.push(Action::ZoomBy(-0.1));
            }
        },
    );
    appearance.row(translated(locale, "Language"), "", language_picker);
    // macOS keeps its own traffic lights over ZapFast's headers.
    if cfg!(any(windows, target_os = "linux")) {
        appearance.row(
            translated(locale, "Custom title bar"),
            translated(
                locale,
                "Draw ZapFast's own title bar and window buttons instead of the desktop's.",
            ),
            custom_titlebar_switch,
        );
    }

    let mut chats = Section::new(translated(locale, "Chats"));
    chats.toggle(
        translated(locale, "Enter sends"),
        keyed(translated(locale, "When off, Ctrl+Enter sends.")),
        |settings| &mut settings.enter_sends,
    );
    chats.account_toggle(
        translated(locale, "Download files automatically"),
        translated(
            locale,
            "Files up to 64 MiB download as they come into view.",
        ),
        |settings| &mut settings.auto_download,
    );
    chats.account_toggle(
        translated(locale, "Fetch older history"),
        translated(
            locale,
            "Asks your phone in the background for older messages in the open, pinned and ten most recent chats.",
        ),
        |settings| &mut settings.history_prefetch,
    );
    // macOS has no public API to pause other apps' media.
    if crate::media_pause::SUPPORTED {
        chats.toggle(
            translated(locale, "Pause other media while recording or playing"),
            translated(locale, "Music and videos in other apps resume afterwards."),
            |settings| &mut settings.pause_other_media,
        );
    }
    chats.row(
        translated(locale, "Keep chats archived"),
        translated(
            locale,
            "When off, a new message brings an archived chat back to the list.",
        ),
        move |ui, app| {
            let mut keep = app.settings.keep_chats_archived;
            let response = widgets::switch(ui, &mut keep);
            theme::reveal_focus(&response);
            let label = crate::i18n::gettext(app.locale, "Keep chats archived");
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::Role::CheckBox,
                    ui.is_enabled(),
                    keep,
                    label.as_ref(),
                )
            });
            if response.changed() {
                app.actions.push(Action::SetKeepChatsArchived(keep));
            }
        },
    );
    chats.row(
        translated(locale, "Locked chats code"),
        translated(
            locale,
            "Opens the Locked tab on this computer. It hides chats, it does not encrypt them.",
        ),
        move |ui, app| {
            // The buffer lives in egui memory: the hash is the only
            // stored form, so there is nothing to read it back from.
            let code_id = egui::Id::unique("settings-chat-lock-code");
            let mut code: String = ui.data_mut(|data| data.get_temp(code_id).unwrap_or_default());
            let response = ui.add(
                egui::TextEdit::singleline(&mut code)
                    .font(theme::regular(13.0))
                    .text_color(palette.text)
                    .desired_width(220.0)
                    .hint_text(crate::i18n::gettext(app.locale, "Secret code"))
                    .password(true),
            );
            if response.changed() {
                let trimmed = code.trim().to_owned();
                app.actions.push(Action::SetChatLockCode(Some(trimmed)));
            }
            if app.settings.chat_lock_code_hash.is_some()
                && ui
                    .small_button(crate::i18n::gettext(app.locale, "Clear"))
                    .clicked()
            {
                code.clear();
                app.actions.push(Action::SetChatLockCode(None));
            }
            ui.data_mut(|data| data.insert_temp(code_id, code));
        },
    );

    let mut notifications = Section::new(translated(locale, "Notifications"));
    notifications.account_toggle(
        translated(locale, "Desktop notifications"),
        translated(
            locale,
            "For chats you are not looking at. Muted chats stay quiet.",
        ),
        |settings| &mut settings.notifications,
    );
    if app.account().settings.notifications {
        let (title, description) = sound_text(locale, false);
        notifications.toggle(
            translated(locale, "Show message content in notifications"),
            translated(locale, "When off, they say only “New message”."),
            |settings| &mut settings.notification_content,
        );
        notifications.row(title, description, |ui, app| sound_control(ui, app, false));
        notifications.row(
            translated(locale, "Limit repeat notifications"),
            translated(
                locale,
                "After one notification, a chat stays quiet for 10 minutes. Opening the chat resets this. In groups, mentions and replies to you still notify.",
            ),
            |ui, app| {
                let palette = app.palette;
                let locale = app.locale;
                let selected = app.account().settings.limit_notifications;
                let response = egui::ComboBox::from_id_salt("limit_notifications")
                    .selected_text(selected.label(locale))
                    .width(200.0_f32.min(ui.available_width()))
                    .show_ui(ui, |ui| {
                        for limit in crate::settings::NotificationLimit::ALL {
                            if theme_option(
                                ui,
                                &palette,
                                limit.label(locale).as_ref(),
                                limit == selected,
                            ) {
                                app.account_mut().settings.limit_notifications = limit;
                                app.account_mut().mark_settings_dirty();
                            }
                        }
                    });
                theme::reveal_focus(&response.response);
            },
        );
        notifications.toggle(
            translated(locale, "Play sounds for group messages"),
            translated(
                locale,
                "When off, only mentions and replies to you make a sound.",
            ),
            |settings| &mut settings.group_sounds,
        );
        let (title, description) = sound_text(locale, true);
        notifications.row(title, description, |ui, app| sound_control(ui, app, true));
    }

    let mut devices = Section::new(translated(locale, "Audio and video"));
    devices.row(
        translated(locale, "Microphone"),
        translated(locale, "For voice messages and calls."),
        |ui, app| device_picker(ui, app, DeviceKind::Microphone),
    );
    devices.row(
        translated(locale, "Speaker"),
        translated(
            locale,
            "For voice messages, videos, sounds and calls. A sound already playing finishes where it started.",
        ),
        |ui, app| device_picker(ui, app, DeviceKind::Speaker),
    );
    devices.row(
        translated(locale, "Camera"),
        translated(locale, "For video calls."),
        |ui, app| device_picker(ui, app, DeviceKind::Camera),
    );

    let mut privacy = Section::new(translated(locale, "Privacy"));
    let receipts_note = if app.account_receipts_off {
        translated(locale, "Off for your account, so only groups get them.")
    } else {
        translated(locale, "Let people see when you read their messages.")
    };
    let receipts_title = translated(locale, "Send read receipts");
    let label = receipts_title.shown.clone();
    privacy.row(receipts_title, receipts_note, move |ui, app| {
        linked_privacy_switch(ui, app, true, &label);
    });
    let typing_title = translated(locale, "Show when you are typing");
    let label = typing_title.shown.clone();
    privacy.row(typing_title, "", move |ui, app| {
        linked_privacy_switch(ui, app, false, &label);
    });
    app_lock_rows(app, &mut privacy);
    privacy.row(
        translated(locale, "Blocked contacts"),
        "",
        move |ui, app| {
            if theme::pill_button(
                ui,
                &app.palette,
                &crate::i18n::gettext(locale, "Manage"),
                false,
            )
            .clicked()
            {
                app.actions
                    .push(Action::ShowDialog(Dialog::BlockedContacts));
            }
        },
    );
    // The account values live on the phone: they are shown once fetched and
    // edited only while connected with a fresh snapshot.
    let editable = app.is_connected() && app.account_privacy.editable();
    let note = if app.account_privacy.fetch_failed {
        Some(crate::i18n::gettext(
            locale,
            "Could not load your account privacy. Trying again when ZapFast reconnects.",
        ))
    } else if !app.is_connected() {
        Some(crate::i18n::gettext(
            locale,
            "Connect to WhatsApp to change your account privacy.",
        ))
    } else if !app.account_privacy.loaded {
        Some(crate::i18n::gettext(
            locale,
            "Loading your account privacy…",
        ))
    } else {
        None
    };
    if let Some(note) = note {
        privacy.block(Vec::new(), move |ui, _app| {
            widgets::rich_text(ui, &note, theme::regular(12.5), palette.secondary);
            ui.add_space(10.0);
        });
    }
    for kind in PrivacyKind::ALL {
        let Some(current) = app.account_privacy.get(kind) else {
            continue;
        };
        let title = Text {
            shown: kind.label(locale),
            source: kind.label(Locale::English),
        };
        let mut description = Text {
            shown: kind.hint(locale),
            source: kind.hint(Locale::English),
        };
        // The people an Except list leaves out are chosen on the phone.
        if current == PrivacyChoice::Except {
            let note = translated(locale, "Change who is excluded on your phone.");
            let join = |hint: &str, note: &str| {
                if hint.is_empty() {
                    note.to_owned()
                } else {
                    format!("{hint} {note}")
                }
            };
            description = Text {
                shown: join(&description.shown, &note.shown).into(),
                source: join(&description.source, &note.source).into(),
            };
        }
        privacy.row(title, description, move |ui, app| {
            ui.add_enabled_ui(editable, |ui| privacy_control(ui, app, kind));
        });
    }

    let mut system = Section::new(translated(locale, "System"));
    // A closed Mac app stays in the Dock, which brings its window back, so
    // on macOS the same setting decides only the menu-bar item.
    if cfg!(target_os = "macos") {
        system.toggle(
            translated(locale, "Show in the menu bar"),
            keyed(translated(
                locale,
                "Closing the window keeps ZapFast in the Dock. Quit with Ctrl+Q.",
            )),
            |settings| &mut settings.keep_running_in_background,
        );
    } else {
        system.toggle(
            translated(locale, "Keep running when the window closes"),
            keyed(translated(locale, "Quit from the tray or with Ctrl+Q.")),
            |settings| &mut settings.keep_running_in_background,
        );
    }
    if app.start_with_system.is_some() {
        system.row(
            translated(locale, "Start at login"),
            translated(locale, "Starts in the tray, without a window."),
            move |ui, app| {
                let Some(mut enabled) = app.start_with_system else {
                    return;
                };
                let response = widgets::switch(ui, &mut enabled);
                theme::reveal_focus(&response);
                let label = crate::i18n::gettext(app.locale, "Start at login");
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::Role::CheckBox,
                        ui.is_enabled(),
                        enabled,
                        label.as_ref(),
                    )
                });
                if response.changed() {
                    app.actions.push(Action::SetStartWithSystem(enabled));
                }
            },
        );
    }
    system.toggle(
        "Check for updates",
        "Asks the ZFPlus repository on GitHub every 2 hours, sending only the ZFPlus version.",
        |settings| &mut settings.check_for_updates,
    );
    system.toggle(
        "Install updates automatically",
        "Downloads a new ZFPlus, installs it and restarts by itself, waiting while you are in a call, recording or typing.",
        |settings| &mut settings.plus.auto_install_updates,
    );
    // ZFPlus: check now, then download, install and restart from here.
    system.block(
        vec![
            "Check for updates now".into(),
            "Update".into(),
            "Stable and Nightly".into(),
        ],
        |ui, app| {
            super::plus_about::updates(app, ui);
            ui.add_space(10.0);
        },
    );
    let environment = app
        .settings
        .proxy
        .is_empty()
        .then(crate::proxy::for_whatsapp)
        .flatten();
    let description = match environment {
        Some(proxy) => {
            let redacted = proxy.redacted();
            let text = translated(locale, "Using {proxy} from the environment.");
            Text {
                shown: text.shown.replace("{proxy}", &redacted).into(),
                source: text.source.replace("{proxy}", &redacted).into(),
            }
        }
        None => translated(
            locale,
            "For WhatsApp, media, and updates. Empty uses ALL_PROXY or HTTPS_PROXY.",
        ),
    };
    system.row(translated(locale, "Proxy"), description, move |ui, app| {
        let id = egui::Id::unique("settings-proxy-draft");
        let mut draft = ui
            .data(|data| data.get_temp::<String>(id))
            .unwrap_or_else(|| app.settings.proxy.clone());
        let response = ui.add(
            egui::TextEdit::singleline(&mut draft)
                .hint_text("socks5h://127.0.0.1:9050")
                .font(theme::regular(13.0))
                .text_color(palette.text)
                .desired_width(220.0),
        );
        if response.lost_focus() {
            app.actions.push(Action::SetProxy(draft.clone()));
            ui.data_mut(|data| data.remove::<String>(id));
        } else if response.has_focus() {
            ui.data_mut(|data| data.insert_temp(id, draft));
        }
    });
    system.row(
        translated(locale, "GIPHY API key"),
        if crate::settings::BUILT_IN_GIPHY_KEY.is_some() {
            translated(
                locale,
                "For GIF search. Replaces the key this build includes.",
            )
        } else {
            translated(
                locale,
                "For GIF search. Get a free key at developers.giphy.com.",
            )
        },
        move |ui, app| {
            let response = ui.add(
                egui::TextEdit::singleline(&mut app.settings.giphy_key)
                    .font(theme::regular(13.0))
                    .text_color(palette.text)
                    .desired_width(220.0),
            );
            if response.changed() {
                app.actions.push(Action::SettingsChanged);
            }
        },
    );

    let mut account_section = Section::new(translated(locale, "Account"));
    account_section.block(
        vec![
            translated(locale, "Your name"),
            Text {
                shown: crate::i18n::pgettext(locale, "profile", "About"),
                source: "About".into(),
            },
            translated(locale, "Change profile picture"),
            translated(locale, "Unlink this computer"),
            translated(locale, "Add account"),
            translated(locale, "Remove this account"),
        ],
        |ui, app| account(app, ui),
    );

    let mut files = Section::new(translated(locale, "Files"));
    // The account on screen: each number keeps its own archive and media.
    let state = app.account().dirs.state.clone();
    let open_folder = crate::i18n::gettext(locale, "Open folder");
    files.row(
        translated(locale, "Message archive"),
        app.account().dirs.archive_db().display().to_string(),
        {
            let open_folder = open_folder.clone();
            move |ui, app| {
                if theme::soft_button(ui, &palette, Some(Icon::ExternalLink), &open_folder, false)
                    .clicked()
                {
                    app.actions.push(Action::OpenFolder(state));
                }
            }
        },
    );
    let custom = app.settings.download_folder.clone();
    let media = custom
        .clone()
        .unwrap_or_else(|| app.account().dirs.media_cache_dir());
    files.row(
        translated(locale, "Downloads"),
        media.display().to_string(),
        move |ui, app| {
            if theme::soft_button(ui, &palette, Some(Icon::ExternalLink), &open_folder, false)
                .clicked()
            {
                let _ = std::fs::create_dir_all(&media);
                app.actions.push(Action::OpenFolder(media.clone()));
            }
            if theme::soft_button(
                ui,
                &palette,
                None,
                &crate::i18n::gettext(app.locale, "Change…"),
                false,
            )
            .clicked()
            {
                app.actions.push(Action::PickDownloadFolder);
            }
            if custom.is_some()
                && theme::soft_button(
                    ui,
                    &palette,
                    None,
                    &crate::i18n::gettext(app.locale, "Use default"),
                    false,
                )
                .clicked()
            {
                app.actions.push(Action::SetDownloadFolder(None));
            }
        },
    );
    files.block(
        vec![
            translated(locale, "Storage used"),
            translated(locale, "Media cache"),
            translated(locale, "Images"),
            translated(locale, "Videos and GIFs"),
            translated(locale, "Stickers"),
            translated(locale, "Other"),
            translated(locale, "Clear…"),
        ],
        storage_usage,
    );
    // ZFPlus: status files and the chat-media cleanup.
    files.block(
        vec![
            translated(locale, "Status photos and videos"),
            translated(locale, "Chat media"),
            translated(locale, "Delete status files"),
            translated(locale, "Clean up"),
        ],
        super::plus_storage::section,
    );
    let log = app.dirs.log_file();
    files.row(
        translated(locale, "Log"),
        log.display().to_string(),
        move |ui, app| {
            if theme::soft_button(
                ui,
                &palette,
                Some(Icon::FileText),
                &crate::i18n::gettext(app.locale, "Open"),
                false,
            )
            .clicked()
            {
                app.actions.push(Action::OpenLog(log.clone()));
            }
            // ZFPlus: the folder the log and its earlier copy are in.
            if let Some(folder) = log.parent()
                && theme::soft_button(
                    ui,
                    &palette,
                    Some(Icon::ExternalLink),
                    &crate::i18n::gettext(app.locale, "Open folder"),
                    false,
                )
                .clicked()
            {
                app.actions.push(Action::OpenFolder(folder.to_path_buf()));
            }
        },
    );

    let diagnostics = diagnostics_section(app);

    let mut about_section = Section::new(translated(locale, "About"));
    about_section.block(
        vec![
            "ZapFast".into(),
            translated(locale, "Keyboard shortcuts"),
            translated(locale, "Source code"),
        ],
        |ui, app| about(app, ui),
    );

    let enhancements = plus_sections();
    let enhancements_last = enhancements_last();
    let mut sections = if enhancements_last {
        Vec::new()
    } else {
        enhancements
    };
    sections.extend([
        appearance,
        chats,
        notifications,
        devices,
        privacy,
        system,
        account_section,
        files,
        diagnostics,
        about_section,
    ]);
    if enhancements_last {
        sections.extend(plus_sections());
    }
    sections
}

/// Settings > Diagnostics: performance recording, its report and folder.
fn diagnostics_section(app: &App) -> Section {
    let palette = app.palette;
    let folder = app.dirs.diagnostics();
    let mut section = Section::new(Text::from("Diagnostics"));
    section.toggle(
        "Record performance",
        "Writes CPU use and frame times to prof.csv and prof-summary.txt, once a second, while it is on. Only numbers and names of parts of ZFPlus: no messages, names or phone numbers. Press F12 to see the numbers live. Turn it off when you are done.",
        |settings| &mut settings.plus.diagnostics,
    );
    section.toggle(
        "Show memory and CPU in the left rail",
        "ZFPlus's own memory and CPU, as Task Manager counts them, with the last minute of each, in the empty part of the left rail. Click it to see what holds the memory.",
        |settings| &mut settings.plus.usage_meter,
    );
    section.row(
        "Warn when memory passes",
        "A notification when ZFPlus's own memory goes over this. Use − and + to pick, 100 MB at a time; Off never warns.",
        move |ui, app| {
            let limit = app.settings.plus.memory_alert_mb;
            let mut changed = None;
            if theme::soft_button(ui, &palette, None, "+", false)
                .on_hover_text("Higher")
                .clicked()
            {
                changed = Some((limit / 100 * 100 + 100).clamp(200, 4000));
            }
            let label = if limit == 0 {
                "Off".to_owned()
            } else {
                format!("{limit} MB")
            };
            ui.add_sized(
                [84.0, 24.0],
                egui::Label::new(
                    egui::RichText::new(label)
                        .font(theme::medium(13.5))
                        .color(if limit == 0 { palette.secondary } else { palette.text }),
                ),
            );
            if theme::soft_button(ui, &palette, None, "−", false)
                .on_hover_text("Lower, down to Off")
                .clicked()
            {
                changed = Some(if limit <= 200 { 0 } else { limit / 100 * 100 - 100 });
            }
            if let Some(limit) = changed {
                app.settings.plus.memory_alert_mb = limit;
                app.actions.push(Action::SettingsChanged);
            }
        },
    );
    section.row(
        "Copy performance report",
        "The summary of the current recording, or of the last one, to paste in a message.",
        {
            let folder = folder.clone();
            move |ui, app| {
                if theme::soft_button(ui, &palette, Some(Icon::Copy), "Copy", false).clicked() {
                    match crate::prof::report(&folder) {
                        Some(report) => {
                            ui.ctx().copy_text(report);
                            app.toast("Performance report copied");
                        }
                        None => {
                            app.toast("Nothing recorded yet. Turn on Record performance first.")
                        }
                    }
                }
            }
        },
    );
    // A block, not a row: a row's control sits in a narrow column at the
    // right, where the results would wrap a letter per line.
    section.block(vec![Text::from("Feature check")], move |ui, app| {
        let id = egui::Id::unique("zfplus-feature-check");
        widgets::setting_row(
            ui,
            &palette,
            "Feature check",
            "Checks on this computer: the WhatsApp link, the Private Mode blur, the tray icon, notifications, starting with the computer and updates. Copy the result to paste in a message.",
            |ui| {
                if theme::soft_button(ui, &palette, Some(Icon::Refresh), "Run check", false)
                    .clicked()
                {
                    let checks = crate::feature_check::run(app);
                    ui.ctx().data_mut(|data| data.insert_temp(id, checks));
                }
                let shown: Option<Vec<crate::feature_check::Check>> =
                    ui.ctx().data(|data| data.get_temp(id));
                if let Some(checks) = &shown
                    && theme::soft_button(ui, &palette, Some(Icon::Copy), "Copy", false).clicked()
                {
                    ui.ctx().copy_text(crate::feature_check::report(checks));
                    app.toast("Feature check copied");
                }
            },
        );
        let shown: Option<Vec<crate::feature_check::Check>> =
            ui.ctx().data(|data| data.get_temp(id));
        if shown.is_some() {
            ui.add_space(4.0);
        }
        for check in shown.unwrap_or_default() {
                use crate::feature_check::Status;
                let color = match check.status {
                    Status::Good => palette.accent,
                    Status::Note => palette.secondary,
                    Status::Problem => palette.danger,
                };
                theme::paragraph(
                    ui,
                    format!("{}  {}: {}", check.status.mark(), check.name, check.detail),
                    theme::regular(12.5),
                    color,
                );
            }
        // ZFPlus: the feature log's counts, as the feature report has them.
        if ui.ctx().data(|data| data.get_temp::<Vec<crate::feature_check::Check>>(id)).is_some() {
            for line in crate::plus_log::summary() {
                theme::paragraph(ui, format!("·  {line}"), theme::regular(12.5), palette.secondary);
            }
        }
        ui.add_space(6.0);
    });
    // ZFPlus: how much each feature logs, and the report to send.
    section.block(
        vec![Text::from("Feature log"), Text::from("Copy feature report")],
        move |ui, app| {
            widgets::setting_row(
                ui,
                &palette,
                "Feature log",
                "Each ZFPlus feature logs under its own tag (plus:status, plus:privacy and so on): counts, timings and error kinds, never messages, names or numbers. Detail logs more, Off only warnings.",
                |ui| {
                    let mut plus = app.settings.plus;
                    for level in [0, 1, 2] {
                        ui.radio_value(&mut plus.feature_log, level, crate::plus_log::level_name(level));
                    }
                    if plus != app.settings.plus {
                        app.settings.plus = plus;
                        crate::plus::set(plus);
                        app.actions.push(Action::SettingsChanged);
                    }
                },
            );
            ui.horizontal(|ui| {
                if theme::soft_button(ui, &palette, Some(Icon::Copy), "Copy feature report", false)
                    .clicked()
                {
                    let checks = crate::feature_check::run(app);
                    ui.ctx().copy_text(crate::feature_check::report(&checks));
                    app.toast("Feature report copied");
                }
            });
            ui.add_space(6.0);
        },
    );
    section.row(
        "App folder",
        crate::plus_uninstall::app_folder()
            .map(|folder| folder.display().to_string())
            .unwrap_or_default(),
        move |ui, app| {
            if theme::soft_button(ui, &palette, Some(Icon::ExternalLink), "Open folder", false)
                .clicked()
                && let Some(folder) = crate::plus_uninstall::app_folder()
            {
                app.actions.push(Action::OpenFolder(folder));
            }
        },
    );
    section.row(
        "Remove ZFPlus",
        "Uninstalls the app from this computer, and if you choose, everything it keeps here.",
        move |ui, app| {
            if theme::pill_button(ui, &palette, "Uninstall…", false).clicked() {
                app.actions
                    .push(Action::ShowDialog(Dialog::ConfirmUninstall));
            }
        },
    );
    section.row(
        "Diagnostics folder",
        folder.display().to_string(),
        move |ui, app| {
            if theme::soft_button(ui, &palette, Some(Icon::ExternalLink), "Open folder", false)
                .clicked()
            {
                let _ = std::fs::create_dir_all(&folder);
                app.actions.push(Action::OpenFolder(folder.clone()));
            }
        },
    );
    section
}

#[cfg(any(test, feature = "demo"))]
thread_local! {
    static ENHANCEMENTS_LAST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Demo tours film ZapFast's own Settings: their scripts point at rows
/// where ZapFast has them, so there ZFPlus's Enhancements come last.
#[cfg(any(test, feature = "demo"))]
pub fn set_enhancements_last(last: bool) {
    ENHANCEMENTS_LAST.with(|cell| cell.set(last));
}

fn enhancements_last() -> bool {
    #[cfg(any(test, feature = "demo"))]
    return ENHANCEMENTS_LAST.with(std::cell::Cell::get);
    #[cfg(not(any(test, feature = "demo")))]
    false
}

/// One Enhancements option: a field of the Plus settings.
type PlusField = fn(&mut crate::plus::PlusSettings) -> &mut bool;

/// One line of an Enhancements group: a box you tick, or a fixed line that
/// says ZapFast already behaves that way.
#[derive(Clone, Copy)]
enum PlusOption {
    Tick(&'static str, &'static str, PlusField),
    Always(&'static str, &'static str),
}

/// The Enhancements page, after WA Web Plus: three groups, each a master
/// switch over the boxes under it.
fn plus_sections() -> Vec<Section> {
    use PlusOption::{Always, Tick};
    let private: Vec<PlusOption> = vec![
        Tick(
            "Show the Private Mode eye in the left rail",
            "On: Private Mode works while this switch and the eye above the star are both on, so the eye turns it on and off in one click. Off: this switch alone turns it on and off.",
            |p| &mut p.show_eye_button,
        ),
        Tick(
            "Blur contact names",
            "Names in the chat list, the chat header and group senders. Hover to reveal.",
            |p| &mut p.blur_names,
        ),
        Tick(
            "Blur contact photos",
            "Profile pictures. Hover to reveal.",
            |p| &mut p.blur_photos,
        ),
        Tick(
            "Blur recent messages",
            "The last-message preview in the chat list. Hover to reveal.",
            |p| &mut p.blur_recent,
        ),
        Tick(
            "Blur conversation messages",
            "Every bubble in the open chat. Hover a message to read it.",
            |p| &mut p.blur_messages,
        ),
        Tick(
            "Blur message composer input",
            "What you are typing. Hover the box to see it.",
            |p| &mut p.blur_composer,
        ),
    ];
    let privacy: Vec<PlusOption> = vec![
        Tick(
            "Hide typing status",
            "Nobody sees \"typing…\" from you.",
            |p| &mut p.hide_typing,
        ),
        Always(
            "Hide recording status",
            "ZapFast never sends \"recording audio…\".",
        ),
        Always(
            "View statuses privately",
            "Statuses opened on the Status page never tell their sender they were seen.",
        ),
        Tick(
            "Play audio messages privately",
            "The blue microphone (played) is not sent to the sender.",
            |p| &mut p.play_privately,
        ),
        Tick(
            "Disable read receipts",
            "No blue ticks are sent when you read a chat.",
            |p| &mut p.disable_read_receipts,
        ),
        Tick(
            "Hide online status (Invisible Mode)",
            "Never announce yourself as online. Your phone keeps its notifications.",
            |p| &mut p.hide_online,
        ),
        Tick(
            "Disable calls",
            "Calls never ring or start on this computer: the call buttons go, and a call rings on your phone only, with a notification here saying who is calling.",
            |p| &mut p.disable_calls,
        ),
        Tick(
            "Restore deleted messages",
            "When someone deletes a message for everyone, it stays in the chat here, marked Deleted, with its words or photo. Only messages this computer received before they were deleted; your own deletions still go.",
            |p| &mut p.restore_deleted,
        ),
        Tick(
            "Hide unread count",
            "The number of unread chats is left off the taskbar (or Dock) icon and the tray icon, so nobody nearby sees it. Inside the window the counts stay.",
            |p| &mut p.hide_unread_count,
        ),
    ];
    let custom: Vec<PlusOption> = vec![
        Tick(
            "Install updates automatically",
            "When a new ZFPlus release is out (it follows every official ZapFast release), download it, install it and restart by itself. It waits while you are in a call, recording, or typing.",
            |p| &mut p.auto_install_updates,
        ),
        Tick(
            "Notify about online activities",
            "A notification when a contact from your recent chats comes online (at most once in five minutes each). WhatsApp only says so for people who share their online status.",
            |p| &mut p.notify_online,
        ),
        Tick(
            "Notify about typing and recording activities",
            "A notification when someone starts typing or recording to you in a chat that is not open.",
            |p| &mut p.notify_typing,
        ),
        Tick(
            "Prevent chats list jumping on message submission",
            "The chat you are writing in stays where it is in the list while it is open, and moves to the top once you leave it. Forwards, status replies and reactions move their chat up at once.",
            |p| &mut p.prevent_list_jump,
        ),
        Tick(
            "Keep search results after replying",
            "Enter in the chat list's search opens the chat and leaves the search and its results in place, so you can reply and go on to the next result. Escape still clears it.",
            |p| &mut p.keep_search,
        ),
        Tick(
            "Full chat history when linking",
            "When this computer is linked, ask the phone for every chat's history from the last year, as WhatsApp for Windows does, not only recent messages. It takes effect at the next link, and the first sync takes longer. Older than that, use Load all messages from phone in a chat's menu.",
            |p| &mut p.full_history,
        ),
        Always(
            "Set custom chat background image",
            "Settings → Appearance → Wallpaper → Choose image.",
        ),
    ];
    let buttons: Vec<PlusOption> = vec![
        Tick(
            "Like button",
            "A 👍 beside each message you hover, one click to react.",
            |p| &mut p.like_button,
        ),
        Tick(
            "Pin chat button",
            "Pin or unpin the open chat from its header.",
            |p| &mut p.pin_button,
        ),
        Tick(
            "Start new chat",
            "A button beside New chat: pick the country code, type any number and message it without saving the contact.",
            |p| &mut p.new_chat_button,
        ),
        Tick(
            "Mark conversation as read/unread",
            "A button in the chat header.",
            |p| &mut p.mark_unread_button,
        ),
        Tick(
            "Translate message button",
            "Translates a message into the interface language through Google Translate. Only the message you click is sent.",
            |p| &mut p.translate_button,
        ),
    ];
    let mut sections = Vec::new();
    for (title, master_title, master_description, master, options) in [
        (
            "Enhancements · Private Mode",
            "Private Mode",
            "Anti screen and status spying.",
            (|settings: &mut Settings| &mut settings.plus.private_mode)
                as fn(&mut Settings) -> &mut bool,
            private,
        ),
        (
            "Enhancements · Hidden activity",
            "Hidden activity",
            "Works whenever ticked, with or without Private Mode. Disable read receipts and Hide typing status are the same switches as Send read receipts and Show when you are typing.",
            (|settings: &mut Settings| &mut settings.plus.privacy_tricks)
                as fn(&mut Settings) -> &mut bool,
            privacy,
        ),
        (
            "Enhancements · Customizations",
            "Customizations",
            "Other different useful functions.",
            (|settings: &mut Settings| &mut settings.plus.customizations)
                as fn(&mut Settings) -> &mut bool,
            custom,
        ),
        (
            "Enhancements · Extra buttons",
            "Extra buttons",
            "Add new buttons with additional functions.",
            (|settings: &mut Settings| &mut settings.plus.extra_buttons)
                as fn(&mut Settings) -> &mut bool,
            buttons,
        ),
    ] {
        let mut section = Section::new(Text::from(title));
        section.toggle(master_title, master_description, master);
        let blur_strength = title.ends_with("Private Mode");
        let mut keywords: Vec<Text> = options
            .iter()
            .map(|option| match option {
                Tick(label, _, _) | Always(label, _) => Text::from(*label),
            })
            .collect();
        if blur_strength {
            keywords.push(Text::from("Blur strength"));
            keywords.push(Text::from("Blur in"));
        }
        section.block(keywords, move |ui, app| {
            let active = *master(&mut app.settings);
            for option in options {
                plus_option(ui, app, option, active);
            }
            // ZFPlus: where it blurs: All, or each section. The eye's menu
            // in the rail shares these.
            if blur_strength {
                let palette = app.palette;
                ui.add_space(6.0);
                theme::text(ui, "Blur in", theme::medium(13.5), palette.text);
                let mut plus = app.settings.plus;
                let all = plus.blur_sections == crate::plus::Section::ALL_BITS;
                if plus_tick(ui, &palette, "All", all, active) {
                    crate::plus::set_all(&mut plus, !all);
                }
                for section in crate::plus::Section::ALL {
                    let ticked = plus.blur_sections & section.bit() != 0;
                    if plus_tick(ui, &palette, section.label(), ticked, active) {
                        crate::plus::set_section(&mut plus, section, !ticked);
                    }
                }
                if plus != app.settings.plus {
                    app.settings.plus = plus;
                    crate::plus::set(plus);
                    app.actions.push(Action::SettingsChanged);
                }
            }
            // ZFPlus: how strong the blur is.
            if blur_strength {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    theme::text(ui, "Blur strength", theme::regular(13.5), app.palette.text);
                    let mut level = app.settings.plus.blur_level.clamp(1, 10);
                    let slider = ui
                        .add(egui::Slider::new(&mut level, 1..=10).show_value(true))
                        .on_hover_text("1 is light; 10 leaves only colours.");
                    if slider.changed() {
                        app.settings.plus.blur_level = level;
                        app.actions.push(Action::SettingsChanged);
                    }
                });
            }
            ui.add_space(8.0);
        });
        sections.push(section);
    }
    // ZFPlus: Mode Hemat, one switch, and each part on its own.
    let mut saver = Section::new(Text::from("Enhancements · Mode Hemat"));
    saver.toggle(
        "Mode Hemat",
        "Saves memory, processor and battery in one go. Untick any part you want to keep as it was. The leaf in the left rail turns it on and off.",
        |settings: &mut Settings| &mut settings.plus.saver,
    );
    saver.toggle(
        "Show the Mode Hemat leaf in the left rail",
        "One click on the leaf, under the Private Mode eye, turns Mode Hemat on and off.",
        |settings: &mut Settings| &mut settings.plus.show_saver_button,
    );
    saver.block(
        crate::plus_saver::Part::ALL
            .iter()
            .map(|part| Text::from(part.label()))
            .collect(),
        |ui, app| {
            let palette = app.palette;
            let active = app.settings.plus.saver;
            let mut parts = app.settings.plus.saver_parts;
            for part in crate::plus_saver::Part::ALL {
                let on = crate::plus_saver::has(parts, part);
                if plus_tick(ui, &palette, part.label(), on, active) {
                    parts = crate::plus_saver::toggle(parts, part, !on);
                }
            }
            let mut release = app.settings.plus.saver_release_mb;
            ui.horizontal(|ui| {
                ui.add_space(26.0);
                theme::text(
                    ui,
                    "Give memory back past",
                    theme::regular(13.5),
                    palette.secondary,
                );
                ui.add(
                    egui::DragValue::new(&mut release)
                        .range(50..=2000)
                        .speed(5)
                        .suffix(" MB"),
                );
                theme::text(
                    ui,
                    "(Task Manager's Memory column)",
                    theme::regular(12.5),
                    palette.dim,
                );
            });
            if parts != app.settings.plus.saver_parts
                || release != app.settings.plus.saver_release_mb
            {
                app.settings.plus.saver_parts = parts;
                app.settings.plus.saver_release_mb = release;
                crate::plus::set(app.settings.plus);
                app.actions.push(Action::SettingsChanged);
            }
            ui.add_space(8.0);
        },
    );
    sections.push(saver);
    sections
}

/// Draws one Enhancements box.
/// ZFPlus: a tick row drawn as the Enhancements' own (a filled box with a
/// check), for options kept outside `PlusOption`. Whether it was clicked.
pub(crate) fn plus_tick(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    label: &str,
    value: bool,
    active: bool,
) -> bool {
    // As wide as its words (a menu fits its longest), at most the room.
    let words = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::regular(13.5), palette.text)
        .size()
        .x;
    let width = ui.available_width().min(words + 40.0).max(60.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 28.0), Sense::click());
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter()
                .rect_filled(rect.expand2(vec2(6.0, 0.0)), 6.0, palette.surface_hover);
        }
        let ink = if active {
            palette.text
        } else {
            palette.secondary
        };
        let tick = Rect::from_min_size(pos2(rect.left(), rect.center().y - 8.0), Vec2::splat(16.0));
        if value {
            let fill = if active { palette.accent } else { palette.dim };
            ui.painter().rect_filled(tick, 3.0, fill);
            theme::paint_icon(ui, Icon::Check, tick.shrink(1.5), 13.0, palette.on_accent);
        } else {
            ui.painter().rect_stroke(
                tick,
                3.0,
                Stroke::new(1.5, palette.secondary),
                egui::StrokeKind::Inside,
            );
        }
        ui.painter().text(
            pos2(tick.right() + 10.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            theme::regular(13.5),
            ink,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn plus_option(ui: &mut egui::Ui, app: &mut App, option: PlusOption, active: bool) {
    let palette = app.palette;
    let (label, hint, field, fixed) = match option {
        PlusOption::Tick(label, hint, field) => (label, hint, Some(field), false),
        PlusOption::Always(label, hint) => (label, hint, None, true),
    };
    let value = field.is_none_or(|field| *field(&mut app.settings.plus));
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), 28.0),
        if fixed {
            Sense::hover()
        } else {
            Sense::click()
        },
    );
    if ui.is_rect_visible(rect) {
        if response.hovered() && !fixed {
            ui.painter()
                .rect_filled(rect.expand2(vec2(6.0, 0.0)), 6.0, palette.surface_hover);
        }
        let ink = if active && !fixed {
            palette.text
        } else {
            palette.secondary
        };
        let tick = Rect::from_min_size(pos2(rect.left(), rect.center().y - 8.0), Vec2::splat(16.0));
        if value {
            let fill = if active && !fixed {
                palette.accent
            } else {
                palette.dim
            };
            ui.painter().rect_filled(tick, 3.0, fill);
            theme::paint_icon(ui, Icon::Check, tick.shrink(1.5), 13.0, palette.on_accent);
        } else {
            ui.painter().rect_stroke(
                tick,
                3.0,
                Stroke::new(1.5, palette.secondary),
                egui::StrokeKind::Inside,
            );
        }
        ui.painter().text(
            pos2(tick.right() + 10.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            theme::regular(13.5),
            ink,
        );
    }
    let response = response.on_hover_text(hint);
    if let Some(field) = field
        && response.clicked()
    {
        let slot = field(&mut app.settings.plus);
        *slot = !*slot;
        app.actions.push(Action::SettingsChanged);
    }
}

/// The app lock: a password, how long ZapFast may go unused, and the form
/// that sets, changes, or removes the password.
fn app_lock_rows(app: &App, privacy: &mut Section) {
    use crate::app_lock::FormMode;
    let locale = app.locale;
    let palette = app.palette;
    let enabled = app.settings.app_lock_hash.is_some();
    privacy.row(
        translated(locale, "App lock"),
        translated(
            locale,
            "Asks for a password at start and after a while unused. It keeps people using this computer out of your chats and encrypts nothing more. A forgotten password means unlinking.",
        ),
        move |ui, app| {
            use crate::i18n::gettext;
            // The row lays its controls out from the right.
            let modes = if enabled {
                vec![
                    (FormMode::TurnOff, gettext(app.locale, "Turn off…")),
                    (FormMode::Change, gettext(app.locale, "Change password…")),
                ]
            } else {
                vec![(FormMode::Set, gettext(app.locale, "Set password…"))]
            };
            for (mode, label) in modes {
                if theme::soft_button(ui, &palette, None, &label, false).clicked() {
                    app.actions.push(Action::AppLockForm(Some(mode)));
                }
            }
        },
    );
    if app.app_lock.form.is_some() {
        // Found by the same words as its row, so a search keeps them together.
        privacy.block(
            vec![
                translated(locale, "App lock"),
                translated(locale, "Lock after"),
            ],
            app_lock_form,
        );
    }
    if enabled {
        // ZFPlus: lock as soon as the window is left.
        privacy.toggle(
            "Lock when minimized or closed to the tray",
            "Locks ZFPlus at once when its window is minimized or closed to the tray.",
            |settings| &mut settings.plus.lock_on_minimize,
        );
        privacy.row(
            "Lock when inactive",
            "Locks ZFPlus when nothing has been done in its window this long: no key, click, scroll or pointer movement over it. Use − and + to pick 1 to 10 minutes; below 1 turns it off.",
            move |ui, app| {
                let minutes = app.settings.plus.lock_inactive_minutes.min(10);
                let mut changed = None;
                if theme::soft_button(ui, &palette, None, "+", false)
                    .on_hover_text("Longer")
                    .clicked()
                {
                    changed = Some((minutes + 1).min(10));
                }
                let label = if minutes == 0 {
                    "Off".to_owned()
                } else if minutes == 1 {
                    "1 minute".to_owned()
                } else {
                    format!("{minutes} minutes")
                };
                ui.add_sized(
                    [84.0, 24.0],
                    egui::Label::new(
                        egui::RichText::new(label)
                            .font(theme::medium(13.5))
                            .color(if minutes == 0 { palette.secondary } else { palette.text }),
                    ),
                );
                if theme::soft_button(ui, &palette, None, "−", false)
                    .on_hover_text("Shorter")
                    .clicked()
                {
                    changed = Some(minutes.saturating_sub(1));
                }
                if let Some(minutes) = changed {
                    app.settings.plus.lock_inactive_minutes = minutes;
                    app.actions.push(Action::SettingsChanged);
                }
            },
        );
        privacy.row(
            translated(locale, "Lock after"),
            keyed(translated(
                locale,
                "Time without using ZapFast, also counted while it is in the tray. Ctrl+Shift+L locks it at once.",
            )),
            move |ui, app| {
                let selected = app.settings.app_lock_after;
                let response = egui::ComboBox::from_id_salt("app_lock_after")
                    .selected_text(selected.label(app.locale))
                    .width(200.0_f32.min(ui.available_width()))
                    .show_ui(ui, |ui| {
                        for after in crate::settings::AutoLock::ALL {
                            if theme_option(
                                ui,
                                &palette,
                                after.label(app.locale).as_ref(),
                                after == selected,
                            ) {
                                app.actions.push(Action::SetAutoLock(after));
                            }
                        }
                    });
                theme::reveal_focus(&response.response);
            },
        );
    }
}

/// The password form under the app lock row. Its fields belong to the view;
/// the passwords leave them only for the checking thread.
fn app_lock_form(ui: &mut egui::Ui, app: &mut App) {
    use crate::app_lock::{FormError, FormMode, MIN_PASSWORD_CHARS};
    use crate::i18n::gettext;
    let palette = app.palette;
    let locale = app.locale;
    let Some(form) = app.app_lock.form.as_mut() else {
        return;
    };
    let mode = form.mode;
    let busy = form.busy;
    let mut submit = false;
    ui.add_space(4.0);
    theme::text(
        ui,
        match mode {
            FormMode::Set => gettext(locale, "Set an app lock password"),
            FormMode::Change => gettext(locale, "Change the app lock password"),
            FormMode::TurnOff => gettext(locale, "Turn off the app lock"),
        },
        theme::semibold(14.0),
        palette.text,
    );
    let count = MIN_PASSWORD_CHARS.to_string();
    let mut fields: Vec<(&mut String, String, &'static str)> = Vec::new();
    if mode != FormMode::Set {
        fields.push((
            &mut form.current,
            gettext(locale, "Current password").into_owned(),
            "app-lock-current",
        ));
    }
    if mode != FormMode::TurnOff {
        fields.push((
            &mut form.new,
            gettext(locale, "New password, at least {count} characters").replace("{count}", &count),
            "app-lock-new",
        ));
        fields.push((
            &mut form.confirm,
            gettext(locale, "Type the new password again").into_owned(),
            "app-lock-confirm",
        ));
    }
    let focus_first = ui.memory(|memory| memory.focused().is_none());
    for (index, (text, hint, id)) in fields.into_iter().enumerate() {
        let id = egui::Id::unique(id);
        // TextEdit surrenders focus on Enter; take the key before drawing it.
        submit |= ui.memory(|memory| memory.has_focus(id))
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        let response = ui.add_enabled(
            !busy,
            egui::TextEdit::singleline(text)
                .id(id)
                .password(true)
                .hint_text(hint)
                .font(theme::regular(13.0))
                .desired_width(320.0_f32.min(ui.available_width())),
        );
        if index == 0 && focus_first && !busy {
            response.request_focus();
        }
    }
    let error = form.error.map(|error| match error {
        FormError::TooShort => gettext(locale, "The password needs at least {count} characters.")
            .replace("{count}", &count),
        FormError::Mismatch => gettext(locale, "The two new passwords are different.").into_owned(),
        FormError::WrongCurrent => gettext(locale, "Wrong password. Try again.").into_owned(),
    });
    if let Some(error) = error {
        widgets::rich_text(ui, &error, theme::regular(12.5), palette.danger);
    }
    ui.horizontal(|ui| {
        let confirm = match mode {
            FormMode::Set => gettext(locale, "Turn on"),
            FormMode::Change => gettext(locale, "Change password"),
            FormMode::TurnOff => gettext(locale, "Turn off"),
        };
        submit |= ui
            .add_enabled_ui(!busy, |ui| theme::pill_button(ui, &palette, &confirm, true))
            .inner
            .clicked();
        if busy {
            theme::spinner(ui, 16.0, palette.accent);
        } else if theme::pill_button(ui, &palette, &gettext(locale, "Cancel"), false).clicked() {
            app.actions.push(Action::AppLockForm(None));
        }
    });
    ui.add_space(10.0);
    if submit && !busy {
        app.actions.push(Action::SubmitAppLockForm);
    }
}

/// A translated description that names keys, with Cmd and Option on macOS.
/// The search still finds it by its English source.
fn keyed(text: Text) -> Text {
    Text {
        shown: super::keys::label(&text.shown).into(),
        source: text.source,
    }
}

/// The theme menu and the button that opens the themes folder.
fn theme_picker(ui: &mut egui::Ui, app: &mut App) {
    let palette = app.palette;
    ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
        let selected = app
            .settings
            .custom_theme
            .as_deref()
            .map(|name| fastframe_theme::display_name(name).to_owned())
            .unwrap_or_else(|| app.settings.theme.said(app.locale).into_owned());
        let response = egui::ComboBox::from_id_salt("appearance_theme")
            .selected_text(" ")
            .width(200.0_f32.min(ui.available_width()))
            .height(320.0)
            .show_ui(ui, |ui| {
                for &choice in ThemeChoice::ALL {
                    if theme_option(
                        ui,
                        &palette,
                        &choice.said(app.locale),
                        app.settings.custom_theme.is_none() && app.settings.theme == choice,
                    ) {
                        app.actions.push(Action::SetTheme(choice));
                    }
                }
                if app.custom_themes.picker_themes().next().is_some() {
                    ui.separator();
                }
                for custom in app.custom_themes.picker_themes() {
                    if theme_option(
                        ui,
                        &palette,
                        fastframe_theme::display_name(&custom.filename),
                        app.settings.custom_theme.as_deref() == Some(custom.filename.as_str()),
                    ) {
                        app.actions
                            .push(Action::SetCustomTheme(custom.filename.clone()));
                    }
                }
            });
        theme::reveal_focus(&response.response);
        let rect = response.response.rect;
        let text = widgets::line(
            ui,
            &selected,
            theme::regular(14.0),
            palette.text,
            rect.width() - 36.0,
            1,
        );
        text.paint(
            ui,
            egui::pos2(rect.left() + 8.0, rect.center().y - text.size().y / 2.0),
            palette.text,
        );
        response.response.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(
                egui::Role::ComboBox,
                ui.is_enabled(),
                crate::i18n::gettext(app.locale, "Theme"),
            );
            info.current_text_value = Some(selected.to_owned());
            info
        });
        if theme::soft_button(
            ui,
            &palette,
            Some(Icon::ExternalLink),
            &crate::i18n::gettext(app.locale, "Open themes folder"),
            false,
        )
        .clicked()
        {
            app.actions.push(Action::OpenThemesFolder);
        }
        if theme::soft_button(
            ui,
            &palette,
            Some(Icon::ExternalLink),
            &crate::i18n::gettext(app.locale, "How to make a theme"),
            false,
        )
        .clicked()
        {
            app.actions.push(Action::OpenUrl(THEMES_GUIDE.to_owned()));
        }
    });
}

/// The website's page on writing a theme.
const THEMES_GUIDE: &str = "https://zapfast.rocks/themes/";

/// The interface language menu.
fn font_picker(ui: &mut egui::Ui, app: &mut App) {
    use crate::settings::FontChoice;
    let palette = app.palette;
    let selected = app.settings.font;
    // "Inter" is a name; "System" is a word.
    let label = |choice: FontChoice| match choice {
        FontChoice::System => crate::i18n::gettext(app.locale, "System").into_owned(),
        FontChoice::Inter => choice.label().to_owned(),
    };
    let response = egui::ComboBox::from_id_salt("interface_font")
        .selected_text(label(selected))
        .width(200.0_f32.min(ui.available_width()))
        .show_ui(ui, |ui| {
            for choice in FontChoice::ALL {
                if theme_option(ui, &palette, &label(choice), selected == choice) {
                    app.actions.push(Action::SetFont(choice));
                }
            }
        });
    theme::reveal_focus(&response.response);
}

fn language_picker(ui: &mut egui::Ui, app: &mut App) {
    let palette = app.palette;
    let selected = app.settings.interface_language;
    let label = match selected {
        Some(locale) => locale.label().to_owned(),
        None => crate::i18n::gettext(app.locale, "Auto").into_owned(),
    };
    let response = egui::ComboBox::from_id_salt("interface_language")
        .selected_text(label)
        .width(200.0_f32.min(ui.available_width()))
        .show_ui(ui, |ui| {
            if theme_option(
                ui,
                &palette,
                crate::i18n::gettext(app.locale, "Auto").as_ref(),
                selected.is_none(),
            ) {
                app.actions.push(Action::SetInterfaceLanguage(None));
            }
            for locale in Locale::ALL {
                if theme_option(ui, &palette, locale.label(), selected == Some(locale)) {
                    app.actions.push(Action::SetInterfaceLanguage(Some(locale)));
                }
            }
        });
    theme::reveal_focus(&response.response);
}

/// Wallpaper colour picker and live preview.
pub fn wallpaper_show(app: &mut App, ui: &mut egui::Ui) {
    super::banner(app, ui);
    let palette = app.palette;
    let body_height = ui.available_height().max(0.0);
    ui.with_layout(
        Layout::left_to_right(Align::Min).with_main_align(Align::Min),
        |ui| {
            const HEADER_HEIGHT: f32 = 52.0;
            const MIN_PREVIEW_WIDTH: f32 = 180.0;
            let total_width = ui.available_width();
            let left_width = (total_width * 0.42)
                .clamp(220.0, 520.0)
                .min((total_width - MIN_PREVIEW_WIDTH).max(0.0));
            let palette_width = (left_width - 40.0).max(0.0);
            let preview_width = (total_width - left_width).max(0.0);
            ui.allocate_ui_with_layout(
                vec2(left_width, body_height),
                Layout::top_down(Align::Min).with_main_align(Align::Min),
                |ui| {
                    let section = ui.max_rect();
                    let header = Rect::from_min_size(
                        section.left_top(),
                        vec2(left_width, HEADER_HEIGHT),
                    );
                    ui.painter().rect_filled(header, 0.0, palette.panel);
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(header)
                            .layout(
                                Layout::left_to_right(Align::Center)
                                    .with_main_align(Align::Min),
                            ),
                        |ui| {
                            ui.add_space(24.0);
                            if theme::icon_button(
                                ui,
                                Icon::ArrowLeft,
                                20.0,
                                palette.secondary,
                                palette.text,
                                crate::i18n::gettext(app.locale, "Back to settings").as_ref(),
                            )
                            .clicked()
                            {
                                app.actions.push(Action::Open(Page::Settings));
                            }
                            theme::text(
                                ui,
                                crate::i18n::gettext(app.locale, "Set chat wallpaper"),
                                theme::bold(18.0),
                                palette.text,
                            );
                        },
                    );

                    let palette_rect = Rect::from_min_size(
                        pos2(section.left() + 20.0, header.bottom() + 20.0),
                        vec2(palette_width, (body_height - HEADER_HEIGHT - 20.0).max(0.0)),
                    );
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(palette_rect)
                            .layout(Layout::top_down(Align::Min).with_main_align(Align::Min)),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("wallpaper-palette")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.allocate_ui_with_layout(
                                        vec2(palette_width, 28.0),
                                        Layout::top_down(Align::Center),
                                        |ui| {
                                            let mut doodles = app.settings.show_wallpaper;
                                            let checkbox = ui.checkbox(
                                                &mut doodles,
                                                crate::i18n::gettext(app.locale, "Add doodles"),
                                            );
                                            checkbox.on_hover_text(crate::i18n::gettext(
                                                app.locale,
                                                "Show the default doodles over the selected colour.",
                                            ));
                                            if doodles != app.settings.show_wallpaper {
                                                app.actions.push(Action::SetWallpaperDoodles(doodles));
                                            }
                                        },
                                    );
                                    ui.add_space(12.0);
                                    image_buttons(app, ui, palette_width);
                                    ui.add_space(18.0);
                                    let button_width = 80.0;
                                    let item_spacing = ui.spacing().item_spacing.x;
                                    let columns = ((palette_width + item_spacing)
                                        / (button_width + item_spacing))
                                        .floor()
                                        .max(1.0)
                                        as usize;
                                    let grid_width = button_width * columns as f32
                                        + item_spacing * columns.saturating_sub(1) as f32;
                                    ui.horizontal(|ui| {
                                        ui.add_space((palette_width - grid_width).max(0.0) / 2.0);
                                        ui.horizontal_wrapped(|ui| {
                                            let selected =
                                                app.settings.wallpaper_color_for(palette.dark);
                                            for color in WallpaperColor::choices(palette.dark) {
                                                if wallpaper_color_button(
                                                    ui,
                                                    &palette,
                                                    app.locale,
                                                    *color,
                                                    selected,
                                                ) {
                                                    app.actions.push(Action::SetWallpaperColor(*color));
                                                }
                                            }
                                        });
                                    });
                                });
                        },
                    );
                },
            );
            let divider_x = ui.cursor().left();
            let divider_top = ui.cursor().top();
            ui.allocate_ui_with_layout(
                vec2(preview_width, body_height),
                Layout::top_down(Align::Min).with_main_align(Align::Min),
                |ui| {
                    let section = ui.max_rect();
                    let header = Rect::from_min_size(
                        section.left_top(),
                        vec2(preview_width, HEADER_HEIGHT),
                    );
                    ui.painter().rect_filled(header, 0.0, palette.panel);
                    ui.painter().text(
                        header.center(),
                        egui::Align2::CENTER_CENTER,
                        crate::i18n::gettext(app.locale, "Wallpaper preview").as_ref(),
                        theme::bold(18.0),
                        palette.text,
                    );
                    let preview = Rect::from_min_size(
                        header.left_bottom(),
                        vec2(preview_width, (body_height - HEADER_HEIGHT).max(0.0)),
                    );
                    // The same look the chat draws, image and theme colour included.
                    wallpaper::paint_rect(ui, preview, &app.wallpaper());
                },
            );
            ui.painter().line_segment(
                [
                    pos2(divider_x, divider_top),
                    pos2(divider_x, divider_top + body_height),
                ],
                Stroke::new(1.0, palette.outline),
            );
        },
    );
}

/// "Choose image…", and "Remove image" while one is set, centred over the
/// colours. An image replaces the colour and doodles in the chat.
fn image_buttons(app: &mut App, ui: &mut egui::Ui, width: f32) {
    let palette = app.palette;
    let choose = crate::i18n::gettext(app.locale, "Choose image…");
    let remove = crate::i18n::gettext(app.locale, "Remove image");
    let has_image = app.account().settings.wallpaper_image.is_some();
    let spacing = ui.spacing().item_spacing.x;
    let mut row_width = theme::soft_button_width(ui, &choose, true);
    if has_image {
        row_width += spacing + theme::soft_button_width(ui, &remove, true);
    }
    ui.allocate_ui_with_layout(
        vec2(width, 32.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add_space(((width - row_width) / 2.0).max(0.0));
            if theme::soft_button(ui, &palette, Some(Icon::Image), &choose, false).clicked() {
                app.actions.push(Action::PickWallpaperImage);
            }
            if has_image
                && theme::soft_button(ui, &palette, Some(Icon::Trash), &remove, false).clicked()
            {
                app.actions.push(Action::RemoveWallpaperImage);
            }
        },
    );
}

/// A wallpaper colour's name in the interface language.
fn wallpaper_label(locale: Locale, color: WallpaperColor) -> String {
    match color {
        WallpaperColor::Theme => {
            crate::i18n::pgettext(locale, "wallpaper colour", "Theme").into_owned()
        }
        color => color.label().to_owned(),
    }
}

fn wallpaper_color_button(
    ui: &mut egui::Ui,
    palette: &Palette,
    locale: Locale,
    color: WallpaperColor,
    selected: WallpaperColor,
) -> bool {
    let fill = color.color32(palette);
    let label = wallpaper_label(locale, color);
    // Theme follows the palette, so its swatch names itself.
    let text = if color == WallpaperColor::Theme {
        egui::RichText::new(label.as_str())
            .font(theme::medium(13.0))
            .color(palette.text)
    } else {
        egui::RichText::new(" ")
    };
    let button = egui::Button::new(text)
        .min_size(Vec2::splat(80.0))
        .fill(fill)
        .stroke(if color == selected {
            Stroke::new(4.0, fill.gamma_multiply(0.5))
        } else if color == WallpaperColor::Theme {
            // Otherwise the swatch vanishes into a panel of the same colour.
            Stroke::new(1.0, palette.outline)
        } else {
            Stroke::NONE
        })
        .corner_radius(CornerRadius::ZERO);
    let response = ui.add(button).on_hover_text(label.as_str());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            ui.is_enabled(),
            color == selected,
            label.as_str(),
        )
    });
    response.clicked()
}

/// The space this account's media cache takes, split by kind, with the
/// button that empties it.
fn storage_usage(ui: &mut egui::Ui, app: &mut App) {
    let palette = app.palette;
    let locale = app.locale;
    let stats = app.storage_stats.unwrap_or_default();
    let measured = app.storage_stats.is_some();
    let total = stats.bytes_total();
    ui.horizontal(|ui| {
        theme::text(
            ui,
            crate::i18n::gettext(locale, "Storage used"),
            theme::medium(14.0),
            palette.text,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let clearing = app.storage_clearing;
            let label = crate::i18n::gettext(locale, "Clear…");
            let clear = ui
                .add_enabled_ui(measured && total > 0 && !clearing, |ui| {
                    theme::soft_button(ui, &palette, Some(Icon::Trash), &label, false)
                })
                .inner;
            if clear.clicked() {
                let id = app.account().id.clone();
                app.actions
                    .push(Action::ShowDialog(Dialog::ConfirmClearMediaCache(id)));
            }
            // A reading that never arrived shows no size rather than zero.
            if measured {
                theme::text(
                    ui,
                    crate::util::bytes(total),
                    theme::semibold(14.0),
                    palette.text,
                );
            }
        });
    });
    ui.add_space(2.0);
    // Each number has a cache of its own: say whose this is.
    let account = app.account().display_label(locale);
    let hint = widgets::line(
        ui,
        &crate::i18n::gettext(
            locale,
            "Photos, videos, stickers and files {account} downloaded to this computer. Clearing them keeps your messages; attachments download again when you open them.",
        )
        .replace("{account}", &account),
        theme::regular(12.5),
        palette.secondary,
        ui.available_width(),
        usize::MAX,
    );
    let (rect, _) = ui.allocate_exact_size(hint.size(), Sense::hover());
    if ui.is_rect_visible(rect) {
        hint.paint(ui, rect.min, palette.secondary);
    }
    if !measured {
        return;
    }
    ui.add_space(10.0);
    // Other only shows when there is something in it.
    for (label, count, bytes, always) in [
        (
            crate::i18n::gettext(locale, "Images"),
            stats.images,
            stats.image_bytes,
            true,
        ),
        (
            crate::i18n::gettext(locale, "Videos and GIFs"),
            stats.videos,
            stats.video_bytes,
            true,
        ),
        (
            crate::i18n::gettext(locale, "Stickers"),
            stats.stickers,
            stats.sticker_bytes,
            true,
        ),
        (
            crate::i18n::gettext(locale, "Other"),
            stats.other,
            stats.other_bytes,
            false,
        ),
    ] {
        if always || count > 0 {
            storage_bar_row(ui, &palette, &label, count, bytes, total);
        }
    }
}

/// One labelled bar: the kind, how many files and how much they weigh, and
/// the share of the total they take.
fn storage_bar_row(
    ui: &mut egui::Ui,
    palette: &Palette,
    label: &str,
    count: u64,
    bytes: u64,
    total: u64,
) {
    ui.horizontal(|ui| {
        theme::text(ui, label, theme::medium(14.0), palette.text);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            theme::text(
                ui,
                format!("{count} · {}", crate::util::bytes(bytes)),
                theme::regular(12.5),
                palette.secondary,
            );
        });
    });
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect_filled(rect, rect.height() / 2.0, palette.outline);
        let width = crate::model::StorageStats::bar_width(bytes, total, rect.width());
        if width > 0.5 {
            ui.painter().rect_filled(
                Rect::from_min_size(rect.min, vec2(width, rect.height())),
                rect.height() / 2.0,
                palette.accent,
            );
        }
    }
    ui.add_space(8.0);
}

/// A titled group of settings on a rounded card.
fn section(
    ui: &mut egui::Ui,
    palette: &Palette,
    title: &str,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    ui.add_space(12.0);
    theme::text(ui, title, theme::bold(18.0), palette.text);
    ui.add_space(8.0);
    Frame::new()
        .fill(theme::blend(palette.panel, palette.surface, 0.5))
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(theme::RADIUS + 2))
        // Every row ends with its own gap, so the bottom margin is smaller.
        .inner_margin(Margin {
            left: 20,
            right: 20,
            top: 16,
            bottom: 6,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
    ui.add_space(8.0);
}

/// The profile picture's side in Settings > Account.
const ACCOUNT_AVATAR: f32 = 56.0;
/// The gap between the picture, the profile, and each account button.
const ACCOUNT_GAP: f32 = 14.0;
/// The least room the profile keeps for its name and number beside the
/// account buttons; with less, the buttons take a row of their own.
const ACCOUNT_NAME_MIN: f32 = 200.0;
/// The pencil beside our name that edits it, and the gap before it.
const ACCOUNT_PENCIL: f32 = 15.0;
const ACCOUNT_PENCIL_GAP: f32 = 6.0;
/// What the pencil takes from the name's row: its button and the gap.
pub(crate) const ACCOUNT_PENCIL_ROOM: f32 =
    ACCOUNT_PENCIL + theme::ICON_BUTTON_PAD + ACCOUNT_PENCIL_GAP;

/// The buttons under our profile, left to right, each with what it does.
/// With other numbers here, unlinking this one also takes it off the
/// switcher; the last one stays, waiting to be linked again.
fn account_buttons(app: &App) -> Vec<(Icon, String, Action)> {
    let leave = if app.has_several_accounts() {
        (
            Icon::LogOut,
            crate::i18n::gettext(app.locale, "Remove this account").to_string(),
            Action::ShowDialog(Dialog::ConfirmRemoveAccount(app.account().id.clone())),
        )
    } else {
        (
            Icon::LogOut,
            crate::i18n::gettext(app.locale, "Unlink this computer").to_string(),
            Action::ShowDialog(Dialog::ConfirmUnlink),
        )
    };
    vec![
        (
            Icon::Plus,
            crate::i18n::gettext(app.locale, "Add account").to_string(),
            Action::AddAccount,
        ),
        leave,
        // ZFPlus: the whole profile, as WhatsApp Web shows it.
        (
            Icon::User,
            crate::i18n::gettext(app.locale, "Profile").to_string(),
            Action::ShowDialog(Dialog::Profile),
        ),
    ]
}

/// Whether account buttons `buttons` points wide fit beside the profile in a
/// row `row` points wide, leaving the name its least room.
fn account_buttons_beside(row: f32, buttons: f32) -> bool {
    row - ACCOUNT_AVATAR - 2.0 * ACCOUNT_GAP - buttons >= ACCOUNT_NAME_MIN
}

/// Our WhatsApp profile, which can be edited in place, and unlinking.
fn account(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let name = app.me_name.clone().unwrap_or_default();
    let me = app.me.clone().unwrap_or_default();
    let phone = crate::model::phone_of(&me)
        .map(crate::util::phone)
        .unwrap_or_else(|| me.clone());
    // The name and About being edited; `None` while not editing.
    let draft_id = ui.scope_id().with("profile_draft");
    let mut draft: Option<(String, String)> = ui.data_mut(|data| data.get_temp(draft_id));
    let mut submitted = false;
    // The buttons are measured in the reader's language: a fixed slot beside
    // the profile let longer labels run over the name and number (#1303).
    let buttons = account_buttons(app);
    let buttons_width = buttons
        .iter()
        .map(|(_, label, _)| theme::soft_button_width(ui, label, true))
        .sum::<f32>()
        + ACCOUNT_GAP * buttons.len().saturating_sub(1) as f32;
    let row = ui.available_width();
    let beside = account_buttons_beside(row, buttons_width);
    let name_width = if beside {
        row - ACCOUNT_AVATAR - 2.0 * ACCOUNT_GAP - buttons_width
    } else {
        row - ACCOUNT_AVATAR - ACCOUNT_GAP
    }
    .max(0.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = ACCOUNT_GAP;
        let picture = app.avatar_full(&me).or_else(|| app.avatar(&me));
        let change_picture = crate::i18n::gettext(app.locale, "Change profile picture");
        if widgets::clickable_avatar(
            ui,
            &palette,
            &name,
            &me,
            ACCOUNT_AVATAR,
            picture.as_deref(),
            &change_picture,
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(change_picture.as_ref())
        .clicked()
        {
            app.actions.push(Action::PickProfilePicture);
        }
        ui.vertical(|ui| {
            ui.set_width(name_width);
            if let Some((draft_name, draft_about)) = &mut draft {
                submitted |= profile_field(
                    ui,
                    &palette,
                    draft_name,
                    &crate::i18n::gettext(app.locale, "Your name"),
                    25,
                );
                ui.add_space(6.0);
                submitted |= profile_field(
                    ui,
                    &palette,
                    draft_about,
                    &crate::i18n::pgettext(app.locale, "profile", "About"),
                    139,
                );
                return;
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = ACCOUNT_PENCIL_GAP;
                let shown = if name.is_empty() {
                    crate::i18n::gettext(app.locale, "Linked device")
                } else {
                    name.clone().into()
                };
                // A long name is cut short of the pencil, so the pair stays
                // inside the room the buttons leave it.
                ui.scope(|ui| {
                    ui.set_max_width((name_width - ACCOUNT_PENCIL_ROOM).max(0.0));
                    theme::text(ui, shown, theme::semibold(16.0), palette.text);
                });
                if theme::icon_button(
                    ui,
                    Icon::Pencil,
                    ACCOUNT_PENCIL,
                    palette.secondary,
                    palette.text,
                    &crate::i18n::gettext(app.locale, "Edit your name and About"),
                )
                .clicked()
                {
                    draft = Some((name.clone(), app.me_about.clone().unwrap_or_default()));
                }
            });
            theme::text(ui, &phone, theme::regular(13.0), palette.secondary);
            if let Some(about) = &app.me_about {
                theme::paragraph(ui, about, theme::regular(13.0), palette.secondary);
            }
        });
        if beside {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Right to left: the last button is the rightmost.
                for (icon, label, action) in buttons.iter().rev() {
                    if theme::soft_button(ui, &palette, Some(*icon), label, false).clicked() {
                        app.actions.push(action.clone());
                    }
                }
            });
        }
    });
    if !beside {
        // Too narrow for the buttons beside the profile: a row of their own
        // under the name, which wraps when even that is too narrow.
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(ACCOUNT_AVATAR + ACCOUNT_GAP);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(ACCOUNT_GAP, 8.0);
                for (icon, label, action) in &buttons {
                    if theme::soft_button(ui, &palette, Some(*icon), label, false).clicked() {
                        app.actions.push(action.clone());
                    }
                }
            });
        });
    }
    if let Some((draft_name, draft_about)) = &draft {
        ui.add_space(10.0);
        let mut done = false;
        ui.horizontal(|ui| {
            ui.add_space(ACCOUNT_AVATAR + ACCOUNT_GAP);
            let name = draft_name.trim();
            let about = draft_about.trim();
            let changed_name =
                (!name.is_empty() && app.me_name.as_deref() != Some(name)).then(|| name.to_owned());
            let changed_about =
                (app.me_about.as_deref().unwrap_or_default() != about).then(|| about.to_owned());
            let save = crate::i18n::gettext(app.locale, "Save");
            if theme::pill_button(ui, &palette, &save, true).clicked() || submitted {
                if changed_name.is_some() || changed_about.is_some() {
                    app.actions.push(Action::SetProfile {
                        name: changed_name,
                        about: changed_about,
                    });
                }
                done = true;
            }
            let cancel = crate::i18n::gettext(app.locale, "Cancel");
            if theme::pill_button(ui, &palette, &cancel, false).clicked() {
                done = true;
            }
        });
        if done {
            draft = None;
        }
    }
    ui.add_space(10.0);
    ui.data_mut(|data| {
        if let Some(draft) = draft {
            data.insert_temp(draft_id, draft);
        } else {
            data.remove::<(String, String)>(draft_id);
        }
    });
}

/// A single-line profile text field with its caption above it. Returns
/// whether Enter submitted it.
fn profile_field(
    ui: &mut egui::Ui,
    palette: &Palette,
    value: &mut String,
    label: &str,
    limit: usize,
) -> bool {
    theme::text(ui, label, theme::medium(12.5), palette.secondary);
    let response = ui.add(
        egui::TextEdit::singleline(value)
            .font(theme::regular(14.0))
            .text_color(palette.text)
            .char_limit(limit)
            .desired_width(ui.available_width()),
    );
    response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
}

/// The version, links to more about ZapFast, and who made it.
fn about(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    super::plus_about::about(app, ui);
    ui.add_space(8.0);
    if theme::soft_button(
        ui,
        &palette,
        Some(Icon::Keyboard),
        &crate::i18n::gettext(app.locale, "Keyboard shortcuts"),
        false,
    )
    .clicked()
    {
        app.actions.push(Action::ShowDialog(Dialog::Shortcuts));
    }
    ui.add_space(10.0);
}

fn custom_titlebar_switch(ui: &mut egui::Ui, app: &mut App) {
    let label = crate::i18n::gettext(app.locale, "Custom title bar");
    let mut value = app.settings.custom_titlebar;
    let response = widgets::switch(ui, &mut value);
    theme::reveal_focus(&response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), value, &label)
    });
    if response.changed() {
        app.actions.push(Action::SetCustomTitlebar(value));
    }
}

fn toggle(
    ui: &mut egui::Ui,
    app: &mut App,
    label: &str,
    description: &str,
    field: impl Fn(&mut crate::settings::Settings) -> &mut bool,
) {
    let palette = app.palette;
    let mut value = *field(&mut app.settings);
    let mut changed = false;
    widgets::setting_row(ui, &palette, label, description, |ui| {
        let response = widgets::switch(ui, &mut value);
        theme::reveal_focus(&response);
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), value, label)
        });
        changed = response.changed();
    });
    if changed {
        *field(&mut app.settings) = value;
        app.actions.push(Action::SettingsChanged);
    }
}

fn account_toggle(
    ui: &mut egui::Ui,
    app: &mut App,
    label: &str,
    description: &str,
    field: impl Fn(&mut crate::settings::AccountSettings) -> &mut bool,
) {
    let palette = app.palette;
    let mut value = *field(&mut app.account_mut().settings);
    let mut changed = false;
    widgets::setting_row(ui, &palette, label, description, |ui| {
        let response = widgets::switch(ui, &mut value);
        theme::reveal_focus(&response);
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), value, label)
        });
        changed = response.changed();
    });
    if changed {
        *field(&mut app.account_mut().settings) = value;
        app.account_mut().mark_settings_dirty();
    }
}

/// "Send read receipts" and "Show when you are typing" are one choice with
/// Enhancements' "Disable read receipts" and "Hide typing status": the switch
/// shows what is really sent, and turning it on clears the box too.
fn linked_privacy_switch(ui: &mut egui::Ui, app: &mut App, receipts: bool, label: &str) {
    let plus = app.settings.plus;
    let (sent, hidden) = if receipts {
        (
            app.account().settings.send_read_receipts,
            plus.privacy_tricks && plus.disable_read_receipts,
        )
    } else {
        (
            app.account().settings.send_typing,
            plus.privacy_tricks && plus.hide_typing,
        )
    };
    let mut value = sent && !hidden;
    let response = widgets::switch(ui, &mut value);
    theme::reveal_focus(&response);
    let enabled = ui.is_enabled();
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, value, label));
    if response.changed() {
        let account = app.account_mut();
        if receipts {
            account.settings.send_read_receipts = value;
        } else {
            account.settings.send_typing = value;
        }
        account.mark_settings_dirty();
        if value {
            if receipts {
                app.settings.plus.disable_read_receipts = false;
            } else {
                app.settings.plus.hide_typing = false;
            }
            app.actions.push(Action::SettingsChanged);
        }
    }
}

/// Title and description of the sound for new messages or for mentions and
/// replies to us, as Pidgin plays one sound for messages and alerts when a
/// chat says your name.
fn sound_text(locale: Locale, mention: bool) -> (Text, Text) {
    if mention {
        (
            translated(locale, "Mention sound"),
            translated(locale, "When a group mentions you or replies to you."),
        )
    } else {
        (translated(locale, "Message sound"), Text::default())
    }
}

/// The sound menu, with a button that plays the current choice.
fn sound_control(ui: &mut egui::Ui, app: &mut App, mention: bool) {
    use crate::i18n::{gettext, pgettext};
    use crate::settings::NotificationSound;
    let palette = app.palette;
    let locale = app.locale;
    let current = if mention {
        app.settings.mention_sound.clone()
    } else {
        app.settings.message_sound.clone()
    };
    let choices = [
        (NotificationSound::Receive, "Pidgin".into()),
        (NotificationSound::Alert, gettext(locale, "Pidgin alert")),
        (NotificationSound::System, gettext(locale, "System default")),
        // Translators: no notification sound.
        (NotificationSound::None, pgettext(locale, "sound", "None")),
    ];
    let selected = match &current {
        NotificationSound::Custom(path) => path.file_name().map_or_else(
            || crate::i18n::gettext(locale, "Custom").into_owned(),
            |name| name.to_string_lossy().into_owned(),
        ),
        sound => choices
            .iter()
            .find(|(choice, _)| choice == sound)
            .map(|(_, name)| name.to_string())
            .unwrap_or_default(),
    };
    if !matches!(current, NotificationSound::System | NotificationSound::None)
        && theme::icon_button(
            ui,
            Icon::Play,
            16.0,
            palette.secondary,
            palette.text,
            &gettext(locale, "Play"),
        )
        .clicked()
    {
        app.actions.push(Action::PreviewSound(current.clone()));
    }
    let response = egui::ComboBox::from_id_salt(("notification-sound", mention))
        .selected_text(selected)
        .width(170.0_f32.min(ui.available_width()))
        .show_ui(ui, |ui| {
            for (sound, name) in choices {
                if ui.selectable_label(current == sound, name).clicked() {
                    app.actions
                        .push(Action::SetNotificationSound { mention, sound });
                }
            }
            if ui
                .selectable_label(false, gettext(locale, "Choose a file…"))
                .clicked()
            {
                app.actions.push(Action::PickNotificationSound { mention });
            }
        });
    theme::reveal_focus(&response.response);
}

/// One account privacy category's picker: what the phone holds, and the
/// values it takes. While a write is in flight it is disabled, so a second
/// pick cannot race the first.
fn privacy_control(ui: &mut egui::Ui, app: &mut App, kind: PrivacyKind) {
    let palette = app.palette;
    let current = app.account_privacy.get(kind);
    let locale = app.locale;
    let selected = current.map_or(Cow::Borrowed("\u{2014}"), |choice| choice.label(locale));
    let pending = app.account_privacy.pending(kind);
    ui.add_enabled_ui(!pending, |ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
            let salt = format!("privacy_{}", kind.wire_name());
            let response = egui::ComboBox::from_id_salt(salt)
                .selected_text(" ")
                .width(220.0_f32.min(ui.available_width()))
                .show_ui(ui, |ui| {
                    for choice in kind.choices() {
                        if theme_option(
                            ui,
                            &palette,
                            &choice.label(locale),
                            current == Some(*choice),
                        ) {
                            app.actions.push(Action::SetAccountPrivacy {
                                kind,
                                choice: *choice,
                            });
                        }
                    }
                });
            theme::reveal_focus(&response.response);
            let rect = response.response.rect;
            let text = widgets::line(
                ui,
                &selected,
                theme::regular(14.0),
                palette.text,
                rect.width() - 36.0,
                1,
            );
            text.paint(
                ui,
                egui::pos2(rect.left() + 8.0, rect.center().y - text.size().y / 2.0),
                palette.text,
            );
            response.response.widget_info(|| {
                let mut info = egui::WidgetInfo::labeled(
                    egui::Role::ComboBox,
                    ui.is_enabled(),
                    kind.label(locale),
                );
                info.current_text_value = Some(selected.to_string());
                info
            });
        });
    });
}

/// The devices of one kind the machine reports, as `(id, name)`.
fn listed_devices(app: &App, kind: DeviceKind) -> Vec<(String, String)> {
    let list = &app.call_devices;
    match kind {
        DeviceKind::Microphone => list
            .microphones
            .iter()
            .map(|device| (device.id.clone(), device.label.clone()))
            .collect(),
        DeviceKind::Speaker => list
            .speakers
            .iter()
            .map(|device| (device.id.clone(), device.label.clone()))
            .collect(),
        DeviceKind::Camera => list
            .cameras
            .iter()
            .map(|device| (device.id.clone(), device.label.clone()))
            .collect(),
    }
}

/// What a device picker shows for the current choice: the device's name, the
/// default, or, for a device that is not plugged in now, the name saved when
/// it was picked or last seen (its id, for a choice saved before names were)
/// and that it is not connected.
fn device_label(
    locale: Locale,
    devices: &crate::settings::DevicePreferences,
    kind: DeviceKind,
    listed: &[(String, String)],
) -> String {
    let Some(id) = devices.get(kind) else {
        return default_device_label(locale, kind);
    };
    if let Some((_, name)) = listed.iter().find(|(known, _)| known == id) {
        return name.clone();
    }
    let saved = devices.name(kind).unwrap_or(id).to_owned();
    // An empty list means discovery has not answered yet, not that nothing is
    // plugged in.
    if listed.is_empty() {
        return saved;
    }
    format!(
        "{saved} ({})",
        crate::i18n::gettext(locale, "not connected")
    )
}

/// The picker's first entry: the system default for sound, the first camera
/// for video, since a camera has no system default.
fn default_device_label(locale: Locale, kind: DeviceKind) -> String {
    match kind {
        DeviceKind::Camera => crate::i18n::gettext(locale, "First camera").into_owned(),
        DeviceKind::Microphone | DeviceKind::Speaker => {
            crate::i18n::gettext(locale, "System default").into_owned()
        }
    }
}

/// A picker for the microphone, speaker or camera every recording, sound and
/// call uses, from the devices the machine reports.
fn device_picker(ui: &mut egui::Ui, app: &mut App, kind: DeviceKind) {
    let palette = app.palette;
    let listed = listed_devices(app, kind);
    let current = app.settings.devices.get(kind).map(str::to_owned);
    let salt = match kind {
        DeviceKind::Microphone => "settings-microphone",
        DeviceKind::Speaker => "settings-speaker",
        DeviceKind::Camera => "settings-camera",
    };
    let response = egui::ComboBox::from_id_salt(salt)
        .selected_text(device_label(
            app.locale,
            &app.settings.devices,
            kind,
            &listed,
        ))
        .width(240.0_f32.min(ui.available_width()))
        .truncate()
        .show_ui(ui, |ui| {
            let default = default_device_label(app.locale, kind);
            if theme_option(ui, &palette, &default, current.is_none()) {
                app.actions.push(Action::SetPreferredDevice(kind, None));
            }
            for (id, name) in &listed {
                if theme_option(ui, &palette, name, current.as_deref() == Some(id.as_str())) {
                    app.actions
                        .push(Action::SetPreferredDevice(kind, Some(id.clone())));
                }
            }
        });
    theme::reveal_focus(&response.response);
}

/// Theme filenames can contain emoji, so paint them through the shared line renderer.
fn theme_option(ui: &mut egui::Ui, palette: &theme::Palette, text: &str, selected: bool) -> bool {
    let response = ui.add(
        egui::Button::selectable(selected, " ").min_size(egui::vec2(ui.available_width(), 28.0)),
    );
    let rect = response.rect;
    let line = widgets::line(
        ui,
        text,
        theme::regular(14.0),
        palette.text,
        rect.width() - 16.0,
        1,
    );
    if ui.is_rect_visible(rect) {
        line.paint(
            ui,
            egui::pos2(rect.left() + 8.0, rect.center().y - line.size().y / 2.0),
            palette.text,
        );
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, text)
    });
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picked device that is not plugged in shows the name saved for it,
    /// or its id when it was picked before names were saved; one that is
    /// listed shows its name now, and before the list arrives nothing is
    /// called unplugged.
    #[test]
    fn an_unplugged_device_is_shown_by_its_saved_name() {
        let locale = Locale::English;
        let listed = vec![("0".to_owned(), "Integrated Camera".to_owned())];
        let mut devices = crate::settings::DevicePreferences {
            camera: Some("usb-webcam".into()),
            camera_name: Some("USB Webcam".into()),
            ..Default::default()
        };
        assert_eq!(
            device_label(locale, &devices, DeviceKind::Camera, &listed),
            "USB Webcam (not connected)"
        );
        assert_eq!(
            device_label(locale, &devices, DeviceKind::Camera, &[]),
            "USB Webcam"
        );
        devices.camera_name = None;
        assert_eq!(
            device_label(locale, &devices, DeviceKind::Camera, &listed),
            "usb-webcam (not connected)"
        );
        devices.camera = Some("0".into());
        assert_eq!(
            device_label(locale, &devices, DeviceKind::Camera, &listed),
            "Integrated Camera"
        );
    }

    #[test]
    fn account_buttons_move_below_the_profile_when_they_leave_the_name_too_little() {
        // The picture, two gaps and the buttons, then the name's least room.
        let buttons = 330.0;
        let fits = ACCOUNT_AVATAR + 2.0 * ACCOUNT_GAP + buttons + ACCOUNT_NAME_MIN;
        assert!(account_buttons_beside(fits, buttons));
        assert!(account_buttons_beside(fits + 300.0, buttons));
        assert!(!account_buttons_beside(fits - 1.0, buttons));
        // Longer labels, as a translation has them, need a wider row.
        assert!(!account_buttons_beside(fits, buttons + 40.0));
        assert!(!account_buttons_beside(0.0, 0.0));
    }

    fn titles(section: Section, filter: &Filter) -> Vec<String> {
        let (_, rows) = section.visible(filter);
        rows.into_iter()
            .map(|(row, _)| row.title.shown.into_owned())
            .collect()
    }

    fn window(locale: Locale) -> Section {
        let mut window = Section::new(translated(locale, "Notifications"));
        window.toggle("Check for updates", "Ask GitHub once a day.", |settings| {
            &mut settings.check_for_updates
        });
        let (title, description) = sound_text(locale, false);
        window.row(title, description, |_, _| {});
        window.toggle(
            translated(locale, "Play sounds for group messages"),
            "",
            |settings| &mut settings.group_sounds,
        );
        window
    }

    #[test]
    fn an_empty_search_shows_every_row() {
        let filter = Filter::new("  ");
        assert!(filter.is_empty());
        assert_eq!(window(Locale::English).visible(&filter).1.len(), 3);
    }

    #[test]
    fn the_search_matches_titles_and_descriptions_ignoring_case_and_accents() {
        let rows = |query| titles(window(Locale::English), &Filter::new(query));
        assert_eq!(
            rows("SOUND"),
            ["Message sound", "Play sounds for group messages"]
        );
        assert_eq!(rows("github"), ["Check for updates"]);
        assert!(rows("proxy").is_empty(), "an empty section is left out");
        // German folds its umlauts, so "tone" finds "Töne".
        let german = |query| titles(window(Locale::German), &Filter::new(query));
        assert_eq!(german("tone"), ["Töne für Gruppennachrichten abspielen"]);
    }

    #[test]
    fn a_translated_setting_is_found_in_english_too() {
        let german = |query| titles(window(Locale::German), &Filter::new(query));
        assert_eq!(german("Nachrichtenton"), ["Nachrichtenton"]);
        assert_eq!(german("message sound"), ["Nachrichtenton"]);
    }

    /// What the theme setting says of a status is found in English too. It is
    /// asked for through `translated`, as the rows are: text asked for
    /// through `gettext` keeps no English words for the search.
    #[test]
    fn a_theme_status_is_found_in_english_too() {
        const SOURCE: &str = include_str!("settings.rs");
        // A checkout may hold the file's lines ended with CRLF.
        let source = SOURCE.replace("\r\n", "\n");
        let said = source
            .split("fn theme_status(")
            .nth(1)
            .and_then(|rest| rest.split("\n}\n").next())
            .expect("the function that says them");
        assert!(
            !said.contains("gettext("),
            "asked for through gettext, a status loses its English words: {said}"
        );
        let text = theme_status(Locale::German, fastframe_theme::Status::Loading);
        assert_eq!(text.source, "Loading local themes…");
        assert_eq!(
            text.shown,
            crate::i18n::gettext(Locale::German, "Loading local themes…")
        );
    }

    #[test]
    fn a_matching_section_title_keeps_all_its_rows() {
        let rows = titles(window(Locale::German), &Filter::new("notifications"));
        assert_eq!(rows.len(), 3);
        let rows = titles(window(Locale::German), &Filter::new("benachrichtigungen"));
        assert_eq!(rows.len(), 3);
        let rows = titles(window(Locale::Turkish), &Filter::new("bildirimler"));
        assert_eq!(rows.len(), 3);
    }

    #[test]
    fn blocks_are_found_by_their_keywords() {
        let mut account = Section::new(translated(Locale::English, "Account"));
        account.block(
            vec![translated(Locale::English, "Unlink this computer")],
            |_, _| {},
        );
        assert_eq!(account.visible(&Filter::new("unlink")).1.len(), 1);
        let mut account = Section::new(translated(Locale::English, "Account"));
        account.block(Vec::new(), |_, _| {});
        assert!(account.visible(&Filter::new("unlink")).1.is_empty());
    }
}

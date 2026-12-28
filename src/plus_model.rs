//! ZFPlus: the types the Enhancements pass between the window and the
//! worker, apart from ZapFast's own in `model` (which re-exports these).

use serde::{Deserialize, Serialize};

use crate::model::*;

/// ZFPlus: one status update of the last day.
#[derive(Clone, Debug, PartialEq)]
pub struct StatusPost {
    pub id: String,
    pub sender: ChatId,
    pub timestamp: i64,
    pub kind: StatusKind,
    /// Its words, or a photo's or video's caption.
    pub text: String,
    /// A text status's background.
    pub background: Option<[u8; 4]>,
    /// A photo's or video's small JPEG preview.
    pub thumbnail: Option<std::sync::Arc<Vec<u8>>>,
    pub mine: bool,
    /// Looked at here before (the sender was not told).
    pub seen: bool,
    /// From someone whose statuses are muted.
    pub muted: bool,
    /// A video's length in seconds, when it says.
    pub seconds: u32,
    /// ZFPlus: its sender deleted it; kept here, marked, until it expires.
    pub deleted: bool,
    /// Our own update: who saw it and when, latest first.
    pub views: Vec<(ChatId, i64)>,
}

/// ZFPlus: who sees the account's statuses, as WhatsApp's Status privacy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusAudience {
    /// All contacts.
    #[default]
    Contacts,
    /// All contacts except those named.
    Except,
    /// Only those named.
    Only,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusKind {
    Text,
    Image,
    Video,
    Other,
}

/// ZFPlus: a community and its groups.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlusCommunity {
    pub id: ChatId,
    pub name: String,
    /// Each group: its id, its name, and whether we are in it.
    pub groups: Vec<(ChatId, String, bool)>,
    /// The community's announcements group, which every member is in.
    pub announcements: Option<ChatId>,
    /// What the community says about itself.
    pub description: String,
    /// How many people are in it, when WhatsApp said.
    pub members: Option<usize>,
}

/// ZFPlus: one product of a business catalogue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogItem {
    pub name: String,
    pub description: String,
    pub price: Option<String>,
    pub link: Option<String>,
}

/// ZFPlus: what the Status, Channels, Communities and Business tools pages
/// ask WhatsApp for.
/// ZFPlus: the status files kept here and what a chat-media cleanup would
/// delete now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlusStorageInfo {
    pub status_files: u64,
    pub status_bytes: u64,
    /// The chat media's total, statuses apart.
    pub chat_bytes: u64,
    pub plan_files: u64,
    pub plan_bytes: u64,
    /// The plan comes from the size limit (else from the age).
    pub full: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PlusRequest {
    LoadStatuses,
    /// The worker's own: WhatsApp's status mutes were read whole
    /// (`complete`), so a mute the phone removed can be undone here.
    StatusMutesRead {
        complete: bool,
    },
    DownloadStatus(String),
    /// Deletes every status photo and video kept here.
    ForgetStatusMedia,
    /// Measures the status files and what a cleanup would delete now.
    MeasurePlusStorage,
    /// Checks the chat media against the limits now, even if the last
    /// question was answered "Leave them".
    CheckMediaNow,
    /// Deletes what the chat-media cleanup offered.
    CleanMedia,
    /// "Leave them": asks again in three days, or sooner past the limit by
    /// another tenth.
    SnoozeMediaCleanup,
    /// The worker's own: keeps the communities as last listed, so the page
    /// shows them at once next time.
    KeepCommunities(String),
    /// Asks WhatsApp again for the followed channels' names (history sync
    /// after a new link often brings channels without them).
    NameChannels,
    /// The media gallery: a page of the newest photos, videos or documents
    /// of every chat, from `offset`.
    LoadGallery {
        filter: String,
        offset: usize,
    },
    /// Mutes or unmutes someone's status updates, here and on the phone.
    MuteStatus {
        sender: String,
        muted: bool,
    },
    /// Keeps the reader's own notes (`crate::plus_data`) in the archive.
    SavePlusData(String),
    /// The worker's own: files a cleanup deleted, so the archive forgets them.
    MediaCleaned {
        files: u64,
        bytes: u64,
    },
    PostStatus {
        text: String,
        background: [u8; 4],
        picture: Option<std::path::PathBuf>,
    },
    /// A status was looked at here; only this app remembers it.
    StatusSeen(String),
    /// Internal: a status this device posted, to keep for My status.
    KeepOwnStatus {
        id: String,
        raw: Vec<u8>,
    },
    /// The account's Status privacy, as the phone last set it.
    LoadStatusPrivacy,
    /// Changes the account's Status privacy, for this and the phone.
    SetStatusPrivacy {
        audience: StatusAudience,
        people: Vec<ChatId>,
    },
    /// Keeps the Status privacy WhatsApp gave, both lists, for next time.
    KeepStatusPrivacy {
        audience: StatusAudience,
        except: Vec<ChatId>,
        only: Vec<ChatId>,
    },
    /// Answers a status in its sender's chat, quoting it, as WhatsApp does.
    ReplyStatus {
        id: String,
        text: String,
    },
    LoadCommunities,
    CreateCommunity {
        name: String,
        description: String,
    },
    JoinCommunityGroup {
        community: ChatId,
        group: ChatId,
    },
    CreateChannel {
        name: String,
        description: String,
    },
    FollowChannel(String),
    UnfollowChannel(ChatId),
    LoadCatalog,
}

/// ZFPlus: what WhatsApp answered those pages.
#[derive(Clone, Debug, PartialEq)]
pub enum PlusAnswer {
    Statuses(Vec<StatusPost>),
    /// Who sees the account's statuses, and the people named.
    StatusPrivacy(StatusAudience, Vec<ChatId>),
    /// Both Status privacy lists WhatsApp keeps: "My contacts except..."
    /// and "Only share with...", each kept while the other is in use.
    StatusLists {
        except: Vec<ChatId>,
        only: Vec<ChatId>,
    },
    StatusMedia {
        id: String,
        result: Result<std::path::PathBuf, String>,
    },
    /// What Settings > Storage shows of ZFPlus's own.
    PlusStorage(PlusStorageInfo),
    /// The chat media passed a limit: ask before deleting.
    MediaCleanup(PlusStorageInfo),
    /// A cleanup or status sweep deleted these.
    MediaCleaned {
        files: u64,
        bytes: u64,
    },
    /// The reader's own notes (`crate::plus_data`), as the archive keeps them.
    PlusData(String),
    /// The media gallery's messages, newest first, for a filter.
    Gallery {
        filter: String,
        offset: usize,
        items: Vec<Message>,
        more: bool,
    },
    Communities(Result<Vec<PlusCommunity>, String>),
    Catalog(Result<Vec<CatalogItem>, String>),
    /// A request that changes something went through (with what to say)
    /// or did not (with why).
    Done(Result<String, String>),
}

/// ZFPlus: a WhatsApp Business account's own profile, as WhatsApp keeps it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BusinessInfo {
    pub description: String,
    pub address: Option<String>,
    pub email: Option<String>,
    pub websites: Vec<String>,
    pub categories: Vec<String>,
    /// The ids WhatsApp knows the categories by, in the same order.
    pub category_ids: Vec<String>,
    /// Each day from Sunday, and how it opens: "Closed", "Open 24 hours",
    /// "By appointment" or "07:30 - 16:30".
    pub hours: Vec<(String, String)>,
    /// The same week to edit: seven days from Sunday, or none when no
    /// hours are set.
    pub week: Vec<DayHours>,
    /// The hours' time zone, as WhatsApp keeps it (an IANA name).
    pub timezone: Option<String>,
}

/// How a business opens on one day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpeningMode {
    #[default]
    Closed,
    AllDay,
    Appointment,
    Hours,
}

/// One day of a business's week: how it opens and, for set hours, each
/// range in minutes past midnight.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DayHours {
    pub mode: OpeningMode,
    pub ranges: Vec<(u32, u32)>,
}

/// ZFPlus: what can be changed of a business profile here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BusinessEdit {
    pub description: String,
    pub address: String,
    pub email: String,
    pub websites: Vec<String>,
    /// Category ids, up to three; `None` leaves them.
    pub categories: Option<Vec<String>>,
    /// Seven days from Sunday; `None` leaves the hours.
    pub week: Option<Vec<DayHours>>,
    pub timezone: Option<String>,
}

/// ZFPlus: a WhatsApp Business quick reply, synced from the phone: typed
/// as `/shortcut`, it stands for the message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickReply {
    pub id: String,
    pub shortcut: String,
    pub message: String,
}

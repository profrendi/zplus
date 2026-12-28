<p align="center">
  <img src="docs/plus/logo.svg" alt="ZFPlus logo" width="96" height="96">
</p>

<h1 align="center">ZFPlus</h1>

<p align="center"><strong>ZapFast + the privacy and productivity features of WA Web Plus.</strong><br>
<strong>ZapFast + fitur privasi dan produktivitas ala WA Web Plus.</strong></p>

<p align="center">
  <a href="https://github.com/profrendi/zplus/releases/latest"><strong>Download / Unduh</strong></a>
</p>

<p align="center"><em>Choose your language below · Pilih bahasa di bawah ini</em></p>

<details open>
<summary><b>English (click to open or close)</b></summary>

> **ZFPlus (ZapFast Plus) is a personal fork, not an official ZapFast release.**
> Everything it is built on is [ZapFast](https://github.com/crmne/zapfast) by
> Carmine Paolino. This repository only adds features on top, and follows every
> official ZapFast release automatically.

<p align="center">
  <img src="docs/plus/private-mode.png" alt="ZFPlus with Private Mode on: names, pictures and messages are blurred" width="820">
</p>

### Why this exists

ZapFast is already great: native WhatsApp, fast, and light on memory. What it
lacks are the privacy and productivity tools people get from the
[WA Web Plus](https://www.wawplus.com/en#benefits) browser extension for
WhatsApp Web. ZapFast has no browser, so the extension can't be installed —
instead, its features were rebuilt directly in ZapFast's code.

### What we added

Every option lives in **Settings → Enhancements** (at the top), in three groups
like WA Web Plus. Each group has a main switch and a list of checkboxes.

<p align="center">
  <img src="docs/plus/enhancements.png" alt="Settings → Enhancements" width="820">
</p>

#### Private Mode
| Feature | What it does |
|---|---|
| Blur contact names | In the chat list, search results and chat header. Hover to reveal. |
| Blur contact photos | Profile pictures in the chat list, header and group chats. |
| Blur recent messages | The last-message preview in the chat list and search results. |
| Blur conversation messages | Every message bubble in the open chat. |
| Blur message composer | What you're typing. |
| Hide "typing…" | Others don't see you typing. |
| Play voice messages privately | The "played" receipt (blue microphone) isn't sent. |
| Disable read receipts | No blue ticks are sent. |
| Invisible Mode | You never show as "online". |
| Disable calls | Calls never ring or start on this computer: the call buttons go, and a call rings on your phone only, with a notification here saying who is calling. |
| Restore deleted messages | Messages deleted for everyone stay visible, marked with 🚫. |
| Hide unread count | The number of unread chats is left off the taskbar (or Dock) icon and the tray icon, so nobody nearby sees it; inside the window the counts stay. |
| Eye button 👁 in the left rail | Turns Private Mode on and off in one click; can be hidden. |
| Lock when minimized | With an app lock password set, ZFPlus locks as soon as it's minimized or closed to the tray. |
| Lock when inactive | Locks after another window has been in front for 1–10 minutes (pick with − and +). |
| Lock button | A lock button above Settings in the left rail locks ZFPlus at once. |

The blur is a real GPU blur (an OpenGL shader), like `filter: blur()` in
WA Web Plus — not just a grey box on top.

#### Customizations
| Feature | What it does |
|---|---|
| Notify when contacts come online | A notification when someone from your recent chats comes online. |
| Notify about typing and recording | A notification when someone starts typing or recording in a chat you don't have open. |
| Chat list doesn't jump | A chat you just sent to keeps its place until someone replies. |
| Keep search results after replying | Enter in the chat list's search opens the chat and leaves the search and its results in place, so you can reply and go on to the next one. Escape still clears it. |
| Install updates automatically | Downloads a new release, installs it and restarts by itself (it waits while you're in a call, recording or typing). |
| About and updates | The ⓘ button above Settings shows what ZFPlus is, links to this repository and the original, and checks, downloads and installs updates on the spot. Settings → System has the same "Check for updates now". |
| Tidier left rail | Archived sits under Chats, Starred under Calls, and Chats shows how many chats are unread, the same number as the taskbar. |
| Lighter on old computers | An open chat draws only the messages on screen, the window repaints only when something changes, search skips one-letter scans, sync runs below the window's priority, and photos are decoded at bubble size on two background threads. |
| Diagnostics | Settings → Diagnostics → Record performance writes CPU and frame times once a second (`prof.csv`, `prof-summary.txt`; numbers only, no messages, names or phone numbers; the CSV is capped at 50 MB, two files kept). F12 shows the numbers live, Copy performance report puts the summary on the clipboard. Off by default. |
| Smooth Private Mode blur | The blur is a two-pass Gaussian on the graphics card, as smooth as WA Web Plus's, with a frosted veil where the card refuses it. |
| Updates from the tray | The tray menu has Check for updates and, while there is one, Update and restart (with the download's progress). A new update is also announced in a notification that opens the update controls. |
| Feature check | Settings → Diagnostics → Feature check lists the link, the account kind, the blur, the tray, notifications, starting with the computer and updates on this computer, to copy and paste. Every release first checks that each ZFPlus feature is still on screen. |
| Why a logout happened | When WhatsApp ends the link, the log records its reason (removed from Linked devices, a server-side logout, a locked account) and the window shows WhatsApp's own explanation when it sent one. |
| WhatsApp Business | A "Business" or "Personal" mark beside Chats says which kind of account is linked. A Business account's quick replies sync from the phone and are one click away in the attach menu. |
| Attach menu like WhatsApp | Document, Photos & videos, Camera, Audio, Contact, Send location and Create poll, in WhatsApp's order, with the account kind on top. Photos & videos and Audio open the file picker on those kinds of files only. Camera takes a photo with the computer's camera; Contact sends a contact card. |
| Draw on a picture | The picture editor draws before sending: pen, straight line, arrow, rectangle, rounded rectangle, ellipse and pixelate, in six colours and four widths, shapes filled or not; text in five type styles, plain or in a filled box; and emoji, stickers and GIF pictures. Everything placed stays its own object until the picture is sent: the Move tool picks it to drag, resize (corner handle), recolour or delete (Del), and double-clicked text opens to be changed. Undo and Redo (Ctrl+Z, Ctrl+Y) take back any of it. Shift keeps lines at even angles and shapes square, and a pen stroke drawn almost straight becomes a straight line. A GIF placed on a photo stays still, since the photo is sent as a photo. |
| Status, Channels, Communities and Business tools | From the rail, laid out as WhatsApp Web: statuses of the last day under Recent, Viewed and Muted, playing one after another with a bar that fills, videos with their sound, all seen without telling their senders; photos and videos saved as sent or sharpened; text, photo and video statuses posted, with Status privacy (my contacts, all but some, only some) kept in step with the phone; channels followed by link, made and unfollowed; communities with their groups, and a community's name and picture on its groups' headers; for a business, its catalogue, profile and lists. |
| Photo editor as a free canvas | Grids and Free canvas lie on a white or coloured canvas; the photo is one picture on it. Every object has eight handles to size it any way (Shift keeps its shape), Crop picture (or Alt) trims a picture, Ctrl+C, Ctrl+X and Ctrl+V copy, cut and paste objects, Shift and drag makes a copy, Ctrl+V pastes a screenshot, Fit to the pictures crops the canvas to them, and text changes on the picture as it is typed or restyled. |
| New group and Edit list like WhatsApp | New group (the ⋯ beside the lists) picks members, then the name, photo, disappearing messages and group permissions. Each list in Lists opens Edit list: its name and colour, the chats on it, people and groups to add, Delete list. |
| Lighter when idle | After a while unused or in the background, the app gives memory back to Windows and runs in its efficiency mode; it comes straight back when used. New chat and its filters draw only the rows in view. |
| Status on the whole window | Status, Channels, Communities and Business tools fill the window beside the rail. A status plays over the whole window on a blurred copy of itself, with large back and next buttons at the sides; Space pauses, the arrow keys step, a double click shows it on its own to zoom, and a reply bar answers it in the sender's chat, with quick reactions and a heart. Updates play on through Recent, then Viewed. Muted updates, and Status privacy with its lists, are read from WhatsApp again, and the privacy lists offer saved contacts with their pictures and numbers. |
| On ZapFast 0.21.3, private notifications | Built on ZapFast 0.21.3. Turning off notification content now holds for ZFPlus and ZFPlus Nightly alike, and with it off no notification names anyone: typing, online and call notifications say nothing about who. A status's video plays with its sound; viewing a status on its own holds its timer for as long as it is looked at, and Pause works there too. Save sharper (2×) is for photos only. Status privacy reads both of WhatsApp's lists, except and only, keeps them, and shows each as WhatsApp has it. |
| Viewed by, lighter after media | Your own status shows how many saw it, and a click lists who and when, as WhatsApp does (counted from when this computer has the status; the phone's earlier count comes with history). On its own, a status's bottom button goes back, and a video has its sound button there. Closing the media viewer or a status lets go of what it showed at once and gives the memory back to Windows within seconds, rather than a minute or more later. |
| Communities and groups like WhatsApp Web | A community's group shows the community's picture in its header with a menu of its groups; Communities shows a picked community as Community info, with its groups to open or join. Group info lists members in large rows with their numbers, and Search beside them opens the Members page with its search. |
| Canvas editing, lists, chats and privacy | In the photo editor, Move picks the photo itself to size, move or crop on a canvas, and grids and Free canvas never show the photo behind; Fit to the pictures is gone. Lists open in the chat list's column with large rows of saved contacts and groups. Mute selected chats offers 8 hours, 1 week or Always. Long names in Send contact wrap. Settings has the log's folder, a Blur strength slider and a softer blur that follows each bubble; the rail's memory reading no longer opens Diagnostics. Videos in the viewer zoom with the wheel. |
| Word art and text like Office | The photo editor's text has typefaces, sizes, bold, italic, underline and strikethrough, Office's colour palette with any colour, word art styles, and Text Fill, Text Outline and Text Effects (shadow, glow, reflection, 3D). Grids take no ground or any colour, with or without lines. |
| Select chats, lists in the header | The ⋯ beside the list chips: New group, New list, and Select chats to mark many read or unread, mute or archive at once. Add to list beside Search in a chat; right-click a list chip to pick its chats. |
| Settings that survive | A setting a newer or older version wrote differently resets only itself; the app lock and every other setting stay. |
| Lists like WhatsApp | Lists (Business labels) are WhatsApp's own: made here, on the phone or on WhatsApp Web, they show everywhere, with each chat's lists under it in the chat list. |
| Word art, pictures and grids in the photo editor | Text in six word art styles, changed again with Edit text; a picture from a file to place freely; grids (2 to 9 boxes) for collages and side by side comparisons. |
| Forward with changes | Add your own message under what you forward, or Edit, then send: the words come quoted with yours under them, and a photo opens in the editor. |
| Usage in the tray | The tray icon's tooltip shows memory (as Task Manager counts it), CPU, processes and threads, live. |
| Remove from Settings | Settings → Diagnostics opens the app's folder and uninstalls ZFPlus, with or without its data. |
| Profile like WhatsApp Web | Your picture's menu in the rail, and Settings → Account, open Profile: the photo (view large, save, change), name and About to edit, the number, WhatsApp or WhatsApp Business, this computer, and for a business its description, address, email, websites, category and hours, editable where WhatsApp allows. Message yourself is there too. |
| Send contacts like WhatsApp | Tick several contacts (You first), each marked WA or NON WA as WhatsApp says, and send them in one message. |
| Location from anywhere | Send location reads links from Google Maps (short ones too), Apple Maps, Waze, OpenStreetMap, Bing and HERE, and My current location sends where this computer is, through Windows' location setting. |
| Turn and mirror in the photo editor | Objects turn freely by their round handle (Shift: steps of 15 degrees), a quarter at a time, and mirror; the whole picture mirrors left to right or top to bottom. |
| Contact photo, large | A contact's photo in its info opens large, with Save as; Save photo saves it at full size. |
| Remove an account | The account switcher (our picture at the foot of the left rail) has a bin beside each account, which asks before removing it from this computer. |
| All your history | Settings → Customizations → Full chat history when linking asks the phone for a year of every chat at the next link, as WhatsApp for Windows does (on by default; it takes effect after linking again). A chat's ⋯ menu has Load all messages from phone, which keeps asking the phone for older pages, at the pace it answers, until it has none left. How far back the phone answers is up to WhatsApp and the phone. |
| Media storage you control | Settings → Files: status photos and videos are kept until the status expires (24 hours) or only while the Status page is open, and older ones are deleted (they used to stay forever); Delete status files empties them at once, and a status's ⋯ menu has Save to this computer. Chat media can have a size limit (3 GB by default) and an age (7 to 180 days); past one, a card asks whether to delete the least recently opened files or leave them. Starred messages, documents (optional), the download folder and saved files are never touched. |
| Smarter list, pages beside the chat | Prevent chats list jumping now holds only the chat you are writing in, and it moves up once you leave it; forwards, status replies and reactions move their chat up at once. A chat opened from Channels or Communities keeps that page in the left column. |
| WhatsApp Web look | Recent searches (8, with pictures, Clear all) under the empty search field; contact info with large group rows and Show all as a searchable list in the middle; roomier info panels; a call's info (picture, Chat, Video and Call buttons, every call by day) instead of jumping into the chat; segmented status rings on chat-list pictures and the Status page (green new, grey seen, a click opens them); Syncing older messages N% in Settings → Files. |
| New tools | Unreplied chip; private notes on contacts (encrypted, never sent); Remind me on any message (1 h, 3 h, tomorrow, next week); a Media gallery of every chat's photos, videos and documents; mute or unmute someone's status from the viewer, synced with the phone; statuses deleted by their sender stay, marked Deleted by sender. |
| Mode Hemat and feature log | One switch saves memory and processor, each part adjustable: plain background, animations only under the pointer, paused in the background, at most 60 frames, smaller chat pictures, memory given back past 300 MB, minimize to tray. Diagnostics has a per-feature log (plus:status, plus:privacy and more; Off, Normal or Detail, counts only) and Copy feature report. |
| Pages side by side, Private Mode everywhere | Status, Channels, Communities, Media gallery, Starred and Archived share the list's column (resizable) and replace one another; what a page shows of a pick goes where the chat goes. Private Mode blurs Chats, Archived, Calls, Status, Channels, Communities and Starred, each switchable; the eye opens a menu (Blur now, All, each section) that stays in step with Settings. A leaf under the eye turns Mode Hemat on and off. |
| Lighter and steadier | Stickers and GIFs move under the pointer whenever the window is on screen; Mode Hemat changes apply at once and its memory amount is adjustable (200 MB by default); an opened photo no longer keeps its pixels twice; the chat wallpaper takes a third of the memory; the gallery loads 60 at a time from an index and opens items in the viewer (who sent it, where, when, Go to message); a community group that needs approval sends a join request; the group member list no longer stops the panel's scrolling. |
| Pages that replace, notes that load | Status, Channels, Communities and the gallery take the whole column, header included, and their detail the whole right side; ring-opened statuses return to the chat. Channels named again after a new link; communities kept and shown at once, listed in parallel. Private Mode's eye menu: All, then Show all (one shared setting with Settings). Gallery previews from the archive, with its own size and sharpness. Status mute syncs with the phone's id and from the list too. Members: admins first with their role, ten then 50 more per Show more; group description Read more in place. Private note also from the chat menu. Leak fixes (editor stamps, Status pictures), a leak watch, slow-frame breakdowns and a start-up timeline in the log. |
| Text after a minimize | Coming back from minimized or from the tray, the window sends its text to the graphics card again, so it never comes back dark or without letters. |
| Nightly back on ZapFast main | ZFPlus Nightly builds again on ZapFast's newest main (egui 0.37, its completed Indonesian translation, a bound on decoded image sizes, Copy link on a right click, accent-free searches and more), with every Enhancement. The bubble photo loader refuses a picture declaring absurd dimensions before reserving memory, in Stable too. |
| Pickers with thousands of contacts | New chat, New group, New call and Forward list everyone once while open and draw only the rows in view. With 12,000 contacts New chat went from a fifth of a second a frame to a few milliseconds, and typing a search no longer stalls. Nightly also starts its build when GitHub's schedule runs late. |
| Lock, gallery, members, status mute, connecting | Lock when inactive counts any input in ZFPlus's window (a key, a click, a scroll or the pointer over it), even while another app has the focus, so reading by scrolling no longer locks it. A gallery picture is sharp once downloaded, a failed download says why, and the viewer and the gallery's right-click menu have Show in folder. Group and community info lists the first twenty members, with Show all for everyone in a list in the middle. A status muted or unmuted on the phone shows here whichever id the phone uses, and while the Status page is used WhatsApp's mutes are read whole every few minutes, as the phone unmutes by removing the mute. A login that hangs at Connecting is dialled again after 90 seconds, and the banner offers Retry after 20. |
| One page for each thing, a highlighter | The rail has one Status (ZFPlus's) and one Communities (ZapFast's, with its search, unread counts and Join); a + there makes a community, and Private Mode blurs that page too. A status watched on the phone or WhatsApp Web is marked seen here. The photo editor has a Highlighter, a photo is never sent before its edit is saved, and an edit that could not be saved opens again instead of being lost. |

#### Extra buttons
| Feature | What it does |
|---|---|
| Like 👍 | React with a thumbs-up in one click, next to any message. |
| Translate 🌐 | Translates a message into the app's language with Google Translate (only the message you click is sent). |
| Start new chat | Pick a country code, type a number, and chat without saving the contact. |
| Pin chat | Pin or unpin the chat from its header. |
| Mark read/unread | A button in the chat header. |

Not available yet: voice message transcription (needs a speech-to-text engine).

### Install

Get the files from the [Releases page](https://github.com/profrendi/zplus/releases/latest):

- **Installer**: `zapfast-v…-x86_64-pc-windows-msvc.msi`. Installs for your user
  only, into `%LOCALAPPDATA%\Programs\ZFPlus`, **no admin rights needed**,
  with Start menu and desktop shortcuts.
- **Portable**: `zapfast-v…-x86_64-pc-windows-msvc.zip`. Unzip it anywhere; your
  chats and login are kept in a `zapfast-data` folder next to it.

You don't need the original ZapFast installed. If it is, both share the same
login, but only one can run at a time (quit one from its tray icon → Quit
before opening the other).

Windows SmartScreen may warn you because the files aren't signed with a
certificate: choose *More info → Run anyway*.

### How updates work

1. **Every 6 hours**, the [`plus-sync`](.github/workflows/plus-sync.yml) workflow
   checks for a new [official ZapFast release](https://github.com/crmne/zapfast/releases).
2. If there is one, it's merged with the Plus features, and the
   [`plus-release`](.github/workflows/plus-release.yml) workflow builds the
   installer and the portable zip, signs `checksums.txt` (Ed25519) and
   publishes a release here.
3. ZFPlus on your computer — installed or portable — sees the new
   release and updates itself, keeping the Plus features.
4. If the merge clashes with the official code, an issue is opened so it can be
   resolved by hand.

Version numbers: `major.minor.(patch × 100 + Plus revision)`. For example,
ZapFast 0.21.1 with the first Plus revision is **0.21.101**; ZapFast 0.21.2
becomes 0.21.201.

### ZFPlus Nightly

A second, separate app for trying what ZapFast is working on before it is
released. It has its own name, chats, login and install folder
(`%LOCALAPPDATA%\Programs\ZFPlus Nightly`), so it installs and runs beside
ZFPlus without touching it, and it shows up as "ZFPlus Nightly" under the
phone's Linked devices. It may have bugs.

- **Once a day**, the [`plus-nightly`](.github/workflows/plus-nightly.yml)
  workflow merges ZFPlus main with ZapFast's main branch, runs the tests,
  builds `zfplus-nightly-v…-x86_64-pc-windows-msvc.msi` and `.zip` and
  publishes them as a pre-release. Nothing new on either side means no
  nightly; a conflict or a failing test opens an issue and publishes nothing.
  When ZapFast's main is too far ahead to merge on its own, a merge done by
  hand is kept in `plus/nightly` and replayed every night.
- ZFPlus never sees these pre-releases, and ZFPlus Nightly only ever installs
  nightlies. Their versions read `0.<yyyymmdd>.<hhmm>-nightly`, shown in the
  app as the date, such as "Nightly 10 Nov 2026, 17:41".
- Both apps' About shows the newest ZFPlus and the newest ZFPlus Nightly,
  with a link to get the other one. Copy performance report names the engine
  each was built on (ZapFast, whatsapp-rust, fastframe, egui, Rust).

### For developers

- Plus features: [`src/plus.rs`](src/plus.rs), [`src/ui/plus_new_chat.rs`](src/ui/plus_new_chat.rs),
  and the code marked with `ZFPlus:` comments in `src/`.
- Packaging: the [`plus/`](plus) folder (Windows cross-build from Linux with
  MinGW, MSI installer with `wixl`, portable zip).
- Short technical notes: [`PLUS.md`](PLUS.md).
- ZapFast's own contributor guides still apply: [`AGENTS.md`](AGENTS.md),
  [`CONTRIBUTING.md`](CONTRIBUTING.md).

### Original sources and credits

- **ZapFast** — the app this is built on. By Carmine Paolino, MIT licence.
  - Source code: https://github.com/crmne/zapfast
  - Website and guides: https://zapfast.rocks
  - Original README: https://github.com/crmne/zapfast#readme
- **WA Web Plus** by Elbruz Technologies — the inspiration for the feature list.
  No code from the extension is used; the features were rebuilt from scratch.
  - https://www.wawplus.com
  - https://chromewebstore.google.com/detail/wa-web-plus-by-elbruz-tec/ekcgkejcjdcmonfpmnljobemcbpnkamh
- **whatsapp-rust** — the WhatsApp protocol library ZapFast uses:
  https://github.com/oxidezap/whatsapp-rust

### Licence and disclaimer

Same licence as ZapFast: [MIT](LICENSE). The original copyright stays with
Carmine Paolino; third-party components are listed in
[`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md).

ZFPlus is not affiliated with WhatsApp, Meta, ZapFast or WA Web Plus.
Features like hiding your online status or blue ticks only change what this
app sends — use them considerately.

</details>

<details>
<summary><b>Bahasa Indonesia (klik untuk membuka atau menutup)</b></summary>

> **ZFPlus (ZapFast Plus) adalah fork pribadi, bukan rilis resmi ZapFast.**
> Seluruh dasarnya adalah [ZapFast](https://github.com/crmne/zapfast) karya
> Carmine Paolino. Repo ini hanya menambahkan fitur di atasnya, dan otomatis
> mengikuti setiap rilis resmi ZapFast.

<p align="center">
  <img src="docs/plus/private-mode.png" alt="ZFPlus dengan Private Mode aktif: nama, foto, dan pesan di-blur" width="820">
</p>

### Kenapa repo ini dibuat

ZapFast sudah sangat bagus: WhatsApp native, cepat, dan hemat memori. Yang
belum ada hanyalah fitur privasi dan produktivitas seperti di ekstensi browser
[WA Web Plus](https://www.wawplus.com/en#benefits) untuk WhatsApp Web. Karena
ZapFast tidak memakai browser, ekstensi itu tidak bisa dipasang. Jadi,
fitur-fiturnya dibuat ulang langsung di dalam kode ZapFast.

### Fitur yang ditambahkan

Semua pengaturan ada di **Settings → Enhancements** (paling atas), dibagi
menjadi tiga grup seperti di WA Web Plus. Setiap grup punya saklar utama dan
daftar pilihan yang bisa dicentang.

<p align="center">
  <img src="docs/plus/enhancements.png" alt="Halaman Settings → Enhancements" width="820">
</p>

#### Private Mode
| Fitur | Fungsinya |
|---|---|
| Blur nama kontak | Di daftar chat, hasil pencarian, dan header chat. Arahkan mouse ke situ untuk melihat. |
| Blur foto kontak | Foto profil di daftar chat, header, dan chat grup. |
| Blur pesan terakhir | Pratinjau pesan terakhir di daftar chat dan hasil pencarian. |
| Blur isi percakapan | Semua gelembung pesan di chat yang sedang dibuka. |
| Blur kotak ketik | Teks yang sedang kamu ketik. |
| Sembunyikan "mengetik…" | Orang lain tidak melihat kamu sedang mengetik. |
| Putar voice note diam-diam | Tanda "sudah diputar" (mikrofon biru) tidak dikirim. |
| Matikan centang biru | Tanda "sudah dibaca" tidak dikirim. |
| Invisible Mode | Kamu tidak pernah terlihat "online". |
| Matikan panggilan | Panggilan tidak pernah berdering atau dimulai di komputer ini: tombol telepon hilang, dan panggilan hanya berdering di HP, dengan notifikasi di sini yang menyebut siapa yang menelepon. |
| Pulihkan pesan yang dihapus | Pesan yang dihapus untuk semua orang tetap bisa dibaca, dengan tanda 🚫. |
| Sembunyikan jumlah belum dibaca | Jumlah chat yang belum dibaca tidak tampil di ikon taskbar (atau Dock) dan ikon tray, jadi orang di sekitar tidak melihatnya; di dalam jendela jumlahnya tetap ada. |
| Tombol mata 👁 di sisi kiri | Menyalakan atau mematikan Private Mode dengan sekali klik; tombolnya juga bisa disembunyikan. |
| Kunci saat diminimize | Kalau password app lock sudah dipasang, ZFPlus langsung terkunci saat diminimize atau ditutup ke tray. |
| Kunci saat tidak aktif | Terkunci setelah jendela lain ada di depan selama 1–10 menit (atur dengan tombol − dan +). |
| Tombol kunci | Tombol gembok di atas Settings di sisi kiri langsung mengunci ZFPlus. |

Efek blur-nya benar-benar mengaburkan tampilan lewat GPU (shader OpenGL),
sama seperti `filter: blur()` di WA Web Plus, bukan sekadar ditutup kotak abu-abu.

#### Customizations
| Fitur | Fungsinya |
|---|---|
| Notifikasi kontak online | Muncul notifikasi saat kontak dari chat terbaru mulai online. |
| Notifikasi mengetik/merekam | Muncul notifikasi saat seseorang mulai mengetik atau merekam di chat yang tidak sedang kamu buka. |
| Daftar chat tidak melompat | Chat yang baru kamu kirimi pesan tetap di posisinya sampai ada balasan. |
| Hasil pencarian tetap setelah membalas | Enter di kolom pencarian daftar chat membuka chat tanpa menghapus pencarian dan hasilnya, jadi kamu bisa membalas lalu lanjut ke hasil berikutnya. Escape tetap menghapusnya. |
| Install update otomatis | Rilis baru diunduh, dipasang, lalu aplikasinya restart sendiri (menunggu dulu kalau kamu sedang telepon, merekam, atau mengetik). |
| About dan update | Tombol ⓘ di atas Settings menampilkan keterangan ZFPlus, link ke repo ini dan repo aslinya, serta bisa cek, unduh, dan pasang update saat itu juga. Settings → System juga punya "Check for updates now". |
| Sisi kiri lebih rapi | Archived ada di bawah Chats, Starred di bawah Calls, dan Chats menampilkan jumlah chat belum dibaca, sama dengan angka di taskbar. |
| Blur Private Mode halus | Blur Gaussian dua tahap di kartu grafis, sehalus WA Web Plus; kalau kartu grafis menolak, diganti lapisan buram. |
| Update dari tray | Menu tray punya Check for updates dan, saat ada pembaruan, Update and restart (dengan progres unduhan). Pembaruan baru juga diumumkan lewat notifikasi yang membuka panel update. |
| Feature check | Settings → Diagnostics → Feature check menampilkan status koneksi, jenis akun, blur, tray, notifikasi, start bersama komputer, dan update, untuk disalin. Setiap rilis dicek dulu bahwa semua fitur ZFPlus masih ada di layar. |
| Alasan logout | Saat WhatsApp memutus tautan, log mencatat alasannya (dihapus dari Perangkat tertaut, logout dari server, akun dikunci) dan jendela menampilkan penjelasan WhatsApp kalau ada. |
| WhatsApp Business | Tanda "Business" atau "Personal" di samping Chats menunjukkan jenis akun. Quick replies akun Business tersinkron dari HP dan bisa dipakai dari menu lampiran. |
| Menu lampiran seperti WhatsApp | Document, Photos & videos, Camera, Audio, Contact, Send location, dan Create poll, urut seperti WhatsApp, dengan jenis akun di atasnya. Photos & videos dan Audio membuka pemilih file khusus jenis file itu saja. Camera memotret pakai kamera komputer; Contact mengirim kartu kontak. |
| Menggambar di foto | Editor foto bisa menggambar sebelum kirim: pena, garis lurus, panah, kotak, kotak sudut bulat, elips, dan piksel (sensor), 6 warna, 4 ketebalan, bentuk bisa diisi warna; teks dengan 5 gaya huruf, polos atau dalam kotak berwarna; serta emoji, stiker, dan gambar GIF. Semua yang dimasukkan tetap jadi objek sendiri sampai foto dikirim: alat Move untuk memilih, menggeser, mengubah ukuran (pegangan di sudut), mengganti warna, atau menghapus (Del), dan teks bisa diklik dua kali untuk diubah. Undo dan Redo (Ctrl+Z, Ctrl+Y) bisa membatalkan semuanya. Shift membuat garis bersudut rapi dan bentuk jadi persegi/lingkaran; coretan pena yang hampir lurus otomatis jadi garis lurus. GIF yang ditaruh di foto jadi gambar diam, karena yang dikirim tetap foto. |
| Status, Channels, Communities, dan Business tools | Dari rel kiri, tampilan seperti WhatsApp Web: status 24 jam terakhir di Recent, Viewed, dan Muted, diputar berurutan dengan garis waktu berjalan, video beserta suaranya, semua dilihat tanpa memberi tahu pengirimnya; foto dan video disimpan asli atau dipertajam; status teks, foto, dan video bisa dibuat, dengan Status privacy (semua kontak, kecuali beberapa, hanya beberapa) yang sama dengan di HP; channel diikuti lewat link, dibuat, dan berhenti diikuti; community beserta grupnya, dan nama serta foto community tampil di header grupnya; untuk bisnis: katalog, profil, dan list. |
| Editor foto sebagai kanvas bebas | Grid dan Free canvas berada di kanvas putih atau berwarna; foto asli menjadi salah satu gambar di atasnya. Setiap objek punya delapan pegangan untuk diubah ukurannya bebas (Shift menjaga proporsi), Crop picture (atau Alt) memotong gambar, Ctrl+C, Ctrl+X, dan Ctrl+V menyalin, memotong, dan menempel objek, Shift sambil tarik membuat salinan, Ctrl+V menempel screenshot, Fit to the pictures memotong kanvas sesuai gambarnya, dan teks langsung berubah di gambar saat diketik atau diganti gayanya. |
| New group dan Edit list seperti WhatsApp | New group (tombol ⋯ di samping list) memilih anggota, lalu nama, foto, pesan sementara, dan izin grup. Setiap list di Lists membuka Edit list: nama dan warnanya, chat di dalamnya, menambah orang atau grup, dan Delete list. |
| Lebih ringan saat diam | Setelah tidak dipakai beberapa saat atau saat di belakang, aplikasi mengembalikan memori ke Windows dan berjalan dalam efficiency mode; langsung normal lagi saat dipakai. New chat dan filternya hanya menggambar baris yang terlihat. |
| Status selayar penuh | Status, Channels, Communities, dan Business tools memenuhi jendela di samping rel. Status diputar selayar penuh di atas salinan buramnya, dengan tombol mundur dan maju besar di kiri-kanan; Spasi menjeda, panah berpindah, klik dua kali menampilkannya sendiri untuk di-zoom, dan kolom balasan menjawab di chat pengirimnya, dengan reaksi cepat dan hati. Status diputar terus dari Recent lalu Viewed. Status yang di-mute dan Status privacy beserta daftarnya dibaca ulang dari WhatsApp, dan daftar privacy menampilkan kontak tersimpan dengan foto dan nomornya. |
| Di atas ZapFast 0.21.3, notifikasi yang tidak bocor | Dibangun di atas ZapFast 0.21.3. Mematikan isi notifikasi sekarang berlaku untuk ZFPlus dan ZFPlus Nightly sekaligus, dan saat mati tidak ada notifikasi yang menyebut nama: notifikasi mengetik, online, dan panggilan tidak menyebut siapa. Video status diputar beserta suaranya; status yang dibuka sendiri menahan waktunya selama dilihat, dan Pause juga bisa di sana. Save sharper (2×) hanya untuk foto. Status privacy membaca kedua daftar WhatsApp, except dan only, menyimpannya, dan menampilkan masing-masing sesuai WhatsApp. |
| Viewed by, lebih ringan setelah media | Status milik sendiri menampilkan berapa yang melihat, dan sekali klik menampilkan siapa dan kapan, seperti WhatsApp (dihitung sejak status ada di komputer ini; hitungan HP sebelumnya ikut dari riwayat). Saat dibuka sendiri, tombol bawah kembali ke status, dan video punya tombol suara di sana. Menutup penampil media atau status langsung melepas isinya dan mengembalikan memori ke Windows dalam beberapa detik, bukan semenit lebih kemudian. |
| Community dan grup seperti WhatsApp Web | Grup dalam community menampilkan foto community di header beserta menu grup-grupnya; Communities menampilkan community yang dipilih seperti Community info, dengan grup untuk dibuka atau diikuti. Group info menampilkan anggota dalam baris besar dengan nomornya, dan tombol Search di sampingnya membuka halaman Members beserta pencariannya. |
| Kanvas editor, list, chat, dan privasi | Di editor foto, Move bisa memilih foto itu sendiri untuk diubah ukuran, dipindah, atau di-crop di atas kanvas, dan grid serta Free canvas tidak pernah menampilkan foto di belakangnya; Fit to the pictures dihapus. Lists terbuka di kolom daftar chat dengan baris besar berisi kontak tersimpan dan grup. Mute pada chat terpilih menawarkan 8 hours, 1 week, atau Always. Nama panjang di Send contact turun ke baris berikutnya. Settings punya folder log, penggeser Blur strength, dan blur yang lebih halus mengikuti tiap bubble; angka memori di rel tidak lagi membuka Diagnostics. Video di penampil bisa di-zoom dengan scroll. |
| Word art dan teks seperti Office | Teks di editor foto punya jenis huruf, ukuran, tebal, miring, garis bawah, coret, palet warna Office dengan warna bebas, gaya word art, serta Text Fill, Text Outline, dan Text Effects (bayangan, glow, pantulan, 3D). Grid bisa tanpa latar atau warna apa pun, dengan atau tanpa garis. |
| Pilih chat, list di header | Tombol ⋯ di samping chip list: New group, New list, dan Select chats untuk menandai banyak chat sekaligus sebagai sudah dibaca atau belum, mute, atau arsip. Add to list ada di samping Search di tiap chat; klik kanan chip list untuk memilih chat-nya. |
| Pengaturan tidak hilang | Satu pengaturan yang ditulis berbeda oleh versi lain hanya mereset dirinya sendiri; app lock dan pengaturan lainnya tetap. |
| List seperti WhatsApp | List (label Business) milik WhatsApp sendiri: dibuat di sini, di HP, atau di WhatsApp Web, tampil di semuanya, dan nama list tiap chat tampil di bawahnya. |
| Word art, gambar, dan grid di editor foto | Teks dengan enam gaya word art, bisa diubah lagi lewat Edit text; gambar dari file yang bisa digeser bebas; grid (2 sampai 9 kotak) untuk kolase dan perbandingan. |
| Forward dengan perubahan | Tambahkan pesan sendiri di bawah yang di-forward, atau Edit, then send: teks asli dikutip dan komentar Anda di bawahnya, foto terbuka di editor. |
| Pemakaian di tray | Tooltip ikon tray menampilkan memori (seperti hitungan Task Manager), CPU, proses, dan thread secara langsung. |
| Hapus dari Settings | Settings → Diagnostics membuka folder aplikasi dan meng-uninstall ZFPlus, dengan atau tanpa datanya. |
| Profil seperti WhatsApp Web | Menu foto Anda di rel kiri, dan Settings → Account, membuka Profile: foto (lihat besar, simpan, ganti), nama dan About yang bisa diubah, nomor, WhatsApp atau WhatsApp Business, komputer ini, dan untuk bisnis: deskripsi, alamat, email, situs, kategori, dan jam buka, bisa diubah sejauh WhatsApp mengizinkan. Ada juga Message yourself. |
| Kirim kontak seperti WhatsApp | Centang beberapa kontak (Anda paling atas), masing-masing bertanda WA atau NON WA sesuai jawaban WhatsApp, lalu kirim sekaligus dalam satu pesan. |
| Lokasi dari mana saja | Send location membaca link Google Maps (termasuk link pendek), Apple Maps, Waze, OpenStreetMap, Bing, dan HERE, dan My current location mengirim lokasi komputer ini lewat pengaturan lokasi Windows. |
| Putar dan balik di editor foto | Objek bisa diputar bebas lewat pegangan bulatnya (Shift: per 15 derajat), per 90 derajat, dan dibalik; seluruh foto bisa dibalik kiri-kanan atau atas-bawah. |
| Foto kontak besar | Foto kontak di info kontak terbuka besar dengan Save as; Save photo menyimpan versi ukuran penuh. |
| Hapus akun | Pengalih akun (foto kita di bawah rel kiri) punya tombol tempat sampah di tiap akun, dengan konfirmasi sebelum akun dihapus dari komputer ini. |
| Semua riwayat chat | Settings → Customizations → Full chat history when linking meminta HP mengirim riwayat setahun semua chat saat menautkan, seperti WhatsApp for Windows (aktif bawaan; berlaku setelah menautkan ulang). Menu ⋯ di chat punya Load all messages from phone, yang terus meminta halaman lebih lama ke HP, mengikuti kecepatan HP menjawab, sampai habis. Seberapa jauh HP mau mengirim tetap ditentukan WhatsApp dan HP. |
| Penyimpanan media bisa diatur | Settings → Files: foto dan video status disimpan sampai status kedaluwarsa (24 jam) atau hanya selama halaman Status terbuka, dan yang lama dihapus (dulu tersimpan selamanya); Delete status files menghapusnya sekaligus, dan menu ⋯ di status punya Save to this computer. Media chat bisa diberi batas ukuran (bawaan 3 GB) dan umur (7 sampai 180 hari); kalau terlampaui, muncul kartu yang menanyakan apakah file yang paling lama tidak dibuka dihapus atau dibiarkan. Pesan berbintang, dokumen (opsional), folder unduhan, dan file yang Anda simpan tidak pernah disentuh. |
| Daftar chat lebih pintar, halaman di samping chat | Prevent chats list jumping sekarang hanya menahan chat yang sedang Anda tulisi, dan chat itu naik begitu ditinggalkan; forward, balas status, dan reaksi langsung menaikkan chat-nya. Chat yang dibuka dari Channels atau Communities tetap menampilkan halaman itu di kolom kiri. |
| Tampilan seperti WA Web | Pencarian terakhir (8, dengan foto, Clear all) di bawah kolom cari yang kosong; info kontak dengan baris grup besar dan Show all berupa daftar dengan pencarian di tengah layar; panel info lebih lega; info panggilan (foto, tombol Chat, Video, Call, riwayat per hari) tanpa langsung membuka chat; lingkaran status bersegmen di foto daftar chat dan halaman Status (hijau baru, abu-abu sudah dilihat, klik untuk membuka); Syncing older messages N% di Settings → Files. |
| Alat baru | Chip Unreplied; catatan pribadi kontak (terenkripsi, tidak pernah dikirim); Remind me di setiap pesan (1 jam, 3 jam, besok, minggu depan); Media gallery berisi foto, video, dan dokumen semua chat; mute/unmute status seseorang dari layar status, tersinkron dengan HP; status yang dihapus pengirimnya tetap ada dengan tanda Deleted by sender. |
| Mode Hemat dan log fitur | Satu tombol menghemat memori dan prosesor, tiap bagian bisa diatur: latar polos, animasi hanya saat disorot, berhenti saat jendela di belakang, maksimal 60 frame, gambar chat lebih kecil, memori dikembalikan di atas 300 MB, minimize ke tray. Diagnostics punya log per fitur (plus:status, plus:privacy dan lainnya; Off, Normal atau Detail, hanya angka) dan Copy feature report. |
| Halaman berdampingan, Private Mode di mana-mana | Status, Channels, Communities, Media gallery, Starred dan Archived memakai kolom daftar chat (bisa ditarik) dan saling menggantikan; detail pilihan tampil di tempat chat. Private Mode mem-blur Chats, Archived, Calls, Status, Channels, Communities dan Starred, masing-masing bisa diatur; ikon mata membuka menu (Blur now, All, tiap bagian) yang selalu sama dengan Settings. Ikon daun di bawah mata menyalakan dan mematikan Mode Hemat. |
| Lebih ringan dan stabil | Stiker dan GIF bergerak saat disorot selama jendela terlihat; perubahan Mode Hemat langsung berlaku dan batas memorinya bisa diatur (bawaan 200 MB); foto yang dibuka tidak lagi menyimpan pikselnya dua kali; gambar latar chat memakai sepertiga memori; galeri memuat 60 item sekali jalan lewat indeks dan membuka item di penampil (pengirim, chat, waktu, Go to message); grup komunitas yang butuh persetujuan mengirim permintaan bergabung; daftar anggota grup tidak lagi menghentikan scroll panel. |
| Halaman menggantikan, catatan langsung dimuat | Status, Channels, Communities dan galeri menutup seluruh kolom termasuk header, dan detailnya seluruh sisi kanan; status dari lingkaran kembali ke chat. Nama saluran diminta ulang setelah tautan baru; komunitas disimpan dan tampil seketika, dimuat paralel. Menu mata Private Mode: All, lalu Show all (satu pengaturan bersama Settings). Galeri memakai thumbnail dari arsip, dengan ukuran dan ketajaman sendiri. Mute status tersinkron memakai ID dari HP, juga dari daftar. Anggota: admin di atas dengan perannya, sepuluh lalu 50 per Show more; deskripsi grup Read more di tempat. Private note juga dari menu chat. Perbaikan kebocoran (stempel editor, gambar Status), pengawas kebocoran, rincian frame lambat dan lini waktu start di log. |
| Teks setelah minimize | Saat jendela dibuka lagi dari minimize atau dari tray, teksnya dikirim ulang ke kartu grafis, jadi jendela tidak kembali gelap atau tanpa huruf. |
| Nightly kembali ke ZapFast main | ZFPlus Nightly kembali dibangun di atas ZapFast main terbaru (egui 0.37, terjemahan Indonesia yang dilengkapi, batas ukuran gambar yang didekode, Copy link di klik kanan, pencarian tanpa peduli aksen, dan lainnya), dengan semua Enhancement. Pemuat foto di bubble menolak gambar yang mengaku berukuran tidak wajar sebelum memakan memori, di Stable juga. |
| Pemilih dengan ribuan kontak | New chat, New group, New call dan Forward menyusun daftar sekali saat dibuka dan hanya menggambar baris yang terlihat. Dengan 12.000 kontak, New chat turun dari seperlima detik per frame menjadi beberapa milidetik, dan mengetik pencarian tidak lagi tersendat. Nightly juga dibangun sendiri saat jadwal GitHub terlambat. |
| Kunci, galeri, anggota, mute status, menyambung | Lock when inactive menghitung setiap input di jendela ZFPlus (tombol, klik, scroll, atau pointer di atasnya), walaupun aplikasi lain sedang fokus, jadi membaca sambil menggulir tidak lagi mengunci. Gambar galeri langsung tajam setelah diunduh, unduhan gagal menyebut alasannya, dan viewer serta menu klik kanan galeri punya Show in folder. Info grup dan komunitas menampilkan dua puluh anggota pertama, dengan Show all untuk semua anggota di daftar tengah. Mute atau unmute status dari HP ikut tampil di sini apa pun ID yang dipakai HP, dan selama halaman Status dipakai daftar mute WhatsApp dibaca utuh setiap beberapa menit, karena HP meng-unmute dengan menghapus mute. Login yang macet di Connecting disambung ulang setelah 90 detik, dan banner menawarkan Retry setelah 20 detik. |
| Satu halaman untuk tiap hal, stabilo | Rel punya satu Status (milik ZFPlus) dan satu Communities (milik ZapFast, dengan pencarian, jumlah belum dibaca, dan Join); tombol + di sana membuat community, dan Private Mode mem-blur halaman itu juga. Status yang sudah ditonton di HP atau WhatsApp Web ditandai sudah dilihat di sini. Editor foto punya Highlighter (stabilo tembus pandang), foto tidak bisa terkirim sebelum hasil editnya selesai disimpan, dan editan yang gagal disimpan terbuka lagi, tidak hilang. |

#### Extra buttons
| Fitur | Fungsinya |
|---|---|
| Tombol Like 👍 | Kasih reaksi jempol sekali klik di samping pesan. |
| Tombol Translate 🌐 | Menerjemahkan pesan ke bahasa aplikasi lewat Google Translate (hanya pesan yang kamu klik yang dikirim). |
| Start new chat | Pilih kode negara, ketik nomornya, lalu langsung chat tanpa perlu menyimpan kontak. |
| Pin chat | Sematkan atau lepas sematan chat langsung dari header. |
| Tandai dibaca/belum dibaca | Tombol di header chat. |

Yang belum tersedia: transkripsi voice note (butuh mesin speech-to-text).

### Cara pasang

Unduh file-nya dari [halaman Releases](https://github.com/profrendi/zplus/releases/latest):

- **Installer**: `zapfast-v…-x86_64-pc-windows-msvc.msi`. Terpasang khusus untuk
  akun Windows kamu di `%LOCALAPPDATA%\Programs\ZFPlus`, **tanpa perlu hak
  admin**, lengkap dengan shortcut di Start menu dan desktop.
- **Portable**: `zapfast-v…-x86_64-pc-windows-msvc.zip`. Ekstrak di folder mana
  saja; data chat dan login disimpan di folder `zapfast-data` di sebelahnya.

ZapFast asli tidak perlu terpasang. Kalau ternyata sudah ada, keduanya memakai
login yang sama, tapi hanya satu yang bisa berjalan dalam satu waktu. Tutup
salah satunya dulu (ikon tray → Quit) sebelum membuka yang lain.

Windows SmartScreen mungkin memberi peringatan karena file-nya tidak memakai
sertifikat tanda tangan digital. Pilih *More info → Run anyway*.

### Cara kerja update

1. **Setiap 6 jam**, workflow [`plus-sync`](.github/workflows/plus-sync.yml)
   mengecek apakah ada [rilis resmi ZapFast](https://github.com/crmne/zapfast/releases) yang baru.
2. Kalau ada, rilis itu digabungkan dengan fitur Plus. Setelah itu workflow
   [`plus-release`](.github/workflows/plus-release.yml) membuat installer dan
   versi portable, menandatangani `checksums.txt` (Ed25519), lalu menerbitkan
   rilisnya di repo ini.
3. ZFPlus di komputer kamu, baik versi installer maupun portable,
   mendeteksi rilis baru itu dan memperbarui dirinya sendiri. Fitur Plus tetap ada.
4. Kalau penggabungannya bentrok dengan perubahan di kode resmi, sebuah
   *issue* otomatis dibuat supaya bisa dibereskan secara manual.

Aturan nomor versi: `mayor.minor.(patch × 100 + revisi Plus)`. Contohnya,
ZapFast 0.21.1 dengan revisi Plus pertama menjadi **0.21.101**, dan ZapFast
0.21.2 nantinya menjadi 0.21.201.

### Untuk pengembang

- Kode fitur Plus: [`src/plus.rs`](src/plus.rs), [`src/ui/plus_new_chat.rs`](src/ui/plus_new_chat.rs),
  serta bagian kode yang diberi komentar `ZFPlus:` di folder `src/`.
- Pembuatan paket: folder [`plus/`](plus) (build Windows dari Linux dengan
  MinGW, installer MSI dengan `wixl`, dan zip portable).
- Catatan teknis singkat: [`PLUS.md`](PLUS.md).
- Panduan kontributor dari ZapFast asli tetap berlaku: [`AGENTS.md`](AGENTS.md),
  [`CONTRIBUTING.md`](CONTRIBUTING.md).

### Sumber asli dan kredit

- **ZapFast**: aplikasi yang menjadi dasar repo ini. Karya Carmine Paolino, berlisensi MIT.
  - Kode sumber: https://github.com/crmne/zapfast
  - Situs dan panduan: https://zapfast.rocks
  - README asli: https://github.com/crmne/zapfast#readme
- **WA Web Plus** dari Elbruz Technologies: inspirasi daftar fiturnya. Tidak ada
  kode dari ekstensi itu yang dipakai; semua fitur dibuat ulang dari nol.
  - https://www.wawplus.com
  - https://chromewebstore.google.com/detail/wa-web-plus-by-elbruz-tec/ekcgkejcjdcmonfpmnljobemcbpnkamh
- **whatsapp-rust**: pustaka protokol WhatsApp yang dipakai ZapFast,
  https://github.com/oxidezap/whatsapp-rust

### Lisensi dan penafian

Lisensinya sama dengan ZapFast: [MIT](LICENSE). Hak cipta aslinya tetap milik
Carmine Paolino; daftar komponen pihak ketiga ada di
[`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md).

ZFPlus tidak berafiliasi dengan WhatsApp, Meta, ZapFast, maupun WA Web Plus.
Fitur seperti menyembunyikan status online atau centang biru hanya mengatur apa
yang dikirim oleh aplikasi ini, jadi gunakan dengan bijak, ya.

</details>

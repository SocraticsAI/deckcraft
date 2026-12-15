// Modified by Socratics, 2026: host chrome switches (incl. ribbon), source links. See MODIFICATIONS.md.
pub type ReadFn = Box<dyn Fn(&str) -> Result<Vec<u8>, String>>;

pub type WriteFn = Box<dyn FnMut(&str, &[u8]) -> Result<(), String>>;

pub type PickFn = Box<dyn FnMut(&str) -> Option<String>>;

/// `(purpose, request id)`. The host shows a picker and later pushes an [`InboxEvent`]
/// carrying that same id. Completing a cancelled or unknown id does nothing: the file is
/// not applied to whichever document happens to be active.
pub type OpenAsyncFn = Box<dyn FnMut(&str, u64)>;

pub type DownloadFn = Box<dyn FnMut(&str, &[u8])>;

/// [`Services::host_save`]: `(file name, bytes, save_as)`. An error means the page didn't get
/// the file, and the save failed.
pub type HostSaveFn = Box<dyn FnMut(&str, &[u8], bool) -> Result<(), String>>;

/// A file the host finished reading for the request `id` from [`SlideApp::begin_external_file`].
#[derive(Clone, Debug)]
pub struct InboxFile {
    /// Cancellation identity. A file whose id was cancelled, or never started, is ignored.
    pub id: u64,
    pub name: String,
    pub bytes: Vec<u8>,
}

/// What the host delivers through [`Inbox`] after an asynchronous read.
#[derive(Clone, Debug)]
pub enum InboxEvent {
    File(InboxFile),
    /// The picker was dismissed or the file could not be read. `id` will not be applied.
    Cancelled {
        id: u64,
    },
}

/// Files delivered asynchronously by the host (web file picker, dropped files).
pub type Inbox = std::sync::Arc<std::sync::Mutex<Vec<InboxEvent>>>;

/// Platform services injected by the host (desktop or web).
#[derive(Default)]
pub struct Services {
    /// Browser-owned presenter popup; absent on native hosts.
    pub presenter: Option<Box<dyn crate::presenter::Host>>,
    /// Open-file dialog for a purpose (`open`, `picture`, `audio`, `video`) → path.
    pub pick_open: Option<PickFn>,
    /// Save dialog with a suggested name → path.
    pub pick_save: Option<PickFn>,
    pub read: Option<ReadFn>,
    pub write: Option<WriteFn>,
    /// Asynchronous open dialog (web). The callback receives the purpose and the request id
    /// from [`SlideApp::begin_external_file`]; the chosen file arrives through `inbox`.
    pub open_async: Option<OpenAsyncFn>,
    /// Hand bytes to the user as a named file (browser download).
    pub download: Option<DownloadFn>,
    /// Web, framed by a page that keeps the files (`?host=parent`): Save and Save As hand the
    /// presentation to that page instead of downloading it, with whether it is a new file
    /// ([`HostSaveFn`]). Save writes a presentation the page sent back under its own name and
    /// format, as the desktop app writes back to the file it opened; a presentation the page
    /// never sent (an untitled one, a repaired copy) goes as a new `.deckcraft` file, as Save
    /// suggests on the desktop. Save As (.pptx or .deckcraft) is always a new file. Either way the
    /// presentation is then that file, and the next Save goes to it. Exports and Print still go
    /// through `download`, which the host also points at the page: they are copies.
    pub host_save: Option<HostSaveFn>,
    pub inbox: Option<Inbox>,
    /// Image on the system clipboard (PNG bytes), when the host can read one.
    pub clipboard_image: Option<Box<dyn FnMut() -> Option<Vec<u8>>>>,
    /// HTML on the system clipboard (Pages, Keynote, and other apps that write `public.html`).
    pub clipboard_html: Option<Box<dyn FnMut() -> Option<String>>>,
    /// Put HTML and its plain-text alternative on the system clipboard. `true` when it landed.
    pub clipboard_set_html: Option<Box<dyn FnMut(&str, &str) -> bool>>,
    /// Audio output for media playback (cpal on desktop); without one media plays silently.
    pub audio_out: Option<Box<dyn deckcraft_media::AudioOut>>,
    /// How many displays are connected, when the host can tell: Presenter View needs a second.
    pub displays: Option<Box<dyn FnMut() -> Option<usize>>>,
    /// Work that must finish on a clean quit. `eframe::App::on_exit` takes and runs it once: on
    /// macOS ⌘Q ends the process inside AppKit's terminate, so nothing after `run_native` runs.
    pub at_exit: Option<Box<dyn FnOnce()>>,
    /// A plain click that puts the caret in a source link ([`Chrome::sources`] on): the link's id and its first
    /// line on screen, `[x, y, w, h]` in egui points.
    pub source_click: Option<Box<dyn FnMut(&str, [f32; 4])>>,
    /// The status bar's Sources switch, shown only when set: a click flips [`Chrome::sources`] and reports the new
    /// state here, for the host to keep.
    pub sources_switch: Option<Box<dyn FnMut(bool)>>,
}

/// What an embedding host shows. Ares hides all four: it owns the window, files and help.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chrome {
    /// The title bar: quick-access toolbar, title, Search, Present, Comments and the light/dark switch.
    pub title_bar: bool,
    /// The ribbon's File tab and the Backstage it opens (also Alt+F, Ctrl+P, `app.home`, `app.backstage`), and the
    /// start screen shown when no presentation is open.
    pub backstage: bool,
    /// About (dialog, Backstage page, Help menu, `app.about`) and Check for Updates.
    pub about: bool,
    /// The command palette (`app.palette`, Ctrl+Shift+P) and Preferences (`app.preferences`, Ctrl+,).
    pub palette: bool,
    /// The ribbon: tab row and body, and the quick access toolbar in the title bar. Off, the slide canvas takes the
    /// space; the status bar, menus, shortcuts, panes and thumbnails stay. (DeckCraft has no keytips.)
    pub ribbon: bool,
    /// Source links (an embedding host's): field runs of type `socratics-link-<id>` get a dotted accent underline,
    /// and a plain click that puts the caret in one calls [`Services::source_click`]. Off, they are plain text.
    pub sources: bool,
}

impl Default for Chrome {
    fn default() -> Self {
        Chrome { title_bar: true, backstage: true, about: true, palette: true, ribbon: true, sources: false }
    }
}

impl Chrome {
    /// Whether the UI command `id` opens a surface this host hides.
    pub(crate) fn hides(&self, id: &str) -> bool {
        match id {
            "app.home" | "app.backstage" => !self.backstage,
            "app.about" | "app.checkUpdates" => !self.about,
            "app.palette" | "app.preferences" => !self.palette,
            _ => false,
        }
    }
}

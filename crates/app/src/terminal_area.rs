//! The terminal hub: split panes with tabs, in the main window and in detached windows, over
//! terminals owned by `kiln-core`'s [`TerminalService`]. Holds the live [`Windows`] model (IDs
//! only) and one [`TerminalView`] per terminal. Detaching a tab, re-docking it or moving it to
//! another window only changes the model and which window renders the view; the terminal
//! (pty, scrollback, program) is never touched. [`crate::terminal_window::TerminalWindow`]
//! renders one window of the model.
//!
//! # Keymap
//!
//! Terminal key bindings use `ctrl-shift` on Windows and Linux (plain `ctrl-` is left to the
//! shell) and `cmd` on macOS. See [`KEYMAP`](keymap::KEYMAP).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::time::Instant;

use gpui::{
    AnyWindowHandle, App, Bounds, Context, Entity, EventEmitter, Focusable, KeyBinding, Pixels,
    Point, Size, Subscription, Task, Window, WindowBounds, WindowOptions, actions, point,
    prelude::*, px, size,
};
use gpui_component::{Root, TitleBar};
use kiln_core::accounts;
use kiln_core::activity::context_for;
use kiln_core::attention::{AttentionCache, SessionAttention};
use kiln_core::browser::Browser;
use kiln_core::cards::DECISION_META;
use kiln_core::cards::{Card, CardStore, visible_cards};
use kiln_core::cdp::{Endpoint, PageWatch};
use kiln_core::checks::CheckEntry;
use kiln_core::digest::{Digest, DigestCache};
use kiln_core::drift::answer_card;
use kiln_core::index::{Index, SyncOptions};
use kiln_core::layout::{
    Axis, DiffTarget, Direction, DropZone, Layout, PaneId, Rect, Tab, TabSpec,
};
use kiln_core::processes;
use kiln_core::recent_folders::{self, FolderChange};
use kiln_core::recovery;
use kiln_core::restore::RestoreStore;
use kiln_core::review::deliver::{self, Delivery, DeliveryStore, Verdict};
use kiln_core::session::SessionState;
use kiln_core::session::{
    Binding, PreparedSession, SessionId, SessionRecord, StartOptions, default_hook_path,
    prepare_session_opts, workspace_key_of,
};
use kiln_core::settings::DEFAULT_STATUS_BAR_TEXT;
use kiln_core::terminal::{
    AgentPhase, GridSize, ShellSpec, SpawnSpec, TerminalHandle, TerminalId, TerminalService,
};
use kiln_core::ticket::{Ticket, ensure_external_stub};
use kiln_core::ticket_usage::{TicketTotal, UsageCounter};
use kiln_core::time::OffsetDateTime;
use kiln_core::ui_state::{load_open_tabs, restorable_tabs, save_open_tabs};
use kiln_core::usage::{UsageReport, UsageStore};
use kiln_core::warnings::Warning;
use kiln_core::windows::{MAIN_WINDOW, WindowId, Windows, window_at};
use kiln_core::workdoc::{self, DocKind, WorkingDoc};
use kiln_core::{Dirs, Settings, Workspace};

use crate::awake::Awake;
use crate::bar_menu::MenuEntry;
use crate::browser_panel::BrowserPanel;
use crate::chips::{self, Chip, title_key};
use crate::close_prompt::{ClosePrompt, Target};
use crate::diff_view::DiffView;
use crate::doc_view::DocView;
use crate::doc_view::OpenSource;
use crate::file_view::{FileEvent, FileView};
use crate::frame::Frame;
use crate::graph_view::GraphView;
use crate::idle_alert::IdleAlerts;
use crate::notifications::Notifications;
use crate::processes_panel::{self, Running};
use crate::session_bar::{Launch, Numbers, kind_of, start_folder};
use crate::terminal_header::{Branches, HEADER_EVERY, Header, HeaderJob};
use crate::terminal_view::{OpenPath, TerminalChanged, TerminalNotice, TerminalView};
use crate::terminal_window::TerminalWindow;
use crate::ticker_model::{self, ChipKeys, NeedsRow, TickerInput, TickerItem, TicketRow};
use crate::tokens::motion::PULSE;
use crate::usage_line::{Subject, Usage};
use crate::warnings_model::Seen;
use crate::writes::{QUIT_LIMIT, Writes};
use restoring::Restoring;

mod browser;
mod cards;
mod closing;
mod events;
mod files;
mod ghosts;
mod keymap;
mod launch;
mod poll;
mod queries;
mod restoring;
mod session_info;
mod tabs;
mod windows;

use browser::BrowserLink;
#[cfg(test)]
pub use cards::PrLinks;
use cards::RESOLVED_KEPT;
pub(crate) use cards::{Done, PhoneView};
pub use events::{AreaEvent, DocTarget, DragSource, doc_target};
use files::DOC_TAB_BASE;
pub(crate) use ghosts::QUIT_WAIT;
pub use keymap::{GoToSession, KEYMAP, apply_shortcuts, bind_keys, effective_keys};
pub(crate) use launch::{Offer, found_shells, missing_shell};
use poll::{PollJob, TickerState};
#[cfg(test)]
use session_info::of_this_run;
pub use windows::drag_source;

/// Where a dragged tab would land: a zone of one pane of one window.
pub type DropTarget = (WindowId, PaneId, DropZone);

/// Where each pane was last painted, in its window's coordinates.
pub type PaneBounds = Rc<RefCell<HashMap<(WindowId, PaneId), Bounds<Pixels>>>>;

/// The panes whose last paint was darkened.
pub type DimmedPanes = Rc<RefCell<HashSet<(WindowId, PaneId)>>>;

actions!(
    kiln_terminal,
    [
        NewTab,
        CloseTab,
        ClosePane,
        SplitRight,
        SplitDown,
        FocusLeft,
        FocusRight,
        FocusUp,
        FocusDown,
        NextTab,
        PrevTab,
        DetachTab,
        RedockTab,
        MaximisePane,
        FocusSessionBar,
        OpenStartBox
    ]
);

impl EventEmitter<AreaEvent> for TerminalArea {}

pub struct TerminalArea {
    service: TerminalService,
    windows: Windows,
    views: HashMap<TerminalId, Entity<TerminalView>>,
    /// Document tabs (Working Doc viewers), keyed by their virtual tab ID.
    docs: HashMap<TerminalId, Entity<DocView>>,
    /// Diff tabs, keyed by their virtual tab ID (same ID space as `docs`).
    diffs: HashMap<TerminalId, Entity<DiffView>>,
    graphs: HashMap<TerminalId, Entity<GraphView>>,
    /// File tabs, keyed by their virtual tab ID (same ID space as `docs`).
    files: HashMap<TerminalId, Entity<FileView>>,
    /// The File and document tabs with unsaved changes.
    unsaved: HashSet<TerminalId>,
    next_doc: u64,
    /// Titles of the Tickets and External tickets that running Sessions are bound to.
    titles: HashMap<String, String>,
    /// What the header above each terminal shows, as of the last header poll.
    headers: HashMap<TerminalId, Header>,
    /// Counts the headers read ahead of their poll, which makes a poll on its way stale.
    headers_epoch: u64,
    /// Set by a test that forces a terminal's Claude flag, so the header poll leaves it alone.
    #[cfg(test)]
    pub(crate) claude_held: bool,
    /// Remembered Working Doc tabs not reopened because Tickets are off.
    held_tabs: Vec<TabSpec>,
    subs: HashMap<TerminalId, Subscription>,
    /// Session browsers (ADR-0008) by terminal, and the screencast panels that are open.
    browsers: HashMap<TerminalId, BrowserLink>,
    shots_kept: u64,
    browser_panels: HashMap<TerminalId, Entity<BrowserPanel>>,
    /// Working directory of new tabs (the Workspace root).
    cwd: PathBuf,
    dirs: Dirs,
    /// Open Workspace and Settings, for starting Sessions.
    pub(crate) context: Option<(Workspace, Settings)>,
    /// [`workspace_key_of`] the context's Workspace: it reads the disk, which render must not.
    pub(crate) workspace_key: String,
    /// The Session number of every terminal (see [`Numbers`]).
    numbers: Numbers,
    running: Running,
    /// Sessions being started, for the bar's busy sign.
    starting: usize,
    /// Sessions asked for by [`Self::start_session`] whose tab is not open yet.
    starting_for: Vec<(Binding, SessionId)>,
    /// The bar's Claude button is still starting one.
    claude_starting: bool,
    /// A shell in a further account is still being started.
    shell_starting: bool,
    /// The further account of the terminals that run in one, by its id.
    terminal_accounts: HashMap<TerminalId, String>,
    /// The first account's files; `None` takes them from Kiln's environment.
    first_account: Option<accounts::First>,
    names: poll::Names,
    fresh: launch::Fresh,
    dimmed: DimmedPanes,
    /// Card resolutions (results attached included), off the UI thread and in order.
    card_writes: Writes,
    /// Pull request cards with a Merge or Discard on its way to GitHub.
    pr_sends: HashSet<String>,
    /// Snapshot pruning ran once for this Workspace.
    pruned: bool,
    /// Tab titles of Session terminals (the Ticket ID or "Scratch").
    session_labels: HashMap<TerminalId, String>,
    /// Cards of the Workspace as of the last poll: every open one and the latest resolved ones.
    cards: Vec<Card>,
    /// The Ticket open in the sidebar's detail view (the cards panel can filter by it).
    detail_ticket: Option<String>,
    /// Every Session in the index, as of the last poll.
    sessions: Vec<SessionRecord>,
    cards_open: bool,
    asked_session: Option<String>,
    usage_totals: Usage,
    /// The open card of a Sessions view, and its window.
    usage_card: Option<(WindowId, String)>,
    /// The Ticket sidebar is off screen: collapsed, or closed for room.
    sidebar_hidden: bool,
    cards_window: WindowId,
    /// What the Ticker shows from the Session logs and transcripts, as of the last poll.
    attention: HashMap<String, SessionAttention>,
    usage: UsageReport,
    /// What each live Session's log says beyond its activity, as of the last poll.
    digests: HashMap<String, Digest>,
    /// Warnings the user has marked "Seen".
    seen_warnings: Seen,
    /// Shared with the poll thread, which reads the logs and transcripts.
    ticker: Arc<Mutex<TickerState>>,
    /// Accepted findings and why the pending ones are not sent yet (9.2).
    deliveries: Vec<Delivery>,
    delivery_verdicts: HashMap<String, Verdict>,
    delivery_pump: deliver::Pump,
    /// A poll has come in, so what the chips hold is real.
    polled: bool,
    /// When the last poll succeeded.
    pub(crate) polled_at: Instant,
    notice: Option<String>,
    pub(crate) notifications: Notifications,
    pub(crate) idle: IdleAlerts,
    pub(crate) awake: Awake,
    /// The question whether to close what still works.
    pub(crate) closing: Option<ClosePrompt>,
    /// What is being looked at before it closes.
    pub(crate) checking: Vec<Target>,
    /// The user chose to quit with work running.
    #[cfg(test)]
    pub(crate) quit_confirmed: bool,
    /// Where a clicked notification reports its terminal.
    clicked: flume::Sender<Option<TerminalId>>,
    /// OS windows of detached windows (the main one is owned by the app root).
    handles: HashMap<WindowId, AnyWindowHandle>,
    /// Detached windows whose OS window is being opened.
    opening: HashSet<WindowId>,
    /// Kiln has no window: none is opened until [`Self::leave_background`].
    hidden: bool,
    /// Where the detached windows were when Kiln's windows closed.
    kept_bounds: HashMap<WindowId, WindowBounds>,
    /// Shells are being looked at before quitting without a window.
    pub(crate) looking_to_quit: bool,
    /// Where to open the OS window of a tab dragged out, in screen units.
    open_at: HashMap<WindowId, (Point<f32>, Option<Size<Pixels>>)>,
    /// Windows in the order they were last active: a stand-in for their stacking order.
    recent: Vec<WindowId>,
    pane_bounds: PaneBounds,
    /// Where the tab being dragged would land.
    drop_preview: Option<DropTarget>,
    /// What is saved for the next run, and the last run's offer.
    restore: Restoring,
    /// The Ghosts' director and what it last said.
    ghosts: ghosts::Ghosts,
    poll_every: std::time::Duration,
    _quit: Subscription,
}

impl TerminalArea {
    /// Creates the hub and reopens the remembered document, diff and File tabs. No terminal is
    /// started: the last run's are only offered (ADR-0017).
    /// Call [`TerminalArea::sync_windows`] afterwards (the constructor already schedules it).
    ///
    /// At `let tickets = this.tickets_enabled();`: Only documents, diffs and files come back by
    /// themselves; terminals wait for a click.
    pub fn new(
        dirs: &Dirs,
        ws: Workspace,
        settings: Settings,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let cwd = ws.root().to_path_buf();
        let service = TerminalService::new();
        let (clicked, clicks) = flume::unbounded();
        crate::background::watch_ghosts(cx.weak_entity(), cx);
        cx.spawn(async move |this, cx| {
            while let Ok(id) = clicks.recv_async().await {
                if this.update(cx, |a, acx| a.open_clicked(id, acx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        let quit = cx.on_app_quit(|this: &mut Self, cx| {
            this.keep_unsaved(cx);
            this.card_writes.drain(QUIT_LIMIT);
            this.save_tabs();
            this.save_usage();
            this.restore_quit();
            this.ghosts.shutdown();
            kiln_core::process_trees::end_all();
            this.awake.release();
            this.service.close_all();
            std::future::ready(())
        });
        let mut this = Self {
            service,
            windows: Windows::new(),
            views: HashMap::new(),
            docs: HashMap::new(),
            diffs: HashMap::new(),
            graphs: HashMap::new(),
            files: HashMap::new(),
            unsaved: HashSet::new(),
            next_doc: 0,
            titles: HashMap::new(),
            headers: HashMap::new(),
            headers_epoch: 0,
            #[cfg(test)]
            claude_held: false,
            held_tabs: Vec::new(),
            subs: HashMap::new(),
            browsers: HashMap::new(),
            shots_kept: 0,
            browser_panels: HashMap::new(),
            cwd,
            dirs: dirs.clone(),
            workspace_key: workspace_key_of(&ws),
            context: Some((ws, settings)),
            numbers: Numbers::default(),
            running: Running::default(),
            starting: 0,
            starting_for: Vec::new(),
            claude_starting: false,
            shell_starting: false,
            terminal_accounts: HashMap::new(),
            first_account: None,
            names: Default::default(),
            fresh: launch::Fresh::default(),
            dimmed: DimmedPanes::default(),
            card_writes: Writes::default(),
            pr_sends: HashSet::new(),
            pruned: false,
            session_labels: HashMap::new(),
            cards: Vec::new(),
            detail_ticket: None,
            sessions: Vec::new(),
            cards_open: false,
            asked_session: None,
            usage_totals: Usage::new(),
            usage_card: None,
            sidebar_hidden: false,
            cards_window: MAIN_WINDOW,
            attention: HashMap::new(),
            usage: UsageReport::default(),
            digests: HashMap::new(),
            seen_warnings: Seen::new(OffsetDateTime::now_utc()),
            ticker: Arc::default(),
            polled: false,
            polled_at: Instant::now(),
            deliveries: Vec::new(),
            delivery_verdicts: HashMap::new(),
            delivery_pump: deliver::Pump::default(),
            notice: None,
            notifications: Notifications::default(),
            idle: IdleAlerts::default(),
            awake: Awake::default(),
            closing: None,
            checking: Vec::new(),
            #[cfg(test)]
            quit_confirmed: false,
            clicked,
            handles: HashMap::new(),
            opening: HashSet::new(),
            hidden: false,
            kept_bounds: HashMap::new(),
            looking_to_quit: false,
            open_at: HashMap::new(),
            recent: Vec::new(),
            pane_bounds: Rc::default(),
            drop_preview: None,
            restore: Restoring::new(RestoreStore::new(dirs)),
            ghosts: ghosts::Ghosts::default(),
            poll_every: poll::POLL_EVERY,
            _quit: quit,
        };
        let tickets = this.tickets_enabled();
        let (open, held) = restorable_tabs(load_open_tabs(&this.dirs), tickets);
        this.held_tabs = held;
        for spec in open {
            if let Some(terminal) = this.spawn_terminal(&spec, cx) {
                this.windows.add_tab(MAIN_WINDOW, Tab { terminal, spec });
            }
        }
        this.restore_start(cx);
        this.start_polling(cx);
        this.start_headers(cx);
        this.start_retro(cx);
        this.start_ghosts(cx);
        this
    }
}

#[cfg(test)]
mod run_tests {
    use super::*;

    #[test]
    fn an_ended_session_without_a_process_names_no_terminal_of_this_run() {
        let mut s = SessionRecord {
            id: "s".into(),
            state: SessionState::Ended,
            binding: kiln_core::session::Binding::Scratch,
            workspace: String::new(),
            cwd: String::new(),
            agent: "claude".into(),
            branch: None,
            terminal: Some(1),
            pid: None,
            started_at: OffsetDateTime::UNIX_EPOCH,
            last_event_at: None,
            ended_at: None,
            end_reason: None,
            exit_code: None,
            agent_session: None,
            events: 0,
            subagent_events: 0,
            prompts: 0,
            tools: 0,
            skipped_lines: 0,
            account: None,
        };
        assert!(!of_this_run(&s, 7));
        s.pid = Some(7);
        assert!(of_this_run(&s, 7));
        assert!(!of_this_run(&s, 8));
    }
}

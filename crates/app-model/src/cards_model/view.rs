use super::{Condensed, PrLines};
use crate::result_view::ResultView;
use kiln_core::cards::{Card, CardKind, CardOption, FileRef, Label, Mock};
use kiln_core::drift::short_id;
use kiln_core::proposals;
use kiln_core::review::deliver::{Delivery, DeliveryStatus, Verdict};
use kiln_core::scripts::card::{self as script, Step};
use kiln_core::session::short_id as id_end;
use kiln_core::terminal::TerminalId;
use kiln_core::time::OffsetDateTime;

/// "just now", "5m ago", "3h ago", "2d ago".
pub fn relative_time(created: OffsetDateTime, now: OffsetDateTime) -> String {
    let secs = (now - created).whole_seconds().max(0);
    match secs {
        0..=59 => "just now".to_owned(),
        60..=3599 => format!("{}m ago", secs / 60),
        3600..=86_399 => format!("{}h ago", secs / 3600),
        _ => format!("{}d ago", secs / 86_400),
    }
}

/// "Session 3": the number of the Session's terminal while it is open, else the end of its ID.
/// Empty when the card has no Session.
pub fn who_line(card: &Card, number: Option<u32>) -> String {
    let session = number.map(|n| n.to_string()).or_else(|| {
        let s = card.session.as_ref()?;
        Some(id_end(s.as_str()).to_owned())
    });
    session.map(|s| format!("Session {s}")).unwrap_or_default()
}

/// Everything a card component draws.
#[derive(Debug, Clone, PartialEq)]
pub struct CardView {
    pub id: String,
    pub kind: CardKind,
    /// The tag before the title.
    pub label: Label,
    /// Chat was pressed: the card is marked "In conversation".
    pub chatting: bool,
    /// An open pull request card.
    pub pr: Option<PrLines>,
    pub title: String,
    /// The Session, at the top left (see [`who_line`]).
    pub who: String,
    pub ticket: Option<String>,
    /// The age, at the top right.
    pub age: String,
    pub urgent: bool,
    /// The one-sentence answer under the title.
    pub answer: Option<String>,
    /// The options of an open Decision card, compared in rows.
    pub rows: Vec<OptionRow>,
    /// An agent raised it (ADR-0014): it takes a note, something else and decline.
    pub agent: bool,
    /// The row chosen and not yet sent.
    pub chosen: Option<String>,
    /// The text box holds something.
    pub noted: bool,
    pub put_aside: bool,
    /// What backs the card up, folded until asked for.
    pub evidence: Option<EvidenceView>,
    /// The evidence is folded out.
    pub unfolded: bool,
    /// The facts line of a result card (duration, files changed, exit status).
    pub facts: Option<String>,
    pub body: Condensed,
    /// The body can be shown in full or condensed again.
    pub expandable: bool,
    pub expanded: bool,
    /// Buttons to show (none once resolved).
    pub options: Vec<CardOption>,
    /// What Enter picks (see [`primary_option`](super::primary_option)); `None` once resolved.
    pub primary: Option<String>,
    /// The option that resolved the card.
    pub resolved: Option<String>,
    /// "Open" has somewhere to go.
    pub can_open: bool,
    /// A result card whose Session has a live card: it gets "Show Session".
    pub show_session: bool,
    /// The Session that raised the card.
    pub session: Option<String>,
    /// Where an accepted review finding is on its way to the agent.
    pub delivery: Option<DeliveryView>,
    /// The command an open Script card asks to save, shown whole.
    pub script: Option<ScriptView>,
    /// The number and terminal of the card's Session, while its terminal is open.
    pub terminal: Option<(u32, TerminalId)>,
    /// The draft of a Skill, hook or proposed Script, and what a saved one can take back.
    pub proposal: Option<ProposalView>,
    pub result: Option<ResultView>,
    pub part_open: Option<usize>,
    pub wide: bool,
    pub grown: Option<usize>,
}

/// One block of a draft as its box shows it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Part {
    /// Kiln's words: what follows and where it goes.
    Note(String),
    /// The text as it is written.
    Text(String),
    /// A hook's command: it runs by itself, so it stands apart.
    Command(String),
}

/// What saving a proposal would write.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Preview {
    /// The user's new name, when one was typed.
    pub name: Option<String>,
    pub parts: Vec<Part>,
    /// The option keys that can save exactly this.
    pub save: Vec<String>,
    /// A name is taken: the card asks for another.
    pub rename: bool,
    pub fingerprint: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProposalView {
    pub open: bool,
    /// How often it was seen, then a line per Session.
    pub sightings: Vec<String>,
    pub preview: Option<Preview>,
    /// The end of this preview was on screen.
    pub seen: bool,
    /// A save or an undo is running.
    pub busy: bool,
    /// The files a saved card wrote.
    pub saved: Vec<String>,
    pub undo: bool,
    pub undone: bool,
}

impl ProposalView {
    /// Whether option `key` can save now.
    pub fn allows(&self, key: &str) -> bool {
        let shown = self.preview.as_ref();
        self.seen && !self.busy && shown.is_some_and(|p| p.save.iter().any(|k| k == key))
    }
}

/// Whether option `key` writes what the card proposes.
pub fn is_save(key: &str) -> bool {
    key == script::SAVE || proposals::Destination::from_option(key).is_some()
}

/// "Seen N times" and why, a line per Session. `number` is that of a Session's open terminal.
pub fn sightings(card: &Card, number: impl Fn(&str) -> Option<u32>) -> Vec<String> {
    let seen = card.meta["evidence"].as_array();
    let Some(seen) = seen.filter(|s| !s.is_empty()) else {
        return Vec::new();
    };
    let count = match seen.len() {
        1 => "Seen once".to_owned(),
        n => format!("Seen {n} times"),
    };
    let lines = seen.iter().map(|one| {
        let session = one["session"].as_str().unwrap_or_default();
        let name = number(session).map_or_else(|| short_id(session).to_owned(), |n| n.to_string());
        let why = one["why"].as_str().unwrap_or_default();
        format!("Session {name}: {why}")
    });
    std::iter::once(count).chain(lines).collect()
}

/// Puts what was read of the draft on a proposal card, and on an open one the save buttons,
/// which stay off until [`ProposalView::allows`] them. [`card_view`](fn@super::card_view) leaves them out.
pub fn with_proposal(mut view: CardView, card: &Card, read: ProposalView) -> CardView {
    let Some(of_card) = view.proposal.take() else {
        return view;
    };
    if card.is_open() {
        view.options = card.options.clone();
    }
    view.proposal = Some(ProposalView {
        sightings: read.sightings,
        preview: read.preview,
        seen: read.seen,
        busy: read.busy,
        ..of_card
    });
    view
}

/// What [`card_view`](fn@super::card_view) knows of a proposal from the card alone.
pub(super) fn proposal_of(card: &Card) -> Option<ProposalView> {
    let saved = card.meta["saved"].is_object();
    if !(card.is_open() && proposals::is_proposed(card)) && !saved {
        return None;
    }
    let undone = card.meta["undone"] == true;
    let files = (saved && !undone).then(|| proposals::saved_files(card));
    Some(ProposalView {
        open: card.is_open(),
        saved: files
            .unwrap_or_default()
            .iter()
            .map(|p| p.display().to_string())
            .collect(),
        undo: saved && !undone && !card.is_open(),
        undone,
        ..ProposalView::default()
    })
}

/// One option of a Decision card: its mark, label and what it gives up, gets and does. A card
/// written before these fields existed has the label alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionRow {
    pub key: String,
    pub label: String,
    pub gives: Option<String>,
    pub gets: Option<String>,
    pub effect: Option<String>,
    pub recommended: bool,
}

impl OptionRow {
    pub fn tag(&self) -> Option<&'static str> {
        self.recommended.then_some("default")
    }
}

impl From<&CardOption> for OptionRow {
    fn from(o: &CardOption) -> Self {
        Self {
            key: o.key.clone(),
            label: o.label.clone(),
            gives: o.gives.clone(),
            gets: o.gets.clone(),
            effect: o.effect.clone(),
            recommended: o.recommended,
        }
    }
}

/// The folded part of a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceView {
    /// Markdown: the body of a card that leads with an answer.
    pub detail: String,
    pub files: Vec<FileRef>,
    pub diff: bool,
    pub image: Option<String>,
    pub mock: Option<Mock>,
}

impl EvidenceView {
    /// What the fold holds, as its button says it.
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if !self.detail.is_empty() {
            parts.push("details".to_owned());
        }
        match self.files.len() {
            0 => {}
            1 => parts.push("1 file".to_owned()),
            n => parts.push(format!("{n} files")),
        }
        if self.diff {
            parts.push("diff".to_owned());
        }
        if self.image.is_some() {
            parts.push("image".to_owned());
        }
        if self.mock.is_some() {
            parts.push("mock-up".to_owned());
        }
        format!("Evidence: {}", parts.join(", "))
    }
}

/// An open Script card's text on its way to the screen (11.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptView {
    Loading,
    Ready(Vec<Step>),
    /// It cannot be shown as it was, so it cannot be saved.
    Unavailable(String),
}

/// Offers `save` on an open Script card once its whole text is there to draw. [`card_view`](fn@super::card_view)
/// leaves it out, so a place that does not show the text cannot approve it.
pub fn with_script(
    mut view: CardView,
    card: &Card,
    loaded: Option<&Result<Vec<Step>, String>>,
) -> CardView {
    if view.script.is_none() {
        return view;
    }
    match loaded {
        Some(Ok(steps)) => {
            view.script = Some(ScriptView::Ready(steps.clone()));
            view.options = card.options.clone();
        }
        Some(Err(e)) => view.script = Some(ScriptView::Unavailable(e.clone())),
        None => {}
    }
    view
}

/// An accepted finding's delivery as the card shows it (9.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryView {
    pub sent: bool,
    pub label: String,
    /// "Send now" is offered: pending, and the only thing in the way is that the agent is busy.
    pub can_send_now: bool,
    /// The send button's text: "Send now", or "Send after my text" when the user has a draft.
    pub send_label: &'static str,
    /// "Cancel send" is offered: pending.
    pub can_cancel: bool,
}

/// The view of a delivery; `verdict` is the pump's latest answer for a pending one.
pub fn delivery_view(d: &Delivery, verdict: Option<Verdict>) -> DeliveryView {
    match &d.status {
        DeliveryStatus::Delivered { .. } => DeliveryView {
            sent: true,
            label: "Sent to the agent".into(),
            can_send_now: false,
            send_label: "Send now",
            can_cancel: false,
        },
        DeliveryStatus::Cancelled { .. } => DeliveryView {
            sent: false,
            label: "Not sent (cancelled)".into(),
            can_send_now: false,
            send_label: "Send now",
            can_cancel: false,
        },
        DeliveryStatus::Pending => DeliveryView {
            sent: false,
            label: match verdict {
                Some(v) => format!("Not sent yet: {}", v.label()),
                None => "Not sent yet: queued".into(),
            },
            can_send_now: verdict.is_some_and(Verdict::forceable),
            send_label: verdict.map_or("Send now", Verdict::send_now_label),
            can_cancel: true,
        },
    }
}

use std::path::PathBuf;

use kiln_core::pr_card::Seen;
use kiln_core::terminal::TerminalId;

use crate::wide_view::Shot;

/// What a card's buttons and keys ask for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardCmd {
    /// Pick option `key` of card `id`.
    Option {
        id: String,
        key: String,
    },
    /// Choose a row of a Decision card; nothing is sent.
    Choose {
        id: String,
        key: String,
    },
    /// `M` on a pull request card: the first press waits for a second, which merges.
    Merge {
        id: String,
        /// What the card showed, as in the two below.
        seen: Seen,
    },
    /// Enter on a pull request card: merges if `M` was pressed.
    Confirm {
        id: String,
        seen: Seen,
    },
    /// The Merge button.
    MergeShown {
        id: String,
        seen: Seen,
    },
    /// `M`, Enter or Space was let go on a pull request or proposal card.
    Released(&'static str),
    /// Enter or Space went down on a save button.
    Pressed {
        key: &'static str,
        held: bool,
    },
    /// The end of the draft `fingerprint` was on screen.
    Seen {
        id: String,
        fingerprint: u64,
    },
    /// Scroll a proposal card's draft.
    Scroll {
        id: String,
        by: i32,
    },
    /// Save option `key` of the draft the button was drawn with.
    Save {
        id: String,
        key: String,
        fingerprint: u64,
    },
    /// Take back what a saved proposal added.
    Undo(String),
    /// Copy the whole text of card `id`.
    CopyText(String),
    /// Show a mock-up of the evidence in its own window.
    OpenMock(PathBuf),
    /// Open the Session of a pull request card beside the panel.
    Chat(String),
    /// Send the chosen option, with the text as a note.
    Send(String),
    /// Ctrl+Enter in the text box: as [`Self::Send`], or something else when none is chosen.
    SendText(String),
    /// Send the text as the user's own answer.
    Other(String),
    Decline(String),
    /// Put the card aside, or bring it back.
    Later(String),
    /// Show the card's whole body, or condense it again.
    ToggleExpand(String),
    /// Fold the card's evidence out, or away.
    ToggleEvidence(String),
    /// Show a file of the evidence in a File tab, at its line.
    OpenFile {
        path: PathBuf,
        line: Option<u32>,
    },
    /// Show the diff sidebar on the Session of card `id`.
    OpenDiff(String),
    TogglePart {
        id: String,
        index: usize,
    },
    OpenTicket(String),
    SavePage(String),
    Widen(String),
    Press(Shot),
    /// Esc: close the expansion, else the panel.
    Escape(String),
    /// Open the live card of this Session.
    ShowSession(String),
    /// The card's Session number: focus that terminal.
    Focus(TerminalId),
    /// Jump to the card's Session tab or Ticket.
    Open(String),
    /// Send an accepted finding now, without waiting for an idle agent.
    SendNow(String),
    /// Give up on sending an accepted finding.
    CancelDelivery(String),
}

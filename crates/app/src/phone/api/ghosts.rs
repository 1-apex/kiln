use kiln_core::ghost::director::{load_runs, request_stop};
use kiln_core::ticket::{Ticket, ghost_state, is_agent_ready, request_agent_ready};
use serde_json::{Value, json};

use super::reply::{Reply, missing, ok, refuse, still_working, unavailable};
use super::{APP_TIME, GITHUB_TIME, act, logged, record, view};
use crate::phone::Hub;
use crate::phone::pair::Device;
use crate::phone::redact::Roots;
use crate::terminal_area::PhoneView;

pub(super) fn stop_ghost(hub: &Hub, phone: &Device, body: &Value) -> Result<Reply, Reply> {
    let view = view(hub)?;
    let ticket = body
        .get("ticket")
        .and_then(Value::as_str)
        .unwrap_or_default();
    has_run(&view, ticket)?;
    request_stop(&view.dirs, Some(&view.ws), ticket).map_err(|_| unavailable())?;
    record(&view.dirs, phone, "stop ghost", ticket, json!({}));
    Ok(ok(&json!({})))
}

pub(super) fn has_run(view: &PhoneView, ticket: &str) -> Result<(), Reply> {
    let runs = load_runs(&view.dirs).map_err(|_| unavailable())?;
    runs.iter()
        .any(|r| r.ticket == ticket && of_workspace(&r.workspace, &view.workspace))
        .then_some(())
        .ok_or_else(missing)
}

pub(super) fn allow_ghost(hub: &Hub, phone: &Device, body: &Value) -> Result<Reply, Reply> {
    let view = view(hub)?;
    let ticket = body
        .get("ticket")
        .and_then(Value::as_str)
        .unwrap_or_default();
    has_run(&view, ticket)?;
    let file = view.ws.tickets_dir().join(format!("{ticket}.md"));
    if !file.is_file() {
        return Err(missing());
    }
    if !view.tickets {
        return Err(refuse("409 Conflict", "Turn on Tickets in Settings first."));
    }
    let read = Ticket::read(&file).map_err(|_| unavailable())?;
    let card = request_agent_ready(&view.dirs, &view.ws, &read, None).map_err(|_| unavailable())?;
    record(&view.dirs, phone, "ask to allow", ticket, json!({}));
    Ok(ok(&json!({ "card": card.id })))
}

/// What the panel's start does, with no second request, like it. The Ticket must still be
/// allowed for a Ghost to work on it.
pub(super) fn start_ghost(hub: &Hub, phone: &Device, body: &Value) -> Result<Reply, Reply> {
    let view = view(hub)?;
    let ticket = body
        .get("ticket")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let file = view.ws.tickets_dir().join(format!("{ticket}.md"));
    if ticket.contains(['/', '\\']) || !file.is_file() {
        return Err(missing());
    }
    // Starting one that is not allowed would turn a stop of all into stops of each run.
    let read = Ticket::read(&file).map_err(|_| unavailable())?;
    if !is_agent_ready(&view.dirs, &view.ws, &read) {
        return Err(refuse(
            "409 Conflict",
            "This Ticket is not allowed for Ghosts.",
        ));
    }
    let id = ticket.clone();
    let started = act(hub, APP_TIME, move |a, done, _| done(a.start_ghost(&id)));
    // The director may be in the middle of a step's start, which fetches.
    let started = started.and_then(|started| match started.recv_timeout(GITHUB_TIME) {
        Ok(done) => done.map_err(|why| refuse("409 Conflict", why)),
        Err(flume::RecvTimeoutError::Disconnected) => {
            Err(refuse("409 Conflict", "Ghosts are not being directed"))
        }
        Err(flume::RecvTimeoutError::Timeout) => Err(still_working()),
    });
    logged(
        &view.dirs,
        phone,
        "start ghost",
        &ticket,
        json!({}),
        started,
    )?;
    Ok(ok(&json!({})))
}

/// Whether a Ghost run of the Workspace `run` is one of the `open` one. A run from before runs
/// named their Workspace counts as one of it.
pub(super) fn of_workspace(run: &str, open: &str) -> bool {
    run.is_empty() || run == open
}

pub(super) fn ghosts_section(view: &PhoneView, roots: &Roots) -> Option<Value> {
    if let Ok(runs) = load_runs(&view.dirs) {
        let ghosts: Vec<Value> = runs
            .iter()
            .filter(|r| of_workspace(&r.workspace, &view.workspace))
            .map(|r| {
                let pr = r.pr.as_deref().map(|pr| {
                    if pr.starts_with("https://") {
                        pr.to_owned()
                    } else {
                        roots.scrub(pr, &[])
                    }
                });
                let file = view.ws.tickets_dir().join(format!("{}.md", r.ticket));
                let allowed = Ticket::read(&file)
                    .is_ok_and(|t| ghost_state(&view.dirs, &view.ws, &t).allowed);
                json!({
                    "allowed": allowed,
                    "ticket": r.ticket,
                    "title": roots.scrub(&r.title, &[]),
                    "stage": r.stage().name(),
                    "label": r.stage().label(),
                    "running": r.running,
                    "stopped": r.stopped,
                    "failed": r.failed,
                    "tokens": r.tokens.values().sum::<u64>(),
                    "cards": r.cards,
                    "pr": pr,
                })
            })
            .collect();
        return Some(Value::from(ghosts));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_open_workspaces_ghosts_are_the_phones() {
        assert!(of_workspace("a", "a"));
        assert!(of_workspace("", "a"));
        assert!(!of_workspace("b", "a"));
    }
}

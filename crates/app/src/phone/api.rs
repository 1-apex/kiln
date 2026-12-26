//! What a paired phone can read and do (ADR-0023). Only reached with a phone's token. Every
//! action goes to the app's own function on the UI thread, through its write queue. There is no
//! route to a terminal, a prompt, a file, a setting or the saving of a Skill, hook or Script, and
//! no path is ever taken from a request.

mod cards;
mod ghosts;
mod reply;
mod results;
mod todos;

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use gpui::{App, Context, Entity};
use kiln_core::Dirs;
use kiln_core::cards::{Card, CardStore, counts, visible_cards};
use kiln_core::events::{append_line, format_ts};
use kiln_core::ghost::director::load_runs;
use kiln_core::ticket::{Ticket, ghost_state};
use kiln_core::time::OffsetDateTime;
use kiln_core::todo;
use kiln_core::usage::Limit;
use serde_json::{Value, json};

pub use self::cards::Confirms;
use self::cards::{answer, card_json, put_aside};
use self::ghosts::{allow_ghost, of_workspace, start_ghost, stop_ghost};
pub use self::reply::Reply;
use self::reply::{busy, missing, ok, refuse, send, still_working, unavailable};
use self::results::picture;
use self::todos::{add_todo, tick_todo};
use crate::phone::Hub;
use crate::phone::pair::Device;
use crate::phone::push::{Subscription, Vapid};
use crate::phone::redact::Roots;
use crate::terminal_area::{Done, PhoneView, TerminalArea};

/// Work for the UI thread.
pub type Job = Box<dyn FnOnce(&mut TerminalArea, &mut Context<TerminalArea>) + Send>;

/// Where [`Job`]s go; one for every server of this Kiln.
pub type Door = Arc<Mutex<Option<flume::Sender<Job>>>>;

const ACCEPTED: &str = "202 Accepted";
/// How long the app may take to say what it shows, or to write.
const APP_TIME: Duration = Duration::from_secs(10);
/// How long Merge and Discard may take, which ask GitHub several times.
const GITHUB_TIME: Duration = Duration::from_secs(90);

/// Serves the phone from `area`, the app's terminals and their cards.
pub fn attach(area: &Entity<TerminalArea>, cx: &mut App) {
    let (send, receive) = flume::unbounded::<Job>();
    let door = crate::phone::door(cx);
    *door.lock().unwrap_or_else(PoisonError::into_inner) = Some(send);
    let area = area.downgrade();
    cx.spawn(async move |cx| {
        while let Ok(job) = receive.recv_async().await {
            if area.update(cx, |a, cx| job(a, cx)).is_err() {
                break;
            }
        }
    })
    .detach();
}

/// What the app shows now.
pub fn view(hub: &Hub) -> Result<PhoneView, Reply> {
    let (tell, told) = flume::bounded(1);
    send(
        hub,
        Box::new(move |a, _| {
            let _ = tell.send(a.phone_view());
        }),
    )?;
    told.recv_timeout(APP_TIME)
        .ok()
        .flatten()
        .ok_or_else(unavailable)
}

/// Runs one of the app's writes and waits for how it went.
fn act<T: Send + 'static>(
    hub: &Hub,
    wait: Duration,
    write: impl FnOnce(&mut TerminalArea, Done<T>, &mut Context<TerminalArea>) + Send + 'static,
) -> Result<T, Reply> {
    let (tell, told) = flume::bounded::<Result<T, String>>(1);
    send(
        hub,
        Box::new(move |a, cx| {
            let done: Done<T> = Box::new(move |result| {
                let _ = tell.send(result);
            });
            a.awake.seen(std::time::Instant::now());
            write(a, done, cx);
        }),
    )?;
    match told.recv_timeout(wait) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(why)) => Err(refuse("409 Conflict", why)),
        // The app's queue turns away a repeat of what it is doing.
        Err(flume::RecvTimeoutError::Disconnected) => Err(busy()),
        Err(flume::RecvTimeoutError::Timeout) => Err(still_working()),
    }
}

fn logged<T>(
    dirs: &Dirs,
    phone: &Device,
    what: &str,
    target: &str,
    more: Value,
    done: Result<T, Reply>,
) -> Result<T, Reply> {
    match &done {
        Ok(_) => record(dirs, phone, what, target, more),
        Err(refusal) if refusal.status == ACCEPTED => {
            let mut more = more;
            more["pending"] = Value::from(true);
            record(dirs, phone, what, target, more);
        }
        Err(_) => {}
    }
    done
}

/// Puts what a phone did into the event log: `phone.jsonl` in local app data.
fn record(dirs: &Dirs, phone: &Device, what: &str, target: &str, more: Value) {
    let mut line = json!({
        "v": 1,
        "ts": format_ts(OffsetDateTime::now_utc()),
        "phone": phone.name,
        "what": what,
        "target": target,
    });
    if let (Some(line), Some(more)) = (line.as_object_mut(), more.as_object()) {
        line.extend(more.clone());
    }
    // What was done stands whether or not it can be noted.
    let _ = append_line(&dirs.data_dir().join("phone.jsonl"), &format!("{line}\n"));
}

/// `path` as a phone is told it: from the root of its repository, else its name alone.
fn short_path(path: &str) -> String {
    let full = Path::new(path);
    if !full.is_absolute() {
        return path.to_owned();
    }
    let root = full.ancestors().skip(1).find(|a| a.join(".git").exists());
    let short = match root.and_then(|r| full.strip_prefix(r).ok()) {
        Some(below) => Some(below),
        None => full.file_name().map(Path::new),
    };
    short.map_or_else(String::new, |s| s.to_string_lossy().replace('\\', "/"))
}

/// `text` with the folders and files that `card` itself is about shortened the same way.
fn without_paths(card: &Card, text: &str) -> String {
    ["draft", "path", "repo"]
        .iter()
        .filter_map(|key| card.meta[*key].as_str())
        .filter(|path| Path::new(path).is_absolute())
        .fold(text.to_owned(), |text, path| {
            text.replace(path, &short_path(path))
        })
}

fn limit_json(limit: Option<Limit>) -> Value {
    limit.map_or(
        Value::Null,
        |l| json!({ "used": l.used_percentage, "resets_at": l.resets_at }),
    )
}

/// Everything a phone reads, by section. A section that cannot be read is left out.
pub fn sections(view: &PhoneView) -> Vec<(&'static str, Value)> {
    let mut all = Vec::new();
    let roots = Roots::of(view);
    if let Ok(log) = CardStore::new(view.dirs.cards_file()).load() {
        let open = log
            .cards
            .into_iter()
            .filter(|c| counts(c) && c.workspace == view.workspace)
            .collect();
        let cards: Vec<Value> = visible_cards(open, view.tickets)
            .iter()
            .map(|c| card_json(c, &roots))
            .collect();
        all.push(("cards", Value::from(cards)));
    }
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
        all.push(("ghosts", Value::from(ghosts)));
    }
    let waiting: Vec<Value> = view
        .waiting
        .iter()
        .map(|w| {
            let asks = roots.scrub(&w.message, &[]);
            let label = roots.scrub(&w.label, &[]);
            json!({ "session": w.session, "label": label, "asks": asks })
        })
        .collect();
    all.push(("sessions", Value::from(waiting)));
    if let Ok(doc) = todo::load(&view.ws) {
        let todos: Vec<Value> = doc
            .open()
            .iter()
            .map(|i| json!({ "text": i.key.text, "nth": i.key.nth, "band": i.band.title() }))
            .collect();
        all.push(("todos", Value::from(todos)));
    }
    let usage: Vec<Value> = view
        .limits
        .iter()
        .map(|(account, limits)| {
            json!({
                "account": account.as_deref().map(|name| roots.scrub(name, &[])),
                "five_hour": limit_json(limits.five_hour),
                "seven_day": limit_json(limits.seven_day),
                "spend": limit_json(limits.spend),
            })
        })
        .collect();
    all.push(("usage", Value::from(usage)));
    all
}

/// Notifies this phone at the address its browser was given.
fn subscribe(hub: &Hub, phone: &Device, body: &Value) -> Result<Reply, Reply> {
    let Some(to) = Subscription::from_browser(body) else {
        return Err(refuse("400 Bad Request", "Not a push address."));
    };
    hub.pairing()
        .subscribe(&phone.id, to)
        .map_err(|_| unavailable())?;
    hub.changed();
    Ok(ok(&json!({})))
}

fn get(hub: &Hub, parts: &[&str]) -> Result<Reply, Reply> {
    match parts {
        ["state"] => {
            let all: serde_json::Map<String, Value> = sections(&view(hub)?)
                .into_iter()
                .map(|(name, value)| (name.to_owned(), value))
                .collect();
            Ok(ok(&Value::Object(all)))
        }
        ["cards", id, "picture", slot] => picture(hub, id, slot),
        ["push"] => {
            let path = hub.pairing().vapid_path();
            let vapid = Vapid::load(&path).map_err(|_| unavailable())?;
            Ok(ok(&json!({ "key": vapid.public() })))
        }
        _ => Err(missing()),
    }
}

fn post(hub: &Hub, phone: &Device, parts: &[&str], body: &Value) -> Result<Reply, Reply> {
    match parts {
        ["cards", id, "answer"] => answer(hub, phone, id, body),
        ["cards", id, "aside"] => put_aside(hub, phone, id, body),
        ["ghosts", "start"] => start_ghost(hub, phone, body),
        ["ghosts", "stop"] => stop_ghost(hub, phone, body),
        ["ghosts", "allow"] => allow_ghost(hub, phone, body),
        ["todos"] => add_todo(hub, phone, body),
        ["todos", "tick"] => tick_todo(hub, phone, body),
        ["push"] => subscribe(hub, phone, body),
        _ => Err(missing()),
    }
}

/// One request below `/api/`, from the paired `phone`. `json` is whether it says its body is.
pub fn handle(
    hub: &Hub,
    phone: &Device,
    method: &str,
    path: &str,
    json: bool,
    body: &[u8],
) -> Reply {
    let parts: Vec<&str> = path.split('/').collect();
    let done = match method {
        "GET" => get(hub, &parts),
        "POST" => match serde_json::from_slice::<Value>(body) {
            Ok(body) if json && body.is_object() => post(hub, phone, &parts, &body),
            _ => Err(refuse("400 Bad Request", "Not JSON.")),
        },
        _ => Err(missing()),
    };
    let done = done.unwrap_or_else(|refusal| refusal);
    if method == "POST" {
        told_without_folders(hub, done)
    } else {
        done
    }
}

/// `done`, a write's answer, whose errors and notes may name folders of this computer.
fn told_without_folders(hub: &Hub, mut done: Reply) -> Reply {
    // Without the app there was no write, so nothing but this module's own words.
    if let (Ok(view), Ok(mut body)) = (view(hub), serde_json::from_slice::<Value>(&done.body)) {
        Roots::of(&view).scrub_all(&mut body);
        done.body = body.to_string().into_bytes();
    }
    done
}

#[cfg(test)]
mod tests {
    use kiln_core::cards::CardOption;
    use kiln_core::pr_card::{self, PrFacts};
    use serde_json::json;

    use super::*;

    pub(super) fn card(meta: Option<&str>, keys: &[&str]) -> Card {
        let mut card = pr_card::new_card("ws".to_owned(), &PrFacts::default());
        if let Some(meta) = meta {
            card.meta = json!({ "type": meta });
        }
        card.options = keys
            .iter()
            .map(|key| CardOption {
                key: (*key).to_owned(),
                label: (*key).to_owned(),
                gives: None,
                gets: None,
                effect: None,
                recommended: false,
            })
            .collect();
        card
    }

    #[test]
    fn a_202_is_logged_as_pending() {
        let dir = tempfile::tempdir().unwrap();
        let dirs = Dirs::new(dir.path().join("config"), dir.path().join("data"));
        let phone: Device = serde_json::from_value(json!({
            "id": "d1", "name": "Pixel", "token_hash": "", "paired_at": 0, "last_seen": 0,
        }))
        .unwrap();
        let log = |done: Result<(), Reply>| {
            let file = dirs.data_dir().join("phone.jsonl");
            let _ = std::fs::remove_file(&file);
            let _ = logged(&dirs, &phone, "start ghost", "TIX-1", json!({}), done);
            std::fs::read_to_string(&file)
                .unwrap_or_default()
                .lines()
                .map(|line| serde_json::from_str::<Value>(line).unwrap())
                .collect::<Vec<_>>()
        };

        let lines = log(Err(refuse("202 Accepted", "Kiln is still working on it.")));
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0]["what"], "start ghost");
        assert_eq!(lines[0]["target"], "TIX-1");
        assert_eq!(lines[0]["pending"], true);

        let lines = log(Ok(()));
        assert_eq!(lines.len(), 1);
        assert!(lines[0].get("pending").is_none());

        assert!(log(Err(refuse("409 Conflict", "Ghosts are off"))).is_empty());
    }
}

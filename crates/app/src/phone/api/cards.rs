use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use kiln_core::cards::{
    ANSWERED_FROM, Card, CardOption, CardStore, DECISION_META, DECLINE, OTHER, counts,
    visible_cards,
};
use kiln_core::events::format_ts;
use kiln_core::ghost::{self, is_permission_request};
use kiln_core::pr_card::{self, PrFacts, Seen};
use kiln_core::ticket::{AGENT_READY_YES, is_agent_ready_request};
use serde_json::{Value, json};

use super::reply::{Reply, busy, missing, ok, refuse, reply, unavailable};
use super::results::result_json;
use super::{APP_TIME, GITHUB_TIME, act, logged, short_path, view, without_paths};
use crate::cards_model::is_save;
use crate::phone::Hub;
use crate::phone::pair::{Device, hex, random};
use crate::phone::redact::Roots;
use crate::terminal_area::PhoneView;

/// How long a second press is waited for.
pub(super) const CONFIRM_FOR: Duration = Duration::from_secs(30);
/// How many second presses may be waited for at once.
pub(super) const CONFIRMS: usize = 32;
pub(super) const LOOK_AGAIN: Duration = Duration::from_millis(100);

pub(super) struct Confirm {
    value: String,
    /// The phone and everything it asked for.
    asked: String,
    until: Instant,
}

/// Second presses being waited for.
#[derive(Default)]
pub struct Confirms(Mutex<Vec<Confirm>>);

impl Confirms {
    /// A value that allows `asked` once, within [`CONFIRM_FOR`] of `now`.
    pub(super) fn ask(&self, asked: String, now: Instant) -> std::io::Result<String> {
        let value = hex(&random::<16>()?);
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.retain(|c| now < c.until);
        if all.len() >= CONFIRMS {
            all.remove(0);
        }
        all.push(Confirm {
            value: value.clone(),
            asked,
            until: now + CONFIRM_FOR,
        });
        Ok(value)
    }

    pub(super) fn take(&self, value: &str, asked: &str, now: Instant) -> bool {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let found = all
            .iter()
            .position(|c| c.value == value && c.asked == asked && now < c.until);
        found.map(|i| all.remove(i)).is_some()
    }
}

/// The card `id` of the open Workspace; the whole ID, not a prefix.
pub(super) fn card_of(view: &PhoneView, id: &str) -> Result<Card, Reply> {
    let log = CardStore::new(view.dirs.cards_file())
        .load()
        .map_err(|_| unavailable())?;
    log.cards
        .into_iter()
        .find(|c| c.id == id && c.workspace == view.workspace)
        .filter(|c| !visible_cards(vec![c.clone()], view.tickets).is_empty())
        .ok_or_else(missing)
}

/// The options of `card` a phone may choose. Merge and Discard are all it does with a pull
/// request, and it saves no Skill, hook or Script.
pub(super) fn offered(card: &Card) -> Vec<&CardOption> {
    let saves =
        kiln_core::proposals::is_proposal(card) || kiln_core::scripts::card::is_script(card);
    card.options
        .iter()
        .filter(|o| !pr_card::is_pr(card) || [pr_card::MERGE, pr_card::DISCARD].contains(&&*o.key))
        .filter(|o| !(saves && is_save(&o.key)))
        .collect()
}

pub(super) fn needs_second(card: &Card, option: &str) -> bool {
    pr_card::is_pr(card) && [pr_card::MERGE, pr_card::DISCARD].contains(&option)
        || is_permission_request(card) && option == ghost::YES
        || is_agent_ready_request(card) && option == AGENT_READY_YES
}

/// Who answered the resolved `card`, and what.
pub(super) fn answered(card: &Card) -> Reply {
    let resolution = card.resolved.as_ref();
    let key = resolution
        .map(|r| r.option_key.as_str())
        .unwrap_or_default();
    let label = card.options.iter().find(|o| o.key == key);
    reply(
        "409 Conflict",
        &json!({
            "error": "This card is already answered.",
            "answered": {
                "by": card.meta[ANSWERED_FROM].as_str().unwrap_or("Kiln on the computer"),
                "option": label.map_or(key, |o| o.label.as_str()),
                "text": resolution.and_then(|r| r.text.as_deref()),
            },
        }),
    )
}

pub(super) fn answer(hub: &Hub, phone: &Device, id: &str, body: &Value) -> Result<Reply, Reply> {
    let view = view(hub)?;
    let card = card_of(&view, id)?;
    if !card.is_open() {
        return Err(answered(&card));
    }
    let field = |k: &str| body.get(k).and_then(Value::as_str);
    let Some(option) = field("option").map(str::to_owned) else {
        return Err(refuse("400 Bad Request", "No option."));
    };
    let decision = card.meta["type"] == DECISION_META;
    let own = decision && (option == OTHER || option == DECLINE);
    if !own && !offered(&card).iter().any(|o| o.key == option) {
        return Err(refuse("403 Forbidden", "That cannot be done from a phone."));
    }
    let text = field("text").filter(|t| !t.trim().is_empty());
    if text.is_some() && !decision {
        return Err(refuse("400 Bad Request", "This card takes no text."));
    }
    let seen = Seen {
        head: field("head").unwrap_or_default().to_owned(),
        base: field("base").unwrap_or_default().to_owned(),
    };
    if needs_second(&card, &option) {
        let asked = json!([phone.id, card.id, option, text, seen.head, seen.base]).to_string();
        let now = Instant::now();
        match field("confirm") {
            None => {
                let value = hub.confirms.ask(asked, now).map_err(|_| unavailable())?;
                return Ok(ok(&json!({
                    "confirm": value,
                    "within": CONFIRM_FOR.as_secs(),
                })));
            }
            Some(value) if !hub.confirms.take(value, &asked, now) => {
                return Err(refuse("403 Forbidden", "Too late. Press again."));
            }
            Some(_) => {}
        }
    }
    let text = text.map(str::to_owned);
    let (card_id, key, from) = (card.id.clone(), option.clone(), phone.name.clone());
    let done = if pr_card::is_pr(&card) {
        act(hub, GITHUB_TIME, move |a, done, cx| {
            a.answer_pr_telling(&card_id, &key, seen, Some(from), done, cx);
        })
    } else {
        act(hub, APP_TIME, move |a, done, cx| {
            a.answer_card_telling(&card_id, &key, text, Some(from), done, cx);
        })
    };
    let session = card.session.as_ref().map(|s| s.as_str());
    let more = json!({ "option": option, "session": session });
    let done = match logged(&view.dirs, phone, "answer", &card.id, more, done) {
        Ok(done) => done,
        // Someone else may have been first.
        Err(refusal) => {
            let until = Instant::now() + APP_TIME;
            let dropped = refusal.body == busy().body;
            loop {
                match card_of(&view, id) {
                    Ok(now) if !now.is_open() => return Err(answered(&now)),
                    _ if dropped && Instant::now() < until => std::thread::sleep(LOOK_AGAIN),
                    _ => return Err(refusal),
                }
            }
        }
    };
    // A pull request card can stay open, with a note.
    let note = PrFacts::of(&done)
        .filter(|_| done.is_open())
        .and_then(|f| f.note);
    Ok(ok(&json!({ "resolved": !done.is_open(), "note": note })))
}

pub(super) fn put_aside(hub: &Hub, phone: &Device, id: &str, body: &Value) -> Result<Reply, Reply> {
    let Some(on) = body.get("on").and_then(Value::as_bool) else {
        return Err(refuse("400 Bad Request", "No `on`."));
    };
    let view = view(hub)?;
    let card = card_of(&view, id)?;
    if !card.is_open() {
        return Err(answered(&card));
    }
    let card_id = card.id.clone();
    let done = act(hub, APP_TIME, move |a, done, cx| {
        a.put_card_aside_telling(&card_id, on, done, cx);
    });
    let more = json!({ "on": on });
    logged(&view.dirs, phone, "put aside", &card.id, more, done)?;
    Ok(ok(&json!({})))
}

pub(super) fn card_json(card: &Card, roots: &Roots) -> Value {
    // The commands a permission card asks about are approved as they are written.
    let asked: Vec<&str> = card.meta["asked"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let told = |text: &str| roots.scrub(&without_paths(card, text), &asked);
    let options: Vec<Value> = offered(card)
        .into_iter()
        .map(|o| {
            json!({
                "key": o.key,
                "label": told(&o.label),
                "gives": o.gives.as_deref().map(told),
                "gets": o.gets.as_deref().map(told),
                "effect": o.effect.as_deref().map(told),
                "recommended": o.recommended,
                "confirm": needs_second(card, &o.key),
            })
        })
        .collect();
    let files: Vec<String> = card
        .evidence
        .files
        .iter()
        .map(|f| match f.line {
            Some(line) => told(&format!("{}:{line}", short_path(&f.path))),
            None => told(&short_path(&f.path)),
        })
        .collect();
    let pr = PrFacts::of(card).map(|f| {
        json!({
            "repo": f.repo,
            "number": f.number,
            "head": f.head,
            "base": f.base,
            "added": f.added,
            "removed": f.removed,
            "files": f.files,
            "checks": {
                "passed": f.checks.passed,
                "failed": f.checks.failed,
                "pending": f.checks.pending,
            },
            "note": f.note.as_deref().map(told),
            "merge_blocked": f.merge_blocked(),
            "before": f.before.is_some(),
            "after": f.after.is_some(),
        })
    });
    let script = card.meta["draft"].as_str().map(|p| told(&short_path(p)));
    let mock = card.evidence.mock.as_ref().map(|m| told(&m.title));
    let result = card.result.as_ref().map(|r| result_json(card, r, &told));
    json!({
        "id": card.id,
        "kind": card.kind.as_str(),
        "label": card.label().as_str(),
        "title": told(&card.title),
        "body": told(&card.body_md),
        "answer": card.answer.as_deref().map(told),
        "urgent": card.urgent,
        "ticket": card.ticket,
        "session": card.session.as_ref().map(|s| s.as_str()),
        "put_aside": card.put_aside,
        "created": format_ts(card.created),
        "options": options,
        // Whether the user's own answer and "decline" are taken too.
        "free_answer": card.meta["type"] == DECISION_META,
        "evidence": {
            "files": files,
            "diff": card.evidence.diff,
            "image": card.evidence.image.is_some(),
            "script": script,
            "mock": mock,
        },
        "pr": pr,
        "result": result,
    })
}

pub(super) fn cards_section(view: &PhoneView, roots: &Roots) -> Option<Value> {
    if let Ok(log) = CardStore::new(view.dirs.cards_file()).load() {
        let open = log
            .cards
            .into_iter()
            .filter(|c| counts(c) && c.workspace == view.workspace)
            .collect();
        let cards: Vec<Value> = visible_cards(open, view.tickets)
            .iter()
            .map(|c| card_json(c, roots))
            .collect();
        return Some(Value::from(cards));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::super::tests::card;
    use super::*;

    fn keys(card: &Card) -> Vec<&str> {
        offered(card).iter().map(|o| o.key.as_str()).collect()
    }

    #[test]
    fn options_waiting_and_titles_are_scrubbed() {
        let roots = Roots::new(Vec::new(), None);
        let mut listed = card(Some(DECISION_META), &["a"]);
        listed.options[0].label = "Delete /srv/acme/old".to_owned();
        listed.options[0].gives = Some(r"C:\Clients\Acme\a".to_owned());
        listed.options[0].effect = Some("/tmp/job/out".to_owned());
        let told = card_json(&listed, &roots);
        assert_eq!(told["options"][0]["key"], "a");
        assert_eq!(told["options"][0]["label"], "Delete old");
        assert_eq!(told["options"][0]["gives"], "a");
        assert_eq!(told["options"][0]["effect"], "out");

        let command = "rm /home/bo/x";
        let mut asks = card(None, &[]);
        asks.meta = json!({ "type": "permission", "asked": [command] });
        asks.title = format!("Run {command}");
        asks.body_md = format!("`{command}`");
        let told = card_json(&asks, &roots);
        assert_eq!(told["title"], asks.title);
        assert_eq!(told["body"], asks.body_md);
    }

    #[test]
    fn a_phone_saves_nothing_and_opens_no_chat() {
        use kiln_core::{proposals, scripts::card as script};

        let pr = card(None, &[pr_card::MERGE, pr_card::CHAT, pr_card::DISCARD]);
        assert_eq!(keys(&pr), [pr_card::MERGE, pr_card::DISCARD]);
        let skill = card(
            Some(proposals::META_TYPE),
            &[
                proposals::SAVE_PROJECT,
                proposals::SAVE_ALL,
                proposals::DISMISS,
            ],
        );
        assert_eq!(keys(&skill), [proposals::DISMISS]);
        let steps = card(Some(script::META_TYPE), &[script::SAVE, script::DISMISS]);
        assert_eq!(keys(&steps), [script::DISMISS]);
    }

    #[test]
    fn merging_discarding_and_allowing_take_a_second_press() {
        let pr = card(None, &[]);
        assert!(needs_second(&pr, pr_card::MERGE) && needs_second(&pr, pr_card::DISCARD));
        let refused = card(Some(ghost::PERMISSION_META), &[]);
        assert!(needs_second(&refused, ghost::YES) && !needs_second(&refused, ghost::NO));
        assert!(!needs_second(&card(Some(DECISION_META), &[]), "1"));
    }

    #[test]
    fn a_second_press_counts_once_for_what_it_was_asked_for_and_in_time() {
        let confirms = Confirms::default();
        let now = Instant::now();
        let value = confirms.ask("merge one".into(), now).unwrap();
        assert!(!confirms.take(&value, "merge another", now));
        assert!(!confirms.take("guess", "merge one", now));
        assert!(!confirms.take(&value, "merge one", now + CONFIRM_FOR));
        assert!(confirms.take(&value, "merge one", now));
        assert!(!confirms.take(&value, "merge one", now));

        let first = confirms.ask("first".into(), now).unwrap();
        for n in 0..CONFIRMS {
            confirms.ask(n.to_string(), now).unwrap();
        }
        assert!(!confirms.take(&first, "first", now));
    }
}

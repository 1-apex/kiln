use kiln_core::cards::ANSWER_TEXT_CHARS;
use kiln_core::todo::{self, Band, ItemRef, Op};
use serde_json::{Value, json};

use super::reply::{Reply, ok, refuse};
use super::{APP_TIME, act, logged, view};
use crate::phone::Hub;
use crate::phone::pair::Device;
use crate::terminal_area::PhoneView;

/// Longest new todo, in characters.
pub(super) const TODO_CHARS: usize = ANSWER_TEXT_CHARS;

pub(super) fn todo_write(
    hub: &Hub,
    phone: &Device,
    what: &str,
    text: &str,
    op: Op,
) -> Result<Reply, Reply> {
    let view = view(hub)?;
    let done = act(hub, APP_TIME, move |a, done, cx| {
        a.change_todo(op, done, cx)
    });
    logged(&view.dirs, phone, what, text, json!({}), done)?;
    Ok(ok(&json!({})))
}

pub(super) fn add_todo(hub: &Hub, phone: &Device, body: &Value) -> Result<Reply, Reply> {
    let given = body.get("text").and_then(Value::as_str).unwrap_or_default();
    let text = todo::clean_text(given);
    if text.is_empty() || text.chars().count() > TODO_CHARS {
        return Err(refuse("400 Bad Request", "No text, or too much."));
    }
    let op = Op::Add {
        text: text.clone(),
        band: Band::Medium,
    };
    todo_write(hub, phone, "add todo", &text, op)
}

pub(super) fn tick_todo(hub: &Hub, phone: &Device, body: &Value) -> Result<Reply, Reply> {
    let text = body.get("text").and_then(Value::as_str);
    let nth = body.get("nth").and_then(Value::as_u64);
    let (Some(text), Some(nth)) = (text, nth.and_then(|n| usize::try_from(n).ok())) else {
        return Err(refuse("400 Bad Request", "Not a todo."));
    };
    let item = ItemRef {
        text: text.to_owned(),
        done: false,
        nth,
    };
    let op = Op::SetDone { item, done: true };
    todo_write(hub, phone, "tick todo", text, op)
}

pub(super) fn todos_section(view: &PhoneView) -> Option<Value> {
    if let Ok(doc) = todo::load(&view.ws) {
        let todos: Vec<Value> = doc
            .open()
            .iter()
            .map(|i| json!({ "text": i.key.text, "nth": i.key.nth, "band": i.band.title() }))
            .collect();
        return Some(Value::from(todos));
    }
    None
}

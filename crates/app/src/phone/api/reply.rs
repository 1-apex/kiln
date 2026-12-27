use std::sync::PoisonError;

use serde_json::{Value, json};

use super::{ACCEPTED, Job};
use crate::phone::Hub;

/// What to answer with.
pub struct Reply {
    pub status: &'static str,
    pub content_type: &'static str,
    pub body: Vec<u8>,
}

pub(super) fn reply(status: &'static str, body: &Value) -> Reply {
    Reply {
        status,
        content_type: "application/json",
        body: body.to_string().into_bytes(),
    }
}

pub(super) fn ok(body: &Value) -> Reply {
    reply("200 OK", body)
}

pub(super) fn refuse(status: &'static str, why: impl Into<String>) -> Reply {
    reply(status, &json!({ "error": why.into() }))
}

pub(super) fn missing() -> Reply {
    refuse("404 Not Found", "Nothing here.")
}

pub(super) fn unavailable() -> Reply {
    refuse("503 Service Unavailable", "Kiln is not ready.")
}

pub(super) fn still_working() -> Reply {
    refuse(ACCEPTED, "Kiln is still working on it.")
}

pub(super) fn busy() -> Reply {
    refuse("409 Conflict", "This is being done already.")
}

pub(super) fn send(hub: &Hub, job: Job) -> Result<(), Reply> {
    let door = hub.door.lock().unwrap_or_else(PoisonError::into_inner);
    let sent = door.as_ref().is_some_and(|d| d.send(job).is_ok());
    sent.then_some(()).ok_or_else(unavailable)
}

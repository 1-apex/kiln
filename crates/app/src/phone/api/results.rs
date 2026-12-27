use std::io::Read;
use std::path::{Component, Path, PathBuf};

use kiln_core::cards::Card;
use kiln_core::pr_card::PrFacts;
use kiln_core::result_record::{Content, Picture, ResultRecord};
use kiln_core::time::OffsetDateTime;
use kiln_core::workspace::KILN_DIR;
use serde_json::{Value, json};

use super::cards::card_of;
use super::reply::{Reply, missing};
use super::view;
use crate::phone::Hub;
use crate::result_view::result_view;
use crate::terminal_area::PhoneView;

/// The largest picture that is sent.
pub(super) const PICTURE_BYTES: u64 = 4 * 1024 * 1024;
pub(super) const RESULT_PICTURE_BYTES: u64 = 5 * 1024 * 1024;

pub(super) fn result_json(
    card: &Card,
    record: &ResultRecord,
    told: &dyn Fn(&str) -> String,
) -> Value {
    let view = result_view(card, OffsetDateTime::now_utc());
    let boxes: Vec<String> = view
        .boxes
        .iter()
        .map(|kind| format!("{kind:?}").to_lowercase())
        .collect();
    let pairs = |lines: &[(String, String)]| -> Vec<[String; 2]> {
        lines.iter().map(|(a, b)| [told(a), told(b)]).collect()
    };
    let parts: Vec<Value> = view
        .parts
        .iter()
        .filter_map(|row| {
            let part = record.parts.get(row.at)?;
            let mut out = content_json(&part.content, row.at + 1, told);
            out["ticket"] = json!(part.ticket.as_deref().map(told));
            out["label"] = json!(part.label.as_deref().map(told));
            out["state"] = json!(part.state);
            out["at"] = json!(row.at);
            Some(out)
        })
        .collect();
    let mut out = content_json(&record.content, 0, told);
    out["headline"] = json!(told(&view.headline));
    out["boxes"] = json!(boxes);
    out["ticket"] = json!(view.ticket.as_deref().map(told));
    out["message"] = json!(view.message.as_deref().map(told));
    out["quiet_facts"] = json!(view.quiet_facts.as_deref().map(told));
    out["cost_lines"] = json!(pairs(&view.cost_lines));
    out["check_lines"] = json!(pairs(&view.check_lines));
    out["tree"] = json!(record.tree);
    out["parts"] = json!(parts);
    out
}

pub(super) fn content_json(content: &Content, p: usize, told: &dyn Fn(&str) -> String) -> Value {
    let lines = |lines: &[String]| -> Vec<String> { lines.iter().map(|l| told(l)).collect() };
    let numbers: Vec<Value> = content
        .numbers
        .iter()
        .map(|n| {
            json!({
                "label": told(&n.label),
                "before": n.before.as_deref().map(told),
                "after": told(&n.after),
            })
        })
        .collect();
    let number =
        |file: &str| -> Option<u64> { Path::new(file).file_stem()?.to_str()?.parse().ok() };
    let pictures: Vec<Value> = content
        .pictures
        .iter()
        .enumerate()
        .map(|(n, picture)| match picture {
            Picture::One { file, caption } => json!({
                "caption": told(caption),
                "slot": format!("r-{p}-{n}-one"),
                "number": number(file),
            }),
            Picture::Pair {
                before,
                after,
                caption,
            } => json!({
                "caption": told(caption),
                "before": format!("r-{p}-{n}-before"),
                "after": format!("r-{p}-{n}-after"),
                "numbers": [number(before), number(after)],
            }),
        })
        .collect();
    json!({
        "headline": told(&content.headline),
        "outcome": content.outcome,
        "added": lines(&content.added),
        "removed": lines(&content.removed),
        "changed": lines(&content.changed),
        "numbers": numbers,
        "notes": lines(&content.notes),
        "pictures": pictures,
    })
}

/// Whether reading `path` would ask another computer or a device: a share or a pipe, but not a
/// drive written with Windows' long path prefix.
pub(super) fn is_network_path(path: &str) -> bool {
    if path.starts_with(r"\??\UNC\") {
        return true;
    }
    let mut chars = path.chars();
    let separator = |c: Option<char>| matches!(c, Some('/' | '\\'));
    if !(separator(chars.next()) && separator(chars.next())) {
        return false;
    }
    !matches!(
        chars.as_str().as_bytes(),
        [b'?', b'/' | b'\\', letter, b':', ..] if letter.is_ascii_alphabetic()
    )
}

/// The content type of a picture, by how it begins.
pub(super) fn picture_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("image/gif")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some("image/webp")
    } else {
        None
    }
}

/// The file at `path` when it is a picture of a size to send. An agent names these paths, so
/// nothing but a picture ever leaves.
pub(super) fn read_picture(path: &Path, limit: u64) -> Option<Reply> {
    if reaches_network(path) {
        return None;
    }
    if !path.is_absolute() || !std::fs::metadata(path).ok()?.is_file() {
        return None;
    }
    let mut body = Vec::new();
    let file = std::fs::File::open(path).ok()?;
    file.take(limit + 1).read_to_end(&mut body).ok()?;
    if body.len() as u64 > limit {
        return None;
    }
    Some(Reply {
        status: "200 OK",
        content_type: picture_type(&body)?,
        body,
    })
}

pub(super) fn reaches_network(path: &Path) -> bool {
    let network = |p: &Path| is_network_path(&p.to_string_lossy());
    network(path) || std::fs::read_link(path).is_ok_and(|to| network(&to))
}

pub(super) fn result_picture(folder: &Path, record: &ResultRecord, slot: &str) -> Option<PathBuf> {
    let mut words = slot.strip_prefix("r-")?.split('-');
    let p: usize = words.next()?.parse().ok()?;
    let n: usize = words.next()?.parse().ok()?;
    let side = words.next()?;
    if words.next().is_some() {
        return None;
    }
    let content = match p.checked_sub(1) {
        None => &record.content,
        Some(i) => &record.parts.get(i)?.content,
    };
    let file = match (content.pictures.get(n)?, side) {
        (Picture::One { file, .. }, "one") => file,
        (Picture::Pair { before, .. }, "before") => before,
        (Picture::Pair { after, .. }, "after") => after,
        _ => return None,
    };
    let named: Vec<Component> = Path::new(file).components().collect();
    let [Component::Normal(card), Component::Normal(name)] = named[..] else {
        return None;
    };
    let card = folder.join(card);
    let path = card.join(name);
    if reaches_network(&card) || reaches_network(&path) {
        return None;
    }
    let found = path.canonicalize().ok()?;
    found
        .starts_with(folder.canonicalize().ok()?)
        .then_some(found)
}

/// A picture of a card, named by the card and its place on it, never by a path.
pub(super) fn picture(hub: &Hub, id: &str, slot: &str) -> Result<Reply, Reply> {
    slot_picture(&view(hub)?, id, slot)
}

pub(super) fn slot_picture(view: &PhoneView, id: &str, slot: &str) -> Result<Reply, Reply> {
    let card = card_of(view, id)?;
    let path = match slot {
        "image" => card.evidence.image.clone(),
        "before" => PrFacts::of(&card).and_then(|f| f.before),
        "after" => PrFacts::of(&card).and_then(|f| f.after),
        _ => {
            let folder = view.ws.root().join(KILN_DIR).join("cards");
            let record = card.result.as_ref();
            return record
                .and_then(|r| result_picture(&folder, r, slot))
                .and_then(|p| read_picture(&p, RESULT_PICTURE_BYTES))
                .ok_or_else(missing);
        }
    };
    path.and_then(|p| read_picture(Path::new(&p), PICTURE_BYTES))
        .ok_or_else(missing)
}

#[cfg(test)]
mod tests {
    use kiln_core::Dirs;
    use kiln_core::cards::{CardKind, CardStore, Mock};
    use kiln_core::result_record::{Part, PartState, ResultFacts};
    use kiln_core::workspace::Workspace;

    use super::super::cards::card_json;
    use super::*;
    use crate::phone::redact::Roots;

    #[test]
    fn a_network_picture_is_not_read() {
        for path in [
            r"\\nas\share\a.png",
            "//nas/share/a.png",
            r"\\?\UNC\nas\share\a.png",
            r"\\.\pipe\x",
        ] {
            assert!(is_network_path(path), "{path}");
        }
        for path in [r"\\?\C:\a.png", r"C:\a.png", "/home/a.png"] {
            assert!(!is_network_path(path), "{path}");
        }
    }

    fn result_card(record: ResultRecord) -> Card {
        let mut card = Card::new(CardKind::Info, "Title", "ws");
        card.result = Some(record);
        card
    }

    fn pictured(file: &str) -> ResultRecord {
        ResultRecord {
            content: Content {
                pictures: vec![Picture::One {
                    file: file.to_owned(),
                    caption: String::new(),
                }],
                ..Content::default()
            },
            ..ResultRecord::default()
        }
    }

    #[test]
    fn a_result_is_told_without_folders_failed_parts_first() {
        let part = |name: &str, state: PartState| Part {
            ticket: None,
            label: Some(name.to_owned()),
            state,
            content: Content::default(),
            facts: ResultFacts::default(),
        };
        let card = result_card(ResultRecord {
            content: Content {
                added: vec!["wrote /srv/acme/a.rs".to_owned()],
                ..Content::default()
            },
            parts: vec![
                part("a", PartState::Done),
                part("b", PartState::Failed),
                part("c", PartState::Open),
            ],
            facts: ResultFacts {
                secs: Some(180),
                ..ResultFacts::default()
            },
            tree: None,
        });
        let told = card_json(&card, &Roots::new(Vec::new(), None));
        let states: Vec<&Value> = told["result"]["parts"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| &p["state"])
            .collect();
        assert_eq!(states, ["failed", "open", "done"]);
        let at: Vec<&Value> = told["result"]["parts"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| &p["at"])
            .collect();
        assert_eq!(at, [1, 2, 0]);
        assert_eq!(told["result"]["added"], json!(["wrote a.rs"]));
        let view = result_view(&card, OffsetDateTime::now_utc());
        assert!(view.quiet_facts.is_some());
        assert_eq!(told["result"]["quiet_facts"], json!(view.quiet_facts));
    }

    #[test]
    fn only_pictures_named_by_the_card_are_found() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("cards");
        std::fs::create_dir_all(folder.join("card")).unwrap();
        let png = b"\x89PNG\r\n\x1a\nrest";
        std::fs::write(folder.join("card/a.png"), png).unwrap();
        std::fs::write(dir.path().join("a.png"), png).unwrap();
        let record = pictured("card/a.png");
        let found = result_picture(&folder, &record, "r-0-0-one");
        let named = folder.join("card").join("a.png").canonicalize().unwrap();
        assert_eq!(found, Some(named));
        for slot in ["r-0-1-one", "r-1-0-one", "image"] {
            assert_eq!(result_picture(&folder, &record, slot), None, "{slot}");
        }
        for file in ["../a.png", "/x/a.png"] {
            let record = pictured(file);
            assert_eq!(
                result_picture(&folder, &record, "r-0-0-one"),
                None,
                "{file}"
            );
        }
    }

    #[test]
    fn a_replaced_picture_changes_what_is_sent() {
        let sent = |picture: Picture| {
            let card = result_card(ResultRecord {
                content: Content {
                    pictures: vec![picture],
                    ..Content::default()
                },
                ..ResultRecord::default()
            });
            card_json(&card, &Roots::new(Vec::new(), None))["result"]["pictures"][0].clone()
        };
        let one = |file: &str| Picture::One {
            file: file.to_owned(),
            caption: "Bar".to_owned(),
        };
        assert_eq!(
            sent(one("card/1.png")),
            json!({ "caption": "Bar", "slot": "r-0-0-one", "number": 1 })
        );
        assert_eq!(sent(one("card/2.png"))["number"], 2);
        let pair = Picture::Pair {
            before: "card/3.png".to_owned(),
            after: "card/4.jpg".to_owned(),
            caption: String::new(),
        };
        assert_eq!(
            sent(pair),
            json!({ "caption": "", "before": "r-0-0-before", "after": "r-0-0-after",
                    "numbers": [3, 4] })
        );
    }

    #[test]
    fn a_result_picture_up_to_5_mib_is_served_by_its_slot() {
        let dir = tempfile::tempdir().unwrap();
        let view = PhoneView {
            ws: Workspace::init(dir.path().join("ws"), "tix").unwrap(),
            dirs: Dirs::new(dir.path().join("config"), dir.path().join("data")),
            workspace: "ws".to_owned(),
            tickets: false,
            waiting: Vec::new(),
            limits: Vec::new(),
        };
        let mut card = result_card(ResultRecord::default());
        let folder = view.ws.root().join(KILN_DIR).join("cards").join(&card.id);
        std::fs::create_dir_all(&folder).unwrap();
        let mut pictures = Vec::new();
        for (name, size) in [
            ("1.png", 4 * 1024 * 1024 + 1),
            ("2.png", 5 * 1024 * 1024 + 1),
        ] {
            let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
            bytes.resize(size, 0);
            std::fs::write(folder.join(name), bytes).unwrap();
            pictures.push(Picture::One {
                file: format!("{}/{name}", card.id),
                caption: String::new(),
            });
        }
        card.result = Some(ResultRecord {
            content: Content {
                pictures,
                ..Content::default()
            },
            ..ResultRecord::default()
        });
        let store = CardStore::new(view.dirs.cards_file());
        store.append_created(&card).unwrap();
        store.append_result(&card).unwrap();
        let served = |slot: &str| {
            slot_picture(&view, &card.id, slot)
                .ok()
                .map(|reply| (reply.content_type, reply.body.len()))
        };
        assert_eq!(
            served("r-0-0-one"),
            Some(("image/png", 4 * 1024 * 1024 + 1))
        );
        assert_eq!(served("r-0-1-one"), None);
    }

    #[test]
    fn the_mock_and_diff_are_named_not_sent() {
        let mut card = Card::new(CardKind::Info, "Title", "ws");
        card.evidence.mock = Some(Mock {
            path: "/tmp/x/m.html".to_owned(),
            title: "New bar".to_owned(),
        });
        card.evidence.diff = true;
        let told = card_json(&card, &Roots::new(Vec::new(), None));
        assert_eq!(told["evidence"]["mock"], "New bar");
        assert_eq!(told["evidence"]["diff"], true);
        assert!(!told.to_string().contains("m.html"));
    }

    #[test]
    fn only_a_picture_of_a_size_to_send_leaves() {
        let dir = tempfile::tempdir().unwrap();
        let put = |name: &str, bytes: &[u8]| {
            let path = dir.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            path
        };
        let png = put("a.png", b"\x89PNG\r\n\x1a\nrest");
        let read = |path: &Path| read_picture(path, PICTURE_BYTES);
        assert_eq!(read(&png).unwrap().content_type, "image/png");
        assert!(read(&put("secret.png", b"token = 1")).is_none());
        assert!(read(&put("mock.svg", b"<svg/>")).is_none());
        let mut big = b"\x89PNG\r\n\x1a\n".to_vec();
        big.resize(PICTURE_BYTES as usize + 1, 0);
        assert!(read(&put("big.png", &big)).is_none());
        assert!(read(Path::new("a.png")).is_none());
        assert!(read(dir.path()).is_none());
    }
}

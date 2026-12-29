#![allow(clippy::unwrap_used)]

use std::thread;
use std::time::Duration;

use super::*;

#[test]
fn held_lock_gives_up_and_names_the_lock_file() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("index.sqlite");
    let _held = lock_for_open(&db).unwrap();

    let limit = Duration::from_millis(60);
    let start = Instant::now();
    let error = lock_within(&db, limit).unwrap_err();

    assert!(start.elapsed() >= limit);
    assert!(matches!(error, Error::Index(_)), "{error:?}");
    let message = error.to_string();
    let lock_file = dir.path().join("index.sqlite.lock");
    assert!(
        message.contains(&lock_file.display().to_string()),
        "{message}"
    );
    assert!(
        message.contains("still being opened elsewhere, in this or another Kiln process"),
        "{message}"
    );
    assert!(!db.exists());
}

#[test]
fn lock_released_while_waiting_is_taken() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("index.sqlite");
    let held = lock_for_open(&db).unwrap();
    let holder = thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));
        drop(held);
    });

    let taken = lock_within(&db, Duration::from_secs(30));

    holder.join().unwrap();
    assert!(taken.is_ok(), "{taken:?}");
}

#[test]
fn free_lock_is_taken_at_once_and_freed_on_drop() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("index.sqlite");

    let first = lock_within(&db, Duration::ZERO).unwrap();
    assert!(lock_within(&db, Duration::ZERO).is_err());
    drop(first);
    lock_within(&db, Duration::from_secs(5)).unwrap();
}

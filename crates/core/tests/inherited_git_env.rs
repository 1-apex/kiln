//! Git variables inherited from the process that started Kiln (a git hook, for one) must not
//! point a lookup at another repository. Each test runs itself again in a child process that has
//! them set, because changing this process's own environment is unsafe with other tests running.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use kiln_core::session::current_branch;
use kiln_core::{gitinfo, quickopen};

/// The repository the child looks at; set only in the child.
const ENV_ASKED: &str = "KILN_TEST_ASKED_REPO";

const INHERITED: [&str; 6] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_COMMON_DIR",
    "GIT_PREFIX",
];

fn git(dir: &Path, args: &[&str]) {
    let mut cmd = Command::new("git");
    for var in INHERITED {
        cmd.env_remove(var);
    }
    let out = cmd
        .args(["-c", "user.name=kiln", "-c", "user.email=kiln@example.test"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn repo(parent: &Path, name: &str) -> PathBuf {
    let dir = parent.join(name);
    fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q"]);
    let head = format!("refs/heads/{name}-branch");
    git(&dir, &["symbolic-ref", "HEAD", &head]);
    fs::write(dir.join(format!("{name}.txt")), name).unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-q", "-m", "init"]);
    dir
}

/// Runs `check` on the repository `asked`, in a child whose git variables name the repository
/// `other`. `test` is the name of the calling test.
fn with_inherited(test: &str, check: fn(&Path)) {
    if let Some(asked) = std::env::var_os(ENV_ASKED) {
        check(Path::new(&asked));
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let asked = repo(tmp.path(), "asked");
    let other = repo(tmp.path(), "other");
    let git_dir = other.join(".git");
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(ENV_ASKED, &asked)
        .env("GIT_DIR", &git_dir)
        .env("GIT_WORK_TREE", &other)
        .env("GIT_INDEX_FILE", git_dir.join("index"))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.contains("1 passed"),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn probe_describes_the_folder_it_is_given() {
    with_inherited("probe_describes_the_folder_it_is_given", |asked| {
        let info = gitinfo::probe(asked);
        assert_eq!(info.repo.as_deref(), Some("asked"));
        assert_eq!(info.branch.as_deref(), Some("asked-branch"));
        assert_eq!(info.worktree, None);
    });
}

#[test]
fn quick_open_lists_the_folder_it_is_given() {
    with_inherited("quick_open_lists_the_folder_it_is_given", |asked| {
        assert_eq!(quickopen::list(asked).files, ["asked.txt"]);
    });
}

#[test]
fn current_branch_is_that_of_the_folder_it_is_given() {
    with_inherited(
        "current_branch_is_that_of_the_folder_it_is_given",
        |asked| assert_eq!(current_branch(asked).as_deref(), Some("asked-branch")),
    );
}

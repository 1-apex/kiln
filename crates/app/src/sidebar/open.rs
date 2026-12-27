use crate::tickets_model::Snapshot;
use kiln_core::Dirs;
use kiln_core::Workspace;
use kiln_core::index::Index;
use kiln_core::index::ListQuery;
use kiln_core::ticket::forget_unlabelled;
use std::path::Path;
use std::process::Command;

/// Reads everything the sidebar shows from the index (syncing it first).
pub(super) fn load_snapshot(
    ws: &Workspace,
    dirs: &Dirs,
    ws_key: &str,
) -> kiln_core::Result<Snapshot> {
    let mut index = Index::open(ws, dirs)?;
    index.sync()?;
    let tickets = index.list(&ListQuery::default())?;
    forget_unlabelled(dirs, ws, &tickets)?;
    Ok(Snapshot {
        tickets,
        edges: index.blocking_edges()?,
        sessions: index
            .sessions()?
            .into_iter()
            .filter(|s| s.workspace == ws_key)
            .collect(),
    })
}

/// The program and arguments that open `path` with the system's default application.
pub fn open_command(path: &Path) -> (&'static str, Vec<String>) {
    let p = path.display().to_string();
    #[cfg(windows)]
    {
        ("cmd", vec!["/C".into(), "start".into(), String::new(), p])
    }
    #[cfg(target_os = "macos")]
    {
        ("open", vec![p])
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        ("xdg-open", vec![p])
    }
}

/// `cmd` reads `&` and friends in an unquoted path as its own syntax; a Windows file name cannot
/// hold a quote, so quoting it is enough.
///
/// At `cmd.creation_flags(0x0800_0000);`: CREATE_NO_WINDOW
///
/// At `std::thread::spawn(move ||`: Reap the launcher so it does not linger as a zombie.
pub(crate) fn open_in_default_app(path: &Path) -> Result<(), String> {
    let (program, args) = open_command(path);
    let mut cmd = Command::new(program);
    #[cfg(not(windows))]
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let file = args.last().map(String::as_str).unwrap_or_default();
        cmd.raw_arg(format!("/C start \"\" \"{file}\""));
    }
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let mut child = cmd.spawn().map_err(|e| format!("{program}: {e}"))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// The body without its `## Comments` section, trimmed.
pub(super) fn body_text(body: &str) -> String {
    let mut out = String::new();
    for line in body.split_inclusive('\n') {
        if line.trim_end() == "## Comments" {
            break;
        }
        out.push_str(line);
    }
    out.trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_text_drops_the_comments_section() {
        assert_eq!(
            body_text("Text\n\nmore\n\n## Comments\n- x\n"),
            "Text\n\nmore"
        );
        assert_eq!(body_text("\n"), "");
        assert_eq!(body_text("only"), "only");
        assert_eq!(body_text("## Comments\n- x\n"), "");
    }

    #[test]
    fn open_command_names_the_platform_opener() {
        let (program, args) = open_command(Path::new("t/kiln-1.md"));
        let expected = if cfg!(windows) {
            "cmd"
        } else if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        assert_eq!(program, expected);
        assert_eq!(args.last().map(String::as_str), Some("t/kiln-1.md"));
    }
}

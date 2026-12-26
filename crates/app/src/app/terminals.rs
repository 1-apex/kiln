use gpui::{Context, Entity, Window, prelude::*};
use kiln_core::windows::MAIN_WINDOW;

use super::AppView;
use crate::background;
use crate::restore_bar::RestoreBar;
use crate::session_bar::SessionBar;
use crate::terminal_area::{AreaEvent, TerminalArea};
use crate::terminal_window::TerminalWindow;

impl AppView {
    /// Creates the terminal area once a Workspace is open; terminals outlive screen switches.
    pub(super) fn ensure_terminals(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ws) = &self.workspace else { return };
        let (ws, settings) = (ws.clone(), self.settings.clone());
        match &self.terminals {
            Some(area) => area.update(cx, |a, _| {
                a.set_cwd(ws.root().to_path_buf());
                a.set_context(ws, settings);
            }),
            None => {
                let dirs = self.dirs.clone();
                let area = cx.new(|cx| TerminalArea::new(&dirs, ws, settings, window, cx));
                crate::phone::api::attach(&area, cx);
                self.attach_terminals(area, window, cx);
            }
        }
    }

    /// Builds the main window's views onto `area`.
    ///
    /// At `self.area_sub = Some(cx.subscribe_in(&area, window, …`: A header chip's "Open ticket"
    /// shows the sidebar (the sidebar opens the detail).
    ///
    /// At `cx.defer(|cx| background::show(cx).detach());`: Asked from a detached window, the
    /// question is behind it.
    pub(super) fn attach_terminals(
        &mut self,
        area: Entity<TerminalArea>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let main = {
            let area = area.clone();
            cx.new(|cx| TerminalWindow::new(area, MAIN_WINDOW, window, cx))
        };
        self.area_sub = Some(cx.subscribe_in(&area, window, |this, _, ev, window, cx| {
            if let AreaEvent::StatusBarText(size) = *ev {
                this.change_settings(|s| s.status_bar_text = size, window, cx);
                if this.settings.status_bar_text == size
                    && let Some(page) = &this.settings_view
                {
                    page.update(cx, |p, cx| p.take_status_text(size, cx));
                }
            }
            if matches!(ev, AreaEvent::OpenTicket(_)) && this.settings.tickets_enabled {
                this.set_sidebar_collapsed(false, cx);
            }
            if matches!(ev, AreaEvent::AskingToQuit) {
                this.show_main(cx);
                cx.defer(|cx| background::show(cx).detach());
            }
            if matches!(ev, AreaEvent::ShowDiff) {
                this.set_diff_panel_collapsed(false, cx);
            }
            if let AreaEvent::BarChoice(entry) = ev {
                this.choose_bar_entry(entry.clone(), window, cx);
            }
            if let AreaEvent::Folders(change) = ev {
                this.save_folders(change.clone(), cx);
            }
            let panel = this.main_terminals.as_ref();
            let panel = panel.map(|main| main.read(cx).cards_panel().clone());
            match (ev, panel) {
                (AreaEvent::ShowCard(id), Some(panel)) => {
                    panel.update(cx, |p, cx| p.show_card(id.clone(), cx));
                }
                (AreaEvent::ShowSessionCard(session), Some(panel)) => {
                    panel.update(cx, |p, cx| p.show_asked(session.clone(), cx));
                }
                _ => {}
            }
        }));
        let panel = main.read(cx).cards_panel().clone();
        self.panel_sub = Some(cx.observe(&panel, |_, _, cx| cx.notify()));
        self.restore_bar = Some(cx.new(|cx| RestoreBar::new(area.clone(), cx)));
        self.terminals = Some(area);
        self.main_terminals = Some(main);
        let area = self.terminals.clone();
        self.session_bar =
            area.map(|a| cx.new(|cx| SessionBar::new(a, MAIN_WINDOW, panel.clone(), window, cx)));
    }
}

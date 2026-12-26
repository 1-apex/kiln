use super::TicketsSidebar;
use super::detail::Detail;
use super::detail_view::pulsing;
use crate::motion::expand;
use crate::tickets_model::repo_choices;
use crate::tokens::HIT_TARGET;
use crate::tokens::space;
use crate::tokens::text;
use gpui::AnyElement;
use gpui::ClickEvent;
use gpui::Context;
use gpui::Window;
use gpui::div;
use gpui::prelude::*;
use gpui_component::ActiveTheme;
use gpui_component::Selectable;
use gpui_component::Sizable;
use gpui_component::button::Button;
use gpui_component::button::ButtonVariants;
use kiln_core::settings::Settings;
#[cfg(test)]
use kiln_core::ticket::TicketId;
use kiln_core::ticket::ghost_state;
use kiln_core::ticket::resolve_repo;

#[derive(Default)]
pub(super) struct State {
    /// Reads of the open Ticket's repository and approval started so far.
    pub(super) ghost_reads: u64,
}

impl TicketsSidebar {
    /// Sets the open Ticket's own `repo`; `None` leaves it to the parents.
    pub fn set_repo(&mut self, repo: Option<String>, cx: &mut Context<Self>) {
        if let Some(d) = &mut self.detail {
            d.picking_repo = false;
        }
        self.edit(
            "repo",
            &format!("{repo:?}"),
            cx,
            move |t| {
                t.repo = repo;
                Ok(())
            },
            |_, _| {},
        );
    }

    /// The `repo` that counts for the open Ticket, and the Ticket that names it.
    #[cfg(test)]
    pub fn repo(&self) -> Option<(String, TicketId)> {
        self.detail.as_ref().and_then(|d| d.repo.clone())
    }

    /// Reads again what the open Ticket's switch and repository picker show, off the UI thread.
    /// Only the latest read is shown.
    pub(crate) fn refresh_ghost(&mut self, cx: &mut Context<Self>) {
        let Some(d) = &self.detail else { return };
        let (dirs, ws, ticket) = (self.dirs.clone(), self.ws.clone(), d.ticket.clone());
        self.repo_state.ghost_reads += 1;
        let read = self.repo_state.ghost_reads;
        let job = cx.background_spawn(async move { ghost_state(&dirs, &ws, &ticket) });
        cx.spawn(async move |this, cx| {
            let state = job.await;
            let _ = this.update(cx, |this, cx| {
                if read != this.repo_state.ghost_reads {
                    return;
                }
                if let Some(d) = &mut this.detail {
                    d.agent_ready = Some(state.allowed);
                    d.allowed_by = state.by.filter(|by| *by != d.id);
                    d.repo = state.repo;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Reads the repositories and pinned folders of Settings, off the UI thread.
    pub(super) fn read_places(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.detail.as_ref().map(|d| d.id.clone()) else {
            return;
        };
        let dirs = self.dirs.clone();
        let job = cx.background_spawn(async move {
            Settings::load_from(&dirs).map(|s| (s.repos, s.pinned_folders))
        });
        cx.spawn(async move |this, cx| {
            let places = job.await;
            let _ = this.update(cx, |this, cx| {
                if let Some(d) = this.detail.as_mut().filter(|d| d.id == id) {
                    d.places = places.ok();
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// The repository line of the detail view, with its picker grown below it.
    pub(super) fn render_repo(
        &self,
        d: &Detail,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme().clone();
        let shown = match &d.repo {
            Some((repo, from)) if *from != d.id => format!("{repo} (from {from})"),
            Some((repo, _)) => repo.clone(),
            None => "none".to_owned(),
        };
        let unknown = match (&d.repo, &d.places) {
            (Some((repo, _)), Some((repos, _))) => resolve_repo(repos, repo).err(),
            _ => None,
        };
        let choices = d.places.as_ref().map_or_else(Vec::new, |(repos, pinned)| {
            let sessions = &self.snapshot.sessions;
            repo_choices(repos, pinned, sessions, self.dirs.data_dir())
        });
        let mut list = div().flex().flex_col().items_start().gap(space::XS);
        if d.ticket.repo.is_some() {
            list = list.child(
                Button::new("repo-clear")
                    .small()
                    .h(HIT_TARGET)
                    .ghost()
                    .label("Use the parent's (clear)")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_repo(None, cx))),
            );
        }
        if choices.is_empty() {
            list = list.child(
                div()
                    .text_size(text::SMALL)
                    .text_color(theme.muted_foreground)
                    .child("No repositories, pinned or recent folders yet."),
            );
        }
        for (i, (label, value)) in choices.into_iter().enumerate() {
            let selected = d.ticket.repo.as_ref() == Some(&value);
            list = list.child(
                Button::new(("repo-choice", i))
                    .small()
                    .h(HIT_TARGET)
                    .ghost()
                    .label(label)
                    .selected(selected)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.set_repo(Some(value.clone()), cx);
                    })),
            );
        }
        pulsing(&self.pulses, "repo", &theme, div())
            .flex()
            .flex_col()
            .items_start()
            .gap(space::XS)
            .child(
                Button::new("repo")
                    .small()
                    .h(HIT_TARGET)
                    .ghost()
                    .label(format!("Repository: {shown}"))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        let Some(d) = &mut this.detail else { return };
                        d.picking_repo = !d.picking_repo;
                        if d.picking_repo {
                            this.read_places(cx);
                        }
                        cx.notify();
                    })),
            )
            .children(unknown.map(|why| {
                div()
                    .text_size(text::SMALL)
                    .text_color(theme.warning)
                    .child(format!("Warning: {why}"))
            }))
            .child(expand("repo-picker", d.picking_repo, list, window, cx))
            .into_any_element()
    }
}

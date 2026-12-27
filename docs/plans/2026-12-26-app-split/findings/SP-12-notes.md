# SP-12 notes

- Branch `run/app-split-sp-12`, head 869e742. Final gate (`--on build`): result in the unit's report.
- Half-done test: none. Two tests from `local/card-minors` failed for setup reasons (Tickets off; drag ends off the labels). No behaviour fix was needed.
- Picture index inside a part is `(part.at + 1) * 256 + n` (`result::PART_SHOTS`).
- Decided 2026-12-26, user: "i think we can keep it open. theyre on opposite sides of the screen most of the time. otherwise, we can add a setting to close it after opening link from there so people have the option for it." Opening a Ticket never closes the cards panel (869e742). The setting is a later option, not built.
- Closing on a card's "Open" was not new: it predates SP-12. It now closes only when "Open" goes to a Session tab (or nowhere), not to a Ticket.
- A `sweep` drag selects only if one end is on text.
- This PC, full `kiln-app` tests under load: 3 `e2e::notify` tests failed or timed out; all 12 notify tests passed alone.

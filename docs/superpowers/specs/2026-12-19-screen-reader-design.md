# Playing with a screen reader

Issue #133, option B: the desktop first, then the browser, each in a pull request of its own.

## What is there

- Every button is a `bevy::ui_widgets::Button`, which asks for `AccessibilityNode(Role::Button)`
  without a name. Bevy names a button from its text only for the deprecated `bevy_ui::Button`
  (`button_changed` in `bevy_ui-0.20.1/src/accessibility.rs`), so ours reach a screen reader
  unnamed.
- No text carries an `AccessibilityNode`, so the depth, the cards and the pages are not in the tree.
- `bevy_winit` sends the tree through AccessKit only once an assistive technology asks for it
  (`AccessibilityRequested`), and it follows `InputFocus`, so keyboard focus is already what a
  screen reader reads. Players without one pay nothing.
- winit has no AccessKit adapter in a browser: the page shows one `<canvas>`.
- Everything on screen is a `Tr`, and `Happened` carries what happens in the dream.

## The desktop

All of it in one module, `src/hud/speech.rs`, so that a Bevy upgrade touches one place.

1. **Names.** After `set_text`, every entity with an `Action` and an `AccessibilityNode` gets the
   text of its descendants as its label, and `disabled` while it has `InteractionDisabled`. A
   label is written only when it differs, since a changed node is sent again.
2. **Texts.** Every text that is a `Tr` (titles, lines of pages, the cards, the top bar) gets
   `Role::Label` with its text as the value, kept up to date the same way. The numbers that rise
   from figures do not: they are the noise this design keeps out.
3. **News.** One hidden node with `Role::Status` and `Live::Polite` holds the last thing said.
   What is said, and nothing else:
   - a new depth, at most once every 10 s (the latest one wins);
   - a Nightmare met, and beaten;
   - the party fallen;
   - a memory back, a keepsake found, an awakening on its own;
   - a page opening: its title.
   Blows, heals and the arts of the fight say nothing. The choice is a function from `Event` and
   the state before and after to an optional `Tr`, without Bevy, so a test can feed it events.
4. **Asking.** The key R says the state now: the place and depth, Reverie, and each of the four
   with health in words (well, hurt, badly hurt, fallen).
5. **A setting**, *News*, on by default: it only speaks when a screen reader listens. Off, the
   news node stays empty; the names stay.
6. AGENTS.md says that a new control needs a text a screen reader can read, and the README says
   what works.

## The browser

1. `web/index.html` gets two visually hidden elements beside the canvas: `role="status"`
   (`aria-live="polite"`) for the news, and `aria-live="assertive"` for the name of the control
   that has focus.
2. `src/browser.rs` writes into them through `web-sys` (`Document`, `Element`), from the same
   systems as on the desktop: the news when it changes, and the focused control's label when
   `InputFocus` changes.
3. The canvas keeps keyboard focus, as now.
4. The size of the web download before and after goes in the pull request.

## Tests

- Opening every page and every card, in every language, no entity with an `Action` has an empty
  label.
- A sequence of events (sinking ten depths in a few seconds, a Nightmare, a fall, a memory, a
  burst of hits) gives exactly the expected news, in order, and the hits give none.
- The R key gives a text with the depth and the four.
- The browser's smoke test reads the status element after the game has sunk a depth.

## Not checked by hand

The owner decided not to test with real screen readers before players report (2026-12-18). What
the tests cannot see (how NVDA or VoiceOver read the tree) waits for such a report.

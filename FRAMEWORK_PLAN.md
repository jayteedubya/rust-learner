# Rust Learner Framework Plan

See [requirements.md](requirements.md) for the product requirements. The framework is ready when a learner can discover and preview a lesson, edit its Rust source, compile and run it from Bash, and resume work after restarting. Use one fixture unit with two small lessons to verify the flow. Curriculum development comes later.

## Current Handoff

| Item | Status |
| --- | --- |
| Branch | `framework-buildout` |
| Last verified | Before the Ratatui changes, build, default launch, fixture listing, Clippy, and three integration tests passed. Formatting passes on the current tree. |
| In progress | Ratatui is declared. The menu, preview, and read-only lesson view are implemented, including the resizable split and space for the terminal pane. |
| Next action | Run `cargo build --locked` where crate sources are available, then open `cargo run -- tests/fixtures/units` in a terminal and verify navigation, resizing, and terminal restoration. |
| Blockers | This session cannot resolve `static.crates.io` to fetch the locked crate sources. The TUI build and interactive checks are pending. |

At the end of each work session, check off verified tasks and update this table with the last verified commit or working-tree state, checks run, the next concrete action, and any blocker. Leave unfinished tasks unchecked.

## 1. Bootstrap the TUI

- [x] Create the Cargo binary.
- [x] Declare Ratatui in the Cargo manifest.
- [ ] Compile and verify the Ratatui terminal setup and cleanup.
- [ ] Add the menu and lesson views with a footer that shows location and available hotkeys.
- [ ] Verify launch and quit in a real terminal. Confirm the application restores the terminal on exit and on handled errors.

## 2. Discover and Preview Lessons

- [x] Discover units under a configurable local directory. Treat each direct lesson folder as one Markdown file plus one Rust source file and report invalid folders.
- [x] Add one test fixture unit with two lessons and verify stable discovery order.
- [ ] Verify menu ordering, Markdown preview, opening a lesson, and returning to the menu.
- [ ] Build the lesson layout with text on the left, the editor on the right, and a terminal pane below. Default the upper split to roughly one-third and two-thirds. Verify keyboard resizing and behavior in narrow terminals.

## 3. Edit and Persist Learner Work

- [x] Key each workspace by unit and lesson. Verify first-open starter creation, preservation on reopen, and resetting one workspace source without changing another or its starter.
- [ ] Add editor input, explicit save, and a visible unsaved-changes indicator. Prompt before leaving or resetting when edits would be lost.
- [ ] Confirm reset before restoring the active source file from its starter. Verify save, reopen, reset cancellation, and reset without changing the starter or the other lesson.

## 4. Embed Interactive Bash

- [ ] Start Bash with a pseudoterminal (PTY) in the lesson workspace with the learner’s normal local permissions. Display its output in the lower pane and forward input while that pane has focus.
- [ ] Provide a documented way to switch focus back to the TUI. Propagate terminal size changes and clean up the Bash session when leaving the lesson or quitting.
- [ ] From Bash, confirm the working directory, compile and run the saved source with `rustc`, and verify compiler errors, interactive stdin, and Ctrl-C.

## 5. Style the TUI

- [ ] Define a shared RGB palette for backgrounds, text, borders, focus, and selection. Apply it consistently to the menu, preview, lesson panes, and hotkey footer.
- [ ] Add a compact ASCII title or illustration to the main menu and hide it on narrow or short terminals.
- [ ] Check the theme in a truecolor terminal at normal and narrow sizes. Verify text contrast and confirm that focus, selection, and important states remain recognizable through markers or labels.

## 6. Install and Verify

- [ ] Add a way to install a unit from a local directory. Validate its lesson layout and report name conflicts without replacing existing files.
- [ ] Add the install script and package the app as a Cargo crate. Verify package contents and a local `cargo install --path .`.
- [ ] Run `cargo fmt --check`, `cargo clippy --all-targets`, and `cargo test`. Repeat the full learner flow in a real terminal with a fresh workspace and after restart.

## Working Defaults

Use **unit** for a group of lessons. Keep installed lesson files separate from learner workspaces. Use the unit and lesson directory names as identifiers and begin with local unit installation. Record changes to these defaults in the handoff when they affect the next milestone.

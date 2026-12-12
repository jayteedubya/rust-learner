# Rust Learner Framework Plan

See [requirements.md](requirements.md) for the product requirements. The framework is ready when a learner can discover and preview a lesson, edit its Rust source, compile and run it from Bash, and resume work after restarting. Use one fixture unit with two small lessons to verify the flow. Curriculum development comes later.

## Current Handoff

| Item | Status |
| --- | --- |
| Branch | `framework-build` |
| Last verified | Formatting, Clippy, and ten app tests passed. Cargo verified the archive, and a clean curriculum install exposed 39 Slow lessons and 28 Fast lessons. Verified the new standalone solutions, both Cargo exercises, shared capstone acceptance on each track, and editor file switching and the Bash project root through a PTY. |
| In progress | Framework and both curriculum tracks are complete. |
| Next action | No remaining stages in this plan. |
| Blockers | None known |

At the end of each work session, check off verified tasks and update this table with the last verified commit or working-tree state, checks run, the next concrete action, and any blocker. Leave unfinished tasks unchecked.

## 1. Bootstrap the TUI

- [x] Create the Cargo binary.
- [x] Declare Ratatui in the Cargo manifest.
- [x] Compile and verify the Ratatui terminal setup and cleanup.
- [x] Add the menu and lesson views with a footer that shows location and available hotkeys.
- [x] Verify launch and quit through a PTY. Confirm the application restores terminal settings after a normal session and after a handled workspace error.

## 2. Discover and Preview Lessons

- [x] Discover units under a configurable local directory. Treat each direct lesson folder as one Markdown file plus one Rust source file and report invalid folders.
- [x] Add one test fixture unit with two lessons and verify stable discovery order.
- [x] Verify menu ordering, Markdown preview, opening a lesson, and returning to the menu.
- [x] Build the lesson layout with text on the left, the editor on the right, and a terminal pane below. Default the upper split to roughly one-third and two-thirds. Verify keyboard resizing and behavior in narrow terminals.

## 3. Edit and Persist Learner Work

- [x] Key each workspace by unit and lesson. Verify first-open starter creation, preservation on reopen, and resetting one workspace source without changing another or its starter.
- [x] Add editor input, explicit save, and a visible unsaved-changes indicator. Prompt before leaving or resetting when edits would be lost.
- [x] Confirm reset before restoring the active source file from its starter. Verify save, reopen, reset cancellation, and reset without changing the starter or the other lesson.

## 4. Embed Interactive Bash

- [x] Start Bash with a pseudoterminal (PTY) in the lesson workspace with the learner’s normal local permissions. Display its output in the lower pane and forward input while that pane has focus.
- [x] Use F3 or Ctrl-] to switch focus between the editor and Bash or restart an exited shell. Propagate terminal size changes and clean up the Bash session when leaving the lesson or quitting.
- [x] On macOS, load `/etc/bashrc` followed by `~/.bashrc` when present. Verify the system startup and both focus shortcuts through a PTY.
- [x] From Bash, confirm the working directory, compile and run the saved source with `rustc`, and verify compiler errors, interactive stdin, and Ctrl-C.

## 5. Style the TUI

- [x] Apply a black-and-white theme with saturated RGB selections, focused titles, hotkeys, and a multicolor wordmark. Verify the controls at regular and narrow widths.
- [x] Add a Rust ASCII wordmark and distinct art for the tracks, previews, and lesson view. Hide art on narrow or short terminals.
- [x] Check the theme in a truecolor terminal at normal and narrow sizes. Verify text contrast and confirm that focus, selection, and important states remain recognizable through markers or labels.
- [x] Add home-row navigation. Use j/k in menus and reading views, Ctrl-Space to cycle panes, and Ctrl-W followed by h/j/k/l or w to move focus without taking a hand off the home row.

## 6. Install and Verify

- [x] Add a way to install a unit from a local directory. Validate its lesson layout and report name conflicts without replacing existing files.
- [x] Add the install script and package the app as a Cargo crate. Verify package contents and a local `cargo install --path .`.
- [x] Run `cargo fmt --check`, `cargo clippy --all-targets`, and `cargo test`. Repeat the full learner flow in a real terminal with a fresh workspace and after restart.

## Working Defaults

Use **unit** for a group of lessons. Keep installed lesson files separate from learner workspaces. Use the unit and lesson directory names as identifiers and begin with local unit installation. Record changes to these defaults in the handoff when they affect the next milestone.

Learner workspaces default to `~/.rust-learner/workspaces`. Set `RUST_LEARNER_WORKSPACES` to override the root.

Install the binary with `./install.sh` or `cargo install --locked --path .`. Run `rust-learner install-unit PATH_TO_UNIT` to add a local unit, then launch `rust-learner`. Unit discovery and installation use `RUST_LEARNER_UNITS` when set, otherwise `./units` if it exists or `~/.rust-learner/units`.

Install the first curriculum unit with `rust-learner install-unit curriculum/01-rust-basics` from the repository root.

Install the second unit with `rust-learner install-unit curriculum/02-control-flow`.

Install the third unit with `rust-learner install-unit curriculum/03-ownership-and-borrowing`.

## 7. Support Two Tracks in Every Curriculum

- [x] Require ordered Slow and Fast unit lists and validate both when a curriculum opens. Keep shared lesson workspaces common to both paths.
- [x] Allow track selection at launch. From the repository root, run `cargo run -- curriculum curriculum slow` or `cargo run -- curriculum curriculum fast`.
- [x] Add a first-program lesson for Slow and a Rust-specific ownership checkpoint for Fast. Give both paths access to Structs and `impl`.
- [x] Install curricula with `rust-learner install-curriculum PATH`. Validate both paths before installation and use T in the menu to switch tracks while retaining shared lesson work.
- [x] Expand Slow with guided practice and Fast with Rust-specific checkpoints tied to the same shared outcomes.
- [x] Author the shared units in `requirements.md`, including traits, composition, lifetimes, and the task tracker capstone. Extend the lesson format for Cargo projects before authoring the multi-file units.
- [x] Verify both tracks from a fresh curriculum install and pass the same capstone acceptance checks on each track.

Cargo project lessons open at the project root in Bash. Save before pressing F7 to cycle the editable files. F4 resets only the active file after confirmation.

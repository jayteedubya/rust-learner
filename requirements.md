# Rust learner
## Overview
This application is intended to be an easily extensible learning platform to help teach me rust. It is largely inspired by codecademy's approach of editor beside documentation.

## UI requirements
1. This program is to be an interactive TUI application.
2. There must be a main menu view to allow users to select different lessons and the ability to peek them.
3. The lesson view must have a text section on one side to show lesson content
4. The lesson view must have a code section on one side to allow the user to complete and write example code
5. All views must a legend at the bottom of the screen to describe where the user is and show hotkeys for navigation
6. The lesson must be configurable according to the bullets below
  - Both content boxes must default to 33% screen width for text and 66% screen width for code
  - Both content boxes must be horizontally resizable
7. The lesson view must have an interactive Bash terminal below the two main panes. Start Bash in the active lesson's working directory and let it run with the learner's normal local permissions. The learner can use it to compile and run their code.
8. Let learners cycle among the lesson text, editor, and Bash with Ctrl-Space and jump to panes with a Vim-style Ctrl-W prefix. Support j/k navigation in the menu and scrolling in the preview and lesson text.

## TUI Styling

- Use black backgrounds, white text, and neutral borders for the reading and code areas. Use saturated RGB fills for selections and focused titles, and accent the hotkeys so available actions are easy to spot.
- Use a readable ASCII wordmark, distinct illustrations for the tracks, and relevant art for previews and lessons. Hide illustrations whenever they would crowd the lesson content or hotkeys.
- Indicate focus, selection, and important states with visible markers or text as well as color.

## Learner Workspace

1. Create a local working copy of the starter Rust file for each lesson. Keep it across application restarts so learners can resume their work.
2. The editor saves to the working copy in the directory where the lesson's Bash session starts. Provide a save action so learners can write their edits to disk before compiling from the prompt.
3. Provide a reset action that confirms before replacing the working copy with the original starter file. Reset applies to the active lesson's source file.

## Lesson Format Requirements
1. Each lesson folder contains one Markdown file and either one standalone Rust source file or a `project/` Cargo starter with `src/main.rs`. Use `Cargo.toml.in` for bundled projects so Cargo includes the starter in the package. The learner workspace receives a regular `Cargo.toml`.
2. Lessons should be fairly atomic past the very basic elements of rust
3. A folder that contains multiple lessons is called a unit.
4. All lessons groups (units) go into a specific working directory

## Functional Requirements
1. This application needs an install script
2. This application needs to be able to install additional lesson groups (units)
3. This application should be packaged as an easilty installable rust crate.

## Curriculum Requirements (Draft)

### Tracks Required for Every Curriculum

- A curriculum supplies an ordered Slow track for first-time programmers and an ordered Fast track for programmers fluent in another language. Both paths reach the same core outcomes and capstone.
- The Slow track starts with running and reading a program, introduces one concept at a time, and gives guided practice before combining concepts.
- The Fast track uses short Rust-specific checkpoints for syntax, ownership, borrowing, and compiler diagnostics. Each checkpoint names the Slow material to revisit if needed.
- A curriculum directory declares both paths in `slow.track` and `fast.track`, with one unit directory name per line in teaching order. Both lists must be nonempty and refer to units with lessons. The author can list the same unit in both tracks. Its lessons share a workspace across the two tracks.
- Offer track choice when opening any curriculum. Installing a complete curriculum must validate both paths before adding it. Keep package and workspace identities distinct across curricula.

The first unit should help a learner who is new to Rust get comfortable with the edit, save, compile, and run cycle. Assume the learner can enter a shell command and has a working Rust toolchain.

### First Unit

| Lesson | Learner outcome |
| --- | --- |
| Compile and run | Compile `main.rs` with `rustc main.rs -o lesson`, run `./lesson`, and change the program’s output. |
| Bindings and values | Use a `let` binding and print its value with `println!`. |
| Mutability | Read a compiler diagnostic for reassignment and use `let mut` when a value needs to change. |
| Functions | Extract a short calculation into a function with a parameter and a return value. |

### Second Unit — Control Flow

Build on Rust Basics. Learners use bindings and functions to make decisions and repeat work. Use fixed inputs in the starter code so learners can check each case by compiling and running the same standalone file.

| Lesson | Learner outcome | Bash check |
| --- | --- | --- |
| Conditionals | Use `if` and `else` to return a value based on a comparison. | Run a passing-score function with 59, 60, and 61. Only 60 and 61 pass. |
| Looping over a range | Use a `for` loop and an inclusive range to accumulate a total. | Sum the integers from 1 through 4 and print 10. |
| Looping while a condition holds | Use a `while` loop to update a mutable binding and stop at a boundary. | Count down from 3, printing 3, 2, 1, then print `Done` once. |
| Matching values | Use `match` to handle specific values and a wildcard for all remaining cases. | Pass `"start"`, `"stop"`, and another string to a function and verify a distinct response for each. |

### Third Unit — Ownership and Borrowing

Build on bindings, mutability, and functions. Use `String` throughout so learners can see when an owned value moves, when a function borrows it, and when a borrow ends.

| Lesson | Learner outcome | Bash check |
| --- | --- | --- |
| Moves | Identify the binding that owns a `String` after assignment and use that binding. | Compile a starter that reads the original binding after the move. Look for E0382, then print `Hello` through the new owner. |
| Shared references | Pass a string to a function as `&str` so the caller can still use it afterward. | Print the length of `"Rust"` inside the function, then print `Rust` in the caller. |
| Mutable references | Pass `&mut String` to a function that appends text in place. | Append `!` inside the function and print `Hello!` in the caller. |
| When a borrow ends | Reorder a read and a mutation so a shared reference has its last use before mutation. | Look for E0502 in the starter, then print `Hello` through the reference and `Hello!` after the mutation. |

Ask learners to resolve these exercises using moves and references. Introduce cloning in a separate exercise when a second owned value is useful.

### Shared Curriculum Beyond the Foundations

| Unit | What learners should be able to build or explain |
| --- | --- |
| Structs and `impl` | Model owned state with a struct. Write associated constructors and use `&self` and `&mut self` receivers. Hide fields in a module and enforce an invariant through public methods. |
| Enums and errors | Use data-bearing enum variants to represent state. Use `Option`, `Result`, and `?` to handle missing data and report recoverable errors. |
| Collections and iterators | Choose between `Vec` and `HashMap`, borrow during iteration, and use iterator adapters to transform and summarize records. |
| Traits and composition | Compose types with fields, define a trait that multiple types implement, and choose between generic bounds and trait objects. Use these tools to model interfaces and polymorphism in Rust. |
| Lifetimes and API design | Use borrowed fields and explicit lifetime relationships in a small API. Compare owned and borrowed return types and explain when each makes sense. |
| Cargo, modules, and tests | Organize a multi-file Cargo project into modules, choose visibility boundaries, and add unit and integration tests for normal and error cases. |
| Closures and concurrency | Use closures and channels to coordinate a worker thread, then handle message delivery and shutdown. |
| Capstone | Build a Cargo-based task tracker with private state, pluggable storage behind a trait, useful errors, and automated tests. Both tracks use the same acceptance checks. |

### Lesson Acceptance Criteria

- Give each lesson one observable outcome. State the task and show how to check the result from the Bash pane.
- Use standalone Rust source files for single-file exercises and Cargo starters for the multi-file exercises and capstone. Include the command and expected result for the format each lesson uses.
- Keep starter code readable and leave a clear place for the learner’s edit. When a lesson intentionally starts with a compiler error, state what the learner should look for in the diagnostic.
- Verify each lesson from a fresh workspace. Check that the learner can find the task, complete it, and confirm the expected output or resolve the intended compiler error.
- Keep the curriculum unit separate from the framework’s test fixtures.

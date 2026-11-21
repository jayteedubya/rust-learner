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

## TUI Styling

- Use a green-dominant RGB palette across the menu, preview, and lesson views. Use bright green for selection and focus, muted green for borders, and high-contrast text on a dark background.
- Add a playful ASCII title or small illustration to the main menu. Keep decorative elements compact and omit them when space is needed for lessons or hotkeys.
- Indicate focus, selection, and important states with visible markers or text as well as color.

## Learner Workspace

1. Create a local working copy of the starter Rust file for each lesson. Keep it across application restarts so learners can resume their work.
2. The editor saves to the working copy in the directory where the lesson's Bash session starts. Provide a save action so learners can write their edits to disk before compiling from the prompt.
3. Provide a reset action that confirms before replacing the working copy with the original starter file. Reset applies to the active lesson's source file.

## Lesson Format Requirements
1. Lessons must be provided as a folder containing one markdown file and one rust source file
2. Lessons should be fairly atomic past the very basic elements of rust
3. Groups of lessons can be created by putting multiple lessons in a folder. These will be called requirements
4. All lessons groups (units) go into a specific working directory

## Functional Requirements
1. This application needs an install script
2. This application needs to be able to install additional lesson groups (units)
3. This application should be packaged as an easilty installable rust crate.

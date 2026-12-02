# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# The README demo and petitcarnets.com's: `make demo` renders
# .github/demo.gif, and the same recording as site/assets/demo.webm and
# demo.mp4, from this file. It runs the real showcase example from this
# checkout: the release pipeline runs with a spinner and a blended bar,
# the component list filters, the benchmark table moves, a note is
# typed, and the pipeline runs again.

Output .github/demo.gif
Output site/assets/demo.webm
Output site/assets/demo.mp4
Require cargo

Set Shell "bash"
Set FontSize 18
Set Width 1200
Set Height 640
Set Padding 24
Set TypingSpeed 45ms
Set Theme "Catppuccin Mocha"

Hide
Type "cargo build -q --example showcase && export PS1='$ ' && clear"
Enter
Sleep 10s
Show

Type "cargo run -q --example showcase"
Enter
# The pipeline: seven steps, then the bar settles.
Sleep 4500ms

# Components: filter the list down to the ones with a "pro" in them.
Tab
Sleep 700ms
Type "/pro"
Sleep 1200ms
# Esc and the next key must arrive apart, or they read as alt+key.
Escape
Sleep 500ms

# Bench: the bytes per frame against Bubble Tea and bubbletea-rs.
Tab
Sleep 900ms
Down
Sleep 350ms
Down
Sleep 350ms
Down
Sleep 900ms

# Notes: wide characters and all.
Tab
Sleep 500ms
Type "Bubble Tea v2, in Rust, with no dependencies 🦀"
Sleep 1200ms

# Back to Ship, and run it again.
Tab
Sleep 600ms
Type "r"
Sleep 4500ms
Ctrl+C
Sleep 500ms

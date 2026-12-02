# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# The README demo: `make demo` renders .github/demo.gif from this file.
# It runs the real counter example from this checkout: the arrow keys
# change the count, q quits, and the program prints the final count
# below the shell prompt it gave back.

Output .github/demo.gif
Require cargo

Set Shell "bash"
Set FontSize 16
Set Width 1000
Set Height 420
Set Padding 20
Set TypingSpeed 40ms
Set Theme "Catppuccin Mocha"

Hide
Type "cargo build -q --example counter && export PS1='$ ' && clear"
Enter
Sleep 8s
Show

Type "cargo run -q --example counter"
Enter
Sleep 1500ms
Up
Sleep 400ms
Up
Sleep 400ms
Up
Sleep 400ms
Down
Sleep 800ms
Type "q"
Sleep 1500ms
Sleep 1s

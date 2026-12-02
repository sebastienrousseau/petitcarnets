---
title: "petitcarnets: Bubble Tea v2 for Rust"
description: "Terminal user interfaces in the Elm architecture (model, update, view), for Rust, with no dependencies, following Bubble Tea v2."
layout: "index"
language: "en-GB"
author: "Sebastien Rousseau"
headline: "petitcarnets"
---

Terminal user interfaces in the Elm architecture (model, update, view),
for Rust, with no dependencies, following
[Bubble Tea](https://github.com/charmbracelet/bubbletea) v2.

![The counter example: the up and down keys change the count, q quits and the program prints the final count](https://raw.githubusercontent.com/sebastienrousseau/petitcarnets/main/.github/demo.gif)

```toml
[dependencies]
petitcarnets = "@VERSION@"
```

## Why petitcarnets

- **A Go programmer reads it on sight.** `Program`, `Model`, `Msg`,
  `Cmd` and `View`, Bubble Tea's key strings and Bubbles' key maps, under
  the same names. The [guide from Go](/manual/go-to-rust/) maps each one.
- **No dependencies.** `cargo tree` prints one crate. The terminal is
  driven through a handful of libc calls in one audited module, the only
  place with `unsafe`.
- **It restores your terminal.** Raw mode and every terminal mode are
  undone on quit, on panic (in `update` or in a task), on `SIGINT` and
  `SIGTERM`, and around an `exec` or a suspend, with no key lost or read
  twice; a real-terminal test checks each one in CI.
- **Messages are yours.** Your own enum, matched exhaustively, instead
  of `Box<dyn Any>` and downcasts.

## A counter in thirty lines

```rust
use petitcarnets as tea;

struct Counter(i64);

impl tea::Model for Counter {
    type Msg = ();

    fn update(&mut self, msg: tea::Msg<()>) -> tea::Cmd<()> {
        match msg {
            tea::Msg::KeyPress(k) if k == "q" || k == "ctrl+c" => return tea::quit(),
            tea::Msg::KeyPress(k) if k == "up" => self.0 += 1,
            tea::Msg::KeyPress(k) if k == "down" => self.0 -= 1,
            _ => {}
        }
        tea::Cmd::none()
    }

    fn view(&self) -> tea::View {
        format!("Count: {}\n\nup/down to change, q to quit", self.0).into()
    }
}

fn main() -> Result<(), tea::Error> {
    tea::Program::new(Counter(0)).run()?;
    Ok(())
}
```

The model is your state, `update` turns a message into a new state and
maybe a command, and `view` draws it.

## Fewer bytes to the terminal

Bytes written per frame, mean over 100 frames on an 80x24 screen,
inline. Byte counts do not depend on the machine.

| Scenario | petitcarnets | Others |
| :--- | ---: | :--- |
| log (24 lines, one new per frame) | 659 | Bubble Tea v2: 1,230; bubbletea-rs: 1,253 |
| list (20 items, cursor moves) | 31.7 | Bubble Tea v2: 32.4; charmed-bubbletea: 241.0 |

Methodology and every scenario: [Benchmarks](/manual/benchmarks/).

## When not to use it

No Windows yet, a smaller ecosystem than ratatui, and no Lip Gloss
layers, Huh or Wish. The [comparison](/manual/comparison/) has the
evidence.

## Read on

- [The manual](/manual/): the guide from Go, the architecture, the
  examples, benchmarks and policies.
- [API reference](https://docs.rs/petitcarnets) on docs.rs.
- [Source and issues](https://github.com/sebastienrousseau/petitcarnets)
  on GitHub.

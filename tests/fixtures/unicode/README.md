# Unicode test data

Unchanged copies of Unicode's own test files, for the width and
grapheme tests. They are not part of the published crate.

| File | Source | SHA-256 |
|---|---|---|
| `GraphemeBreakTest-17.0.0.txt` | https://www.unicode.org/Public/17.0.0/ucd/auxiliary/GraphemeBreakTest.txt | `e2d134d2c52919ba…` |
| `GraphemeBreakTest-15.0.0.txt` | https://www.unicode.org/Public/15.0.0/ucd/auxiliary/GraphemeBreakTest.txt | `0d2080d0def294a4…` |
| `emoji-test-17.0.0.txt` | https://www.unicode.org/Public/17.0.0/emoji/emoji-test.txt | `1d8a944f88d7952f…` |
| `EastAsianWidth-17.0.0.txt` | https://www.unicode.org/Public/17.0.0/ucd/EastAsianWidth.txt | `ea7ce50f3444a050…` |

Two versions of the break test, because the two width methods follow
two versions: the default (`GraphemeWidth`, from uax29 v2.7.0) is
Unicode 17.0.0, and `WcWidth`'s grapheme splitting (uniseg v0.4.7) is
Unicode 15.0.0. `sha256sum` gives the full checksums.

They are © Unicode, Inc., under the Unicode License v3
([LICENSE-UNICODE](LICENSE-UNICODE)).

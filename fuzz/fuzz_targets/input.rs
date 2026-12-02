// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Bytes from the terminal, through the input decoder and the scanner
//! in chunks: no read past the buffer, no input left stuck.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| petitcarnets::fuzz::input(data));

// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See LICENSE.txt in the project root.

#![no_std]

use core::panic::PanicInfo;

const SPACE: u8 = b' ';
const TAB: u8 = b'\t';
const COMMA: u8 = b',';
const MAX_LINES: usize = 10_000;
const TEXT_CAPACITY: usize = 256 * 1024;
const TAB_SIZES: [usize; 7] = [2, 4, 6, 8, 3, 5, 7];

// Each instance has private, unshared memory and no imports.
static mut TEXT: [u8; TEXT_CAPACITY] = [0; TEXT_CAPACITY];
static mut LINE_LENGTHS: [u32; MAX_LINES] = [0; MAX_LINES];

#[panic_handler]
fn panic(_: &PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}

#[unsafe(no_mangle)]
pub extern "C" fn text_ptr() -> *mut u8 {
    (&raw mut TEXT).cast()
}

#[unsafe(no_mangle)]
pub extern "C" fn text_capacity() -> usize {
    TEXT_CAPACITY
}

#[unsafe(no_mangle)]
pub extern "C" fn line_lengths_ptr() -> *mut u32 {
    (&raw mut LINE_LENGTHS).cast()
}

#[unsafe(no_mangle)]
pub extern "C" fn line_capacity() -> usize {
    MAX_LINES
}

#[derive(Clone, Copy)]
struct Indentation {
    spaces: usize,
    tabs: usize,
}

impl Indentation {
    fn of(line: &[u8]) -> Self {
        let mut spaces = 0;
        let mut tabs = 0;
        for &unit in line {
            match unit {
                SPACE => spaces += 1,
                TAB => tabs += 1,
                _ => break,
            }
        }
        Self { spaces, tabs }
    }

    fn width(self) -> usize {
        self.spaces + self.tabs
    }
}

fn spaces_diff(previous: &[u8], a: Indentation, current: &[u8], b: Indentation) -> (usize, bool) {
    let common = previous[..a.width()]
        .iter()
        .zip(&current[..b.width()])
        .take_while(|(left, right)| left == right)
        .count();
    let common_spaces = previous[..common]
        .iter()
        .filter(|&&unit| unit == SPACE)
        .count();
    let common_tabs = common - common_spaces;
    let previous_spaces = a.spaces - common_spaces;
    let previous_tabs = a.tabs - common_tabs;
    let current_spaces = b.spaces - common_spaces;
    let current_tabs = b.tabs - common_tabs;

    if (previous_spaces > 0 && previous_tabs > 0) || (current_spaces > 0 && current_tabs > 0) {
        return (0, false);
    }

    let tabs = previous_tabs.abs_diff(current_tabs);
    let spaces = previous_spaces.abs_diff(current_spaces);
    if tabs != 0 {
        return (if spaces % tabs == 0 { spaces / tabs } else { 0 }, false);
    }

    let aligned = spaces > 0
        && current_spaces > 0
        && current.get(current_spaces).is_some_and(|&unit| unit != SPACE)
        && previous.last() == Some(&COMMA)
        && is_space_at_utf16_offset(previous, current_spaces - 1);
    (spaces, aligned)
}

fn is_space_at_utf16_offset(line: &[u8], offset: usize) -> bool {
    let mut remaining = offset;
    // The adapter encodes each line with TextEncoder, including replacement for
    // unpaired surrogates. Replacement still occupies one UTF-16 code unit.
    for character in core::str::from_utf8(line).expect("UTF-8 from TextEncoder").chars() {
        if remaining == 0 {
            return character == ' ';
        }
        let width = character.len_utf16();
        if remaining < width {
            return false;
        }
        remaining -= width;
    }
    false
}

fn guess(text: &[u8], lengths: &[u32], default_size: usize, default_spaces: bool) -> (usize, bool) {
    let mut lines_with_tabs = 0;
    let mut lines_with_spaces = 0;
    let mut scores = [0; 9];
    let mut previous = &[][..];
    let mut previous_indent = Indentation { spaces: 0, tabs: 0 };
    let mut remaining = text;

    for &length in lengths {
        let (line, rest) = remaining.split_at(length as usize);
        remaining = rest;
        let indent = Indentation::of(line);
        if indent.width() == line.len() {
            continue;
        }

        if indent.tabs > 0 {
            lines_with_tabs += 1;
        } else if indent.spaces > 1 {
            lines_with_spaces += 1;
        }

        let (spaces, aligned) = spaces_diff(previous, previous_indent, line, indent);
        if aligned && !(default_spaces && default_size == spaces) {
            continue;
        }
        if let Some(score) = scores.get_mut(spaces) {
            *score += 1;
        }
        previous = line;
        previous_indent = indent;
    }

    let insert_spaces = match lines_with_spaces.cmp(&lines_with_tabs) {
        core::cmp::Ordering::Greater => true,
        core::cmp::Ordering::Less => false,
        core::cmp::Ordering::Equal => default_spaces,
    };
    if !insert_spaces {
        return (default_size, false);
    }

    let mut size = default_size;
    let mut best = 0;
    for candidate in TAB_SIZES {
        if scores[candidate] > best {
            best = scores[candidate];
            size = candidate;
        }
    }
    if size == 4 && scores[4] > 0 && scores[2] > 0 && scores[2] * 2 >= scores[4] {
        size = 2;
    }
    (size, true)
}

#[unsafe(no_mangle)]
pub extern "C" fn guess_indentation(lines: usize, default_size: usize, default_spaces: bool) -> u32 {
    assert!(lines <= MAX_LINES);
    // JavaScript fills these buffers before calling and cannot reenter while Rust reads them.
    let lengths = unsafe { &*(&raw const LINE_LENGTHS) };
    let text = unsafe { &*(&raw const TEXT) };
    let (size, spaces) = guess(text, &lengths[..lines], default_size, default_spaces);
    (size as u32) << 1 | u32::from(spaces)
}

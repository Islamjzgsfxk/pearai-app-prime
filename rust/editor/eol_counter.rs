// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See LICENSE.txt in the project root.

#![no_std]

use core::panic::PanicInfo;

const BUFFER_CAPACITY: usize = 16 * 1024;
const LF: u16 = 0x0a;
const CR: u16 = 0x0d;

// The module is instantiated once per JS realm and has no imports or shared memory.
// The caller fills this buffer before each call and reads the result back from it.
static mut BUFFER: [u16; BUFFER_CAPACITY] = [0; BUFFER_CAPACITY];

#[panic_handler]
fn panic(_: &PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}

#[unsafe(no_mangle)]
pub extern "C" fn buffer_ptr() -> *mut u16 {
    (&raw mut BUFFER).cast()
}

#[unsafe(no_mangle)]
pub extern "C" fn buffer_capacity() -> usize {
    BUFFER_CAPACITY
}

fn count(text: &[u16]) -> [u16; 4] {
    let mut eol_count = 0;
    let mut first_line_length = text.len();
    let mut last_line_start = 0;
    let mut eol = 0;
    let mut index = 0;

    while index < text.len() {
        let kind = match text[index] {
            LF => 1,
            CR if text.get(index + 1) == Some(&LF) => 2,
            CR => 3,
            _ => 0,
        };

        if kind != 0 {
            if eol_count == 0 {
                first_line_length = index;
            }
            eol_count += 1;
            eol |= kind;
            if kind == 2 {
                index += 1;
            }
            last_line_start = index + 1;
        }
        index += 1;
    }

    [
        eol_count,
        first_line_length as u16,
        (text.len() - last_line_start) as u16,
        eol,
    ]
}

#[unsafe(no_mangle)]
pub extern "C" fn count_eol(length: usize) {
    assert!(length <= BUFFER_CAPACITY);
    // JavaScript cannot reenter this module during the call. The result fits in
    // the first four entries, and each UTF-16 offset fits in a u16.
    let buffer = unsafe { &mut *(&raw mut BUFFER) };
    let result = count(&buffer[..length]);
    buffer[..result.len()].copy_from_slice(&result);
}

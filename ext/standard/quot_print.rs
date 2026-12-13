#![no_std]

use core::panic::PanicInfo;

#[path = "../../Zend/zend_string.rs"]
pub mod zend_string;

use zend_string::{RawZendString, ZendString};

unsafe extern "C" {
    fn abort() -> !;
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    unsafe { abort() }
}

// Required by core even when all panics abort.
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}

const FAILURE: usize = usize::MAX;
const HEX: &[u8; 16] = b"0123456789ABCDEF";
const MAX_LINE_LENGTH: usize = 75;

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}

fn write_byte(output: &mut [u8], output_len: &mut usize, byte: u8) -> Option<()> {
    let slot = output.get_mut(*output_len)?;
    *slot = byte;
    *output_len += 1;
    Some(())
}

fn write_soft_line_break(output: &mut [u8], output_len: &mut usize) -> Option<()> {
    write_byte(output, output_len, b'=')?;
    write_byte(output, output_len, b'\r')?;
    write_byte(output, output_len, b'\n')
}

fn decode_strict(input: &[u8], output: &mut [u8], replace_underscore: bool) -> Option<usize> {
    let mut input_pos = 0;
    let mut output_len = 0;

    while input_pos < input.len() && input[input_pos] != 0 {
        if input[input_pos] != b'=' {
            let byte = if replace_underscore && input[input_pos] == b'_' {
                b' '
            } else {
                input[input_pos]
            };
            write_byte(output, &mut output_len, byte)?;
            input_pos += 1;
            continue;
        }

        input_pos += 1;
        if input_pos == input.len() || input[input_pos] == 0 {
            break;
        }

        if let Some(high) = hex_value(input[input_pos]) {
            input_pos += 1;
            let low = hex_value(*input.get(input_pos)?)?;
            write_byte(output, &mut output_len, (high << 4) | low)?;
            input_pos += 1;
            continue;
        }

        if !matches!(input[input_pos], b' ' | b'\t' | b'\r' | b'\n') {
            return None;
        }

        while matches!(input.get(input_pos), Some(b' ' | b'\t')) {
            input_pos += 1;
        }

        match input.get(input_pos) {
            Some(b'\r') => {
                input_pos += 1;
                if matches!(input.get(input_pos), Some(b'\n')) {
                    input_pos += 1;
                }
            }
            Some(b'\n') => input_pos += 1,
            Some(byte) if hex_value(*byte).is_some() => input_pos += 1,
            _ => return None,
        }
    }

    Some(output_len)
}

fn decode(input: &[u8], output: &mut [u8]) -> Option<usize> {
    let mut input_pos = 0;
    let mut output_len = 0;

    while input_pos < input.len() {
        if input[input_pos] != b'=' {
            write_byte(output, &mut output_len, input[input_pos])?;
            input_pos += 1;
            continue;
        }

        if input.len() - input_pos > 2 {
            if let (Some(high), Some(low)) = (
                hex_value(input[input_pos + 1]),
                hex_value(input[input_pos + 2]),
            ) {
                write_byte(output, &mut output_len, (high << 4) | low)?;
                input_pos += 3;
                continue;
            }
        }

        let mut offset = 1;
        while offset < input.len() - input_pos && matches!(input[input_pos + offset], b' ' | b'\t')
        {
            offset += 1;
        }

        if offset == input.len() - input_pos {
            input_pos += offset;
        } else if input[input_pos + offset] == b'\r'
            && offset + 1 < input.len() - input_pos
            && input[input_pos + offset + 1] == b'\n'
        {
            input_pos += offset + 2;
        } else if matches!(input[input_pos + offset], b'\r' | b'\n') {
            input_pos += offset + 1;
        } else {
            write_byte(output, &mut output_len, b'=')?;
            input_pos += 1;
        }
    }

    Some(output_len)
}

fn encode(input: &[u8], output: &mut [u8]) -> Option<usize> {
    let mut input_pos = 0;
    let mut line_length = 0usize;
    let mut output_len = 0;

    while input_pos < input.len() {
        let byte = input[input_pos];
        input_pos += 1;

        if byte == b'\r' && matches!(input.get(input_pos), Some(b'\n')) {
            write_byte(output, &mut output_len, b'\r')?;
            write_byte(output, &mut output_len, b'\n')?;
            input_pos += 1;
            line_length = 0;
            continue;
        }

        let encode = byte < 0x20
            || byte == 0x7f
            || byte >= 0x80
            || byte == b'='
            || (byte == b' ' && matches!(input.get(input_pos), Some(b'\r')));

        if encode {
            line_length = line_length.checked_add(3)?;
            let breaks_line = (line_length > MAX_LINE_LENGTH && (byte <= 0xbf || byte > 0xf4))
                || ((0xc0..=0xdf).contains(&byte) && line_length + 3 > MAX_LINE_LENGTH)
                || ((0xe0..=0xef).contains(&byte) && line_length + 6 > MAX_LINE_LENGTH)
                || ((0xf0..=0xf4).contains(&byte) && line_length + 9 > MAX_LINE_LENGTH);

            if breaks_line {
                write_soft_line_break(output, &mut output_len)?;
                line_length = 3;
            }

            write_byte(output, &mut output_len, b'=')?;
            write_byte(output, &mut output_len, HEX[(byte >> 4) as usize])?;
            write_byte(output, &mut output_len, HEX[(byte & 0xf) as usize])?;
        } else {
            line_length = line_length.checked_add(1)?;
            if line_length > MAX_LINE_LENGTH {
                write_soft_line_break(output, &mut output_len)?;
                line_length = 1;
            }
            write_byte(output, &mut output_len, byte)?;
        }
    }

    Some(output_len)
}

unsafe fn transform<F>(
    input: *const u8,
    input_len: usize,
    output: *mut u8,
    output_capacity: usize,
    output_owner: *mut RawZendString,
    transform: F,
) -> usize
where
    F: FnOnce(&[u8], &mut [u8]) -> Option<usize>,
{
    // C callers provide distinct buffers valid for their respective lengths.
    let Some(output_owner) = (unsafe { ZendString::from_raw(output_owner) }) else {
        return FAILURE;
    };
    if input_len == 0 {
        output_owner.into_raw();
        return 0;
    }
    if input.is_null() || output.is_null() {
        return FAILURE;
    }

    let input = unsafe { core::slice::from_raw_parts(input, input_len) };
    let output = unsafe { core::slice::from_raw_parts_mut(output, output_capacity) };
    match transform(input, output) {
        Some(output_len) => {
            output_owner.into_raw();
            output_len
        }
        None => FAILURE,
    }
}

#[no_mangle]
pub unsafe extern "C" fn php_quot_print_decode(
    input: *const u8,
    input_len: usize,
    replace_underscore: i32,
) -> *mut RawZendString {
    if input_len > 0 && input.is_null() {
        return core::ptr::null_mut();
    }

    let mut output = ZendString::new(input_len);
    let input = if input_len == 0 {
        &[]
    } else {
        unsafe { core::slice::from_raw_parts(input, input_len) }
    };
    let output_bytes = unsafe { output.as_bytes_mut() };
    let Some(output_len) = decode_strict(input, output_bytes, replace_underscore != 0) else {
        return core::ptr::null_mut();
    };

    unsafe { output.set_len(output_len) };
    output.into_raw()
}

#[no_mangle]
pub unsafe extern "C" fn php_quoted_printable_decode_rust(
    input: *const u8,
    input_len: usize,
    output: *mut u8,
    output_capacity: usize,
    output_owner: *mut RawZendString,
) -> usize {
    unsafe {
        transform(
            input,
            input_len,
            output,
            output_capacity,
            output_owner,
            decode,
        )
    }
}

#[no_mangle]
pub unsafe extern "C" fn php_quot_print_encode_rust(
    input: *const u8,
    input_len: usize,
    output: *mut u8,
    output_capacity: usize,
    output_owner: *mut RawZendString,
) -> usize {
    unsafe {
        transform(
            input,
            input_len,
            output,
            output_capacity,
            output_owner,
            encode,
        )
    }
}

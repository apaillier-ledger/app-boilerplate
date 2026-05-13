#![no_std]

use core::panic::PanicInfo;
use serde::{Deserialize, Serialize};

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

/// A compact transaction summary, serialized with postcard.
///
/// Postcard wire format (all little-endian varints):
///   amount:  varint u64
///   fee:     varint u64
///   nonce:   varint u32
///   to:      20 raw bytes (fixed-size, no length prefix)
#[derive(Serialize, Deserialize)]
struct TxSummary {
    amount: u64,
    fee:    u64,
    nonce:  u32,
    to:     [u8; 20],
}

/// C-friendly output struct (matches TxSummary layout exactly).
#[repr(C)]
pub struct CTxSummary {
    pub amount: u64,
    pub fee:    u64,
    pub nonce:  u32,
    pub to:     [u8; 20],
}

/// Deserialize a postcard-encoded TxSummary from `buf[0..len]` into `out`.
/// Returns true on success.
#[unsafe(no_mangle)]
pub extern "C" fn crab_decode_tx(buf: *const u8, len: usize, out: *mut CTxSummary) -> bool {
    let (buf, out) = unsafe {
        let Some(out) = out.as_mut() else { return false };
        (core::slice::from_raw_parts(buf, len), out)
    };
    match postcard::from_bytes::<TxSummary>(buf) {
        Ok(tx) => {
            out.amount = tx.amount;
            out.fee    = tx.fee;
            out.nonce  = tx.nonce;
            out.to     = tx.to;
            true
        }
        Err(_) => false,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn crab_add(a: u64, b: u64) -> u64 { a + b }

#[unsafe(no_mangle)]
pub extern "C" fn crab_mult(a: u64, b: u64) -> u64 { a * b }

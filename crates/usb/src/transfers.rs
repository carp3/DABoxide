// SPDX-License-Identifier: GPL-2.0-or-later
//! Continuous USB reading with several transfers queued at once.
//!
//! The stick has almost no buffer of its own. With one request at a time, samples
//! are lost whenever the computer is slow to ask for more, and each loss is an
//! audible dropout. Keeping a queue of requests with the USB controller avoids that.

use crate::Frame;
use rusb::UsbContext;
use rusb::constants::{
    LIBUSB_ERROR_INTERRUPTED, LIBUSB_TRANSFER_CANCELLED, LIBUSB_TRANSFER_COMPLETED,
    LIBUSB_TRANSFER_TIMED_OUT,
};
use rusb::ffi::{self, libusb_transfer};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{SyncSender, TrySendError};

const QUEUE: usize = 16;
const SIZE: usize = 32 * 1024; // 8 ms of samples
const ENDPOINT: u8 = 0x81;

struct Shared<'a> {
    tx: &'a SyncSender<Frame>,
    stop: &'a AtomicBool,
    lost: AtomicBool,
    dropped: AtomicBool,
    active: AtomicUsize,
}

extern "system" fn on_complete(transfer: *mut libusb_transfer) {
    // SAFETY: libusb passes back the transfer we submitted. `user_data` points to the
    // `Shared` in `run`, which outlives every transfer because `run` waits for
    // `active` to reach zero before returning.
    let (t, shared) = unsafe {
        let t = &mut *transfer;
        (&mut *transfer, &*(t.user_data as *const Shared))
    };
    let again = match t.status {
        LIBUSB_TRANSFER_COMPLETED | LIBUSB_TRANSFER_TIMED_OUT => {
            if t.actual_length > 0 {
                // SAFETY: libusb has filled `actual_length` bytes of our buffer.
                let data =
                    unsafe { std::slice::from_raw_parts(t.buffer, t.actual_length as usize) };
                if shared.dropped.swap(false, Ordering::Relaxed)
                    && shared.tx.try_send(Frame::Event("overflow".into())).is_err()
                {
                    shared.dropped.store(true, Ordering::Relaxed);
                }
                match shared.tx.try_send(Frame::Samples(data.to_vec())) {
                    Ok(()) => {}
                    Err(TrySendError::Full(_)) => shared.dropped.store(true, Ordering::Relaxed),
                    Err(TrySendError::Disconnected(_)) => {
                        shared.stop.store(true, Ordering::Relaxed)
                    }
                }
            }
            !shared.stop.load(Ordering::Relaxed)
        }
        LIBUSB_TRANSFER_CANCELLED => false,
        _ => {
            shared.lost.store(true, Ordering::Relaxed);
            false
        }
    };
    // SAFETY: the transfer has completed, so it may be submitted again.
    if !again || unsafe { ffi::libusb_submit_transfer(transfer) } != 0 {
        if again {
            shared.lost.store(true, Ordering::Relaxed);
        }
        shared.active.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Reads until `stop` is set or the stick disappears.
pub fn run(
    handle: &rusb::DeviceHandle<rusb::GlobalContext>,
    tx: &SyncSender<Frame>,
    stop: &AtomicBool,
) -> Result<(), rusb::Error> {
    let shared = Shared {
        tx,
        stop,
        lost: AtomicBool::new(false),
        dropped: AtomicBool::new(false),
        active: AtomicUsize::new(0),
    };
    let mut buffers = vec![vec![0u8; SIZE]; QUEUE];
    let mut transfers = Vec::with_capacity(QUEUE);
    for buffer in &mut buffers {
        // SAFETY: the buffer, `shared` and the handle all outlive the transfer; see
        // the wait on `active` below.
        unsafe {
            let t = ffi::libusb_alloc_transfer(0);
            if t.is_null() {
                break;
            }
            ffi::libusb_fill_bulk_transfer(
                t,
                handle.as_raw(),
                ENDPOINT,
                buffer.as_mut_ptr(),
                SIZE as i32,
                on_complete,
                std::ptr::from_ref(&shared).cast_mut().cast(),
                0,
            );
            shared.active.fetch_add(1, Ordering::Relaxed);
            if ffi::libusb_submit_transfer(t) == 0 {
                transfers.push(t);
            } else {
                shared.active.fetch_sub(1, Ordering::Relaxed);
                ffi::libusb_free_transfer(t);
                break;
            }
        }
    }
    let started = !transfers.is_empty();
    let context = rusb::GlobalContext::default();
    let mut cancelled = false;
    while shared.active.load(Ordering::Relaxed) > 0 {
        let ending = stop.load(Ordering::Relaxed) || shared.lost.load(Ordering::Relaxed);
        if ending && !cancelled {
            cancelled = true;
            for &t in &transfers {
                // SAFETY: the transfer is still allocated. Cancelling one that has
                // already finished only returns an error.
                unsafe { ffi::libusb_cancel_transfer(t) };
            }
        }
        let tv = libc_timeval(100_000);
        // SAFETY: the context is valid for the life of the program.
        let r = unsafe { ffi::libusb_handle_events_timeout(context.as_raw(), &tv) };
        if r < 0 && r != LIBUSB_ERROR_INTERRUPTED {
            shared.lost.store(true, Ordering::Relaxed);
        }
    }
    for t in transfers {
        // SAFETY: nothing is in flight any more.
        unsafe { ffi::libusb_free_transfer(t) };
    }
    if shared.lost.load(Ordering::Relaxed) || !started {
        return Err(rusb::Error::NoDevice);
    }
    Ok(())
}

fn libc_timeval(micros: i64) -> libc::timeval {
    libc::timeval {
        tv_sec: 0,
        tv_usec: micros as _,
    }
}

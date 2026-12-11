//! The C functions behind the Swift entry point (`OpenVodozemac.swift`), so an
//! iOS PushKit handler can open an Olm message before Flutter has started.
//!
//! Text crosses as UTF-8 bytes with a length. Every buffer handed back is
//! owned by this library and freed with [`open_vodozemac_bytes_free`]. A status
//! of 0 is success; the codes are listed in `open_vodozemac_ffi.h`.

// C takes each buffer as a pointer and a length, which doubles the arguments.
#![allow(clippy::too_many_arguments)]

use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::olm::{OlmAccount, OlmSession, OpenVodozemacError};

const OK: i32 = 0;
const INVALID_ARGUMENT: i32 = 100;
const PANIC: i32 = 101;

/// Bytes owned by this library.
#[repr(C)]
pub struct OpenVodozemacBytes {
    pub data: *mut u8,
    pub len: usize,
}

impl OpenVodozemacBytes {
    const EMPTY: Self = Self {
        data: std::ptr::null_mut(),
        len: 0,
    };

    fn from_string(value: String) -> Self {
        let bytes = value.into_bytes().into_boxed_slice();
        let len = bytes.len();
        Self {
            data: Box::into_raw(bytes).cast::<u8>(),
            len,
        }
    }
}

fn status(error: OpenVodozemacError) -> i32 {
    match error {
        OpenVodozemacError::PickleKeyLength => 1,
        OpenVodozemacError::Pickle => 2,
        OpenVodozemacError::Key => 3,
        OpenVodozemacError::Message => 4,
        OpenVodozemacError::Decryption => 5,
        OpenVodozemacError::SessionCreation => 6,
        OpenVodozemacError::Utf8 => 7,
        OpenVodozemacError::Encryption => 8,
    }
}

/// # Safety
/// `data` must be valid for reads of `len` bytes, or be null with `len` 0.
unsafe fn bytes<'a>(data: *const u8, len: usize) -> Result<&'a [u8], i32> {
    if data.is_null() {
        return if len == 0 {
            Ok(&[])
        } else {
            Err(INVALID_ARGUMENT)
        };
    }
    Ok(unsafe { std::slice::from_raw_parts(data, len) })
}

/// # Safety
/// As for [`bytes`].
unsafe fn text(data: *const u8, len: usize) -> Result<String, i32> {
    let bytes = unsafe { bytes(data, len) }?;
    String::from_utf8(bytes.to_vec()).map_err(|_| INVALID_ARGUMENT)
}

/// Runs `body` and writes its strings to `outputs` on success. A panic never
/// crosses into Swift: it becomes a status.
///
/// # Safety
/// Each output pointer must be valid for one write.
unsafe fn run<const N: usize>(
    outputs: [*mut OpenVodozemacBytes; N],
    body: impl FnOnce() -> Result<[String; N], i32>,
) -> i32 {
    if outputs.iter().any(|output| output.is_null()) {
        return INVALID_ARGUMENT;
    }
    for output in outputs {
        unsafe { output.write(OpenVodozemacBytes::EMPTY) };
    }
    match catch_unwind(AssertUnwindSafe(body)) {
        Ok(Ok(values)) => {
            for (output, value) in outputs.into_iter().zip(values) {
                unsafe { output.write(OpenVodozemacBytes::from_string(value)) };
            }
            OK
        }
        Ok(Err(code)) => code,
        Err(_) => PANIC,
    }
}

/// Frees bytes this library returned. Empty bytes are ignored.
///
/// # Safety
/// `bytes` must have come from this library and not have been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn open_vodozemac_bytes_free(bytes: OpenVodozemacBytes) {
    if !bytes.data.is_null() {
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(bytes.data, bytes.len)) });
    }
}

/// Decrypts an Olm message with a pickled session. On success `plaintext`
/// holds the message and `session_pickle_out` the session as it stands after
/// decrypting, pickled under the same key.
///
/// # Safety
/// Each input must be valid for reads of its length, or be null with length
/// 0; each output must be valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn open_vodozemac_session_decrypt(
    session_pickle: *const u8,
    session_pickle_len: usize,
    pickle_key: *const u8,
    pickle_key_len: usize,
    message_type: u32,
    ciphertext: *const u8,
    ciphertext_len: usize,
    plaintext: *mut OpenVodozemacBytes,
    session_pickle_out: *mut OpenVodozemacBytes,
) -> i32 {
    unsafe {
        run([plaintext, session_pickle_out], || {
            let pickle_key = bytes(pickle_key, pickle_key_len)?.to_vec();
            let mut session = OlmSession::from_pickle(
                text(session_pickle, session_pickle_len)?,
                pickle_key.clone(),
            )
            .map_err(status)?;
            let opened = session
                .decrypt(message_type, text(ciphertext, ciphertext_len)?)
                .map_err(status)?;
            Ok([opened, session.pickle(pickle_key).map_err(status)?])
        })
    }
}

/// Opens a pre-key message with a pickled account, creating the session the
/// message started. On success `plaintext` holds the message,
/// `session_pickle_out` the new session and `account_pickle_out` the account
/// without the one-time key the message used, both pickled under the same key.
///
/// # Safety
/// As for [`open_vodozemac_session_decrypt`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn open_vodozemac_account_create_inbound_session(
    account_pickle: *const u8,
    account_pickle_len: usize,
    pickle_key: *const u8,
    pickle_key_len: usize,
    identity_key: *const u8,
    identity_key_len: usize,
    pre_key_message: *const u8,
    pre_key_message_len: usize,
    plaintext: *mut OpenVodozemacBytes,
    session_pickle_out: *mut OpenVodozemacBytes,
    account_pickle_out: *mut OpenVodozemacBytes,
) -> i32 {
    unsafe {
        run([plaintext, session_pickle_out, account_pickle_out], || {
            let pickle_key = bytes(pickle_key, pickle_key_len)?.to_vec();
            let mut account = OlmAccount::from_pickle(
                text(account_pickle, account_pickle_len)?,
                pickle_key.clone(),
            )
            .map_err(status)?;
            let (session, opened) = account
                .create_inbound_session(
                    text(identity_key, identity_key_len)?,
                    text(pre_key_message, pre_key_message_len)?,
                )
                .map_err(status)?;
            Ok([
                opened,
                session.pickle(pickle_key.clone()).map_err(status)?,
                account.pickle(pickle_key).map_err(status)?,
            ])
        })
    }
}

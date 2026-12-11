//! The C functions behind the Swift entry point, called as Swift calls them.
#![cfg(feature = "swift")]

use open_vodozemac::olm::OlmAccount;
use open_vodozemac::swift::{
    OpenVodozemacBytes, open_vodozemac_account_create_inbound_session, open_vodozemac_bytes_free,
    open_vodozemac_session_decrypt,
};

fn empty() -> OpenVodozemacBytes {
    OpenVodozemacBytes {
        data: std::ptr::null_mut(),
        len: 0,
    }
}

/// Copies the bytes out as text and frees them.
fn take(bytes: OpenVodozemacBytes) -> String {
    let text = if bytes.data.is_null() {
        String::new()
    } else {
        String::from_utf8(unsafe { std::slice::from_raw_parts(bytes.data, bytes.len) }.to_vec())
            .unwrap()
    };
    unsafe { open_vodozemac_bytes_free(bytes) };
    text
}

fn inbound(
    account_pickle: &str,
    key: &[u8],
    identity_key: &str,
    message: &str,
) -> (i32, [String; 3]) {
    let (mut plaintext, mut session, mut account) = (empty(), empty(), empty());
    let status = unsafe {
        open_vodozemac_account_create_inbound_session(
            account_pickle.as_ptr(),
            account_pickle.len(),
            key.as_ptr(),
            key.len(),
            identity_key.as_ptr(),
            identity_key.len(),
            message.as_ptr(),
            message.len(),
            &mut plaintext,
            &mut session,
            &mut account,
        )
    };
    (status, [take(plaintext), take(session), take(account)])
}

fn decrypt(
    session_pickle: &str,
    key: &[u8],
    message_type: u32,
    ciphertext: &str,
) -> (i32, [String; 2]) {
    let (mut plaintext, mut session) = (empty(), empty());
    let status = unsafe {
        open_vodozemac_session_decrypt(
            session_pickle.as_ptr(),
            session_pickle.len(),
            key.as_ptr(),
            key.len(),
            message_type,
            ciphertext.as_ptr(),
            ciphertext.len(),
            &mut plaintext,
            &mut session,
        )
    };
    (status, [take(plaintext), take(session)])
}

#[test]
fn a_call_envelope_opens_from_pickles_and_the_session_carries_on() {
    let key: Vec<u8> = (0..32).collect();
    let alice = OlmAccount::new();
    let mut bob = OlmAccount::new();
    bob.generate_one_time_keys(1);
    let one_time_key = bob.one_time_keys().remove(0);
    bob.mark_keys_as_published();
    let mut alice_session = alice
        .create_outbound_session(bob.identity_keys().curve25519, one_time_key.key)
        .unwrap();
    let envelope = alice_session
        .encrypt(r#"{"call":"c-1","from":"Zoë"}"#.into())
        .unwrap();
    let alice_curve25519 = alice.identity_keys().curve25519;

    let (status, [plaintext, session_pickle, account_pickle]) = inbound(
        &bob.pickle(key.clone()).unwrap(),
        &key,
        &alice_curve25519,
        &envelope.ciphertext,
    );
    assert_eq!(status, 0);
    assert_eq!(plaintext, r#"{"call":"c-1","from":"Zoë"}"#);

    // The account it returns has spent the one-time key.
    let (status, _) = inbound(
        &account_pickle,
        &key,
        &alice_curve25519,
        &envelope.ciphertext,
    );
    assert_eq!(status, 6);

    // The session it returns opens Alice's next message.
    let next = alice_session.encrypt("ringing".into()).unwrap();
    let (status, [plaintext, _]) =
        decrypt(&session_pickle, &key, next.message_type, &next.ciphertext);
    assert_eq!(status, 0);
    assert_eq!(plaintext, "ringing");
}

#[test]
fn failures_are_status_codes_with_nothing_returned() {
    let key: Vec<u8> = (0..32).collect();
    let (status, [plaintext, session]) = decrypt("not a pickle", &key, 1, "AAAA");
    assert_eq!((status, plaintext.as_str(), session.as_str()), (2, "", ""));

    let (status, _) = decrypt("not a pickle", &key[..31], 1, "AAAA");
    assert_eq!(status, 1);

    let mut plaintext = empty();
    let status = unsafe {
        open_vodozemac_session_decrypt(
            std::ptr::null(),
            5,
            key.as_ptr(),
            key.len(),
            1,
            std::ptr::null(),
            0,
            &mut plaintext,
            std::ptr::null_mut(),
        )
    };
    assert_eq!(status, 100);
}

use std::collections::HashSet;

use open_vodozemac::olm::{OlmAccount, OlmSession, OpenVodozemacError, verify_signature};

fn pickle_key() -> Vec<u8> {
    (100..132).collect()
}

/// Bob publishes one one-time key and Alice starts a session with it.
fn alice_and_bob() -> (OlmAccount, OlmAccount, OlmSession) {
    let alice = OlmAccount::new();
    let mut bob = OlmAccount::new();
    bob.generate_one_time_keys(1);
    let one_time_key = bob.one_time_keys().remove(0);
    bob.mark_keys_as_published();
    let session = alice
        .create_outbound_session(bob.identity_keys().curve25519, one_time_key.key)
        .unwrap();
    (alice, bob, session)
}

#[test]
fn two_accounts_exchange_messages_both_ways() {
    let (alice, mut bob, mut alice_session) = alice_and_bob();

    let first = alice_session.encrypt("hello Bob".into()).unwrap();
    assert_eq!(first.message_type, 0);
    let (mut bob_session, plaintext) = bob
        .create_inbound_session(alice.identity_keys().curve25519, first.ciphertext)
        .unwrap();
    assert_eq!(plaintext, "hello Bob");
    assert_eq!(bob_session.session_id(), alice_session.session_id());

    let reply = bob_session.encrypt("hello Alice".into()).unwrap();
    assert_eq!(reply.message_type, 1);
    assert_eq!(
        alice_session
            .decrypt(reply.message_type, reply.ciphertext)
            .unwrap(),
        "hello Alice"
    );
    assert!(alice_session.has_received_message());

    // After the reply Alice's messages are normal messages, and both sides
    // keep going, out of order too.
    let second = alice_session.encrypt("second".into()).unwrap();
    let third = alice_session.encrypt("third".into()).unwrap();
    assert_eq!(second.message_type, 1);
    assert_eq!(
        bob_session
            .decrypt(third.message_type, third.ciphertext)
            .unwrap(),
        "third"
    );
    assert_eq!(
        bob_session
            .decrypt(second.message_type, second.ciphertext)
            .unwrap(),
        "second"
    );
}

#[test]
fn a_first_message_sent_while_the_other_device_was_offline_opens() {
    let (alice, mut bob, mut alice_session) = alice_and_bob();

    // Alice sends three messages before Bob's device has seen any of them.
    let sent: Vec<_> = ["one", "two", "three"]
        .map(|text| alice_session.encrypt(text.into()).unwrap())
        .into();
    assert!(sent.iter().all(|message| message.message_type == 0));

    let (mut bob_session, plaintext) = bob
        .create_inbound_session(alice.identity_keys().curve25519, sent[0].ciphertext.clone())
        .unwrap();
    assert_eq!(plaintext, "one");
    assert_eq!(
        bob_session.decrypt(0, sent[2].ciphertext.clone()).unwrap(),
        "three"
    );
    assert_eq!(
        bob_session.decrypt(0, sent[1].ciphertext.clone()).unwrap(),
        "two"
    );

    // The one-time key is spent: the same pre-key message cannot open a
    // second session.
    assert_eq!(
        bob.create_inbound_session(alice.identity_keys().curve25519, sent[0].ciphertext.clone())
            .err(),
        Some(OpenVodozemacError::SessionCreation)
    );
}

#[test]
fn a_fallback_key_opens_sessions_until_it_is_replaced() {
    let mut bob = OlmAccount::new();
    bob.generate_fallback_key();
    let fallback = bob.fallback_key().unwrap();
    bob.mark_keys_as_published();
    assert!(bob.fallback_key().is_none());

    for text in ["from Alice", "from Carol"] {
        let sender = OlmAccount::new();
        let mut session = sender
            .create_outbound_session(bob.identity_keys().curve25519, fallback.key.clone())
            .unwrap();
        let message = session.encrypt(text.into()).unwrap();
        let (_, plaintext) = bob
            .create_inbound_session(sender.identity_keys().curve25519, message.ciphertext)
            .unwrap();
        assert_eq!(plaintext, text);
    }

    bob.generate_fallback_key();
    assert!(bob.forget_fallback_key());
    assert!(!bob.forget_fallback_key());
}

#[test]
fn one_time_keys_are_listed_until_published() {
    let mut account = OlmAccount::new();
    assert_eq!(account.max_number_of_one_time_keys(), 50);
    account.generate_one_time_keys(5);
    let keys = account.one_time_keys();
    assert_eq!(keys.len(), 5);
    let ids: HashSet<_> = keys.iter().map(|key| key.key_id.as_str()).collect();
    assert_eq!(ids.len(), 5);

    account.mark_keys_as_published();
    assert!(account.one_time_keys().is_empty());
}

#[test]
fn a_signed_key_verifies_and_a_changed_one_does_not() {
    let account = OlmAccount::new();
    let signing_key = account.identity_keys().ed25519;
    let payload = r#"{"deviceId":"d","key":"k","keyId":"i"}"#.to_owned();
    let signature = account.sign(payload.clone());

    assert!(verify_signature(
        signing_key.clone(),
        payload.clone(),
        signature.clone()
    ));
    assert!(!verify_signature(
        signing_key.clone(),
        payload.replace('k', "K"),
        signature.clone()
    ));
    assert!(!verify_signature(
        OlmAccount::new().identity_keys().ed25519,
        payload.clone(),
        signature
    ));
    assert!(!verify_signature(
        signing_key,
        payload,
        "not a signature".into()
    ));
}

#[test]
fn pickles_reload_and_the_conversation_continues() {
    let (alice, mut bob, mut alice_session) = alice_and_bob();
    let first = alice_session.encrypt("before pickling".into()).unwrap();

    let alice = OlmAccount::from_pickle(alice.pickle(pickle_key()).unwrap(), pickle_key()).unwrap();
    let mut alice_session =
        OlmSession::from_pickle(alice_session.pickle(pickle_key()).unwrap(), pickle_key()).unwrap();

    let (bob_session, plaintext) = bob
        .create_inbound_session(alice.identity_keys().curve25519, first.ciphertext)
        .unwrap();
    assert_eq!(plaintext, "before pickling");
    let mut bob_session =
        OlmSession::from_pickle(bob_session.pickle(pickle_key()).unwrap(), pickle_key()).unwrap();
    let reply = bob_session.encrypt("after pickling".into()).unwrap();
    assert_eq!(
        alice_session
            .decrypt(reply.message_type, reply.ciphertext)
            .unwrap(),
        "after pickling"
    );
}

#[test]
fn a_pickle_opens_only_with_its_own_32_byte_key() {
    let account = OlmAccount::new();
    let pickle = account.pickle(pickle_key()).unwrap();
    let mut other_key = pickle_key();
    other_key[0] ^= 1;

    assert_eq!(
        OlmAccount::from_pickle(pickle.clone(), other_key).err(),
        Some(OpenVodozemacError::Pickle)
    );
    assert_eq!(
        OlmAccount::from_pickle(pickle, vec![7; 31]).err(),
        Some(OpenVodozemacError::PickleKeyLength)
    );
    assert_eq!(
        account.pickle(vec![7; 33]).err(),
        Some(OpenVodozemacError::PickleKeyLength)
    );
}

#[test]
fn bad_input_is_an_error_and_a_failed_decrypt_changes_nothing() {
    let (alice, mut bob, mut alice_session) = alice_and_bob();
    assert_eq!(
        alice
            .create_outbound_session("not a key".into(), "nor this".into())
            .err(),
        Some(OpenVodozemacError::Key)
    );

    let message = alice_session.encrypt("intact".into()).unwrap();
    let (mut bob_session, _) = bob
        .create_inbound_session(alice.identity_keys().curve25519, message.ciphertext.clone())
        .unwrap();
    let reply = bob_session.encrypt("reply".into()).unwrap();

    assert_eq!(
        alice_session.decrypt(2, reply.ciphertext.clone()).err(),
        Some(OpenVodozemacError::Message)
    );
    assert_eq!(
        alice_session.decrypt(1, "%%%".into()).err(),
        Some(OpenVodozemacError::Message)
    );
    let mut tampered = reply.ciphertext.clone().into_bytes();
    let last = tampered.len() - 2;
    tampered[last] = if tampered[last] == b'A' { b'B' } else { b'A' };
    assert_eq!(
        alice_session
            .decrypt(1, String::from_utf8(tampered).unwrap())
            .err(),
        Some(OpenVodozemacError::Decryption)
    );
    assert_eq!(
        alice_session
            .decrypt(reply.message_type, reply.ciphertext)
            .unwrap(),
        "reply"
    );
}

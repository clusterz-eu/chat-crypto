//! State pickled by vodozemac 0.10, the version older Dart bindings wrap,
//! opens here and the conversation continues in both directions.
#![cfg(not(target_family = "wasm"))]

use open_vodozemac::olm::{OlmAccount, OlmSession, verify_signature};
use vodozemac_0_10::olm::{Account, OlmMessage, SessionConfig};

const KEY: [u8; 32] = [42; 32];

/// A message as the old bindings carried it: its type and unpadded base64.
fn parts(message: &OlmMessage) -> (u32, String) {
    let (message_type, bytes) = message.to_parts();
    (message_type as u32, vodozemac_0_10::base64_encode(bytes))
}

#[test]
fn accounts_and_sessions_pickled_by_vodozemac_0_10_carry_on() {
    // Everything up to the pickles runs on vodozemac 0.10.
    let alice = Account::new();
    let mut bob = Account::new();
    bob.generate_one_time_keys(2);
    let mut one_time_keys: Vec<_> = bob.one_time_keys().into_iter().collect();
    one_time_keys.sort_by_key(|(key_id, _)| *key_id);
    bob.mark_keys_as_published();
    let (alice_identity, bob_identity) = (alice.identity_keys(), bob.identity_keys());

    let mut alice_session = alice
        .create_outbound_session(
            SessionConfig::version_1(),
            bob_identity.curve25519,
            one_time_keys[0].1,
        )
        .unwrap();
    let OlmMessage::PreKey(first) = alice_session.encrypt("first").unwrap() else {
        panic!("a new session sends a pre-key message");
    };
    let mut bob_session = bob
        .create_inbound_session(
            SessionConfig::version_1(),
            alice_identity.curve25519,
            &first,
        )
        .unwrap()
        .session;
    let reply = bob_session.encrypt("reply").unwrap();
    alice_session.decrypt(&reply).unwrap();
    // Sent before the pickles are taken, opened after.
    let in_flight = parts(&alice_session.encrypt("in flight").unwrap());

    let alice_pickle = alice.pickle().encrypt(&KEY);
    let bob_pickle = bob.pickle().encrypt(&KEY);
    let alice_session_pickle = alice_session.pickle().encrypt(&KEY);
    let bob_session_pickle = bob_session.pickle().encrypt(&KEY);

    // From here on, this crate on the current vodozemac.
    let alice = OlmAccount::from_pickle(alice_pickle, KEY.to_vec()).unwrap();
    let mut bob = OlmAccount::from_pickle(bob_pickle, KEY.to_vec()).unwrap();
    let mut alice_session = OlmSession::from_pickle(alice_session_pickle, KEY.to_vec()).unwrap();
    let mut bob_session = OlmSession::from_pickle(bob_session_pickle, KEY.to_vec()).unwrap();

    assert_eq!(
        alice.identity_keys().curve25519,
        alice_identity.curve25519.to_base64()
    );
    assert_eq!(
        alice.identity_keys().ed25519,
        alice_identity.ed25519.to_base64()
    );
    // The reloaded account signs with the secret behind its old public key.
    let signature = alice.sign("check".into());
    assert!(verify_signature(
        alice_identity.ed25519.to_base64(),
        "check".into(),
        signature
    ));
    assert_eq!(bob_session.session_id(), alice_session.session_id());

    assert_eq!(
        bob_session.decrypt(in_flight.0, in_flight.1).unwrap(),
        "in flight"
    );
    let answer = bob_session.encrypt("answer".into()).unwrap();
    assert_eq!(
        alice_session
            .decrypt(answer.message_type, answer.ciphertext)
            .unwrap(),
        "answer"
    );

    // Bob's second one-time key, made by 0.10 and already published, still
    // opens a session with a new device.
    let carol = OlmAccount::new();
    let mut carol_session = carol
        .create_outbound_session(
            bob.identity_keys().curve25519,
            one_time_keys[1].1.to_base64(),
        )
        .unwrap();
    let hello = carol_session
        .encrypt("hello from a new device".into())
        .unwrap();
    let (_, plaintext) = bob
        .create_inbound_session(carol.identity_keys().curve25519, hello.ciphertext)
        .unwrap();
    assert_eq!(plaintext, "hello from a new device");
}

//! Prints test vectors as JSON: Olm state and messages made by this Rust build,
//! which the Dart, Swift and WebAssembly tests must open. The keys are new on
//! every run and protect nothing.

use open_vodozemac::olm::OlmAccount;
use serde_json::json;

const PRE_KEY_PLAINTEXT: &str = r#"{"call":"c-1","key":"q83vEjRWeJA","from":"Zoë"}"#;
const REPLY_PLAINTEXT: &str = "Answered on the second ring ☎";
const SIGNED_MESSAGE: &str = r#"{"deviceId":"d-1","key":"k","keyId":"AAAAAQ"}"#;

fn main() {
    let pickle_key: Vec<u8> = (0..32).collect();

    let alice = OlmAccount::new();
    let mut bob = OlmAccount::new();
    bob.generate_one_time_keys(1);
    let one_time_key = bob.one_time_keys().remove(0);
    bob.mark_keys_as_published();
    let (alice_keys, bob_keys) = (alice.identity_keys(), bob.identity_keys());

    let mut alice_session = alice
        .create_outbound_session(bob_keys.curve25519.clone(), one_time_key.key)
        .expect("Bob's keys parse");
    let pre_key = alice_session
        .encrypt(PRE_KEY_PLAINTEXT.into())
        .expect("encrypts");
    // Bob's account as it was before the message arrived: each binding opens
    // the pre-key message from this pickle.
    let bob_account_pickle = bob.pickle(pickle_key.clone()).expect("32-byte key");

    let (mut bob_session, _) = bob
        .create_inbound_session(alice_keys.curve25519.clone(), pre_key.ciphertext.clone())
        .expect("the pre-key message opens");
    let reply = bob_session
        .encrypt(REPLY_PLAINTEXT.into())
        .expect("encrypts");

    let vectors = json!({
        "pickleKey": pickle_key,
        "alice": {
            "curve25519": alice_keys.curve25519,
            "ed25519": alice_keys.ed25519,
            "sessionPickle": alice_session.pickle(pickle_key.clone()).expect("32-byte key"),
        },
        "bob": {
            "curve25519": bob_keys.curve25519,
            "ed25519": bob_keys.ed25519,
            "accountPickle": bob_account_pickle,
        },
        "preKeyMessage": {
            "messageType": pre_key.message_type,
            "ciphertext": pre_key.ciphertext,
            "plaintext": PRE_KEY_PLAINTEXT,
        },
        "reply": {
            "messageType": reply.message_type,
            "ciphertext": reply.ciphertext,
            "plaintext": REPLY_PLAINTEXT,
        },
        "signature": {
            "signingKey": alice_keys.ed25519,
            "message": SIGNED_MESSAGE,
            "signature": alice.sign(SIGNED_MESSAGE.into()),
        },
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&vectors).expect("serialises")
    );
}

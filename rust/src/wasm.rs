//! The WebAssembly binding: the Olm API as JavaScript classes. Errors are
//! thrown as `Error`s whose message names what failed.
//!
//! The Rust names carry a `Js` prefix so flutter_rust_bridge, which reads the
//! whole crate, never mistakes them for the Dart API's types; JavaScript sees
//! the plain names.

// wasm-bindgen turns `new` into the JavaScript constructor.
#![allow(clippy::new_without_default)]

use wasm_bindgen::prelude::*;

use crate::olm;

fn thrown(error: olm::OpenVodozemacError) -> JsError {
    JsError::new(&error.to_string())
}

/// A device's two public identity keys, as unpadded base64.
#[wasm_bindgen(js_name = IdentityKeys)]
pub struct JsIdentityKeys(olm::IdentityKeys);

#[wasm_bindgen(js_class = IdentityKeys)]
impl JsIdentityKeys {
    /// The Curve25519 key that sessions with this device are made from.
    #[wasm_bindgen(getter)]
    pub fn curve25519(&self) -> String {
        self.0.curve25519.clone()
    }

    /// The Ed25519 key that signs this device's one-time and fallback keys.
    #[wasm_bindgen(getter)]
    pub fn ed25519(&self) -> String {
        self.0.ed25519.clone()
    }
}

/// A one-time or fallback key, with the id the account gave it.
#[wasm_bindgen(js_name = OneTimeKey)]
pub struct JsOneTimeKey(olm::OneTimeKey);

#[wasm_bindgen(js_class = OneTimeKey)]
impl JsOneTimeKey {
    #[wasm_bindgen(getter = keyId)]
    pub fn key_id(&self) -> String {
        self.0.key_id.clone()
    }

    /// The public Curve25519 key.
    #[wasm_bindgen(getter)]
    pub fn key(&self) -> String {
        self.0.key.clone()
    }
}

/// An encrypted Olm message: type 0 is a pre-key message, type 1 continues a
/// session.
#[wasm_bindgen(js_name = OlmMessage)]
pub struct JsOlmMessage(olm::OlmMessage);

#[wasm_bindgen(js_class = OlmMessage)]
impl JsOlmMessage {
    #[wasm_bindgen(getter = messageType)]
    pub fn message_type(&self) -> u32 {
        self.0.message_type
    }

    #[wasm_bindgen(getter)]
    pub fn ciphertext(&self) -> String {
        self.0.ciphertext.clone()
    }
}

/// The session a pre-key message started, and that message's plaintext.
#[wasm_bindgen(js_name = InboundSession)]
pub struct JsInboundSession {
    session: Option<olm::OlmSession>,
    plaintext: String,
}

#[wasm_bindgen(js_class = InboundSession)]
impl JsInboundSession {
    #[wasm_bindgen(getter)]
    pub fn plaintext(&self) -> String {
        self.plaintext.clone()
    }

    /// Takes the new session. It can be taken once; a second call throws.
    #[wasm_bindgen(js_name = takeSession)]
    pub fn take_session(&mut self) -> Result<JsOlmSession, JsError> {
        self.session
            .take()
            .map(JsOlmSession)
            .ok_or_else(|| JsError::new("the session was already taken"))
    }
}

/// One device's Olm account.
#[wasm_bindgen(js_name = OlmAccount)]
pub struct JsOlmAccount(olm::OlmAccount);

#[wasm_bindgen(js_class = OlmAccount)]
impl JsOlmAccount {
    /// Creates an account with new identity keys.
    #[wasm_bindgen(constructor)]
    pub fn new() -> JsOlmAccount {
        JsOlmAccount(olm::OlmAccount::new())
    }

    /// Opens an account pickled under the same 32-byte key.
    #[wasm_bindgen(js_name = fromPickle)]
    pub fn from_pickle(pickle: String, pickle_key: Vec<u8>) -> Result<JsOlmAccount, JsError> {
        olm::OlmAccount::from_pickle(pickle, pickle_key)
            .map(JsOlmAccount)
            .map_err(thrown)
    }

    /// The account encrypted under a 32-byte key, for storage.
    pub fn pickle(&self, pickle_key: Vec<u8>) -> Result<String, JsError> {
        self.0.pickle(pickle_key).map_err(thrown)
    }

    #[wasm_bindgen(js_name = identityKeys)]
    pub fn identity_keys(&self) -> JsIdentityKeys {
        JsIdentityKeys(self.0.identity_keys())
    }

    /// Signs `message` with the account's Ed25519 key.
    pub fn sign(&self, message: String) -> String {
        self.0.sign(message)
    }

    /// The most one-time keys a device should keep published at once.
    #[wasm_bindgen(js_name = maxNumberOfOneTimeKeys)]
    pub fn max_number_of_one_time_keys(&self) -> u32 {
        self.0.max_number_of_one_time_keys()
    }

    #[wasm_bindgen(js_name = generateOneTimeKeys)]
    pub fn generate_one_time_keys(&mut self, count: u32) {
        self.0.generate_one_time_keys(count);
    }

    /// The one-time keys not yet marked as published, oldest first.
    #[wasm_bindgen(js_name = oneTimeKeys)]
    pub fn one_time_keys(&self) -> Vec<JsOneTimeKey> {
        self.0
            .one_time_keys()
            .into_iter()
            .map(JsOneTimeKey)
            .collect()
    }

    #[wasm_bindgen(js_name = generateFallbackKey)]
    pub fn generate_fallback_key(&mut self) {
        self.0.generate_fallback_key();
    }

    /// The fallback key, if it is not yet marked as published.
    #[wasm_bindgen(js_name = fallbackKey)]
    pub fn fallback_key(&self) -> Option<JsOneTimeKey> {
        self.0.fallback_key().map(JsOneTimeKey)
    }

    /// Forgets the previous fallback key. Returns whether there was one.
    #[wasm_bindgen(js_name = forgetFallbackKey)]
    pub fn forget_fallback_key(&mut self) -> bool {
        self.0.forget_fallback_key()
    }

    /// Marks every current one-time key and the fallback key as published.
    #[wasm_bindgen(js_name = markKeysAsPublished)]
    pub fn mark_keys_as_published(&mut self) {
        self.0.mark_keys_as_published();
    }

    /// Starts a session with another device from its identity key and one of
    /// its one-time or fallback keys.
    #[wasm_bindgen(js_name = createOutboundSession)]
    pub fn create_outbound_session(
        &self,
        identity_key: String,
        one_time_key: String,
    ) -> Result<JsOlmSession, JsError> {
        self.0
            .create_outbound_session(identity_key, one_time_key)
            .map(JsOlmSession)
            .map_err(thrown)
    }

    /// Opens a pre-key message, creating the session it started. The one-time
    /// key it used is removed, so pickle the account again afterwards.
    #[wasm_bindgen(js_name = createInboundSession)]
    pub fn create_inbound_session(
        &mut self,
        identity_key: String,
        pre_key_message: String,
    ) -> Result<JsInboundSession, JsError> {
        let (session, plaintext) = self
            .0
            .create_inbound_session(identity_key, pre_key_message)
            .map_err(thrown)?;
        Ok(JsInboundSession {
            session: Some(session),
            plaintext,
        })
    }
}

/// An Olm session with one other device.
#[wasm_bindgen(js_name = OlmSession)]
pub struct JsOlmSession(olm::OlmSession);

#[wasm_bindgen(js_class = OlmSession)]
impl JsOlmSession {
    /// Opens a session pickled under the same 32-byte key.
    #[wasm_bindgen(js_name = fromPickle)]
    pub fn from_pickle(pickle: String, pickle_key: Vec<u8>) -> Result<JsOlmSession, JsError> {
        olm::OlmSession::from_pickle(pickle, pickle_key)
            .map(JsOlmSession)
            .map_err(thrown)
    }

    /// The session encrypted under a 32-byte key, for storage.
    pub fn pickle(&self, pickle_key: Vec<u8>) -> Result<String, JsError> {
        self.0.pickle(pickle_key).map_err(thrown)
    }

    /// The session's id, the same on both devices.
    #[wasm_bindgen(js_name = sessionId)]
    pub fn session_id(&self) -> String {
        self.0.session_id()
    }

    /// Whether this session has decrypted a message from the other device.
    #[wasm_bindgen(js_name = hasReceivedMessage)]
    pub fn has_received_message(&self) -> bool {
        self.0.has_received_message()
    }

    pub fn encrypt(&mut self, plaintext: String) -> Result<JsOlmMessage, JsError> {
        self.0.encrypt(plaintext).map(JsOlmMessage).map_err(thrown)
    }

    /// Decrypts a message from the other device. A message that fails to
    /// decrypt leaves the session unchanged.
    pub fn decrypt(&mut self, message_type: u32, ciphertext: String) -> Result<String, JsError> {
        self.0.decrypt(message_type, ciphertext).map_err(thrown)
    }
}

/// Whether `signature` is the Ed25519 signature of `signingKey` over
/// `message`. A key or signature that does not parse gives false.
#[wasm_bindgen(js_name = verifySignature)]
pub fn verify_signature(signing_key: String, message: String, signature: String) -> bool {
    olm::verify_signature(signing_key, message, signature)
}

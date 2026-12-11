//! The Olm API every binding exposes. Each call passes straight through to
//! vodozemac's `Account` and `Session`; nothing here encrypts, signs or derives
//! a key itself.
//!
//! Keys, signatures and ciphertexts are unpadded base64, as vodozemac and
//! Matrix write them. Pickles are vodozemac's own encrypted pickles under a
//! 32-byte key, so state pickled by other vodozemac bindings opens here.
//!
//! flutter_rust_bridge reads this module to generate the Dart API, so every
//! public item uses types it can carry, and the doc comments become the Dart
//! documentation.

use vodozemac::olm::{
    Account, AccountPickle, OlmMessage as VodozemacMessage, PreKeyMessage, Session, SessionConfig,
    SessionPickle,
};
use vodozemac::{Curve25519PublicKey, Ed25519PublicKey, Ed25519Signature};

/// What failed. The text names the failure and never holds key material or
/// message content, so it is safe to log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum OpenVodozemacError {
    #[error("the pickle key is not 32 bytes")]
    PickleKeyLength,
    #[error("the pickle does not open with this key")]
    Pickle,
    #[error("a key is not a valid public key in unpadded base64")]
    Key,
    #[error("the message type or ciphertext does not parse")]
    Message,
    #[error("this session cannot decrypt the message")]
    Decryption,
    #[error("no session can be created from these keys or this message")]
    SessionCreation,
    #[error("the decrypted message is not UTF-8 text")]
    Utf8,
    #[error("this session cannot encrypt")]
    Encryption,
}

/// A device's two public identity keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentityKeys {
    /// The Curve25519 key that sessions with this device are made from.
    pub curve25519: String,
    /// The Ed25519 key that signs this device's one-time and fallback keys.
    pub ed25519: String,
}

/// A one-time or fallback key, with the id the account gave it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OneTimeKey {
    pub key_id: String,
    /// The public Curve25519 key.
    pub key: String,
}

/// An encrypted Olm message. Type 0 is a pre-key message, which can start a
/// session on the receiving device; type 1 continues an established session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OlmMessage {
    pub message_type: u32,
    pub ciphertext: String,
}

/// One device's Olm account: its identity keys and its one-time and fallback
/// keys.
pub struct OlmAccount {
    inner: Account,
}

// flutter_rust_bridge turns `new` into the Dart constructor; a Default impl
// would add nothing callable.
#[allow(clippy::new_without_default)]
impl OlmAccount {
    /// Creates an account with new identity keys.
    pub fn new() -> Self {
        Self {
            inner: Account::new(),
        }
    }

    /// Opens an account pickled under the same 32-byte key.
    pub fn from_pickle(pickle: String, pickle_key: Vec<u8>) -> Result<Self, OpenVodozemacError> {
        let pickle = AccountPickle::from_encrypted(&pickle, pickle_key_array(&pickle_key)?)
            .map_err(|_| OpenVodozemacError::Pickle)?;
        Ok(Self {
            inner: Account::from_pickle(pickle),
        })
    }

    /// The account encrypted under a 32-byte key, for storage.
    pub fn pickle(&self, pickle_key: Vec<u8>) -> Result<String, OpenVodozemacError> {
        Ok(self.inner.pickle().encrypt(pickle_key_array(&pickle_key)?))
    }

    pub fn identity_keys(&self) -> IdentityKeys {
        let keys = self.inner.identity_keys();
        IdentityKeys {
            curve25519: keys.curve25519.to_base64(),
            ed25519: keys.ed25519.to_base64(),
        }
    }

    /// Signs `message` with the account's Ed25519 key.
    pub fn sign(&self, message: String) -> String {
        self.inner.sign(message.as_bytes()).to_base64()
    }

    /// The most one-time keys a device should keep published at once.
    pub fn max_number_of_one_time_keys(&self) -> u32 {
        self.inner.max_number_of_one_time_keys() as u32
    }

    /// Generates `count` one-time keys. The account holds a limited number and
    /// drops the oldest to make room.
    pub fn generate_one_time_keys(&mut self, count: u32) {
        self.inner.generate_one_time_keys(count as usize);
    }

    /// The one-time keys not yet marked as published, oldest first.
    pub fn one_time_keys(&self) -> Vec<OneTimeKey> {
        let mut keys: Vec<_> = self.inner.one_time_keys().into_iter().collect();
        keys.sort_by_key(|(key_id, _)| *key_id);
        keys.into_iter()
            .map(|(key_id, key)| OneTimeKey {
                key_id: key_id.to_base64(),
                key: key.to_base64(),
            })
            .collect()
    }

    /// Generates a fallback key, used when another device finds no one-time
    /// key left. The account keeps the previous one until it is forgotten.
    pub fn generate_fallback_key(&mut self) {
        self.inner.generate_fallback_key();
    }

    /// The fallback key, if it is not yet marked as published.
    pub fn fallback_key(&self) -> Option<OneTimeKey> {
        self.inner
            .fallback_key()
            .into_iter()
            .next()
            .map(|(key_id, key)| OneTimeKey {
                key_id: key_id.to_base64(),
                key: key.to_base64(),
            })
    }

    /// Forgets the previous fallback key. Returns whether there was one.
    pub fn forget_fallback_key(&mut self) -> bool {
        self.inner.forget_fallback_key()
    }

    /// Marks every current one-time key and the fallback key as published.
    pub fn mark_keys_as_published(&mut self) {
        self.inner.mark_keys_as_published();
    }

    /// Starts a session with another device from its identity key and one of
    /// its one-time or fallback keys. Messages it encrypts are pre-key
    /// messages until the other device replies.
    pub fn create_outbound_session(
        &self,
        identity_key: String,
        one_time_key: String,
    ) -> Result<OlmSession, OpenVodozemacError> {
        let session = self
            .inner
            .create_outbound_session(
                SessionConfig::version_1(),
                curve25519_key(&identity_key)?,
                curve25519_key(&one_time_key)?,
            )
            .map_err(|_| OpenVodozemacError::SessionCreation)?;
        Ok(OlmSession { inner: session })
    }

    /// Opens a pre-key message from the device whose identity key is given.
    /// Returns the session the message started and the message's plaintext.
    /// The one-time key the message used is removed from the account, so
    /// pickle the account again afterwards.
    pub fn create_inbound_session(
        &mut self,
        identity_key: String,
        pre_key_message: String,
    ) -> Result<(OlmSession, String), OpenVodozemacError> {
        let message = PreKeyMessage::from_base64(&pre_key_message)
            .map_err(|_| OpenVodozemacError::Message)?;
        let created = self
            .inner
            .create_inbound_session(
                SessionConfig::version_1(),
                curve25519_key(&identity_key)?,
                &message,
            )
            .map_err(|_| OpenVodozemacError::SessionCreation)?;
        let plaintext =
            String::from_utf8(created.plaintext).map_err(|_| OpenVodozemacError::Utf8)?;
        Ok((
            OlmSession {
                inner: created.session,
            },
            plaintext,
        ))
    }
}

/// An Olm session with one other device.
pub struct OlmSession {
    inner: Session,
}

impl OlmSession {
    /// Opens a session pickled under the same 32-byte key.
    pub fn from_pickle(pickle: String, pickle_key: Vec<u8>) -> Result<Self, OpenVodozemacError> {
        let pickle = SessionPickle::from_encrypted(&pickle, pickle_key_array(&pickle_key)?)
            .map_err(|_| OpenVodozemacError::Pickle)?;
        Ok(Self {
            inner: Session::from_pickle(pickle),
        })
    }

    /// The session encrypted under a 32-byte key, for storage.
    pub fn pickle(&self, pickle_key: Vec<u8>) -> Result<String, OpenVodozemacError> {
        Ok(self.inner.pickle().encrypt(pickle_key_array(&pickle_key)?))
    }

    /// The session's id, the same on both devices.
    pub fn session_id(&self) -> String {
        self.inner.session_id()
    }

    /// Whether this session has decrypted a message from the other device.
    pub fn has_received_message(&self) -> bool {
        self.inner.has_received_message()
    }

    pub fn encrypt(&mut self, plaintext: String) -> Result<OlmMessage, OpenVodozemacError> {
        let message = self
            .inner
            .encrypt(plaintext.as_bytes())
            .map_err(|_| OpenVodozemacError::Encryption)?;
        let (message_type, ciphertext) = message.to_parts();
        Ok(OlmMessage {
            message_type: message_type as u32,
            ciphertext: vodozemac::base64_encode(ciphertext),
        })
    }

    /// Decrypts a message from the other device. A message that fails to
    /// decrypt leaves the session unchanged.
    pub fn decrypt(
        &mut self,
        message_type: u32,
        ciphertext: String,
    ) -> Result<String, OpenVodozemacError> {
        let bytes =
            vodozemac::base64_decode(&ciphertext).map_err(|_| OpenVodozemacError::Message)?;
        let message = VodozemacMessage::from_parts(message_type as usize, &bytes)
            .map_err(|_| OpenVodozemacError::Message)?;
        let plaintext = self
            .inner
            .decrypt(&message)
            .map_err(|_| OpenVodozemacError::Decryption)?;
        String::from_utf8(plaintext).map_err(|_| OpenVodozemacError::Utf8)
    }
}

/// Whether `signature` is the Ed25519 signature of `signing_key` over
/// `message`. A key or signature that does not parse gives false.
pub fn verify_signature(signing_key: String, message: String, signature: String) -> bool {
    let (Ok(key), Ok(signature)) = (
        Ed25519PublicKey::from_base64(&signing_key),
        Ed25519Signature::from_base64(&signature),
    ) else {
        return false;
    };
    key.verify(message.as_bytes(), &signature).is_ok()
}

fn pickle_key_array(pickle_key: &[u8]) -> Result<&[u8; 32], OpenVodozemacError> {
    pickle_key
        .try_into()
        .map_err(|_| OpenVodozemacError::PickleKeyLength)
}

fn curve25519_key(key: &str) -> Result<Curve25519PublicKey, OpenVodozemacError> {
    Curve25519PublicKey::from_base64(key).map_err(|_| OpenVodozemacError::Key)
}

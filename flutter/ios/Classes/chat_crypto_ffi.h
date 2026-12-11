// The C functions behind ChatCrypto.swift. Text crosses as UTF-8 bytes with a
// length; everything returned is owned by chat-crypto and freed with
// chat_crypto_bytes_free.
//
// Status codes: 0 success; 1 the pickle key is not 32 bytes; 2 the pickle
// does not open with this key; 3 a key does not parse; 4 the message does not
// parse; 5 the session cannot decrypt the message; 6 no session can be
// created from these keys or this message; 7 the plaintext is not UTF-8;
// 8 the session cannot encrypt; 100 an invalid argument; 101 an internal
// failure.

#ifndef CHAT_CRYPTO_FFI_H
#define CHAT_CRYPTO_FFI_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct ChatCryptoBytes {
  uint8_t *data;
  size_t len;
} ChatCryptoBytes;

// Frees bytes chat-crypto returned. Empty bytes are ignored.
void chat_crypto_bytes_free(ChatCryptoBytes bytes);

// Decrypts an Olm message with a pickled session. On success `plaintext`
// holds the message and `session_pickle_out` the session after decrypting.
int32_t chat_crypto_session_decrypt(const uint8_t *session_pickle, size_t session_pickle_len,
                                    const uint8_t *pickle_key, size_t pickle_key_len,
                                    uint32_t message_type,
                                    const uint8_t *ciphertext, size_t ciphertext_len,
                                    ChatCryptoBytes *plaintext,
                                    ChatCryptoBytes *session_pickle_out);

// Opens a pre-key message with a pickled account. On success `plaintext`
// holds the message, `session_pickle_out` the new session and
// `account_pickle_out` the account without the one-time key the message used.
int32_t chat_crypto_account_create_inbound_session(
    const uint8_t *account_pickle, size_t account_pickle_len,
    const uint8_t *pickle_key, size_t pickle_key_len,
    const uint8_t *identity_key, size_t identity_key_len,
    const uint8_t *pre_key_message, size_t pre_key_message_len,
    ChatCryptoBytes *plaintext,
    ChatCryptoBytes *session_pickle_out,
    ChatCryptoBytes *account_pickle_out);

#ifdef __cplusplus
}
#endif

#endif

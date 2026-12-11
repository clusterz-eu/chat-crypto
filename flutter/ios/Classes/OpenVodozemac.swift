import Foundation

/// Opens Olm messages in Swift, for an iOS PushKit handler that must decrypt
/// before the Flutter engine has started. It takes the pickles and the
/// pickle key the Dart side stores, and keeps nothing between calls.
public enum OpenVodozemac {
    /// A message opened with an existing session.
    public struct Decrypted {
        public let plaintext: String
        /// The session after decrypting, pickled under the same key.
        public let sessionPickle: String
    }

    /// A pre-key message, and the session it started.
    public struct Inbound {
        public let plaintext: String
        /// The new session, pickled under the same key.
        public let sessionPickle: String
        /// The account without the one-time key the message used.
        public let accountPickle: String
    }

    /// Decrypts a message with a pickled session.
    public static func decrypt(
        sessionPickle: String, pickleKey: Data, messageType: Int, ciphertext: String
    ) throws -> Decrypted {
        guard let messageType = UInt32(exactly: messageType) else {
            throw OpenVodozemacError.message
        }
        var plaintext = OpenVodozemacBytes()
        var session = OpenVodozemacBytes()
        let status = withBytes(sessionPickle) { pickle in
            withBytes(pickleKey) { key in
                withBytes(ciphertext) { message in
                    open_vodozemac_session_decrypt(
                        pickle.baseAddress, pickle.count, key.baseAddress, key.count,
                        messageType, message.baseAddress, message.count,
                        &plaintext, &session)
                }
            }
        }
        let texts = try collect(status, [plaintext, session])
        return Decrypted(plaintext: texts[0], sessionPickle: texts[1])
    }

    /// Opens a pre-key message from the device whose Curve25519 identity key
    /// is given, creating the session it started.
    public static func createInboundSession(
        accountPickle: String, pickleKey: Data, identityKey: String, preKeyMessage: String
    ) throws -> Inbound {
        var plaintext = OpenVodozemacBytes()
        var session = OpenVodozemacBytes()
        var account = OpenVodozemacBytes()
        let status = withBytes(accountPickle) { pickle in
            withBytes(pickleKey) { key in
                withBytes(identityKey) { identity in
                    withBytes(preKeyMessage) { message in
                        open_vodozemac_account_create_inbound_session(
                            pickle.baseAddress, pickle.count, key.baseAddress, key.count,
                            identity.baseAddress, identity.count,
                            message.baseAddress, message.count,
                            &plaintext, &session, &account)
                    }
                }
            }
        }
        let texts = try collect(status, [plaintext, session, account])
        return Inbound(plaintext: texts[0], sessionPickle: texts[1], accountPickle: texts[2])
    }

    private static func withBytes<R>(
        _ text: String, _ body: (UnsafeBufferPointer<UInt8>) -> R
    ) -> R {
        Array(text.utf8).withUnsafeBufferPointer(body)
    }

    private static func withBytes<R>(
        _ data: Data, _ body: (UnsafeBufferPointer<UInt8>) -> R
    ) -> R {
        data.withUnsafeBytes { body($0.bindMemory(to: UInt8.self)) }
    }

    /// Frees what the C side returned, as text if the call succeeded.
    private static func collect(_ status: Int32, _ outputs: [OpenVodozemacBytes]) throws -> [String] {
        defer { outputs.forEach(open_vodozemac_bytes_free) }
        guard status == 0 else {
            throw OpenVodozemacError(rawValue: status) ?? .internalFailure
        }
        return outputs.map { bytes in
            String(decoding: UnsafeBufferPointer(start: bytes.data, count: bytes.len), as: UTF8.self)
        }
    }
}

/// What failed, as the Rust library reports it. None of it carries key
/// material or message content.
public enum OpenVodozemacError: Int32, Error {
    case pickleKeyLength = 1
    case pickle = 2
    case key = 3
    case message = 4
    case decryption = 5
    case sessionCreation = 6
    case utf8 = 7
    case encryption = 8
    case invalidArgument = 100
    case internalFailure = 101
}

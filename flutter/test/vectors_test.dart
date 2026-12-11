import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:chat_crypto/chat_crypto.dart';
import 'package:flutter_test/flutter_test.dart';

/// Opens state and messages made by the Rust build. CHAT_CRYPTO_VECTORS names
/// the output of `cargo run --example vectors`.
void main() {
  final path = Platform.environment['CHAT_CRYPTO_VECTORS'];

  setUpAll(ChatCrypto.init);

  test(
    'opens what the Rust build made',
    () {
      final vectors = jsonDecode(File(path!).readAsStringSync()) as Map;
      final pickleKey = Uint8List.fromList(
        (vectors['pickleKey'] as List).cast<int>(),
      );

      final bob = OlmAccount.fromPickle(
        pickle: vectors['bob']['accountPickle'] as String,
        pickleKey: pickleKey,
      );
      final (_, plaintext) = bob.createInboundSession(
        identityKey: vectors['alice']['curve25519'] as String,
        preKeyMessage: vectors['preKeyMessage']['ciphertext'] as String,
      );
      expect(plaintext, vectors['preKeyMessage']['plaintext']);

      final alice = OlmSession.fromPickle(
        pickle: vectors['alice']['sessionPickle'] as String,
        pickleKey: pickleKey,
      );
      expect(
        alice.decrypt(
          messageType: vectors['reply']['messageType'] as int,
          ciphertext: vectors['reply']['ciphertext'] as String,
        ),
        vectors['reply']['plaintext'],
      );

      final signed = vectors['signature'] as Map;
      expect(
        verifySignature(
          signingKey: signed['signingKey'] as String,
          message: signed['message'] as String,
          signature: signed['signature'] as String,
        ),
        isTrue,
      );
    },
    skip: path == null ? 'CHAT_CRYPTO_VECTORS is not set' : false,
  );
}

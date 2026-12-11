import 'dart:typed_data';

import 'package:open_vodozemac/open_vodozemac.dart';
import 'package:flutter_test/flutter_test.dart';

/// Runs on the host against the library built in ../rust, and on a phone or
/// simulator through example/integration_test against the release binaries.
void main() {
  setUpAll(OpenVodozemac.init);

  final pickleKey = Uint8List.fromList(List.generate(32, (i) => i));

  /// Bob publishes one one-time key and Alice starts a session with it.
  (OlmAccount, OlmAccount, OlmSession) aliceAndBob() {
    final alice = OlmAccount();
    final bob = OlmAccount();
    bob.generateOneTimeKeys(count: 1);
    final oneTimeKey = bob.oneTimeKeys().single;
    bob.markKeysAsPublished();
    final session = alice.createOutboundSession(
      identityKey: bob.identityKeys().curve25519,
      oneTimeKey: oneTimeKey.key,
    );
    return (alice, bob, session);
  }

  test('two accounts exchange messages both ways', () {
    final (alice, bob, aliceSession) = aliceAndBob();

    final first = aliceSession.encrypt(plaintext: 'hello Bob');
    expect(first.messageType, 0);
    final (bobSession, plaintext) = bob.createInboundSession(
      identityKey: alice.identityKeys().curve25519,
      preKeyMessage: first.ciphertext,
    );
    expect(plaintext, 'hello Bob');
    expect(bobSession.sessionId(), aliceSession.sessionId());

    final reply = bobSession.encrypt(plaintext: 'hello Alice, ça va');
    expect(reply.messageType, 1);
    expect(
      aliceSession.decrypt(
        messageType: reply.messageType,
        ciphertext: reply.ciphertext,
      ),
      'hello Alice, ça va',
    );
  });

  test('pickles reload and the conversation carries on', () {
    final (alice, bob, aliceSession) = aliceAndBob();
    final first = aliceSession.encrypt(plaintext: 'before pickling');

    final reloadedBob = OlmAccount.fromPickle(
      pickle: bob.pickle(pickleKey: pickleKey),
      pickleKey: pickleKey,
    );
    final (bobSession, plaintext) = reloadedBob.createInboundSession(
      identityKey: alice.identityKeys().curve25519,
      preKeyMessage: first.ciphertext,
    );
    expect(plaintext, 'before pickling');

    final reloadedAliceSession = OlmSession.fromPickle(
      pickle: aliceSession.pickle(pickleKey: pickleKey),
      pickleKey: pickleKey,
    );
    final reply = bobSession.encrypt(plaintext: 'after pickling');
    expect(
      reloadedAliceSession.decrypt(
        messageType: reply.messageType,
        ciphertext: reply.ciphertext,
      ),
      'after pickling',
    );
  });

  test('a signed key verifies and a changed one does not', () {
    final account = OlmAccount();
    final signingKey = account.identityKeys().ed25519;
    const payload = '{"deviceId":"d","key":"k","keyId":"i"}';
    final signature = account.sign(message: payload);

    expect(
      verifySignature(
        signingKey: signingKey,
        message: payload,
        signature: signature,
      ),
      isTrue,
    );
    expect(
      verifySignature(
        signingKey: signingKey,
        message: '$payload ',
        signature: signature,
      ),
      isFalse,
    );
  });

  test('failures throw OpenVodozemacError', () {
    expect(
      () => OlmAccount.fromPickle(pickle: 'not a pickle', pickleKey: pickleKey),
      throwsA(OpenVodozemacError.pickle),
    );
    expect(
      () => OlmAccount().pickle(pickleKey: Uint8List(31)),
      throwsA(OpenVodozemacError.pickleKeyLength),
    );
  });
}

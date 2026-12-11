// Runs against the packed package installed beside this file, as an app
// would use it. OPEN_VODOZEMAC_VECTORS names the output of
// `cargo run --example vectors`; without it that test is skipped.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';

import {
  initSync,
  OlmAccount,
  OlmSession,
  verifySignature,
} from 'open-vodozemac';

initSync({
  module: await readFile(new URL(import.meta.resolve('open-vodozemac/open_vodozemac_bg.wasm'))),
});

const pickleKey = Uint8Array.from({ length: 32 }, (_, i) => i);

function aliceAndBob() {
  const alice = new OlmAccount();
  const bob = new OlmAccount();
  bob.generateOneTimeKeys(1);
  const [oneTimeKey] = bob.oneTimeKeys();
  bob.markKeysAsPublished();
  const session = alice.createOutboundSession(bob.identityKeys().curve25519, oneTimeKey.key);
  return { alice, bob, session };
}

test('two accounts exchange messages both ways', () => {
  const { alice, bob, session: aliceSession } = aliceAndBob();

  const first = aliceSession.encrypt('hello Bob');
  assert.equal(first.messageType, 0);
  const inbound = bob.createInboundSession(alice.identityKeys().curve25519, first.ciphertext);
  assert.equal(inbound.plaintext, 'hello Bob');
  const bobSession = inbound.takeSession();
  assert.equal(bobSession.sessionId(), aliceSession.sessionId());
  assert.throws(() => inbound.takeSession());

  const reply = bobSession.encrypt('hello Alice, ça va');
  assert.equal(reply.messageType, 1);
  assert.equal(aliceSession.decrypt(reply.messageType, reply.ciphertext), 'hello Alice, ça va');
});

test('pickles reload and the conversation carries on', () => {
  const { alice, bob, session: aliceSession } = aliceAndBob();
  const first = aliceSession.encrypt('before pickling');

  const reloadedBob = OlmAccount.fromPickle(bob.pickle(pickleKey), pickleKey);
  const inbound = reloadedBob.createInboundSession(alice.identityKeys().curve25519, first.ciphertext);
  assert.equal(inbound.plaintext, 'before pickling');

  const reloadedAlice = OlmSession.fromPickle(aliceSession.pickle(pickleKey), pickleKey);
  const reply = inbound.takeSession().encrypt('after pickling');
  assert.equal(reloadedAlice.decrypt(reply.messageType, reply.ciphertext), 'after pickling');
});

test('a signed key verifies and a changed one does not', () => {
  const account = new OlmAccount();
  const payload = '{"deviceId":"d","key":"k","keyId":"i"}';
  const signature = account.sign(payload);
  assert.equal(verifySignature(account.identityKeys().ed25519, payload, signature), true);
  assert.equal(verifySignature(account.identityKeys().ed25519, `${payload} `, signature), false);
});

test('failures throw with a message that names them', () => {
  assert.throws(() => OlmAccount.fromPickle('not a pickle', pickleKey), /pickle does not open/);
  assert.throws(() => new OlmAccount().pickle(new Uint8Array(31)), /not 32 bytes/);
});

const vectorsPath = process.env.OPEN_VODOZEMAC_VECTORS;

test('opens what the Rust build made', { skip: !vectorsPath && 'OPEN_VODOZEMAC_VECTORS is not set' }, async () => {
  const vectors = JSON.parse(await readFile(vectorsPath, 'utf8'));
  const key = Uint8Array.from(vectors.pickleKey);

  const bob = OlmAccount.fromPickle(vectors.bob.accountPickle, key);
  const inbound = bob.createInboundSession(vectors.alice.curve25519, vectors.preKeyMessage.ciphertext);
  assert.equal(inbound.plaintext, vectors.preKeyMessage.plaintext);

  const alice = OlmSession.fromPickle(vectors.alice.sessionPickle, key);
  assert.equal(alice.decrypt(vectors.reply.messageType, vectors.reply.ciphertext), vectors.reply.plaintext);

  const { signingKey, message, signature } = vectors.signature;
  assert.equal(verifySignature(signingKey, message, signature), true);
});

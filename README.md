# open-vodozemac

Apache-2.0 bindings to vodozemac, the Matrix.org Foundation's audited Olm
library, for Flutter, Swift and the web: a permissive alternative to the
AGPL-3.0 Dart bindings. Unofficial; not made or endorsed by the Matrix.org
Foundation.

open-vodozemac binds [vodozemac](https://github.com/matrix-org/vodozemac), the
Rust implementation of Olm. vodozemac has been audited by Least Authority; its
README links the report. open-vodozemac adds no cryptography of its own: every
key, signature, encryption, decryption and pickle comes from vodozemac. The
Rust crate only carries vodozemac's calls to Dart, Swift and JavaScript.

It gives Flutter apps on Android and iOS, Swift code on iOS, and web pages
Olm for end-to-end encryption.

| | Version |
|---|---|
| vodozemac | 0.12.0 |
| flutter_rust_bridge (Dart binding) | 2.13.0 |
| wasm-bindgen (WebAssembly binding) | 0.2.130 |

## What it does

- Accounts: create one, read its Curve25519 and Ed25519 identity keys, sign
  with it, generate one-time keys and a fallback key, mark them as published.
- Sessions: start one from another device's identity key and one-time key,
  or open one from that device's first message (a pre-key message).
- Encrypt and decrypt messages. Type 0 is a pre-key message; type 1
  continues a session.
- Pickle and unpickle accounts and sessions under a 32-byte key. These are
  vodozemac's own encrypted pickles. Pickles made by vodozemac 0.10 load, and
  a test proves it.
- Verify an Ed25519 signature.

Keys, signatures and ciphertexts are unpadded base64, as Matrix writes them.
Errors name what failed and never hold key material or message text.

## Flutter (Android and iOS)

Depend on a release tag:

```yaml
dependencies:
  open_vodozemac:
    git:
      url: https://github.com/clusterz-eu/open-vodozemac.git
      ref: v0.2.0
      path: flutter
```

`pubspec.lock` records the commit the tag points to. When the app is built,
Gradle (Android) and CocoaPods (iOS) download that release's prebuilt
libraries and check them against the SHA-256 checksums committed at the tag,
in `flutter/binaries.sha256`. The build fails if a file does not match. The
app's builder needs no Rust toolchain.

- iOS: keep `use_frameworks!` in the Podfile, which is Flutter's default.
  The package uses CocoaPods; Flutter falls back to CocoaPods for it when
  the app otherwise uses Swift Package Manager.
- Android: arm64-v8a, armeabi-v7a and x86_64, aligned for 16 KB pages.
- Flutter web and desktop are not supported. In the browser, use the
  WebAssembly package below.

```dart
import 'package:open_vodozemac/open_vodozemac.dart';

await OpenVodozemac.init(); // once, before anything else

final account = OlmAccount();
account.generateOneTimeKeys(count: 20);
// Publish account.identityKeys(), and each of account.oneTimeKeys()
// signed with account.sign(message: ...), then:
account.markKeysAsPublished();
final stored = account.pickle(pickleKey: pickleKey); // 32 bytes from the Keychain or Keystore

// To write to another device, from its published keys:
final session = account.createOutboundSession(
  identityKey: theirIdentityKey,
  oneTimeKey: theirOneTimeKey,
);
final message = session.encrypt(plaintext: 'hello');
// Send message.messageType and message.ciphertext.

// The other device opens the first message and replies on the session:
final (inbound, plaintext) = theirAccount.createInboundSession(
  identityKey: account.identityKeys().curve25519,
  preKeyMessage: message.ciphertext,
);
```

Failures are thrown as `OpenVodozemacError` values, such as
`OpenVodozemacError.decryption`.

## Swift (an iOS PushKit handler)

The iOS library also has a Swift entry point, for code that runs before
Flutter has started, such as a PushKit handler that must open a call's
encrypted envelope. It takes the same pickles and pickle key the Dart side
stores. Where they live, for example a Keychain item both sides can read, is
up to the app.

```swift
import open_vodozemac

// A message on an existing session:
let opened = try OpenVodozemac.decrypt(
    sessionPickle: sessionPickle, pickleKey: pickleKey,
    messageType: messageType, ciphertext: ciphertext)
// opened.plaintext, and opened.sessionPickle: the session after decrypting

// A first message from a device with no session yet:
let inbound = try OpenVodozemac.createInboundSession(
    accountPickle: accountPickle, pickleKey: pickleKey,
    identityKey: senderIdentityKey, preKeyMessage: ciphertext)
// inbound.plaintext, inbound.sessionPickle, inbound.accountPickle
```

The Swift entry point stores nothing. If the handler does not save the
pickles it gets back, the Dart side can still open the same message later
from the state it has. Failures are thrown as `OpenVodozemacError`.

## Web (WebAssembly, for example in Next.js)

Depend on the release's package:

```json
{
  "dependencies": {
    "open-vodozemac": "https://github.com/clusterz-eu/open-vodozemac/releases/download/v0.2.0/open-vodozemac-0.2.0.tgz"
  }
}
```

npm records the tarball's integrity hash in `package-lock.json`. No Rust is
needed to build the page.

```js
'use client';

import init, { OlmAccount } from 'open-vodozemac';

await init(); // fetches open_vodozemac_bg.wasm, which the bundler emits

const account = new OlmAccount();
const inbound = account.createInboundSession(senderIdentityKey, ciphertext);
const session = inbound.takeSession();
console.log(inbound.plaintext);
```

The page's Content Security Policy must allow WebAssembly:
`script-src 'self' 'wasm-unsafe-eval'`. Failures are thrown as `Error`s whose
message names what failed.

## Releases

Each release on GitHub has four files:

- `open-vodozemac-android-<version>.zip`: `libopen_vodozemac.so` for each Android ABI.
- `open-vodozemac-ios-<version>.zip`: `OpenVodozemac.xcframework`, static
  libraries for iOS devices and the simulator.
- `open-vodozemac-<version>.tgz`: the WebAssembly package.
- `SHA256SUMS`.

To make a release, set the version in `rust/Cargo.toml`,
`flutter/pubspec.yaml` and `web/package.json`, merge it to `main`, and run the
Release workflow with that version. The workflow builds the files, commits
their checksums to `flutter/binaries.sha256`, tags that commit, and publishes
the release. It then builds a Flutter app for an Android emulator and an iOS
simulator, a Node project and a Next.js page from the release, with Rust's
tools made to fail if called. The round trip runs on the emulator, on the
simulator and in Node, and the Next.js build must emit the WebAssembly
module.

## Working on it

- Rust tests: `cargo test --features swift` in `rust/`.
- After changing `rust/src/olm.rs`, regenerate the Dart binding with
  flutter_rust_bridge_codegen 2.13.0. Run it in `flutter/` with
  `CARGO_MANIFEST_DIR` set to the `rust/` folder, which makes it read the
  sources directly: `CARGO_MANIFEST_DIR=$PWD/../rust flutter_rust_bridge_codegen generate`,
  then `cargo fmt` in `rust/`. CI fails if the committed binding differs.
- Dart tests: `cargo build --release --features dart` in `rust/`, then
  `flutter test` in `flutter/`.
- Release files: `scripts/build-android.sh`, `scripts/build-ios.sh` and
  `scripts/build-web.sh`. Each says what it needs.

## Licence

Apache-2.0. See [LICENSE](LICENSE). vodozemac is Apache-2.0,
flutter_rust_bridge is MIT, and wasm-bindgen is MIT or Apache-2.0.

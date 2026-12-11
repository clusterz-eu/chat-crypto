// Opens, through the Swift entry point, the vectors the Rust build printed
// with `cargo run --example vectors`. Pass that file's path as the argument.
import Foundation

func check(_ passed: Bool, _ what: String) {
    print(passed ? "ok: \(what)" : "FAILED: \(what)")
    if !passed { exit(1) }
}

let path = CommandLine.arguments[1]
let vectors = try JSONSerialization.jsonObject(
    with: Data(contentsOf: URL(fileURLWithPath: path))) as! [String: Any]
let pickleKey = Data((vectors["pickleKey"] as! [Int]).map { UInt8($0) })
let alice = vectors["alice"] as! [String: Any]
let bob = vectors["bob"] as! [String: Any]
let preKeyMessage = vectors["preKeyMessage"] as! [String: Any]
let reply = vectors["reply"] as! [String: Any]

let inbound = try OpenVodozemac.createInboundSession(
    accountPickle: bob["accountPickle"] as! String, pickleKey: pickleKey,
    identityKey: alice["curve25519"] as! String,
    preKeyMessage: preKeyMessage["ciphertext"] as! String)
check(inbound.plaintext == preKeyMessage["plaintext"] as! String, "a call envelope opens from the account")

do {
    _ = try OpenVodozemac.createInboundSession(
        accountPickle: inbound.accountPickle, pickleKey: pickleKey,
        identityKey: alice["curve25519"] as! String,
        preKeyMessage: preKeyMessage["ciphertext"] as! String)
    check(false, "the returned account has spent the one-time key")
} catch OpenVodozemacError.sessionCreation {
    check(true, "the returned account has spent the one-time key")
}

let decrypted = try OpenVodozemac.decrypt(
    sessionPickle: alice["sessionPickle"] as! String, pickleKey: pickleKey,
    messageType: reply["messageType"] as! Int, ciphertext: reply["ciphertext"] as! String)
check(decrypted.plaintext == reply["plaintext"] as! String, "a message opens from a session pickle")

do {
    _ = try OpenVodozemac.decrypt(
        sessionPickle: alice["sessionPickle"] as! String, pickleKey: pickleKey.prefix(31),
        messageType: 1, ciphertext: reply["ciphertext"] as! String)
    check(false, "a short pickle key is refused")
} catch OpenVodozemacError.pickleKeyLength {
    check(true, "a short pickle key is refused")
}

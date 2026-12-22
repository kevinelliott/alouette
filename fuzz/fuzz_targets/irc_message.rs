#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let s = proto_irc::client::decode(data);
    for line in s.lines() {
        let _ = proto_irc::Message::parse(line);
    }
});

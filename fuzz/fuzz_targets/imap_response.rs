#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = proto_imap::parse::tokens(data);
    let _ = proto_imap::parse::literal_len(data);
    let _ = proto_imap::decode_mutf7(&String::from_utf8_lossy(data));
});

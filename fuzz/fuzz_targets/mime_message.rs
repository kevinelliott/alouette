#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = alouette_mail::message::parse(data);
    let _ = alouette_mail::message::parse_addresses(&String::from_utf8_lossy(data));
});

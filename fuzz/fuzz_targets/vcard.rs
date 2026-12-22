#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = alouette_pim::Contact::parse_all(&String::from_utf8_lossy(data));
});

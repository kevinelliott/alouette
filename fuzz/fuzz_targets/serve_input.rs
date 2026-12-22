#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut p = alouette_serve::input::Parser::new();
    for chunk in data.chunks(3) {
        let _ = p.feed(chunk);
    }
});

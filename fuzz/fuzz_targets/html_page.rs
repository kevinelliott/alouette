#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data);
    let _ = alouette_html::Page::parse(&s, "https://example.org/");
    let _ = alouette_html::Page::parse_reader(&s, "https://example.org/");
});

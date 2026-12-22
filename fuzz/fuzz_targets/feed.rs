#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = alouette_feeds::parse(data, None);
    let _ = alouette_feeds::parse_opml(&String::from_utf8_lossy(data));
});

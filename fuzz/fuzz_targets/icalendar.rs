#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data);
    let _ = alouette_pim::event::Calendar::parse(&s);
    let _ = alouette_pim::rrule::RRule::parse(&s);
    let _ = alouette_pim::dav::parse_multistatus(&s);
});

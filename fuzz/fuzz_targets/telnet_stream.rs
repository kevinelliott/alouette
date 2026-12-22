#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut t = proto_telnet::Telnet::new("xterm", 80, 24);
    let _ = t.receive(data);
});

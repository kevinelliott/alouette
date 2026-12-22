#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    for line in String::from_utf8_lossy(data).lines() {
        let _ = proto_ftp::parse_list(line);
        let _ = proto_ftp::parse_mlsd(line);
        let _ = proto_ftp::parse_pasv(line);
        let _ = proto_ftp::parse_epsv(line);
    }
});

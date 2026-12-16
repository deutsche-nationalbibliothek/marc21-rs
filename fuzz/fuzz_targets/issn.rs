#![no_main]

use libfuzzer_sys::fuzz_target;
use marc21_stdnum::Issn;

fuzz_target!(|data: &[u8]| {
    let _ = Issn::new(data);
});

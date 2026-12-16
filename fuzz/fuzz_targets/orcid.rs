#![no_main]

use libfuzzer_sys::fuzz_target;
use marc21_stdnum::Isni;

fuzz_target!(|data: &[u8]| {
    let _ = Isni::new(data);
});

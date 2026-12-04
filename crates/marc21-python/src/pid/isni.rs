use isni::Isni;
use pyo3::prelude::*;

/// Checks whether the value is a valid ISNI.
///
/// This function checks whether the specified value is a formally valid
/// `International Standard Name Identifier`_ (ISNI). It does not check
/// whether the ISNI has actually been assigned. Any of the following
/// formats will be accepted, given that the check digit in the last
/// position  is correct:
///
/// * `0000000122905087` --- compact form
/// * `ISNI 0000 0001 2290 5087` --- human-readable, print
/// * `https://isni.org/isni/0000000122905087` --- URI
/// * `(isni)0000000122905087` --- LOC/MARC
///
/// .. versionadded:: 0.5.0
///
/// .. _International Standard Name Identifier: https://en.wikipedia.org/wiki/International_Standard_Name_Identifier
///
/// .. warning::
///     This functionality is considered unstable. It may be changed at
///     any point without it being considered a breaking change.
///
/// Parameters
/// ----------
/// value : str
///     The value to be checked.
///
/// Returns
/// -------
/// bool
///     Returns ``True`` if the given value is valid, otherwise
///     ``False``.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import isni_validate
/// >>>
/// >>> assert isni_validate("0000000122905087") == True
/// >>> assert isni_validate("(isni)0000000122905087") == True
/// >>> assert isni_validate("https://isni.org/isni/0000000122905087") == True
/// >>> assert isni_validate("ISNI 0000 0001 2290 5087") == True
///
/// The following ISNI is invalid because the checksum is incorrect.
///
/// >>> assert isni_validate("000000012290508X") == False
#[pyfunction]
#[pyo3(signature = (value, *))]
pub fn isni_validate(value: &str) -> bool {
    Isni::new(value).is_ok()
}

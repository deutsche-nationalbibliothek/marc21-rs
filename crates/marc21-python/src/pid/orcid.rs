use isni::Orcid;
use pyo3::prelude::*;

/// Checks whether the value is a valid ORCID.
///
/// This function checks whether the specified value is a formally valid
/// `Open Researcher and Contributor ID`_ (ORCID). The validation fails
/// if the ORCID does not match one of the following formats, the check
/// digit is incorrect, or the ORCID falls outside the ISNI ranges in
/// which ORCIDs are allocated.
///
/// * `NNNN-NNNN-NNNN-NNNC` (hyphenated)
/// * `https://orcid.org/NNNNNNNNNNNNNNNC` (URL)
/// * `(orcid)NNNNNNNNNNNNNNNC` (LOC, MARC21)
///
/// .. versionadded:: 0.5.0
///
/// .. _Open Researcher and Contributor ID: https://en.wikipedia.org/wiki/ORCID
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
/// >>> from marc21_learn.pid import orcid_validate
/// >>>
/// >>> assert orcid_validate("https://orcid.org/0009-0000-8366-9524")
/// >>> assert orcid_validate("(orcid)0009-0000-8366-9524")
/// >>> assert orcid_validate("0009-0000-8366-9524")
///
/// The following ORCIDs are invalid:
///
/// >>> # invalid check digit
/// >>> assert not orcid_validate("0009-0000-8366-952X")
/// >>>
/// >>> # outside orcid range
/// >>> assert not orcid_validate("0000-0001-2144-2113")
#[pyfunction]
#[pyo3(signature = (value, *))]
pub fn orcid_validate(value: &str) -> bool {
    Orcid::new(value).is_ok()
}

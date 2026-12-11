use std::str::FromStr;
use std::sync::OnceLock;

use isni::Orcid;
use pyo3::prelude::*;
use regex::Regex;

use crate::PyMatch;

fn orcid_re() -> &'static Regex {
    static ORCID_RE: OnceLock<Regex> = OnceLock::new();

    ORCID_RE.get_or_init(|| {
        Regex::new(
            r"(?ix)
                (?:https:\/\/orcid\.org\/|ORCiD\s+|\(orcid\))
                (\d{4})-?(\d{4})-?(\d{4})-?(\d{3}[\dX])",
        )
        .unwrap()
    })
}

/// Find the first ORCiD in the given haystack.
///
/// This function searches for the first ORCiD in the given haystack. By
/// default, the ORCiD is validated (check digit verification); if an
/// invalid ORCiD are to be included as well, the ``validate`` flag must
/// be set to ``False``.
///
/// The underlying regular expression only accepts ORCiDs that begin
/// with one of the prefixes ``https://orcid.org``, ``ORCiD\s+``, or ``(orcid)``.
/// The search is case-insensitive, and the check digit ``x`` is
/// normalized to ``X``.
///
/// .. versionadded:: 0.5.0
///
/// .. warning::
///     This functionality is considered unstable. It may be changed at
///     any point without it being considered a breaking change.
///
/// Parameters
/// ----------
/// haystack : str
///     The string to be searched.
///
/// validate : bool, default=True
///     If set, the value found is verified to ensure that it is a
///     formally valid ORCiD.
///
/// Returns
/// -------
/// Match | None
///     The first match, if any.
///
/// See Also
/// --------
/// orcid_findall : Find all non-overlapping ORCiDs in the given
///     haystack.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import orcid_find
/// >>>
/// >>> orcid_find("ORCiD 0009-0000-8366-9524")
/// Match(value: '0009-0000-8366-9524', start: 0, end: 25)
/// >>> orcid_find("Donald Knuth: https://orcid.org/0009-0000-8366-9524")
/// Match(value: '0009-0000-8366-9524', start: 14, end: 51)
///
/// The result can be converted to a string by using the ``__str__``
/// interface:
///
/// >>> if (orcid:= orcid_find("(orcid)0009-0000-8366-9524")):
/// ...     print(orcid)
/// ...
/// 0009-0000-8366-9524
#[pyfunction]
#[pyo3(signature = (haystack, *, validate = true))]
pub fn orcid_find(
    haystack: &str,
    validate: bool,
) -> PyResult<Option<PyMatch>> {
    if let Some(caps) = orcid_re().captures(haystack) {
        let group0 = caps.get(0).unwrap();
        let group1 = caps.get(1).unwrap();
        let group2 = caps.get(2).unwrap();
        let group3 = caps.get(3).unwrap();
        let group4 = caps.get(4).unwrap();

        let value = format!(
            "{}-{}-{}-{}",
            group1.as_str(),
            group2.as_str(),
            group3.as_str(),
            // If the case-insensitive match finds the check digit `x`,
            // it is normalized to `X`.
            group4.as_str().to_uppercase()
        );

        let r#match = PyMatch {
            value,
            start: group0.start(),
            end: group0.end(),
        };

        if validate {
            if let Ok(_orcid) = Orcid::from_str(&r#match.value) {
                return Ok(Some(r#match));
            }
        } else {
            return Ok(Some(r#match));
        }
    }

    Ok(None)
}

/// Find all non-overlapping ORCiDs in the given haystack.
///
/// This function searches for all non-averlapping ORCiDs in the given
/// haystack. By default, all ORCiDs are validated (check digit
/// verification); if invalid ORCiDs are to be included as well, the
/// ``validate`` flag must be set to ``False``.
///
/// The underlying regular expression only accepts ORCiDs that begin
/// with one of the prefixes ``https://orcid.org``, ``ORCiD\s+``, or ``(orcid)``.
/// The search is case-insensitive, and the check digit ``x`` is
/// normalized to ``X``.
///
/// .. versionadded:: 0.5.0
///
/// .. warning::
///     This functionality is considered unstable. It may be changed at
///     any point without it being considered a breaking change.
///
/// Parameters
/// ----------
/// haystack : str
///     The string to be searched.
///
/// validate : bool, default=True
///     If set, the value found is verified to ensure that it is a
///     formally valid ORCiD.
///
/// Returns
/// -------
/// list[Match]
///     The list of all matches.
///
/// See Also
/// --------
/// orcid_find : Find the first ORCiD in the given haystack.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import orcid_findall
/// >>>
/// >>> haystack = "<a href=\"https://orcid.org/0009-0000-8366-9524\">ORCiD 0009-0000-8366-9524</a>"
/// >>> result = orcid_findall(haystack)
/// >>> assert len(result) == 2
/// >>> result[0]
/// Match(value: '0009-0000-8366-9524', start: 9, end: 46)
/// >>> result[1]
/// Match(value: '0009-0000-8366-9524', start: 48, end: 73)
#[pyfunction]
#[pyo3(signature = (haystack, *, validate = true))]
pub fn orcid_findall(
    haystack: &str,
    validate: bool,
) -> PyResult<Vec<PyMatch>> {
    let mut result = vec![];

    for caps in orcid_re().captures_iter(haystack) {
        let group0 = caps.get(0).unwrap();
        let group1 = caps.get(1).unwrap();
        let group2 = caps.get(2).unwrap();
        let group3 = caps.get(3).unwrap();
        let group4 = caps.get(4).unwrap();

        let value = format!(
            "{}-{}-{}-{}",
            group1.as_str(),
            group2.as_str(),
            group3.as_str(),
            // If the case-insensitive match finds the check digit `x`,
            // it is normalized to `X`.
            group4.as_str().to_uppercase()
        );

        let r#match = PyMatch {
            value,
            start: group0.start(),
            end: group0.end(),
        };

        if !validate || Orcid::from_str(&r#match.value).is_ok() {
            result.push(r#match);
        }
    }

    Ok(result)
}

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

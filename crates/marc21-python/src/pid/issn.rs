use std::sync::OnceLock;

use issn::Issn;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use regex::Regex;

use crate::PyMatch;

fn issn_re() -> &'static Regex {
    static ISSN_RE: OnceLock<Regex> = OnceLock::new();

    ISSN_RE.get_or_init(|| {
        Regex::new(
            r"(?ix)(\d{4})([\u0020\u002D\u00AD\u2010\u2011\u2014])(\d{3}[\dX])",
        )
        .unwrap()
    })
}

/// Checks whether the value is a valid ISSN.
///
/// This function checks whether the specified value is a formally valid
/// `International Standard Serial Number`_ (ISSN). It does not check
/// whether the ISSN has actually been assigned or is associated with a
/// resource.
///
/// .. versionadded:: 0.4.0
///
/// .. _International Standard Serial Number: https://en.wikipedia.org/wiki/ISSN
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
/// >>> from marc21_learn.pid import issn_validate
/// >>>
/// >>> assert issn_validate("2191-4664") == True
/// >>> assert issn_validate("0720-6763") == True
///
/// The following ISSN is invalid because the checksum is incorrect.
///
/// >>> assert issn_validate("2191-466X") == False
#[pyfunction]
#[pyo3(signature = (value, *))]
pub fn issn_validate(value: &str) -> bool {
    Issn::new(value).is_ok()
}

/// Find the first ISSN in the given haystack.
///
/// This function searches for the first ISSN in the given haystack. By
/// default, all ISSNs are validated (check digit verification); if
/// invalid ISSNs are to be included as well, the ``validate`` flag must
/// be set to ``False``.
///
/// The underlying regular expressions accepts the following separators:
///
/// * `U+0020` SPACE
/// * `U+002D` HYPHEN-MINUS
/// * `U+00AD` SOFT HYPHEN
/// * `U+2010` HYPHEN
/// * `U+2011` NON-BREAKING HYPHEN
/// * `U+2014` EM DASH
///
/// If a match is found, the ISSN with a hyphen (HYPHEN-MINUS U+002D) is
/// returned as the value, in accordance with the standard.
///
/// .. versionadded:: 0.4.0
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
///     formally valid ISSN.
///
/// Returns
/// -------
/// Match | None
///     The first match, if any.
///
/// See Also
/// --------
/// issn_findall : Find all non-overlapping ISSNs in the given haystack.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import issn_find
/// >>>
/// >>> issn_find("2191-4664")
/// Match(value: '2191-4664', start: 0, end: 9)
/// >>> issn_find("eISSN 2191-4664")
/// Match(value: '2191-4664', start: 6, end: 15)
///
/// The result can be converted to a string by using the ``__str__``
/// interface:
///
/// >>> if (issn:= issn_find("ISSN 2191-4664")):
/// ...     print(issn)
/// ...
/// 2191-4664
#[pyfunction]
#[pyo3(signature = (haystack, *, validate = true))]
pub fn issn_find(
    haystack: &str,
    validate: bool,
) -> PyResult<Option<PyMatch>> {
    if let Some(caps) = issn_re().captures(haystack) {
        debug_assert_eq!(caps.len(), 4);

        let group1 = caps.get(1).unwrap();
        let group3 = caps.get(3).unwrap();

        let r#match = PyMatch {
            value: format!("{}-{}", group1.as_str(), group3.as_str()),
            start: group1.start(),
            end: group3.end(),
        };

        if validate {
            if Issn::new(&r#match.value).is_ok() {
                return Ok(Some(r#match));
            }
        } else {
            return Ok(Some(r#match));
        }
    }

    Ok(None)
}

/// Find all non-overlapping ISSNs in the given haystack.
///
/// This function searches for all non-averlapping ISSNs in the given
/// haystack. By default, all ISSNs are validated (check digit
/// verification); if invalid ISSNs are to be included as well, the
/// ``validate`` flag must be set to ``False``.
///
/// The underlying regular expressions accepts the following separators:
///
/// * `U+0020` SPACE
/// * `U+002D` HYPHEN-MINUS
/// * `U+00AD` SOFT HYPHEN
/// * `U+2010` HYPHEN
/// * `U+2011` NON-BREAKING HYPHEN
/// * `U+2014` EM DASH
///
/// If a match is found, the ISSN with a hyphen (HYPHEN-MINUS U+002D) is
/// returned as the value, in accordance with the standard.
///
/// .. versionadded:: 0.4.0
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
///     formally valid ISSN.
///
/// Returns
/// -------
/// list[Match]
///     The list of all matches.
///
/// See Also
/// --------
/// issn_find : Find the first ISSN in the given haystack.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import issn_findall
/// >>>
/// >>> haystack = "eISSN 2191-4664 ISSN 0720-6763"
/// >>> result = issn_findall(haystack)
/// >>> assert len(result) == 2
/// >>> result[0]
/// Match(value: '2191-4664', start: 6, end: 15)
/// >>> result[1]
/// Match(value: '0720-6763', start: 21, end: 30)
#[pyfunction]
#[pyo3(signature = (haystack, *, validate = true))]
pub fn issn_findall(
    haystack: &str,
    validate: bool,
) -> PyResult<Vec<PyMatch>> {
    let mut result = vec![];

    for caps in issn_re().captures_iter(haystack) {
        debug_assert_eq!(caps.len(), 4);

        let group1 = caps.get(1).unwrap();
        let group3 = caps.get(3).unwrap();

        let r#match = PyMatch {
            value: format!("{}-{}", group1.as_str(), group3.as_str()),
            start: group1.start(),
            end: group3.end(),
        };

        if validate {
            if Issn::new(&r#match.value).is_ok() {
                result.push(r#match);
            }
        } else {
            result.push(r#match);
        }
    }

    Ok(result)
}

/// Parses an ISSN from a URN.
///
/// This function is used to derive an ISSN from a Uniform Resource Name
/// (URN) when the namespace `issn` is used.
///
/// .. versionadded:: 0.4.0
///
/// .. warning::
///     This functionality is considered unstable. It may be changed at
///     any point without it being considered a breaking change.
///
/// Parameters
/// ----------
/// value : str
///     The value to be parsed.
///
/// strict : bool, default=False
///     If set, a ``ValueError`` is raised if an invalid ISSN is passed,
///     otherwise ``None`` is returned.
///
/// Returns
/// -------
/// str | None
///     The ISSN extracted from the given URN.
///
/// Raises
/// ------
/// ValueError
///     Raised if the URN does not start with `urn:issn:`
///     (case-insensitive) or the extracted value is not a valid ISSN.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import issn_from_urn
/// >>>
/// >>> issn_from_urn("urn:issn:2191-4664")
/// '2191-4664'
/// >>> issn_from_urn("URN:ISSN:0720-6763")
/// '0720-6763'
#[pyfunction]
#[pyo3(signature = (urn, *, strict = false))]
pub fn issn_from_urn(
    urn: &str,
    strict: bool,
) -> PyResult<Option<String>> {
    let value_lower = urn.to_uppercase();
    let value_org = urn;

    let Some(value) = value_lower.strip_prefix("URN:") else {
        if strict {
            return Err(PyValueError::new_err(format!(
                "The value '{value_org}' is not a URN (missing 'urn:' prefix)."
            )));
        } else {
            return Ok(None);
        }
    };

    let Some(value) = value.strip_prefix("ISSN:") else {
        if strict {
            return Err(PyValueError::new_err(format!(
                "The urn '{value_org}' is not associated with the 'issn' namespace."
            )));
        } else {
            return Ok(None);
        }
    };

    let issn = match Issn::new(value) {
        Err(_) if !strict => return Ok(None),
        Err(_) => {
            return Err(PyValueError::new_err(format!(
                "The extracted value '{value}' is not a valid ISSN."
            )));
        }
        Ok(issn) => issn,
    };

    Ok(Some(issn.to_string()))
}

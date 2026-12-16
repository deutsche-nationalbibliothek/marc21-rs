use std::str::FromStr;
use std::sync::OnceLock;

use marc21_stdnum::Isni;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedStr;
use regex::Regex;

use crate::PyMatch;

fn isni_re() -> &'static Regex {
    static ISNI_RE: OnceLock<Regex> = OnceLock::new();

    ISNI_RE.get_or_init(|| {
        Regex::new(
            r"(?ix)
                (?:https:\/\/isni\.org\/isni\/|\(isni\)|ISNI\s)
                (\d{4})\s?(\d{4})\s?(\d{4})\s?(\d{3}[\dX])
            ",
        )
        .unwrap()
    })
}

#[derive(Debug, Default, PartialEq)]
pub enum Layout {
    #[default]
    Compact,
    Display,
    IsniOrg,
    Marc,
}

impl<'a, 'py> FromPyObject<'a, 'py> for Layout {
    type Error = PyErr;

    fn extract(
        o: Borrowed<'a, 'py, PyAny>,
    ) -> Result<Self, Self::Error> {
        let version = match &*o.extract::<PyBackedStr>()? {
            "compact" => Self::Compact,
            "display" => Self::Display,
            "isni.org" => Self::IsniOrg,
            "marc" => Self::Marc,
            v => {
                return Err(PyValueError::new_err(format!(
                    "`layout` must be one of {{'compact', 'display', \
                    'insi.org', 'marc'}}, got '{v}'"
                )));
            }
        };

        Ok(version)
    }
}

/// Find the first ISNI in the given haystack.
///
/// This function searches for the first ISNI in the given haystack.
/// By default, the ISNI is validated (check digit verification); if
/// an invalid ISNI is to be included as well, the ``validate``
/// flag must be set to ``False``.
///
/// The underlying regular expression only accepts ISNIs that begin
/// with one of the prefixes ``https://isni.org/``, ``ISNI\s``, or
/// ``(isni)``. The search is case-insensitive, and the check digit
/// ``x`` is normalized to ``X``.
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
///     formally valid ISNI.
///
/// Returns
/// -------
/// Match | None
///     The first match, if any.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import isni_find
/// >>>
/// >>> isni_find("https://isni.org/isni/0000000121241960")
/// Match(value: '0000000121241960', start: 0, end: 38)
/// >>> isni_find("ISNI 0000 0001 2124 1960")
/// Match(value: '0000000121241960', start: 0, end: 24)
/// >>> isni_find("(isni)0000000121241960")
/// Match(value: '0000000121241960', start: 0, end: 22)
///
/// The result can be converted to a string by using the ``__str__``
/// interface:
///
/// >>> if (isni:= isni_find("(isni)0000000121241960")):
/// ...     print(isni)
/// ...
/// 0000000121241960
#[pyfunction]
#[pyo3(signature = (haystack, *, validate = true))]
pub fn isni_find(
    haystack: &str,
    validate: bool,
) -> PyResult<Option<PyMatch>> {
    for caps in isni_re().captures_iter(haystack) {
        debug_assert_eq!(caps.len(), 5);

        let group0 = caps.get(0).unwrap();
        let value = format!(
            "{}{}{}{}",
            caps.get(1).unwrap().as_str(),
            caps.get(2).unwrap().as_str(),
            caps.get(3).unwrap().as_str(),
            // If the case-insensitive match finds the check digit `x`,
            // it is normalized to `X`.
            caps.get(4).unwrap().as_str().to_uppercase(),
        );

        let r#match = PyMatch {
            value,
            start: group0.start(),
            end: group0.end(),
        };

        if !validate || Isni::from_str(&r#match.value).is_ok() {
            return Ok(Some(r#match));
        }
    }

    Ok(None)
}

/// Find all non-overlapping ISNIs in the given haystack.
///
/// This function searches for all non-averlapping ISNIs in the
/// given haystack. By default, all ISNIs are validated (check digit
/// verification); if invalid ISNIs are to be included as well, the
/// ``validate`` flag must be set to ``False``.
///
/// The underlying regular expression only accepts ISNIs that begin
/// with one of the prefixes ``https://isni.org/isni/``, ``ISNI `` or
/// ``(isni)``. The search is case-insensitive, and the check digit
/// ``x`` is normalized to ``X``.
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
///     formally valid ISNI.
///
/// Returns
/// -------
/// list[Match]
///     The list of all matches.
///
/// See Also
/// --------
/// isni_find : Find the first ISNI in the given haystack.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import isni_findall
/// >>>
/// >>> haystack = "<a href=\"https://isni.org/isni/0000000121241960\">ISNI 0000 0001 2124 1960</a>"
/// >>> result = isni_findall(haystack)
/// >>> assert len(result) == 2
/// >>> result[0]
/// Match(value: '0000000121241960', start: 9, end: 47)
/// >>> result[1]
/// Match(value: '0000000121241960', start: 49, end: 73)
#[pyfunction]
#[pyo3(signature = (haystack, *, validate = true))]
pub fn isni_findall(
    haystack: &str,
    validate: bool,
) -> PyResult<Vec<PyMatch>> {
    let mut result = vec![];

    for caps in isni_re().captures_iter(haystack) {
        debug_assert_eq!(caps.len(), 5);

        let group0 = caps.get(0).unwrap();
        let value = format!(
            "{}{}{}{}",
            caps.get(1).unwrap().as_str(),
            caps.get(2).unwrap().as_str(),
            caps.get(3).unwrap().as_str(),
            // If the case-insensitive match finds the check digit `x`,
            // it is normalized to `X`.
            caps.get(4).unwrap().as_str().to_uppercase(),
        );

        let r#match = PyMatch {
            value,
            start: group0.start(),
            end: group0.end(),
        };

        if !validate || Isni::from_str(&r#match.value).is_ok() {
            result.push(r#match);
        }
    }

    Ok(result)
}

/// Returns the ISNI in the specified format
///
/// This function formats the given ISNI according to the desired
/// layout. If the ISNI is invalid, either the value ``None`` is
/// returned, or—if the ``strict`` flag is set—a ``ValueError`` is
/// raised.
///
/// .. versionadded:: 0.5.0
///
/// .. warning::
///     This functionality is considered unstable. It may be changed at
///     any point without it being considered a breaking change.
///
/// Parameters
/// ----------
/// isni : str
///     The ISNI to be formatted
///
/// layout : {'compact', 'display', 'isni.org', 'marc'}
///     Choose the desired layout in which the ISNI should be
///     returned. The ``compact`` layout is used by default.
///
/// strict : bool, default=False
///     If set, a ``ValueError`` is raised if an invalid ISNI is passed,
///     otherwise ``None`` is returned.
///
/// Returns
/// -------
/// str | None
///     The formatted ISNI.
///
/// Raises
/// ------
/// ValueError
///     Raised if the ``strict`` flag is set and the given ISNI is
///     invalid, or if the ``layout`` is not recognized.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import isni_format
/// >>>
/// >>> isni_format("0000000121241960", layout="compact")
/// '0000000121241960'
/// >>> isni_format("0000000121241960", layout="isni.org")
/// 'https://isni.org/isni/0000000121241960'
/// >>> isni_format("0000000121241960", layout="display")
/// 'ISNI 0000 0001 2124 1960'
/// >>> isni_format("0000000121241960", layout="marc")
/// '(isni)0000000121241960'
#[pyfunction]
#[pyo3(signature = (isni, *, layout = None, strict = false))]
pub fn isni_format(
    isni: &str,
    layout: Option<Layout>,
    strict: bool,
) -> PyResult<Option<String>> {
    let isni = match Isni::new(isni) {
        Err(_) if !strict => return Ok(None),
        Err(_) => {
            return Err(PyValueError::new_err(format!(
                "The given value '{isni}' is not a valid ISNI."
            )));
        }
        Ok(issn) => issn.to_string(),
    };

    let format = layout.unwrap_or_default();
    let isni = match format {
        Layout::Compact => isni.to_string(),
        Layout::IsniOrg => format!("https://isni.org/isni/{isni}"),
        Layout::Marc => format!("(isni){isni}"),
        Layout::Display => format!(
            "ISNI {} {} {} {}",
            &isni[0..4],
            &isni[4..8],
            &isni[8..12],
            &isni[12..]
        ),
    };

    Ok(Some(isni))
}

/// Parses an ISNI from a URN.
///
/// This function is used to derive an ISNI from a Uniform Resource Name
/// (URN) when the namespace `isni` is used.
///
/// .. versionadded:: 0.5.0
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
///     If set, a ``ValueError`` is raised if an invalid ISNI is passed,
///     otherwise ``None`` is returned.
///
/// Returns
/// -------
/// str | None
///     The ISNI extracted from the given URN.
///
/// Raises
/// ------
/// ValueError
///     Raised if the URN does not start with `urn:isni:`
///     (case-insensitive) or the extracted value is not a valid ISNI.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import isni_from_urn
/// >>>
/// >>> isni_from_urn("urn:isni:0000000121241960")
/// '0000000121241960'
/// >>> isni_from_urn("URN:ISNI:0000000121241960")
/// '0000000121241960'
#[pyfunction]
#[pyo3(signature = (urn, *, strict = false))]
pub fn isni_from_urn(
    urn: &str,
    strict: bool,
) -> PyResult<Option<String>> {
    let value = urn.to_uppercase();

    let Some(value) = value.strip_prefix("URN:") else {
        if strict {
            return Err(PyValueError::new_err(format!(
                "The value '{urn}' is not a URN (missing 'urn:' prefix)."
            )));
        } else {
            return Ok(None);
        }
    };

    let Some(value) = value.strip_prefix("ISNI:") else {
        if strict {
            return Err(PyValueError::new_err(format!(
                "The urn '{urn}' is not associated with the 'isni' namespace."
            )));
        } else {
            return Ok(None);
        }
    };

    let isni = match Isni::new(value) {
        Err(_) if !strict => return Ok(None),
        Err(_) => {
            return Err(PyValueError::new_err(format!(
                "The extracted value '{value}' is not a valid ISNI."
            )));
        }
        Ok(issn) => issn,
    };

    Ok(Some(isni.to_string()))
}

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

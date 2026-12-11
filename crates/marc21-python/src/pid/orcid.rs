use std::str::FromStr;
use std::sync::OnceLock;

use isni::Orcid;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedStr;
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

#[derive(Debug, Default, PartialEq)]
pub enum Layout {
    #[default]
    Full,
    Compact,
    Marc,
}

impl<'a, 'py> FromPyObject<'a, 'py> for Layout {
    type Error = PyErr;

    fn extract(
        o: Borrowed<'a, 'py, PyAny>,
    ) -> Result<Self, Self::Error> {
        let version = match &*o.extract::<PyBackedStr>()? {
            "compact" => Self::Compact,
            "full" => Self::Full,
            "marc" => Self::Marc,
            v => {
                return Err(PyValueError::new_err(format!(
                    "`layout` must be one of {{'full', 'compact', 'marc'}}, got '{v}'"
                )));
            }
        };

        Ok(version)
    }
}

/// Find the first ORCID iD in the given haystack.
///
/// This function searches for the first ORCID iD in the given haystack.
/// By default, the ORCID iD is validated (check digit verification); if
/// an invalid ORCID iD is to be included as well, the ``validate``
/// flag must be set to ``False``.
///
/// The underlying regular expression only accepts ORCID iDs that begin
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
///     formally valid ORCID iD.
///
/// Returns
/// -------
/// Match | None
///     The first match, if any.
///
/// See Also
/// --------
/// orcid_findall : Find all non-overlapping ORCID iDs in the given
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

/// Find all non-overlapping ORCID iDs in the given haystack.
///
/// This function searches for all non-averlapping ORCID iDs in the
/// given haystack. By default, all ORCID iDs are validated (check digit
/// verification); if invalid ORCiDs are to be included as well, the
/// ``validate`` flag must be set to ``False``.
///
/// The underlying regular expression only accepts ORCID iDs that begin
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
///     formally valid ORCID iD.
///
/// Returns
/// -------
/// list[Match]
///     The list of all matches.
///
/// See Also
/// --------
/// orcid_find : Find the first ORCID iD in the given haystack.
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

/// Returns the specified ORCID iD in the specified format
///
/// This function formats the given ORCID iD according to the desired
/// layout. If the ORCID iD is invalid, either the value ``None`` is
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
/// orcid : str
///     The ORCID iD to be formatted
///
/// layout : {'full', 'compact', 'marc'}, default='full'
///     Choose the desired layout in which the ORCID iD should be
///     returned.
///
/// strict : bool, default=False
///     If set, a ``ValueError`` is raised if an invalid ORCID iD is
///     passed, otherwise ``None`` is returned.
///
/// Returns
/// -------
/// str | None
///     The formatted ORCID iD.
///
/// Raises
/// ------
/// ValueError
///     Raised if the ``strict`` flag is set and the given ORCID iD is
///     invalid, or if the ``layout`` is not recognized.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import orcid_format
/// >>>
/// >>> orcid_format("https://orcid.org/0000-0002-2771-9344", layout="full")
/// 'https://orcid.org/0000-0002-2771-9344'
/// >>> orcid_format("https://orcid.org/0000-0002-2771-9344", layout="compact")
/// '0000-0002-2771-9344'
/// >>> orcid_format("https://orcid.org/0000-0002-2771-9344", layout="marc")
/// '(orcid)0000-0002-2771-9344'
#[pyfunction]
#[pyo3(signature = (orcid, *, layout = None, strict = false))]
pub fn orcid_format(
    orcid: &str,
    layout: Option<Layout>,
    strict: bool,
) -> PyResult<Option<String>> {
    let orcid = match Orcid::new(orcid) {
        Ok(orcid) => orcid.to_string(),
        Err(_) if !strict => return Ok(None),
        Err(_) => {
            return Err(PyValueError::new_err(format!(
                "The given value '{orcid}' is not a valid ORCID iD."
            )));
        }
    };

    Ok(Some(match layout.unwrap_or_default() {
        Layout::Full => format!("https://orcid.org/{orcid}"),
        Layout::Marc => format!("(orcid){orcid}"),
        Layout::Compact => orcid.to_string(),
    }))
}

/// Checks whether the value is a valid ORCID iD.
///
/// This function checks whether the specified value is a formally valid
/// `Open Researcher and Contributor ID`_ (ORCID). The validation fails
/// if the ORCID iD does not match one of the following formats, the
/// check digit is incorrect, or the ORCID iD falls outside the ISNI
/// ranges in which ORCIDs are allocated.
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

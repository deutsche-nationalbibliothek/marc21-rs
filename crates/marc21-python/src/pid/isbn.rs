use std::str::FromStr;
use std::sync::OnceLock;

use isbn::{Isbn, Isbn10, Isbn13};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedStr;
use regex::Regex;

use crate::PyMatch;

#[derive(Debug, PartialEq)]
pub enum Version {
    Isbn13,
    Isbn10,
}

impl<'a, 'py> FromPyObject<'a, 'py> for Version {
    type Error = PyErr;

    fn extract(
        o: Borrowed<'a, 'py, PyAny>,
    ) -> Result<Self, Self::Error> {
        let version = match &*o.extract::<PyBackedStr>()? {
            "ISBN-13" => Self::Isbn13,
            "ISBN-10" => Self::Isbn10,
            v => {
                return Err(PyValueError::new_err(format!(
                    "`version` must be one of {{'ISBN-13', 'ISBN-10'}}, got {v}"
                )));
            }
        };

        Ok(version)
    }
}

#[derive(Debug, PartialEq)]
pub enum Element {
    Prefix,
    Group,
    Registrant,
    Publication,
    CheckDigit,
}

impl<'a, 'py> FromPyObject<'a, 'py> for Element {
    type Error = PyErr;

    fn extract(
        o: Borrowed<'a, 'py, PyAny>,
    ) -> Result<Self, Self::Error> {
        let element = match &*o.extract::<PyBackedStr>()? {
            "prefix" => Self::Prefix,
            "group" => Self::Group,
            "registrant" => Self::Registrant,
            "publication" => Self::Publication,
            "check-digit" => Self::CheckDigit,
            value => {
                return Err(PyValueError::new_err(format!(
                    "`element` must be one of {{'prefix', 'group', 'registrant', \
                     'publication', 'check-digit'}}, got {value}"
                )));
            }
        };

        Ok(element)
    }
}

impl From<Element> for usize {
    fn from(value: Element) -> Self {
        match value {
            Element::Prefix => 1,
            Element::Group => 2,
            Element::Registrant => 3,
            Element::Publication => 4,
            Element::CheckDigit => 5,
        }
    }
}

/// Checks whether the value is a valid ISBN.
///
/// This function checks whether the specified value is a formally valid
/// ISBN. It does not check whether the ISBN has actually been assigned
/// or is associated with a resource.
///
/// .. versionadded:: 0.3.0
///
/// Parameters
/// ----------
/// value : str
///     The value to be checked.
///
/// version : {'ISBN-13', 'ISBN-10'}
///     Restriction to a specific ISBN version to be checked. If no
///     version is selected, both ISBNs in the ISBN-13 format and
///     ISBN-10 format are accepted.
///
/// Returns
/// -------
/// bool
///     Returns ``True`` if the given value is valid, otherwise
///     ``False``.
///
/// Raises
/// ------
/// ValueError
///     If the version is invalid.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import isbn_validate
/// >>>
/// >>> isbn_validate("978-3-10-031815-2")
/// True
/// >>> isbn_validate("3-10-031815-3")
/// True
///
/// The following ISBN is invalid because the check digit is incorrect.
///
/// >>> isbn_validate("9783100318153")
/// False
#[pyfunction]
#[pyo3(signature = (value, *, version = None))]
#[pyo3(text_signature = "(value, *, version = None)")]
pub fn isbn_validate(value: &str, version: Option<Version>) -> bool {
    match version {
        Some(Version::Isbn13) => Isbn13::from_str(value).is_ok(),
        Some(Version::Isbn10) => Isbn10::from_str(value).is_ok(),
        None => Isbn::from_str(value).is_ok(),
    }
}

/// Converts a ISBN into a unique, uniform format.
///
/// The provided ISBN is first validated and, if necessary, converted to
/// an ISBN-13. The individual components are separated by hyphens.
///
/// .. versionadded:: 0.3.0
///
/// Parameters
/// ----------
/// value : str
///     The value to be checked.
///
/// hyphenate : bool, default=True
///     Whether hyphens should be used to separate the components or
///     not.
///
/// strict : bool, default=False
///     If set, a ``ValueError`` is raised if an invalid ISBN is passed,
///     otherwise ``None`` is returned.
///
/// Returns
/// -------
/// str
///     The canonical form of the given ISBN.
///
/// Raises
/// ------
/// ValueError
///     If the given ISBN is invalid.
///
/// See Also
/// --------
/// isbn_hyphenate : Returns the ISBN in hyphenated form.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import isbn_canonicalize
/// >>>
/// >>> isbn_canonicalize("9783100318152")
/// '978-3-10-031815-2'
/// >>> isbn_canonicalize("3100318153")
/// '978-3-10-031815-2'
/// >>> isbn_canonicalize("9783100318152", hyphenate=False)
/// '9783100318152'
#[pyfunction]
#[pyo3(signature = (value, *, hyphenate = true, strict = false))]
pub fn isbn_canonicalize(
    value: &str,
    hyphenate: bool,
    strict: bool,
) -> PyResult<Option<String>> {
    let isbn = match Isbn::from_str(value) {
        Ok(Isbn::_10(value)) => Isbn13::from(value),
        Ok(Isbn::_13(value)) => value,
        Err(_) if !strict => return Ok(None),
        Err(_) => {
            return Err(PyValueError::new_err(format!(
                "The value '{value}' is not a valid ISBN."
            )));
        }
    };

    let result = if hyphenate {
        isbn.hyphenate().unwrap().to_string()
    } else {
        isbn.to_string()
    };

    Ok(Some(result))
}

/// Returns the ISBN in hyphenated form.
///
/// This function returns the ISBN in hyphenated form. By default, the
/// version (ISBN-13, ISBN-10) of the given ISBN is not changed.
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
///     The value to be checked.
///
/// version : {'ISBN-13', 'ISBN-10'}
///     If a version is specified, the provided ISBN is converted to the
///     corresponding version.
///
/// strict : bool, default=False
///     If set, a ``ValueError`` is raised if an invalid ISBN is passed,
///     otherwise ``None`` is returned.
///
/// Returns
/// -------
/// str
///     Returns the given ISBN in hyphenated form.
///
/// Raises
/// ------
/// ValueError
///     If any of the following conditions occur:
///
///     * hyphenation fails due to invalid ISBN range
///     * conversion from ISBN-13 to ISBN-10 fails
///     * `version` is invalid
///
/// See Also
/// --------
/// isbn_canonicalize : Converts a ISBN into a unique, uniform format.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import isbn_hyphenate
/// >>>
/// >>> isbn_hyphenate("9783100318152")
/// '978-3-10-031815-2'
/// >>> isbn_hyphenate("3-10-031815-3")
/// '3-10-031815-3'
#[pyfunction]
#[pyo3(signature = (value, *, version = None, strict = false))]
pub fn isbn_hyphenate(
    value: &str,
    version: Option<Version>,
    strict: bool,
) -> PyResult<Option<String>> {
    let isbn: Isbn = match Isbn::from_str(value) {
        Ok(Isbn::_13(isbn13)) if version == Some(Version::Isbn10) => {
            if let Ok(isbn10) = Isbn10::try_from(isbn13) {
                isbn10.into()
            } else {
                return Err(PyValueError::new_err(format!(
                    "The ISBN-13 '{isbn13}' could not be converted into an ISBN-10."
                )));
            }
        }
        Ok(Isbn::_10(isbn)) if version == Some(Version::Isbn13) => {
            Isbn13::from(isbn).into()
        }
        Ok(isbn13) => isbn13,
        Err(_) if !strict => return Ok(None),
        Err(_) => {
            return Err(PyValueError::new_err(format!(
                "The value '{value}' is not a valid ISBN."
            )));
        }
    };

    let hyphenated = isbn
        .hyphenate()
        .map_err(|_| {
            PyValueError::new_err(format!(
                "The ISBN '{isbn}' could not be hyphenated (invalid range).",
            ))
        })?
        .to_string();

    Ok(Some(hyphenated))
}

fn isbn_re() -> &'static Regex {
    static ISBN_RE: OnceLock<Regex> = OnceLock::new();

    ISBN_RE.get_or_init(|| {
        Regex::new(
            r"(?:(?:ISBN(?:-1[03])?(?::\s)?\s*)?((?:97[89][-\ ]?)?\d{1,5}[-\ ]?(?:\d+[-\ ]?){2}(?:\d|X)))",
        )
        .unwrap()
    })
}

/// Find the first ISBN in the given haystack.
///
/// This function searches for the first ISBN in the given haystack. By
/// default, all ISBNs are validated (check digit verification); if
/// invalid ISBNs are to be included as well, the ``validate`` flag must
/// be set to ``False``.
///
/// The underlying regular expression is based on the approach described
/// in the book *Regular Expressions Cookbook* by Jan Goyvaerts and
/// Steven Levithan [1]_. It finds ISBNs in both the ISBN-10 and ISBN-13
/// formats. The individual components of an ISBN can be separated
/// either by a space (``SPACE U+0020``) or a hyphen (``HYPHEN-MINUS
/// U+002D``).
///
/// .. [1] Jan Goyvaerts and Steven Levithan. O'Reilly, Beijing u.a.,
///      2nd ed., ISBN 978-1-4493-1943-4, 2012, p. 292.
///
/// .. versionadded:: 0.3.0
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
///     formally valid ISBN.
///
/// Returns
/// -------
/// Match | None
///     The first match, if any.
///
/// See Also
/// --------
/// isbn_findall : Find all non-overlapping ISBNs in the given haystack.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import isbn_find
/// >>>
/// >>> isbn_find("ISBN 978-3-10-031815-2")
/// Match(value: '978-3-10-031815-2', start: 5, end: 22)
/// >>> isbn_find("ISBN-13: 9783100318152")
/// Match(value: '9783100318152', start: 9, end: 22)
///
/// The result can be converted to a string by using the ``__str__``
/// interface:
///
/// >>> if (isbn := isbn_find("978-0-571-08989-5")):
/// ...     print(isbn)
/// ...
/// 978-0-571-08989-5
#[pyfunction]
#[pyo3(signature = (haystack, *, validate = true))]
pub fn isbn_find(
    haystack: &str,
    validate: bool,
) -> PyResult<Option<PyMatch>> {
    if let Some(caps) = isbn_re().captures(haystack) {
        debug_assert_eq!(caps.len(), 2);

        let group1 = caps.get(1).unwrap();
        let r#match = PyMatch {
            value: group1.as_str().into(),
            start: group1.start(),
            end: group1.end(),
        };

        if validate {
            if let Ok(_isbn) = Isbn::from_str(&r#match.value) {
                return Ok(Some(r#match));
            }
        } else {
            return Ok(Some(r#match));
        }
    }

    Ok(None)
}

/// Find all non-overlapping ISBNs in the given haystack.
///
/// This function searches for all non-averlapping ISBNs in the given
/// haystack. By default, all ISBNs are validated (check digit
/// verification); if invalid ISBNs are to be included as well, the
/// ``validate`` flag must be set to ``False``.
///
/// The underlying regular expression is based on the approach described
/// in the book *Regular Expressions Cookbook* by Jan Goyvaerts and
/// Steven Levithan [1]_. It finds ISBNs in both the ISBN-10 and ISBN-13
/// formats. The individual components of an ISBN can be separated
/// either by a space (``SPACE U+0020``) or a hyphen (``HYPHEN-MINUS
/// U+002D``).
///
/// .. [1] Jan Goyvaerts and Steven Levithan. O'Reilly, Beijing u.a.,
///      2nd ed., ISBN 978-1-4493-1943-4, 2012, p. 292.
///
/// .. versionadded:: 0.3.0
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
///     formally valid ISBN.
///
/// Returns
/// -------
/// list[Match]
///     The list of all matches.
///
/// See Also
/// --------
/// isbn_find : Find the first ISBN in the given haystack.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import isbn_findall
/// >>>
/// >>> haystack = "ISBN-13: 978-1-098-17130-8 ISBN-10: 1098171306"
/// >>> result = isbn_findall(haystack)
/// >>> assert len(result) == 2
/// >>> result[0]
/// Match(value: '978-1-098-17130-8', start: 9, end: 26)
/// >>> result[1]
/// Match(value: '1098171306', start: 36, end: 46)
#[pyfunction]
#[pyo3(signature = (haystack, *, validate = true))]
pub fn isbn_findall(
    haystack: &str,
    validate: bool,
) -> PyResult<Vec<PyMatch>> {
    let mut result = vec![];

    for caps in isbn_re().captures_iter(haystack) {
        debug_assert_eq!(caps.len(), 2);

        let group1 = caps.get(1).unwrap();
        let r#match = PyMatch {
            value: group1.as_str().into(),
            start: group1.start(),
            end: group1.end(),
        };

        if validate {
            if let Ok(_isbn) = Isbn::from_str(&r#match.value) {
                result.push(r#match);
            }
        } else {
            result.push(r#match);
        }
    }

    Ok(result)
}

/// Truncates the ISBN after the specified element.
///
/// This function truncates the ISBN to the specified element. If an
/// ISBN-10 is passed, it is converted to an ISBN-13 beforehand.
///
/// .. versionadded:: 0.3.0
///
/// .. warning::
///     This functionality is considered unstable. It may be changed at
///     any point without it being considered a breaking change.
///
/// Parameters
/// ----------
/// value : str
///     The value to be truncated.
///
/// element : IsbnElement, default = 'registrant'
///     The element (``prefix``, ``group``, ``registrant``,
///     ``publication``, or ``check-digit``) up to which the cut should
///     be made.
///
/// hyphenate : bool, default=True
///     Whether hyphens should be used to separate the elements or not.
///
/// strict : bool, default=False
///     If set, a ``ValueError`` is raised if an invalid ISBN is passed,
///     otherwise ``None`` is returned.
///
/// Returns
/// -------
/// str
///     The truncated ISBN.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import isbn_truncate
/// >>>
/// >>> isbn_truncate("978-3-10-031815-2", element="prefix")
/// '978'
/// >>> isbn_truncate("978-3-10-031815-2", element="group")
/// '978-3'
/// >>> isbn_truncate("978-3-10-031815-2", element="registrant")
/// '978-3-10'
/// >>> isbn_truncate("978-3-10-031815-2", element="publication")
/// '978-3-10-031815'
/// >>> isbn_truncate("978-3-10-031815-2", element="check-digit")
/// '978-3-10-031815-2'
#[pyfunction]
#[pyo3(signature = (value, *, element = Element::Registrant, hyphenate = true, strict = false))]
pub fn isbn_truncate(
    value: &str,
    element: Element,
    hyphenate: bool,
    strict: bool,
) -> PyResult<Option<String>> {
    let isbn = match Isbn::from_str(value) {
        Ok(Isbn::_10(value)) => Isbn13::from(value),
        Ok(Isbn::_13(value)) => value,
        Err(_) if !strict => return Ok(None),
        Err(_) => {
            return Err(PyValueError::new_err(format!(
                "The value '{value}' is not a valid ISBN."
            )));
        }
    };

    let isbn_str = isbn.hyphenate().unwrap().to_string();
    let separator = if hyphenate { "-" } else { "" };

    let result = isbn_str
        .split("-")
        .take(element.into())
        .collect::<Vec<_>>()
        .join(separator);

    Ok(Some(result))
}

/// Parses an ISBN from a DOI (ISBN-A).
///
/// The syntax of an ISBN-A is specified in `DOI® System and the ISBN
/// System`_. The parsed value is additionally validated (check-digit
/// verification).
///
/// .. _DOI® System and the ISBN System: https://www.doi.org/the-identifier/resources/factsheets/doi-system-and-the-isbn-system
///
/// .. versionadded:: 0.3.0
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
/// hyphenate : bool, default=True
///     Whether hyphens should be used to separate the elements or not.
///
/// strict : bool, default=False
///     If set, a ``ValueError`` is raised if an invalid ISBN is passed,
///     otherwise ``None`` is returned.
///
/// Returns
/// -------
/// str
///     The parsed ISBN.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import isbn_from_doi
/// >>>
/// >>> isbn_from_doi("10.978.310/0318152")
/// '978-3-10-031815-2'
#[pyfunction]
#[pyo3(signature = (value, *, hyphenate = true, strict = false))]
pub fn isbn_from_doi(
    value: &str,
    hyphenate: bool,
    strict: bool,
) -> PyResult<Option<String>> {
    let Some(value) = value.strip_prefix("10.") else {
        if strict {
            return Err(PyValueError::new_err("missing '10.' prefix"));
        } else {
            return Ok(None);
        }
    };

    let Some((prefix, value)) = value.split_once(".") else {
        if strict {
            return Err(PyValueError::new_err(
                "could not find registration group and publisher prefix",
            ));
        } else {
            return Ok(None);
        }
    };

    let Some((lhs, rhs)) = value.split_once("/") else {
        if strict {
            return Err(PyValueError::new_err(
                "missing suffix divider '/'",
            ));
        } else {
            return Ok(None);
        }
    };

    let isbn_str = format!("{prefix}{lhs}{rhs}");
    let isbn = match Isbn::from_str(&format!("{prefix}{lhs}{rhs}")) {
        Ok(Isbn::_10(value)) => Isbn13::from(value),
        Ok(Isbn::_13(value)) => value,
        Err(_) if !strict => return Ok(None),
        Err(_) => {
            return Err(PyValueError::new_err(format!(
                "The extracted value '{isbn_str}' is not a valid ISBN."
            )));
        }
    };

    let result = if hyphenate {
        isbn.hyphenate().unwrap().to_string()
    } else {
        isbn.to_string()
    };

    Ok(Some(result))
}

/// Parses an ISBN from a URN.
///
/// This function is used to derive an ISBN from a Uniform Resource Name
/// (URN) when the namespace `isbn` is used.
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
/// hyphenate : bool, default=True
///     Whether hyphens should be used to separate the elements or not.
///
/// version : {'ISBN-13', 'ISBN-10'}
///     Selects a specific ISBN version to which the extracted ISBN will
///     be converted. If no version is specified, no conversion will
///     take place.
///
/// strict : bool, default=False
///     If set, a ``ValueError`` is raised if an invalid ISBN is passed,
///     otherwise ``None`` is returned.
///
/// Returns
/// -------
/// str | None
///     The ISBN extracted from the given URN.
///
/// Raises
/// ------
/// ValueError
///     If any of the following conditions are met:
///
///     * the given ISBN version is invalid
///     * the URN does not start with `urn:isbn:` (case-insensitive)
///     * a ISBN-13 could not be converted into a ISBN-10
///     * the extracted value is not a valid ISBN
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import isbn_from_urn
/// >>>
/// >>> isbn_from_urn("urn:isbn:9783100318152")
/// '978-3-10-031815-2'
/// >>> isbn_from_urn("URN:ISBN:9783100318152")
/// '978-3-10-031815-2'
#[pyfunction]
#[pyo3(signature = (value, *, hyphenate = true, version = None, strict = false))]
pub fn isbn_from_urn(
    value: &str,
    hyphenate: bool,
    version: Option<Version>,
    strict: bool,
) -> PyResult<Option<String>> {
    let value_org = value.to_lowercase();

    let Some(value) = value_org.strip_prefix("urn:") else {
        if strict {
            return Err(PyValueError::new_err(format!(
                "The value '{value_org}' is not a URN (missing 'urn:' prefix)."
            )));
        } else {
            return Ok(None);
        }
    };

    let Some(value) = value.strip_prefix("isbn:") else {
        if strict {
            return Err(PyValueError::new_err(format!(
                "The urn '{value_org}' is not associated with the 'isbn' namespace."
            )));
        } else {
            return Ok(None);
        }
    };

    let isbn = match Isbn::from_str(value) {
        Err(_) if !strict => return Ok(None),
        Err(_) => {
            return Err(PyValueError::new_err(format!(
                "The extracted value '{value}' is not a valid ISBN."
            )));
        }
        Ok(isbn) => match isbn {
            Isbn::_10(isbn)
                if matches!(version, Some(Version::Isbn13)) =>
            {
                Isbn13::from(isbn).into()
            }
            Isbn::_13(isbn)
                if matches!(version, Some(Version::Isbn10)) =>
            {
                Isbn10::try_from(isbn)
                    .map_err(|_| {
                        PyValueError::new_err(format!(
                            "The value '{value}' could not be converted into \
                             an ISBN-10.",
                        ))
                    })?
                    .into()
            }
            value => value,
        },
    };

    let result = if hyphenate {
        isbn.hyphenate().unwrap().to_string()
    } else {
        isbn.to_string()
    };

    Ok(Some(result))
}

#[cfg(test)]
mod tests {
    use Version::*;

    use super::*;

    #[test]
    fn test_isbn_validate() {
        assert!(isbn_validate("978-0-571-08989-5", None));
        assert!(isbn_validate("978-0-571-08989-5", Some(Isbn13)));
        assert!(!isbn_validate("978-0-571-08989-5", Some(Isbn10)));

        assert!(isbn_validate("978 0 571 08989 5", None));
        assert!(isbn_validate("978 0 571 08989 5", Some(Isbn13)));
        assert!(!isbn_validate("978 0 571 08989 5", Some(Isbn10)));

        assert!(isbn_validate("9780571089895", None));
        assert!(isbn_validate("9780571089895", Some(Isbn13)));
        assert!(!isbn_validate("9780571089895", Some(Isbn10)));

        assert!(!isbn_validate("9780571089896", None));
        assert!(!isbn_validate("9780571089896", Some(Isbn13)));
        assert!(!isbn_validate("9780571089896", Some(Isbn10)));

        assert!(isbn_validate("3-10-031820-X", None));
        assert!(!isbn_validate("3-10-031820-X", Some(Isbn13)));
        assert!(isbn_validate("3-10-031820-X", Some(Isbn10)));

        assert!(isbn_validate("3 10 031820 X", None));
        assert!(!isbn_validate("3 10 031820 X", Some(Isbn13)));
        assert!(isbn_validate("3 10 031820 X", Some(Isbn10)));

        assert!(isbn_validate("310031820X", None));
        assert!(!isbn_validate("310031820X", Some(Isbn13)));
        assert!(isbn_validate("310031820X", Some(Isbn10)));

        assert!(!isbn_validate("3100318209", None));
        assert!(!isbn_validate("3100318209", Some(Isbn13)));
        assert!(!isbn_validate("3100318209", Some(Isbn10)));
    }
}

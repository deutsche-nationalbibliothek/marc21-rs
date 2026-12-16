use std::str::FromStr;

use isbn::{Isbn, Isbn10, Isbn13};
use isni::Isni;
use marc21_stdnum::Issn;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

use crate::pid::isbn::Version;

/// Creates a URN from an ISBN.
///
/// This function creates a URN from an ISBN. The given value is always
/// validated. Both the leading schema ``urn:`` and the namespace
/// identifier ``isbn:`` are returned in lower case. The
/// namespace-specific string (ISBN) uses hyphens by default.
///
/// .. versionadded:: 0.4.0
///
/// .. warning::
///     This functionality is considered unstable. It may be changed at
///     any point without it being considered a breaking change.
///
/// Parameters
/// ----------
/// isbn : str
///     The ISBN to be converted.
///
/// version : {'ISBN-13', 'ISBN-10'}
///     If a version is specified, the provided ISBN is converted to the
///     corresponding version.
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
/// str | None
///     The URN created from the given ISBN.
///
/// Raises
/// ------
/// ValueError
///     If any of the following conditions occur:
///     
///     * the given ISBN is invalid and the ``strict`` flag is set
///     * the ISBN could not be hyphenated due to an invalid range
///     * an invalid ``version`` is passed
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import urn_from_isbn
/// >>>
/// >>> urn_from_isbn("9780201896831")
/// 'urn:isbn:978-0-201-89683-1'
#[pyfunction]
#[pyo3(signature = (isbn, *, version = None, hyphenate = true, strict = false))]
pub fn urn_from_isbn(
    isbn: &str,
    version: Option<Version>,
    hyphenate: bool,
    strict: bool,
) -> PyResult<Option<String>> {
    let isbn: Isbn = match Isbn::from_str(isbn) {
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
                "The value '{isbn}' is not a valid ISBN."
            )));
        }
    };

    let isbn = if hyphenate {
        isbn.hyphenate()
            .map_err(|_| {
                PyValueError::new_err(format!(
                    "The ISBN '{isbn}' could not be hyphenated (invalid range).",
                ))
            })?.to_string()
    } else {
        isbn.to_string()
    };

    Ok(Some(format!("urn:isbn:{isbn}")))
}

/// Creates a URN from an ISSN.
///
/// This function creates a URN from an ISSN. The given value is always
/// validated. Both the leading schema ``urn:`` and the namespace
/// identifier ``issn:`` are returned in lower case.
///
/// .. versionadded:: 0.4.0
///
/// .. warning::
///     This functionality is considered unstable. It may be changed at
///     any point without it being considered a breaking change.
///
/// Parameters
/// ----------
/// issn : str
///     The ISSN to be converted.
///
/// strict : bool, default=False
///     If set, a ``ValueError`` is raised if an invalid ISSN is passed,
///     otherwise ``None`` is returned.
///
/// Returns
/// -------
/// str | None
///     The URN created from the given ISSN.
///
/// Raises
/// ------
/// ValueError
///     If the given ISSN is invalid and the ``strict`` flag is set.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import urn_from_issn
/// >>>
/// >>> urn_from_issn("2191-4664")
/// 'urn:issn:2191-4664'
#[pyfunction]
#[pyo3(signature = (issn, *, strict = false))]
pub fn urn_from_issn(
    issn: &str,
    strict: bool,
) -> PyResult<Option<String>> {
    let issn = match Issn::new(issn) {
        Ok(issn) => issn,
        Err(_) if !strict => return Ok(None),
        Err(_) => {
            return Err(PyValueError::new_err(format!(
                "The value '{issn}' is not a valid ISSN."
            )));
        }
    };

    Ok(Some(format!("urn:issn:{issn}")))
}

/// Creates a URN from an ISNI.
///
/// This function creates a URN from an ISNI. The given value is always
/// validated. Both the leading schema ``urn:`` and the namespace
/// identifier ``isni:`` are returned in lower case.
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
///     The ISNI to be converted.
///
/// strict : bool, default=False
///     If set, a ``ValueError`` is raised if an invalid ISNI is passed,
///     otherwise ``None`` is returned.
///
/// Returns
/// -------
/// str | None
///     The URN created from the given ISNI.
///
/// Raises
/// ------
/// ValueError
///     If the given ISNI is invalid and the ``strict`` flag is set.
///
/// Examples
/// --------
/// >>> from marc21_learn.pid import urn_from_isni
/// >>>
/// >>> urn_from_isni("0000000121241960")
/// 'urn:isni:0000000121241960'
#[pyfunction]
#[pyo3(signature = (isni, *, strict = false))]
pub fn urn_from_isni(
    isni: &str,
    strict: bool,
) -> PyResult<Option<String>> {
    let isni = match Isni::new(isni) {
        Ok(isni) => isni,
        Err(_) if !strict => return Ok(None),
        Err(_) => {
            return Err(PyValueError::new_err(format!(
                "The value '{isni}' is not a valid ISNI."
            )));
        }
    };

    Ok(Some(format!("urn:isni:{isni}")))
}

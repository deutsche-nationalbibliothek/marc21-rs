use issn::Issn;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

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
///     If set, a ``ValueError`` is raised if an invalid ISBN is passed,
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

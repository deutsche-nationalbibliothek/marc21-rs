use marc21_python::io::PyMarcReader;
use marc21_python::{PyMatch, pid};
use pyo3::intern;
use pyo3::prelude::*;

macro_rules! set_name {
    ($python:expr, $module:expr, $name:expr) => {
        $module.setattr("__name__", $name)?;
        $python
            .import(intern!($python, "sys"))?
            .getattr(intern!($python, "modules"))?
            .set_item($name, &$module)?;
    };
}

#[pyfunction]
const fn __version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[pymodule]
fn _runtime(
    py: Python<'_>,
    parent: &Bound<'_, PyModule>,
) -> PyResult<()> {
    // Top-Level Module
    parent.add_wrapped(wrap_pyfunction!(__version))?;
    parent.add_class::<PyMatch>()?;

    // Input/Output
    let m = PyModule::new(parent.py(), "io")?;
    m.add_class::<PyMarcReader>()?;
    parent.add_submodule(&m)?;

    set_name!(py, m, "marc21_learn._runtime.io");

    // PID
    let m = PyModule::new(parent.py(), "pid")?;

    // DOI
    m.add_wrapped(wrap_pyfunction!(pid::doi_from_isbn))?;

    // ISBN
    m.add_wrapped(wrap_pyfunction!(pid::isbn_canonicalize))?;
    m.add_wrapped(wrap_pyfunction!(pid::isbn_find))?;
    m.add_wrapped(wrap_pyfunction!(pid::isbn_findall))?;
    m.add_wrapped(wrap_pyfunction!(pid::isbn_from_doi))?;
    m.add_wrapped(wrap_pyfunction!(pid::isbn_from_urn))?;
    m.add_wrapped(wrap_pyfunction!(pid::isbn_hyphenate))?;
    m.add_wrapped(wrap_pyfunction!(pid::isbn_truncate))?;
    m.add_wrapped(wrap_pyfunction!(pid::isbn_validate))?;

    // ISNI
    m.add_wrapped(wrap_pyfunction!(pid::isni_find))?;
    m.add_wrapped(wrap_pyfunction!(pid::isni_findall))?;
    m.add_wrapped(wrap_pyfunction!(pid::isni_format))?;
    m.add_wrapped(wrap_pyfunction!(pid::isni_from_urn))?;
    m.add_wrapped(wrap_pyfunction!(pid::isni_validate))?;

    // ISSN
    m.add_wrapped(wrap_pyfunction!(pid::issn_find))?;
    m.add_wrapped(wrap_pyfunction!(pid::issn_findall))?;
    m.add_wrapped(wrap_pyfunction!(pid::issn_from_urn))?;
    m.add_wrapped(wrap_pyfunction!(pid::issn_validate))?;

    // ORCID
    m.add_wrapped(wrap_pyfunction!(pid::orcid_find))?;
    m.add_wrapped(wrap_pyfunction!(pid::orcid_findall))?;
    m.add_wrapped(wrap_pyfunction!(pid::orcid_format))?;
    m.add_wrapped(wrap_pyfunction!(pid::orcid_validate))?;

    // URN
    m.add_wrapped(wrap_pyfunction!(pid::urn_from_isbn))?;
    m.add_wrapped(wrap_pyfunction!(pid::urn_from_isni))?;
    m.add_wrapped(wrap_pyfunction!(pid::urn_from_issn))?;

    parent.add_submodule(&m)?;
    set_name!(py, m, "marc21_learn._runtime.pid");

    Ok(())
}

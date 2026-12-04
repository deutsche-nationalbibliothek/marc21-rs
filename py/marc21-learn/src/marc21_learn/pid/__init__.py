"""Utilities for working with persistent identifiers."""

from marc21_learn._runtime.pid import (
    # DOI
    doi_from_isbn,
    # ISBN
    isbn_canonicalize,
    isbn_find,
    isbn_findall,
    isbn_from_doi,
    isbn_from_urn,
    isbn_hyphenate,
    isbn_truncate,
    isbn_validate,
    # ISNI
    isni_format,
    isni_from_urn,
    isni_validate,
    # ISSN
    issn_find,
    issn_findall,
    issn_from_urn,
    issn_validate,
    # URN
    urn_from_isbn,
    urn_from_isni,
    urn_from_issn,
)
from marc21_learn.pid._issn import issn_re

__all__ = [
    # DOI
    "doi_from_isbn",
    # ISBN
    "isbn_canonicalize",
    "isbn_find",
    "isbn_findall",
    "isbn_from_doi",
    "isbn_from_urn",
    "isbn_hyphenate",
    "isbn_truncate",
    "isbn_validate",
    # ISNI
    "isni_format",
    "isni_from_urn",
    "isni_validate",
    # ISSN
    "issn_find",
    "issn_findall",
    "issn_from_urn",
    "issn_re",
    "issn_validate",
    # URN
    "urn_from_isbn",
    "urn_from_isni",
    "urn_from_issn",
]

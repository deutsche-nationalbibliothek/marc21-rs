from marc21_learn import Match
from marc21_learn._typing import (
    IsbnElement,
    IsbnVersion,
    IsniLayout,
    OrcidLayout,
)

# DOI
def doi_from_isbn(
    value: str,
    strict: bool = False,
) -> str | None: ...

# ISBN
def isbn_from_doi(
    value: str,
    *,
    hyphenate: bool = True,
    strict: bool = False,
) -> str | None: ...
def isbn_from_urn(
    value: str,
    *,
    version: IsbnVersion | None = None,
    hyphenate: bool = True,
    strict: bool = False,
) -> str | None: ...
def isbn_hyphenate(
    value: str,
    *,
    version: IsbnVersion | None = None,
    strict: bool = False,
) -> str | None: ...
def isbn_validate(
    value: str,
    *,
    version: IsbnVersion | None = None,
) -> bool: ...
def isbn_canonicalize(
    value: str,
    *,
    hyphenate: bool = True,
    strict: bool = False,
) -> str | None: ...
def isbn_find(haystack: str, *, validate: bool = True) -> Match | None: ...
def isbn_findall(haystack: str, *, validate: bool = True) -> list[Match]: ...
def isbn_truncate(
    value: str,
    *,
    element: IsbnElement = "registrant",
    hyphenate: bool = True,
    strict: bool = False,
) -> str | None: ...

# ISNI
def isni_find(haystack: str, *, validate: bool = False) -> Match | None: ...
def isni_findall(haystack: str, *, validate: bool = False) -> list[Match]: ...
def isni_format(
    isni: str,
    *,
    layout: IsniLayout | None = None,
    strict: bool = False,
) -> str | None: ...
def isni_from_urn(urn: str, *, strict: bool = False) -> str | None: ...
def isni_validate(value: str) -> bool: ...

# ISSN
def issn_find(haystack: str, *, validate: bool = False) -> Match | None: ...
def issn_findall(haystack: str, *, validate: bool = False) -> list[Match]: ...
def issn_from_urn(urn: str, *, strict: bool = False) -> str | None: ...
def issn_validate(value: str) -> bool: ...

# ORCID
def orcid_find(haystack: str, *, validate: bool = False) -> Match | None: ...
def orcid_findall(
    haystack: str,
    *,
    validate: bool = False,
) -> list[Match]: ...
def orcid_format(
    orcid: str,
    *,
    layout: OrcidLayout | None = None,
    strict: bool = False,
) -> str | None: ...
def orcid_validate(value: str) -> bool: ...

# URN
def urn_from_isbn(
    isbn: str,
    *,
    version: IsbnVersion | None = None,
    hyphenate: bool = True,
    strict: bool = False,
) -> str | None: ...
def urn_from_isni(isni: str, *, strict: bool = False) -> str | None: ...
def urn_from_issn(issn: str, *, strict: bool = False) -> str | None: ...

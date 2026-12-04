"""Test Uniform Resource Name (URN) functions."""

import pytest

from marc21_learn.pid import urn_from_isbn, urn_from_isni, urn_from_issn


def test_urn_from_isbn() -> None:
    """Test the `urn_from_isbn` function."""
    assert urn_from_isbn("978-0-201-89683-1") == "urn:isbn:978-0-201-89683-1"
    assert urn_from_isbn("9780201896831") == "urn:isbn:978-0-201-89683-1"
    assert urn_from_isbn("0-201-89683-4") == "urn:isbn:0-201-89683-4"
    assert urn_from_isbn("0201896834") == "urn:isbn:0-201-89683-4"

    # Version
    isbn = "978-0-201-89683-1"
    assert urn_from_isbn(isbn, version=None) == "urn:isbn:978-0-201-89683-1"
    assert urn_from_isbn(isbn, version="ISBN-10") == "urn:isbn:0-201-89683-4"
    assert (
        urn_from_isbn(isbn, version="ISBN-13") == "urn:isbn:978-0-201-89683-1"
    )

    isbn = "0-201-89683-4"
    assert urn_from_isbn(isbn, version=None) == "urn:isbn:0-201-89683-4"
    assert urn_from_isbn(isbn, version="ISBN-10") == "urn:isbn:0-201-89683-4"
    assert (
        urn_from_isbn(isbn, version="ISBN-13") == "urn:isbn:978-0-201-89683-1"
    )

    with pytest.raises(
        ValueError,
        match=r"`version` must be one of {'ISBN-13', 'ISBN-10'}",
    ):
        urn_from_isbn("978-3-10-031820-6", version="ISBN-12")  # ty: ignore

    # Invalid ISBN
    assert not urn_from_isbn("978-0-201-89683-X", strict=False)
    assert not urn_from_isbn("978-0-201-89683-X")

    with pytest.raises(
        ValueError,
        match=r"The value '978-0-201-89683-X' is not a valid ISBN.",
    ):
        urn_from_isbn("978-0-201-89683-X", strict=True)


def test_urn_from_issn() -> None:
    """Test the `urn_from_issn` function."""
    assert urn_from_issn("2191-4664") == "urn:issn:2191-4664"
    assert urn_from_issn("0720-6763") == "urn:issn:0720-6763"

    # Invalid ISSN
    assert not urn_from_issn("2191-466X", strict=False)
    assert not urn_from_issn("2191-466X")

    with pytest.raises(
        ValueError,
        match=r"The value '2191-466X' is not a valid ISSN.",
    ):
        urn_from_issn("2191-466X", strict=True)


def test_urn_from_isni() -> None:
    """Test the `urn_from_isni` function."""
    assert urn_from_isni("0000000121241960") == "urn:isni:0000000121241960"
    assert (
        urn_from_isni("(isni)0000000121241960") == "urn:isni:0000000121241960"
    )
    assert (
        urn_from_isni("ISNI 0000 0001 2124 1960")
        == "urn:isni:0000000121241960"
    )
    assert (
        urn_from_isni("https://isni.org/isni/0000000121241960")
        == "urn:isni:0000000121241960"
    )

    # Invalid ISSN
    assert not urn_from_isni("000000012124196X", strict=False)
    assert not urn_from_isni("000000012124196X")

    with pytest.raises(
        ValueError,
        match=r"The value '000000012124196X' is not a valid ISNI.",
    ):
        urn_from_isni("000000012124196X", strict=True)

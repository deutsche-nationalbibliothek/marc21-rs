"""Test ISSN functions."""

import re

import pytest

from marc21_learn import Match
from marc21_learn.pid import (
    issn_find,
    issn_findall,
    issn_from_urn,
    issn_re,
    issn_validate,
)


def test_issn_find() -> None:
    """Test the `issn_find` function."""
    match = issn_find("eISSN 2191-4664")
    assert isinstance(match, Match)
    assert match.value == "2191-4664"
    assert str(match) == "2191-4664"
    assert match.start == 6
    assert match.end == 15

    assert issn_find("eISSN 2191-4664", validate=True)
    assert not issn_find("eISSN 2191-466X", validate=True)
    assert issn_find("eISSN 2191-4664", validate=False)
    assert issn_find("eISSN 2191-466X", validate=False)

    # seperators
    assert str(issn_find("2191-4664")) == "2191-4664"
    assert str(issn_find("2191\u00ad4664")) == "2191-4664"
    assert str(issn_find("2191\u20104664")) == "2191-4664"
    assert str(issn_find("2191\u20114664")) == "2191-4664"
    assert str(issn_find("2191\u20144664")) == "2191-4664"


def test_issn_findall() -> None:
    """Test the `issn_findall` function."""
    haystack = "eISSN 2191-4664 ISSN 0720-6763"
    matches = issn_findall(haystack)
    assert len(matches) == 2

    assert str(matches[0]) == "2191-4664"
    assert matches[0].value == "2191-4664"
    assert matches[0].start == 6
    assert matches[0].end == 15

    assert str(matches[1]) == "0720-6763"
    assert matches[1].value == "0720-6763"
    assert matches[1].start == 21
    assert matches[1].end == 30

    assert str(issn_find("2191-466X", validate=False)) == "2191-466X"
    assert not issn_find("2191-466X", validate=True)

    assert not issn_find("foobar")


def test_issn_from_urn() -> None:
    """Tests the `issn_from_urn` function."""
    assert issn_from_urn("urn:issn:2191-4664") == "2191-4664"
    assert issn_from_urn("urn:issn:0720-6763") == "0720-6763"

    # prefix and namespace is case-insensitive
    assert issn_from_urn("URN:ISSN:2191-4664") == "2191-4664"
    assert issn_from_urn("URN:ISSN:0720-6763") == "0720-6763"

    # strict
    assert issn_from_urn("urn:issn:2191-466X") is None
    assert issn_from_urn("urn:issn:0720-6760", strict=False) is None

    with pytest.raises(
        ValueError,
        match=r"The extracted value '0720-676X' is not a valid ISSN.",
    ):
        issn_from_urn("urn:issn:0720-676X", strict=True)

    with pytest.raises(
        ValueError,
        match=r"The urn 'urn:foo:0720-6763' is not associated with the 'issn' namespace.",
    ):
        issn_from_urn("urn:foo:0720-6763", strict=True)

    with pytest.raises(
        ValueError,
        match=r"The value 'foo:issn:0720-6763' is not a URN \(missing 'urn:' prefix\).",
    ):
        issn_from_urn("foo:issn:0720-6763", strict=True)


def test_issn_validate() -> None:
    """Tests the `issn_validate` function."""
    assert issn_validate("2194-8860")
    assert issn_validate("2569-7641")
    assert issn_validate("0038-7452")
    assert issn_validate("0720-6763")
    assert issn_validate("2191-4664")
    assert issn_validate("2367-2765")
    assert issn_validate("2509-8586")
    assert issn_validate("1861-6097")
    assert issn_validate("1011-0798")
    assert issn_validate("0040-5329")

    # invalid checksum
    assert not issn_validate("2194-8861")

    # invalid separator
    assert not issn_validate("2194 8860")

    # invalid length
    assert not issn_validate("2194-8860 (ISSN)")

    # invalid size
    assert not issn_validate("2194-886")
    assert not issn_validate("")


def test_issn_re() -> None:
    """Test the `issn_re` function."""
    assert issn_re().fullmatch("2194-8860")
    assert issn_re().search("2194-8860")

    assert issn_re(flags=re.IGNORECASE).fullmatch("1050-124x")
    assert not issn_re().fullmatch("1050-124x")

    assert not issn_re().fullmatch("ISSN 2194-8860")
    assert issn_re().search("ISSN 2194-8860")

    match = issn_re().search("ISSN 2194-8860")
    assert match.span() == (5, 14)
    assert match.group("issn") == "2194-8860"
    assert match.group("left") == "2194"
    assert match.group("right") == "8860"

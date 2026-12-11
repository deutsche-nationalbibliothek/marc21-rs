"""Test ORCID functions."""

import pytest

from marc21_learn import Match
from marc21_learn.pid import (
    orcid_find,
    orcid_findall,
    orcid_format,
    orcid_re,
    orcid_validate,
)


def test_orcid_find() -> None:
    """Tests the `orcid_find` function."""
    match = orcid_find("ORCiD 0009-0000-8366-9524")
    assert isinstance(match, Match)
    assert match.value == "0009-0000-8366-9524"
    assert str(match) == "0009-0000-8366-9524"
    assert match.start == 0
    assert match.end == 25

    match = orcid_find("https://orcid.org/0009-0000-8366-9524")
    assert isinstance(match, Match)
    assert match.value == "0009-0000-8366-9524"
    assert str(match) == "0009-0000-8366-9524"
    assert match.start == 0
    assert match.end == 37

    match = orcid_find("(orcid)0009-0000-8366-9524")
    assert isinstance(match, Match)
    assert match.value == "0009-0000-8366-9524"
    assert str(match) == "0009-0000-8366-9524"
    assert match.start == 0
    assert match.end == 26

    # validate flag
    assert orcid_find("(orcid)0009-0000-8366-9524", validate=True)
    assert orcid_find("(orcid)0009-0000-8366-9524", validate=False)
    assert not orcid_find("(orcid)0009-0000-8366-952X", validate=True)
    assert orcid_find("(orcid)0009-0000-8366-952X", validate=False)

    # missing / wrong prefixes
    assert not orcid_find("http://orcid.org/0009-0000-8366-9524")
    assert not orcid_find("0009-0000-8366-9524")


def test_orcid_findall() -> None:
    """Tests the `orcid_findall` function."""
    matches = orcid_findall("(orcid)0009-0000-8366-9524")
    assert len(matches) == 1
    assert matches[0].value == "0009-0000-8366-9524"
    assert matches[0].start == 0
    assert matches[0].end == 26

    matches = orcid_findall(
        '<a href="https://orcid.org/0009-0000-8366-9524">ORCiD 0009-0000-8366-9524</a>',
    )
    assert len(matches) == 2

    assert matches[0].value == "0009-0000-8366-9524"
    assert matches[0].start == 9
    assert matches[0].end == 46

    assert matches[1].value == "0009-0000-8366-9524"
    assert matches[1].start == 48
    assert matches[1].end == 73

    # validate flag
    matches = orcid_findall("(orcid)0009-0000-8366-9524", validate=True)
    assert len(matches) == 1

    matches = orcid_findall("(orcid)0009-0000-8366-9524", validate=False)
    assert len(matches) == 1

    matches = orcid_findall("(orcid)0009-0000-8366-952X", validate=True)
    assert len(matches) == 0

    matches = orcid_findall("(orcid)0009-0000-8366-952X", validate=False)
    assert len(matches) == 1


def test_orcid_format() -> None:
    """Tests the `orcid_format` function."""
    orcid = "https://orcid.org/0000-0002-2771-9344"

    assert orcid_format(orcid, layout="full") == orcid
    assert orcid_format(orcid, layout="compact") == "0000-0002-2771-9344"
    assert orcid_format(orcid, layout="marc") == "(orcid)0000-0002-2771-9344"

    # strict
    assert orcid_format(orcid, strict=False) == orcid
    assert orcid_format(orcid, strict=True) == orcid

    assert not orcid_format("(orcid)0000-0002-2771-934X", strict=False)
    with pytest.raises(
        ValueError,
        match=r"The given value '\(orcid\)0000-0002-2771-934X' is not a valid ORCID iD.",
    ):
        orcid_format("(orcid)0000-0002-2771-934X", strict=True)

    # invalid layout
    with pytest.raises(
        ValueError,
        match=r"`layout` must be one of {'full', 'compact', 'marc'}, got 'xyz'",
    ):
        orcid_format("(orcid)0000-0002-2771-9344", layout="xyz")  # ty: ignore


def test_orcid_re() -> None:
    """Tests the `orcid_re` function."""
    pattern = orcid_re()

    match = pattern.fullmatch("https://orcid.org/0000-0002-2771-9344")
    assert match.group("orcid") == "0000-0002-2771-9344"
    assert match.group("prefix") == "https://orcid.org/"

    match = pattern.fullmatch("(orcid)0000-0002-2771-9344")
    assert match.group("orcid") == "0000-0002-2771-9344"
    assert match.group("prefix") == "(orcid)"


def test_orcid_validate() -> None:
    """Tests the `orcid_validate` function."""
    assert not orcid_validate("000900008366952X")
    assert not orcid_validate("0009000083669524")
    assert orcid_validate("0009-0000-8366-9524")

    assert not orcid_validate("https://orcid.org/0009000083669524")
    assert orcid_validate("https://orcid.org/0009-0000-8366-9524")

    assert not orcid_validate("(orcid)0009000083669524")
    assert orcid_validate("(orcid)0009-0000-8366-9524")

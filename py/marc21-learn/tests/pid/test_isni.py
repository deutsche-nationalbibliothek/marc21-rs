"""Test ISNI functions."""

import re

import pytest

from marc21_learn import Match
from marc21_learn.pid import (
    isni_find,
    isni_findall,
    isni_format,
    isni_from_urn,
    isni_re,
    isni_validate,
)


def test_isni_find() -> None:
    """Tests the `isni_find` function."""
    match = isni_find("(isni)0000000121241960")
    assert isinstance(match, Match)
    assert match.value == "0000000121241960"
    assert match.start == 0
    assert match.end == 22

    match = isni_find("ISNI 0000 0001 2124 1960")
    assert isinstance(match, Match)
    assert match.value == "0000000121241960"
    assert match.start == 0
    assert match.end == 24

    match = isni_find("ISNI 0000000121241960")
    assert isinstance(match, Match)
    assert match.value == "0000000121241960"
    assert match.start == 0
    assert match.end == 21

    match = isni_find("https://isni.org/isni/0000000121241960")
    assert isinstance(match, Match)
    assert match.value == "0000000121241960"
    assert match.start == 0
    assert match.end == 38

    # validate
    match = isni_find(
        "(isni)000000012124196X, (isni)0000000121241960",
        validate=True,
    )
    assert isinstance(match, Match)
    assert match.value == "0000000121241960"
    assert match.start == 24
    assert match.end == 46

    match = isni_find(
        "(isni)000000012124196X, (isni)0000000121241960",
        validate=False,
    )
    assert isinstance(match, Match)
    assert match.value == "000000012124196X"
    assert match.start == 0
    assert match.end == 22


def test_isni_findall() -> None:
    """Tests the `isni_findall` function."""
    matches = isni_findall(
        "<a href='https://isni.org/isni/0000000121241960'>(isni)0000000121241960</a>",
    )
    assert len(matches) == 2

    assert isinstance(matches[0], Match)
    assert str(matches[0]) == "0000000121241960"
    assert matches[0].value == "0000000121241960"
    assert matches[0].start == 9
    assert matches[0].end == 47

    assert isinstance(matches[1], Match)
    assert str(matches[1]) == "0000000121241960"
    assert matches[1].value == "0000000121241960"
    assert matches[1].start == 49
    assert matches[1].end == 71

    # validate
    matches = isni_findall(
        "<a href='https://isni.org/isni/000000012124196X'>(isni)0000000121241960</a>",
        validate=True,
    )
    assert len(matches) == 1
    assert isinstance(matches[0], Match)
    assert str(matches[0]) == "0000000121241960"
    assert matches[0].value == "0000000121241960"
    assert matches[0].start == 49
    assert matches[0].end == 71

    matches = isni_findall(
        "<a href='https://isni.org/isni/000000012124196X'>(isni)0000000121241960</a>",
        validate=False,
    )
    assert len(matches) == 2

    assert isinstance(matches[0], Match)
    assert str(matches[0]) == "000000012124196X"
    assert matches[0].value == "000000012124196X"
    assert matches[0].start == 9
    assert matches[0].end == 47

    assert isinstance(matches[1], Match)
    assert str(matches[1]) == "0000000121241960"
    assert matches[1].value == "0000000121241960"
    assert matches[1].start == 49
    assert matches[1].end == 71


def test_isni_format() -> None:
    """Tests the `isni_format` function."""
    assert isni_format("0000000121241960") == "0000000121241960"

    assert (
        isni_format("0000000121241960", layout="compact")
        == "0000000121241960"
    )
    assert (
        isni_format("0000000121241960", layout="isni.org")
        == "https://isni.org/isni/0000000121241960"
    )
    assert (
        isni_format("0000000121241960", layout="display")
        == "ISNI 0000 0001 2124 1960"
    )
    assert (
        isni_format("0000000121241960", layout="marc")
        == "(isni)0000000121241960"
    )

    # invalid layout
    with pytest.raises(
        ValueError,
        match=r"`layout` must be one of {'compact', 'display', 'insi.org', 'marc'}, got 'foobar'",
    ):
        isni_format("0000000121241960", layout="foobar")  # ty: ignore

    # strict
    assert not isni_format("000000012124196Y", strict=False)
    assert not isni_format("000000012124196Y")

    with pytest.raises(
        ValueError,
        match=r"The given value '000000012124196X' is not a valid ISNI.",
    ):
        isni_format("000000012124196X", strict=True)


def test_isni_from_urn() -> None:
    """Tests the `isni_from_urn` function."""
    assert isni_from_urn("urn:isni:0000000121241960") == "0000000121241960"
    assert isni_from_urn("URN:ISNI:0000000121241960") == "0000000121241960"

    # strict
    assert isni_from_urn("urn:isni:000000012124196X") is None

    with pytest.raises(
        ValueError,
        match=r"The extracted value '000000012124196X' is not a valid ISNI.",
    ):
        isni_from_urn("urn:isni:000000012124196X", strict=True)

    with pytest.raises(
        ValueError,
        match=r"The urn 'urn:foo:0000000121241960' is not associated with the 'isni' namespace.",
    ):
        isni_from_urn("urn:foo:0000000121241960", strict=True)

    with pytest.raises(
        ValueError,
        match=r"The value 'foo:issn:0000000121241960' is not a URN \(missing 'urn:' prefix\).",
    ):
        isni_from_urn("foo:issn:0000000121241960", strict=True)


def test_isni() -> None:
    """Tests the `isni_re` function."""
    pattern = isni_re()

    match = pattern.fullmatch("https://isni.org/isni/0000000122905087")
    assert isinstance(match, re.Match)
    assert match.group("isni") == "0000000122905087"
    assert match.group("prefix") == "https://isni.org/isni/"

    match = pattern.fullmatch("(isni)0000000122905087")
    assert isinstance(match, re.Match)
    assert match.group("isni") == "0000000122905087"
    assert match.group("prefix") == "(isni)"

    match = pattern.fullmatch("ISNI 0000 0001 2290 5087")
    assert isinstance(match, re.Match)
    assert match.group("isni") == "0000 0001 2290 5087"
    assert match.group("prefix") == "ISNI "


def test_isni_validate() -> None:
    """Test the `isni_validate` function."""
    # compact form
    assert not isni_validate("0000000122905089")
    assert isni_validate("0000000122905087")

    # human-readable, print
    assert not isni_validate("ISNI 0000000122905087")
    assert not isni_validate("ISNI 0000-0001-2290-5087")
    assert not isni_validate("ISNI 0000 0001 2290 508X")
    assert isni_validate("ISNI 0000 0001 2290 5087")

    # URI
    assert not isni_validate("https://www.isni.org/isni/0000000122905087")
    assert not isni_validate("http://isni.org/isni/0000000122905087")
    assert not isni_validate("https://isni.org/isni/000000012290508X")
    assert isni_validate("https://isni.org/isni/0000000122905087")

    # LOC/MARC21
    assert not isni_validate("(isni)0000 0001 2290 5087")
    assert not isni_validate("(isni)0000-0001-2290-5087")
    assert not isni_validate("(isni)000000012290508X")
    assert not isni_validate("(ISNI)0000000122905087")
    assert isni_validate("(isni)0000000122905087")

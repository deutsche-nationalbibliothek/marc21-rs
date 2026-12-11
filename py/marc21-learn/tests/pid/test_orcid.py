"""Test ORCID functions."""

from marc21_learn import Match
from marc21_learn.pid import orcid_find, orcid_findall, orcid_validate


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


def test_orcid_validate() -> None:
    """Tests the `orcid_validate` function."""
    assert not orcid_validate("000900008366952X")
    assert not orcid_validate("0009000083669524")
    assert orcid_validate("0009-0000-8366-9524")

    assert not orcid_validate("https://orcid.org/0009000083669524")
    assert orcid_validate("https://orcid.org/0009-0000-8366-9524")

    assert not orcid_validate("(orcid)0009000083669524")
    assert orcid_validate("(orcid)0009-0000-8366-9524")

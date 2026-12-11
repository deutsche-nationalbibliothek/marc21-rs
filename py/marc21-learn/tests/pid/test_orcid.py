"""Test ORCID functions."""

from marc21_learn import Match
from marc21_learn.pid import orcid_find, orcid_validate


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


def test_orcid_validate() -> None:
    """Tests the `orcid_validate` function."""
    assert not orcid_validate("000900008366952X")
    assert not orcid_validate("0009000083669524")
    assert orcid_validate("0009-0000-8366-9524")

    assert not orcid_validate("https://orcid.org/0009000083669524")
    assert orcid_validate("https://orcid.org/0009-0000-8366-9524")

    assert not orcid_validate("(orcid)0009000083669524")
    assert orcid_validate("(orcid)0009-0000-8366-9524")

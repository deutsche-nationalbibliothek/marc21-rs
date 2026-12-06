"""Test ORCID functions."""

from marc21_learn.pid import orcid_validate


def test_orcid_validate() -> None:
    """Tests the `orcid_validate` function."""
    assert not orcid_validate("000900008366952X")
    assert not orcid_validate("0009000083669524")
    assert orcid_validate("0009-0000-8366-9524")

    assert not orcid_validate("https://orcid.org/0009000083669524")
    assert orcid_validate("https://orcid.org/0009-0000-8366-9524")

    assert not orcid_validate("(orcid)0009000083669524")
    assert orcid_validate("(orcid)0009-0000-8366-9524")

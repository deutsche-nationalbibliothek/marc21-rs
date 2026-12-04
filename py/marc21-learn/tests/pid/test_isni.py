"""Test ISNI functions."""

from marc21_learn.pid import isni_validate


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

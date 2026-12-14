"""Utilities for working with ORCID iDs."""

import re

from marc21_learn._runtime.pid import (
    orcid_find,
    orcid_findall,
    orcid_format,
    orcid_validate,
)

__all__ = [
    "orcid_find",
    "orcid_findall",
    "orcid_format",
    "orcid_re",
    "orcid_validate",
]


def orcid_re(
    *,
    flags: re.RegexFlag = re.NOFLAG,
) -> re.Pattern:
    """
    Return a regular expression to match a ORCID iD.

    .. currentmodule:: marc21_learn.pid

    The returned regular expression matches all ORCID iDs that begin with
    either the prefix ``https://orcid.org/`` or ``(orcid)``. The expression
    accepts ORCID iDs from the ranges ``0000-0001-5000-0007`` through
    ``0000-0003-5000-0001`` and ``0009-0000-0000-0000`` through
    ``0009-0010 -000-00000``. The regex attempts to map these ranges as
    accurately as possible, but unfortunately, false positives may also be
    returned. Therefore, it is strongly recommended to validate the results
    using :py:func:`orcid_validate`, which performs a precise check of the
    ranges as well as a checksum validation.

    .. versionadded:: 0.5.0

    Parameters
    ----------
    flags : re.RegexFlag
        Additional regex matching flags.

    Returns
    -------
    pattern : re.Pattern
        Returns the compiled regular expression.

    See Also
    --------
    orcid_find : Find the first ORCID iD in the given haystack.
    orcid_findall : Find all non-overlapping ORCID iDs in the given haystack.

    Examples
    --------
    >>> from marc21_learn.pid import orcid_re
    >>>
    >>> pattern = orcid_re()
    >>> assert pattern.fullmatch("https://orcid.org/0009-0000-8366-9524")
    >>> assert pattern.search("(orcid)0009-0000-8366-9524")

    The regular expression uses the two named groups ``orcid`` and ``prefix``
    to access the prefix (``https://orcid.org`` or ``(orcid)``) and the
    ORCID iD:

    >>> match = pattern.fullmatch("https://orcid.org/0009-0000-8366-9524")
    >>> match.group("orcid")
    '0009-0000-8366-9524'
    >>> match.group("prefix")
    'https://orcid.org/'

    Notes
    -----
    The underlying regular expression does not use the anchors ``^`` or ``$``
    in order to take advantage of Python's regex API (:py:func:`re.fullmatch`,
    :py:func:`re.prefixmatch`, etc.).
    """
    return re.compile(
        r"""
            (?P<prefix>(?:https:\/\/orcid\.org/|\(orcid\)))
            (?P<orcid>(?:
                  0000-000(?:1-[5-9]|2-\d|3-[0-5])\d{3}-\d{3}[\dX]
                | 0009-00[01]\d-\d{4}-\d{3}[\dX]
            ))
        """,
        re.VERBOSE | re.ASCII | flags,
    )

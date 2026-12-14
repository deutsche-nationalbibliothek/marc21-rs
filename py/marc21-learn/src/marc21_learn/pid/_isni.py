"""Utilities for working with ISNIs."""

import re

from marc21_learn._runtime.pid import (
    isni_find,
    isni_findall,
    isni_format,
    isni_from_urn,
    isni_validate,
)

__all__ = [
    "isni_find",
    "isni_findall",
    "isni_format",
    "isni_from_urn",
    "isni_re",
    "isni_validate",
]


def isni_re(
    *,
    flags: re.RegexFlag = re.NOFLAG,
) -> re.Pattern:
    r"""
    Return a regular expression to match an ISNI.

    .. currentmodule:: marc21_learn.pid

    The returned regular expression matches all ISNI that begin with
    either the prefix ``https://isni.org/isni/``, ``ISNI\s`` or ``(isni)``.
    It is strongly recommended to validate the results using
    :py:func:`isni_validate`, which performs a checksum validation.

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
    isni_find : Find the first ISNI in the given haystack.
    isni_findall : Find all non-overlapping ISNIs in the given haystack.

    Examples
    --------
    >>> from marc21_learn.pid import isni_re
    >>>
    >>> pattern = isni_re()
    >>> assert pattern.fullmatch("https://isni.org/isni/0000000121241960")
    >>> assert pattern.fullmatch("(isni)0000000121241960")
    >>> assert pattern.fullmatch("ISNI 0000 0001 2124 1960")
    >>> assert pattern.search("My ISNI 0000 0001 2124 1960")

    The regular expression uses the two named groups ``isni`` and ``prefix``
    to access the prefix (``https://isni.org/isni/``, ``ISNI\s`` or ``(isni)``)
    and the extracted ISNI:

    >>> match = pattern.fullmatch("https://isni.org/isni/0000000121241960")
    >>> match.group("isni")
    '0000000121241960'
    >>> match.group("prefix")
    'https://isni.org/isni/'

    Notes
    -----
    The underlying regular expression does not use the anchors ``^`` or ``$``
    in order to take advantage of Python's regex API (:py:func:`re.fullmatch`,
    :py:func:`re.prefixmatch`, etc.).
    """
    return re.compile(
        r"""
            (?P<prefix>https:\/\/isni\.org\/isni\/|\(isni\)|ISNI\s)
            (?P<isni>\d{4}\s?\d{4}\s?\d{4}\s?\d{3}[\dX])
        """,
        re.VERBOSE | re.ASCII | flags,
    )

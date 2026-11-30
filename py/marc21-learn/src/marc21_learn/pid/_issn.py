"""Utilities for working with ISSN."""

import re


def issn_re(
    *,
    flags: re.RegexFlag = re.NOFLAG,
) -> re.Pattern:
    """
    Return a regular expression to match an ISSN.

    .. versionadded:: 0.4.0

    Parameters
    ----------
    flags : re.RegexFlag
        Additional regex matching flags.

    Returns
    -------
    pattern : re.Pattern
        Returns the compiled regular expression.

    Examples
    --------
    >>> from marc21_learn.pid import issn_re
    >>>
    >>> pattern = issn_re()
    >>> assert pattern.fullmatch("2191-4664")
    >>> assert pattern.search("ISSN 2191-4664")

    The regular expression uses the named groups `issn` for the complete ISSN,
    `left` for the first group of four digits, and `right` for the second
    group of three digits plus the checksum:

    >>> match = pattern.fullmatch("2191-4664")
    >>> match.group("issn")
    '2191-4664'
    >>> match.group("left")
    '2191'
    >>> match.group("right")
    '4664'

    Notes
    -----
    The underlying regular expression does not use the anchors ``^`` or ``$``
    in order to take advantage of Python's regex API (:py:func:`re.fullmatch`,
    :py:func:`re.prefixmatch`, etc.).
    """
    return re.compile(
        r"(?P<issn>(?P<left>[0-9]{4})-(?P<right>[0-9]{3}[0-9X]))",
        re.ASCII | flags,
    )

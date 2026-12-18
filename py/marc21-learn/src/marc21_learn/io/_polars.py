"""Polars I/O Plugin."""

from collections.abc import Iterable
from glob import glob
from pathlib import Path
from typing import TYPE_CHECKING

import polars as pl
from polars.io.plugins import register_io_source

from marc21_learn._runtime.io import MarcReader

if TYPE_CHECKING:
    from collections.abc import Iterator


def _normalize_source(
    sources: str | Path,
    *,
    use_glob: bool,
) -> list[Path]:
    paths: list[Path] = []

    if isinstance(sources, str):
        if use_glob:
            paths = [Path(p) for p in glob(sources) if Path(p).is_file()]  # noqa: PTH207
            if not paths:
                msg = "Empty glob pattern"
                raise FileNotFoundError(msg)
        elif (path := Path(sources)).is_file():
            paths.append(path)
        else:
            msg = f"No such file: {sources}"
            raise FileNotFoundError(msg)
    elif isinstance(sources, Path):
        if sources.is_file():
            paths.append(sources)
        else:
            msg = f"No such file: {sources}"
            raise FileNotFoundError(msg)

    return paths


def _prepare_sources(
    sources: str | Path | Iterable[Path | str],
    *,
    use_glob: bool,
) -> list[Path]:
    paths: list[Path] = []

    if isinstance(sources, (str, Path)):
        sources = [sources]

    if isinstance(sources, Iterable):
        for source in sources:
            paths += _normalize_source(source, use_glob=use_glob)

    return paths


def _prepare_header(
    header: str | list[str] | None,
    reader: MarcReader,
) -> list[str]:
    if not header:
        header = reader.names()
    elif isinstance(header, str):
        header = list(map(str.strip, header.split(",")))

    if len(header) != reader.width():
        msg = (
            "The length of the header does not match the width of the query."
        )
        raise ValueError(msg)

    seen = set()
    dups = set()

    for name in header:
        if name in seen:
            dups.add(name)
        else:
            seen.add(name)

    if dups:
        msg = (
            "Column names must always be unique."
            f"The following names are duplicates: {dups}."
        )
        raise ValueError(msg)

    return header


def parse_schema(header: list[str], dtypes: list[str]) -> pl.Schema:
    mapping = {}

    for key, dtype in zip(header, dtypes, strict=True):
        match dtype:
            case "uint32":
                mapping[key] = pl.UInt32
            case "char" | "string" | _:
                mapping[key] = pl.String

    return pl.Schema(mapping)


def scan_marc21(
    sources: str | Path | Iterable[Path | str],
    query: str,
    *,
    header: str | list[str] | None = None,
    where: str | None = None,
    skip_invalid: bool = True,
    glob: bool = False,
) -> pl.LazyFrame:
    """
    Read and project MARC21 files into a LazyFrame.

    Parameters
    ----------
    sources
        Path(s) to MARC21 files. Files with `.gz` (Gzip) or `.zst`
        (Zstandard) suffix are automatically decompressed.

    query
        A query that defines the projection to be performed.

    header
        Specify the column names either as a list or as a string (comma-
        separated list). Any column names specified using an ``AS`` clause are
        overridden by this parameter. The number of columns must always match
        the width of the query, and the column names must always be unique;
        there must be no duplicates.

    where
        A filter expression (record matcher) used to filter records in advance.
        This prevents unnecessary memory allocations and thereby improves
        significantly the performance of the query execution.

    skip_invalid
        Whether to skip invalid records or not (default ``True``).

    glob
        When set, all sources of type ``str`` are interpreted as glob patterns.

    Raises
    ------
    ValueError
        - The number of columns does not match the width of the query
          (``header`` parameter)
        - The column names are not unique (``header`` parameter,
          ``AS`` clause)

    UnicodeDecodeError
        If the record does not contain valid UTF-8 values.

    See Also
    --------
    read_marc21 : Read and project MARC21 files into a DataFrame.

    Examples
    --------
    >>> from marc21_learn.io import scan_marc21
    >>> df = scan_marc21("../tests/data/ada.mrc.gz", "001 AS `cn`").collect()
    >>> df
    shape: (1, 1)
    ┌───────────┐
    │ cn        │
    │ ---       │
    │ str       │
    ╞═══════════╡
    │ 119232022 │
    └───────────┘
    """
    reader = MarcReader(
        _prepare_sources(sources, use_glob=glob),
        query,
        skip_invalid=skip_invalid,
        where=where,
    )

    header = _prepare_header(header, reader)
    schema = parse_schema(header, reader.dtypes())

    def source_generator(
        with_columns: list[str] | None,
        predicate: pl.Expr | None,
        n_rows: int | None,
        batch_size: int | None,
    ) -> Iterator[pl.DataFrame]:

        if batch_size is None:
            batch_size = 100

        while n_rows is None or n_rows > 0:
            if n_rows is not None:
                batch_size = min(batch_size, n_rows)

            rows = []

            for _ in range(batch_size):
                try:
                    row = next(reader)
                    rows.append(row)
                except StopIteration:
                    n_rows = 0
                    break

            df = pl.from_records(rows, schema=schema, orient="row")

            if n_rows is not None:
                n_rows -= df.height

            if with_columns is not None:
                df = df.select(with_columns)

            if predicate is not None:
                df = df.filter(predicate)

            yield df

    return register_io_source(io_source=source_generator, schema=schema)


def read_marc21(
    sources: str | Path | list[str] | list[Path],
    query: str,
    *,
    header: str | list[str] | None = None,
    where: str | None = None,
    skip_invalid: bool = True,
    glob: bool = False,
) -> pl.DataFrame:
    """
    Read and project MARC21 files into a DataFrame.

    Parameters
    ----------
    sources
        Path(s) to MARC21 files. Files with `.gz` (Gzip) or `.zst`
        (Zstandard) suffix are automatically decompressed.

    query
        A query that defines the projection to be performed.

    header
        Specify the column names either as a list or as a string (comma-
        separated list). Any column names specified using an ``AS`` clause are
        overridden by this parameter. The number of columns must always match
        the width of the query, and the column names must always be unique;
        there must be no duplicates.

    where
        A filter expression (record matcher) used to filter records in advance.
        This prevents unnecessary memory allocations and thereby improves
        significantly the performance of the query execution.

    skip_invalid
        Whether to skip invalid records or not (default ``True``).

    glob
        When set, all sources of type ``str`` are interpreted as glob patterns.

    Raises
    ------
    ValueError
        - The number of columns does not match the width of the query
          (``header`` parameter)
        - The column names are not unique (``header`` parameter,
          ``AS`` clause)

    UnicodeDecodeError
        If the record does not contain valid UTF-8 values.

    See Also
    --------
    scan_marc21 : Read and project MARC21 files into a LazyFrame.

    Examples
    --------
    >>> from marc21_learn.io import read_marc21
    >>> df = read_marc21("../tests/data/ada.mrc.gz", "001 AS `cn`")
    >>> df
    shape: (1, 1)
    ┌───────────┐
    │ cn        │
    │ ---       │
    │ str       │
    ╞═══════════╡
    │ 119232022 │
    └───────────┘
    """
    return scan_marc21(
        sources,
        query,
        header=header,
        where=where,
        skip_invalid=skip_invalid,
        glob=glob,
    ).collect()

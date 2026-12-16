# marc21-stdnum

[![docs.rs](https://img.shields.io/docsrs/marc21-stdnum?label=Documentation)](https://docs.rs/marc21-stdnum/latest/marc21-stdnum/)
[![crates.io](https://img.shields.io/crates/v/marc21-stdnum)](https://crates.io/crates/marc21-stdnum)
[![License](https://img.shields.io/github/license/deutsche-nationalbibliothek/marc21-rs?color=blue)](./LICENSE)

This library provides data types for working with standard numbers—such
as ISBNs, ISSNs, or ORCID iDs—that are frequently used in the context of
bibliographic metadata or authority data.

The library is used by the following projects:

* [pica] (CLI) — to find invalid standard numbers in PICA+ records using the [check][check2] command
* [marc21] (CLI) — to find invalid standard numbers in MARC21 records using the [check] command
* [marc21-learn] (Python) — provides [utility functions] for working with standard numbers
* [datashed] (CLI) - to [extract standard numbers] from fulltext documents

This project is developed by the Metadata Department of the [German National
Library] (DNB). It is used for data analysis and for automating metadata
workflows (data engineering) as part of automatic subject indexing.

## Contributing

All contributors are required to "sign-off" their commits (using `git commit
-s`) to indicate that they have agreed to the [Developer Certificate of
Origin][DCO].

## License

This project is licensed under the [European Union Public License 1.2](./LICENSE).

[check2]: https://deutsche-nationalbibliothek.github.io/pica-rs/commands/check.html#issn
[check]: https://deutsche-nationalbibliothek.github.io/marc21-rs/marc21-cli/reference/commands/marc21-check.html
[datashed]: https://deutsche-nationalbibliothek.github.io/dataset-tools/index.html#datashed
[DCO]: https://developercertificate.org
[extract standard numbers]: https://deutsche-nationalbibliothek.github.io/dataset-tools/getting-started/datashed.html#bibliographic-references
[German National Library]: https://dnb.de/
[marc21]: https://deutsche-nationalbibliothek.github.io/marc21-rs/marc21-cli/
[marc21-learn]: https://pypi.org/project/marc21-learn/
[pica]: https://deutsche-nationalbibliothek.github.io/pica-rs/
[utility functions]: https://deutsche-nationalbibliothek.github.io/marc21-rs/marc21-learn/reference/pid.html#international-standard-serial-number-issn

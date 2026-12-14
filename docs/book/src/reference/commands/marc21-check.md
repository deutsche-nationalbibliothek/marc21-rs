# marc21-check(1)

## NAME

*marc21-check* --- Validate records against rule sets

## SYNOPSIS

`marc21 check` [_options_] [_path_]...


## DESCRIPTION

The `check` command can be used to verify whether records conform to
a set of rules. The rules are defined by the user and are referenced
by a unique identifier that can be chosen freely. When the command is
executed, the input records are checked against each rule. If validation
for a rule fails, the record is written to the output along with the
control number (field 001), an error message, and the rule’s identifier.
By default, the output is in [DVRF] format.

A set of rules is defined in [TOML] format and contains a list of
rule definitions. The rule set can optionally be restricted using
the (global) `scope` option. The rules contained in the file are then
checked only for the records within the scope. In the following example,
two rules with the identifiers `RULE001` and `RULE002` are defined. In
accordance with the scope, these rules are applied only to authority
records.

```toml
scope = 'ldr.type == "z"'

[rule.R001]
message = 'invalid field ABC'
...

[rule.R002]
message = 'invalid field DEF'
...
```

A rule consists, in addition to the identifier, of a error `message`
(required),  a (local) `scope`, the error `level` (`warning`, `info`,
`error`), and the the `validator` specification (required). Depending on the
selected [validator], there might be additional required fields.

The output format is automatically determined based on the file extension.
The following formats are supported: [DVRF] format (file extension `.json`),
CSV format (file extension `.csv`), text format (file extension `.txt`). Each
of them can be compressed by appending `.gz` (Gzip) or `.zst` (Zstandard),
e.g. `.csv.zst`. If the format cannot be determined based on the file
extension, the [DVRF] format is used by default. In text
format, the control number is written to the output line by line without any
additional information.

In the following example, the records in the file `DUMP.mrc.gz` are checked
against the two rule sets `gnd.toml` and `dnb.toml`; the output is in [DVRF]
format:

```console,ignore
$ marc21 check -s -R gnd.toml -R dnb.toml DUMP.mrc.gz -o result.json
```


## VALIDATORS

### Datetime

The *datetime validator* checks whether a field contains a valid date or
time. The values to be validated are specified using the `path` option,
which expects a [path] expression. The date format can be specified using the
`format` option; by default, the `%Y-%m-%d` format is used. 

```toml
[rule.DATETIME-001]
validator = 'datetime'
format = "%Y%m%d"
path = '005[0:8]'

[rule.DATETIME-002]
validator = 'datetime'
format = "%y%m%d"
path = '008[0:6]'

[rule.DATETIME-003]
validator = 'datetime'
format = "%Y%m%d"
path = '883/*.[dx]'
```

The validator supports the following options/flags:

`path = <path>`
  : A [path] expression which specifies the values to be checked.
  
`format = <format>`
  : A "printf"-style format, which specifies the format of the date or
    datetime (default `%Y-%m-%d`).

`scope = <record-matcher>`
  : Only records that meet the specified [record matcher] are checked.

`invert-matcher = true | false`
  : If this flag is set, the result is inverted: A record fails
    validation if the filter expression is `false`.

### Duplicates

The *duplicates validator* can be used to verify whether a value — or a
combination of multiple values — appears more than once. The default threshold
is `2` and can be changed using the `threshold` option. The following rule
checks whether there are values (rows of the query) in subfield `a` of data
field `041` that appear more than twice:

```toml
[rule.DUPLICATE-LANGUAGE-CODES]
validator = 'duplicates'
query = '041.a'
```

The validator supports the following options/flags:

`query = <query>`
  : A [query] whose values are checked for duplicates.
  
`threshold = <n>`
  : The threshold value at which a row is considered a duplicate.

`separator = <sep>`
  : The separator used to join the individual columns of the query.This is
    only necessary if a duplicate was found; in that case, it is written to
    the output.

`scope = <record-matcher>`
  : Only records that meet the specified [record matcher] are checked.

`invert-matcher = true | false`
  : If this flag is set, the result is inverted: A record fails
    validation if the filter expression is `false`.


### Filter

The *filter validator* checks whether a record matches a filter criterion
([record matcher]). Unless explicitly stated by the `invert-match` flag,
the validation fails if the record match the filter expression. The filter
expression must therefore be constructed in such a way that it identifies
invalid records.

In the following example, the field `075` is checked to ensure that only valid
entity codes appear in the subfield `$b` when the subfield `$2` is set to the
value `gndgen`. The validation of a record fails if a value is found in the
field `$b` that is not `b`, `f`, `g`, `p`, `s`, or `u`.

```toml
[rule.GND-001-INVALID-ENTITY-CODE]
message = 'invalid entity code'
validator = 'filter'
filter = '075{ b not in ["b", "f", "g", "p", "s", "u"] && 2 == "gndgen" }'
```

The validator supports the following options/flags:

`filter = <record-matcher>`
  : A [record matcher] expression that is evaluated against the record.

`invert-matcher = true | false`
  : If this flag is set, the result is inverted: A record fails
    validation if the filter expression is `false`.


### ISBN

The *isbn* validator checks whether the content of a field contains a
valid ISBN. The `format` option can be used to specify whether to check
only for valid ISBN-13s or for ISBN-10s.

```toml
[rule.ISBN]
validator = 'isbn'
path = '020.a'
```

The validator supports the following options/flags:

`path = <path>`
  : A [path] expression which specifies the values to be checked.

`format = isbn13 | isbn10`
  : Whether to check only for ISBN-13 or ISBN-10. If this option is not
    specified, both ISBN-13 and ISBN-10 are allowed.

`scope = <record-matcher>`
  : Only records that meet the specified [record matcher] are checked.

`invert-matcher = true | false`
  : If this flag is set, the result is inverted: A record fails
    validation if the filter expression is `false`.


### ORCID

The *orcid* validator checks whether the content of a field contains a
valid [Open Researcher and Contributor ID] (ORCID). Validation fails if
the ORCID does not match one of the following formats, the check digit
is incorrect, or the ORCID falls outside the ISNI ranges in which ORCIDs
are allocated.

* `NNNN-NNNN-NNNN-NNNC` (compact)
* `https://orcid.org/NNNNNNNNNNNNNNNC` (URL)
* `(orcid)NNNNNNNNNNNNNNNC` (LOC, MARC21)

```toml
[rule.ORCID]
validator = 'orcid'
path = '024/7#{ a | 2 == "orcid" }'
```

The validator supports the following options/flags:

`path = <path>`
  : A [path] expression which specifies the values to be checked.
  
`scope = <record-matcher>`
  : Only records that meet the specified [record matcher] are checked.

`invert-matcher = true | false`
  : If this flag is set, the result is inverted: A record fails
    validation if the filter expression is `false`.


### ISNI

The *isni* validator checks whether the content of a field contains a
valid [International Standard Name Identifier] (ISNI). Validation fails
if the ISNI does not match any of the following formats or if the check
digit C is incorrect:

* `NNNNNNNNNNNNNNNC` (compact, default)
* `ISNI NNNN NNNN NNNN NNNC` (human-readable, print)
* `https://isni.org/isni/NNNNNNNNNNNNNNNC` (URL)
* `(isni)NNNNNNNNNNNNNNNC` (LOC, MARC21)

```toml
[rule.ISNI]
validator = 'isni'
path = '024/7#{ a | 2 == "isni" }'
```

The validator supports the following options/flags:

`path = <path>`
  : A [path] expression which specifies the values to be checked.
  
`scope = <record-matcher>`
  : Only records that meet the specified [record matcher] are checked.

`invert-matcher = true | false`
  : If this flag is set, the result is inverted: A record fails
    validation if the filter expression is `false`.


### ISSN

The *issn* validator checks whether the content of a field contains a valid
[International Standard Serial Number] (ISSN).

```toml
[rule.ISSN]
validator = 'issn'
path = '02[23]/*.a'
```

The validator supports the following options/flags:

`path = <path>`
  : A [path] expression which specifies the values to be checked.
  
`scope = <record-matcher>`
  : Only records that meet the specified [record matcher] are checked.

`invert-matcher = true | false`
  : If this flag is set, the result is inverted: A record fails
    validation if the filter expression is `false`.

## OPTIONS

### FILTER OPTIONS

{{ #include filter-opts.md }}

### COMMON OPTIONS

{{ #include common-opts.md }}

## EXIT STATUS

{{ #include exit-status.md }}


[DVRF]: https://gbv.github.io/data-validation-report-format/
[International Standard Name Identifier]: https://en.wikipedia.org/wiki/International_Standard_Name_Identifier
[International Standard Serial Number]: https://en.wikipedia.org/wiki/ISSN
[Open Researcher and Contributor ID]: https://en.wikipedia.org/wiki/ORCID
[path]: ../../concepts/query-and-path.md#path
[query]: ../../concepts/query-and-path.md#query
[record matcher]: ../../concepts/record-matcher.md
[TOML]: https://toml.io/en/
[validator]: #validators

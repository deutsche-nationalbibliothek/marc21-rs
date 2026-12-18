# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_marc21_global_optspecs
    string join \n h/help V/version
end

function __fish_marc21_needs_command
    # Figure out if the current invocation already has a command.
    set -l cmd (commandline -opc)
    set -e cmd[1]
    argparse -s (__fish_marc21_global_optspecs) -- $cmd 2>/dev/null
    or return
    if set -q argv[1]
        # Also print the command, so this can be used to figure out what it is.
        echo $argv[1]
        return 1
    end
    return 0
end

function __fish_marc21_using_subcommand
    set -l cmd (__fish_marc21_needs_command)
    test -z "$cmd"
    and return 1
    contains -- $cmd[1] $argv
end

complete -c marc21 -n "__fish_marc21_needs_command" -s h -l help -d 'Print help'
complete -c marc21 -n "__fish_marc21_needs_command" -s V -l version -d 'Print version'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "check" -d 'Validate records against rule sets'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "concat" -d 'Concatenate records from multiple inputs'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "cat" -d 'Concatenate records from multiple inputs'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "count" -d 'Prints the number of records in the input data'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "cnt" -d 'Prints the number of records in the input data'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "dedup" -d 'Remove duplicate records from the input'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "describe" -d 'Creates a frequency table of all subfield codes'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "filter" -d 'Filter records that fulfill a specified condition'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "frequency" -d 'Compute a frequency table of values'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "freq" -d 'Compute a frequency table of values'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "glimpse" -d 'Print a dense preview of a data field'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "grep" -d 'Search for records whose values match a pattern'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "hash" -d 'Compute SHA-256 checksum of records'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "invalid" -d 'Output invalid records that cannot be decoded'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "partition" -d 'Partition records by values'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "print" -d 'Print records in human readable format'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "sample" -d 'Select a random permutation of records'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "select" -d 'Transforms records into CSV or TSV format'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "skosify" -d 'Convert records to SKOS/RDF'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "split" -d 'Splits a list of records into chunks'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "build-completion" -d 'Generate shell completions (e.g. Bash or ZSH)'
complete -c marc21 -n "__fish_marc21_needs_command" -f -a "build-man"
complete -c marc21 -n "__fish_marc21_using_subcommand check" -s R -l rule-set -d 'A set of rules to be checked' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand check" -s o -l output -d 'Write output to <filename> instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand check" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand check" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand check" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand check" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand check" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand check" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand check" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand check" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand check" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand check" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand check" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand check" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand check" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -l tee -d 'Write to another output file at the same time' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -s o -l output -d 'Write output to <filename> instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -s a -l append -d 'Append to the given file, do not overwrite'
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand concat" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -l tee -d 'Write to another output file at the same time' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -s o -l output -d 'Write output to <filename> instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -s a -l append -d 'Append to the given file, do not overwrite'
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand cat" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand count" -s o -l output -d 'Write output to FILENAME instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand count" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand count" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand count" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand count" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand count" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand count" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand count" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand count" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand count" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand count" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand count" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand count" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand count" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand cnt" -s o -l output -d 'Write output to FILENAME instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand cnt" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand cnt" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand cnt" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand cnt" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand cnt" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand cnt" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand cnt" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand cnt" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand cnt" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand cnt" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand cnt" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand cnt" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand cnt" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -l strategy -d 'Use the given strategy to determine duplicate records' -r -f -a "cn\t''
hash\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -s o -l output -d 'Write output to FILENAME instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand dedup" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -s o -l output -d 'Write output to <path> instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -l tsv -d 'Write output tab-separated (TSV)'
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand describe" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand filter" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand filter" -l strsim-threshold -d 'The minimum score for string similarity comparisons (0 <= score <= 100)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand filter" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand filter" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand filter" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand filter" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand filter" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand filter" -l filter-normalization -d 'Transliterate the given filter expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand filter" -s o -l output -d 'Write output to FILENAME instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand filter" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand filter" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand filter" -s v -l invert-match -d 'Inverts the specified filter criterion, which means that only records that do not match the criterion are returned'
complete -c marc21 -n "__fish_marc21_using_subcommand filter" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand filter" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -s t -l threshold -d 'Ignore rows with a frequency less than <n>' -r
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -s n -l num -d 'Limit result to the <n> most frequent subfield values' -r
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -l separator -d 'Sets the separator used for squashing of repeated subfield values into a single value. Note that it\'s possible to use the empty string as a separator' -r
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -l quote-style -d 'The quoting style to use when writing CSV/TSV' -r -f -a "always\t''
necessary\t''
non-numeric\t''
never\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -s H -l header -d 'Insert a header row before the data. The header should be entered as a comma-separated list. Leading and trailing spaces in each column are automatically removed' -r
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -s o -l output -d 'Write output to <path> instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -s u -l unique -d 'This flag ensures that all values generated for a record are counted only once in the frequency table'
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -s r -l reverse -d 'Sort results in reverse order'
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -l relative -d 'Compute relative frequencies instead of absolute frequencies'
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -l squash -d 'Whether to squash all values of a repeated subfield into a single value or not. The separator can be specified by the `--separator` option'
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -l merge -d 'If set, values of a column are merged into a single value. The separator can be specified by the `--separator`'
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -l tsv -d 'Write output tab-separated (TSV)'
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand frequency" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -s t -l threshold -d 'Ignore rows with a frequency less than <n>' -r
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -s n -l num -d 'Limit result to the <n> most frequent subfield values' -r
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -l separator -d 'Sets the separator used for squashing of repeated subfield values into a single value. Note that it\'s possible to use the empty string as a separator' -r
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -l quote-style -d 'The quoting style to use when writing CSV/TSV' -r -f -a "always\t''
necessary\t''
non-numeric\t''
never\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -s H -l header -d 'Insert a header row before the data. The header should be entered as a comma-separated list. Leading and trailing spaces in each column are automatically removed' -r
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -s o -l output -d 'Write output to <path> instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -s u -l unique -d 'This flag ensures that all values generated for a record are counted only once in the frequency table'
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -s r -l reverse -d 'Sort results in reverse order'
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -l relative -d 'Compute relative frequencies instead of absolute frequencies'
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -l squash -d 'Whether to squash all values of a repeated subfield into a single value or not. The separator can be specified by the `--separator` option'
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -l merge -d 'If set, values of a column are merged into a single value. The separator can be specified by the `--separator`'
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -l tsv -d 'Write output tab-separated (TSV)'
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand freq" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -s n -l max-values -d 'Maximum number of values to show per subfield' -r
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -s o -l output -d 'Write output to FILENAME instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand glimpse" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -l or -d 'Search for multiple, possibly overlapping, regexes in a single search. The regular expression consists of the main pattern and all other pattern passed by this option. The regex matches if a subfield is found that matches against at least one pattern' -r
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -s o -l output -d 'Write output to <filename> instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -s i -l ignore-case -d 'If this flag is set, matching will be performed case insensitive'
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -s v -l invert-match -d 'Inverts the specified regular expression, which means that only records that do not match the criterion are returned'
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand grep" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -s o -l output -d 'Write output to FILENAME instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -l tsv -d 'Write output tab-separated (TSV)'
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand hash" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand invalid" -s o -l output -d 'Write output to FILENAME instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand invalid" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand invalid" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand invalid" -s h -l help -d 'Print help'
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -s t -l template -d 'A template for naming the individual partitions. The placeholder `{}` is replaced by the value of the path expression. If the template ends with the suffix `.gz` or `.zst`, the partitions are compressed in Gzip or Zstandard format, respectively' -r
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -s o -l output -d 'Write output to <path>; by default all partitions are written to the current working directory' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand partition" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand print" -l translit -d 'Transliterate the output into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand print" -l format -d 'Choose between the standard output format (`default`) and the Mnemonic MARC Text File Format (`mnemonic`). If no explicit selection is made, the `mnemonic` format is used for file extensions `.mrk`, `.mrk.gz` and `.mrk.zst`; otherwise, the output is in the standard format' -r -f -a "mnemonic\t''
default\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand print" -s o -l output -d 'Write output to <path> instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand print" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand print" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand print" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand print" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand print" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand print" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand print" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand print" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand print" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand print" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand print" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand print" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand print" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -l seed -d 'Initialize the RNG with a seed value to get deterministic random record' -r
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -s o -l output -d 'Write output to FILENAME instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand sample" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand select" -l separator -d 'Sets the separator used for squashing of repeated subfield values into a single value. Note that it\'s possible to use the empty string as a separator' -r
complete -c marc21 -n "__fish_marc21_using_subcommand select" -l quote-style -d 'The quoting style to use when writing CSV/TSV' -r -f -a "always\t''
necessary\t''
non-numeric\t''
never\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand select" -s H -l header -d 'Insert a header row before the data. The header should be entered as a comma-separated list. Leading and trailing spaces in each column are automatically removed. Note that This option takes precedence over column names specified using an `AS` clause' -r
complete -c marc21 -n "__fish_marc21_using_subcommand select" -s o -l output -d 'Write output to <path> instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand select" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand select" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand select" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand select" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand select" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand select" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand select" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand select" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand select" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand select" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand select" -l squash -d 'Whether to squash all values of a repeated subfield into a single value or not. The separator can be specified by the `--separator` option'
complete -c marc21 -n "__fish_marc21_using_subcommand select" -l merge -d 'If set, all values of a column are merged into a single value. The separator can be specified by the `--separator`'
complete -c marc21 -n "__fish_marc21_using_subcommand select" -l tsv -d 'Write output tab-separated (TSV)'
complete -c marc21 -n "__fish_marc21_using_subcommand select" -l no-header -d 'If set, no header is included in the output'
complete -c marc21 -n "__fish_marc21_using_subcommand select" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand select" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand select" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -s c -l config -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -l format -r -f -a "turtle\t''
nt\t''
nq\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -s o -l output -d 'Write output to <filename> instead of stdout' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -l normalize -d 'Whether to normalize (canonicalize) the SKOS/RDF graph or not. This options requires the N-Quads output format'
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand skosify" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand split" -l filename -d 'Filename template ("{}" is replaced by the chunk number)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand split" -s o -l outdir -d 'Write partitions into <path>' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand split" -l query-normalization -d 'Transliterate all query/path expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand split" -l filter-normalization -d 'Transliterate the given filter or query expression into the specified Unicode normal form' -r -f -a "nfd\t''
nfkd\t''
nfc\t''
nfkc\t''"
complete -c marc21 -n "__fish_marc21_using_subcommand split" -s l -l limit -d 'Limit the result to first <n> records (a limit value `0` means no limit)' -r
complete -c marc21 -n "__fish_marc21_using_subcommand split" -l strsim-threshold -d 'The minimum score for string similarity comparisons. The value must be between 0 and 100' -r
complete -c marc21 -n "__fish_marc21_using_subcommand split" -l where -d 'An expression for filtering records' -r
complete -c marc21 -n "__fish_marc21_using_subcommand split" -s A -l allow-list -d 'Ignores all records that are *not* explicitly listed in one of the allow lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand split" -s D -l deny-list -d 'Ignores all records that are listed in one of the deny lists' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand split" -l filter-list-source -d 'Specify a path expression to determine the values to be compared against Allow/Deny lists. By default the control number of a record (field 001) is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand split" -l filter-list-column -d 'Specify the column name from which the values for an Allow/Deny list are sourced in CSV format. By default, the column name `cn` is used' -r
complete -c marc21 -n "__fish_marc21_using_subcommand split" -l compression -d 'Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`) output. Gzip supports the levels 0..=9, Zstandard the levels -131072..=22, where negative levels trade compression ratio for speed and level 0 selects its default level 3' -r
complete -c marc21 -n "__fish_marc21_using_subcommand split" -s s -l skip-invalid -d 'Skip invalid records that can\'t be decoded'
complete -c marc21 -n "__fish_marc21_using_subcommand split" -s p -l progress -d 'If set, show a progress bar'
complete -c marc21 -n "__fish_marc21_using_subcommand split" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c marc21 -n "__fish_marc21_using_subcommand build-completion" -s o -l output -d 'Write output to <filename>' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand build-completion" -s h -l help -d 'Print help'
complete -c marc21 -n "__fish_marc21_using_subcommand build-man" -s o -l outdir -d 'Write output to <path>' -r -F
complete -c marc21 -n "__fish_marc21_using_subcommand build-man" -s h -l help -d 'Print help'

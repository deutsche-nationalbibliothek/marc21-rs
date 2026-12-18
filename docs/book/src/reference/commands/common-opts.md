`-p`, `--progress`
: If set, show a progress bar

`--compression <n>`
: Specify the compression level of Gzip (`*.gz`) and Zstandard (`*.zst`)
output (default: 3). Gzip supports the levels 0..=9, Zstandard the levels
-131072..=22, where negative levels trade compression ratio for speed and
level 0 selects its default level 3.

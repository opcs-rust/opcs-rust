# opcs-cli

The `opcs` command-line tool for OPCS-4 (spec/06-cli.md).

Version 0.2.1 targets OPCS-4.11. Version 0.1.0 targets OPCS-4.10.

```sh
cargo install opcs-cli

opcs parse H22.9 O29.1
opcs check O29.1 Y76.7 W84.4 Z81.2 Z94.2
opcs chapters
opcs standard PRule7
opcs title --release OPCS4.txt H22.9
opcs search --release OPCS4.txt closure cornea
```

Exit status: 0 success; 1 a check found an error, or a code is not in the
release; 2 usage, parse, or file errors.

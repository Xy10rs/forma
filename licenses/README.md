# Included third-party licenses

This directory is maintained by `python3 scripts/generate_notices.py`. Files are
copied byte for byte from the local Cargo sources selected by the locked root
and example projects for `x86_64-unknown-linux-gnu`. Runtime dependencies,
build-script dependencies and procedural macros are included. Each package
version has its own directory; all supplied license alternatives and notices
are retained, including additional Unicode terms and the LLVM exception.

See [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) for the inventory and
[index.json](index.json) for declared expressions, authors, repositories,
manifest origins, lockfile hashes, source filenames and content SHA-256 hashes.
The generator stops when required original notices are missing.

`rust-standard-library/` contains the complete upstream standard-library notice
and Apache/MIT texts for the exact compiler recorded in index.json. If a minimal
installation lacks these documentation files, regeneration may reuse this
bundle only when its recorded compiler version and every stored file hash match.
For a different compiler, install its original documentation before regenerating.

Rust, Cargo and native GTK/Libadwaita libraries are not bundled. System libraries
retain the licenses supplied by their operating-system packages. Forma's own
MIT license does not replace the licenses of its dependencies.

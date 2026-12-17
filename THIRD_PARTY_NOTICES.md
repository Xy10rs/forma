# Third-party notices — Forma 1.0.0

Forma's own application source is licensed under the [MIT license](LICENSE). This inventory records original notices for the locked Linux x86-64 root application and exported example.

## Scope and provenance

The table contains **67 distinct package/version pairs** in the union of both projects' `x86_64-unknown-linux-gnu` dependency graphs. Runtime packages, build scripts and procedural macros are included; development-only dependencies and Forma's own workspace packages are excluded. Different package versions remain separate.

Regenerate from locally available dependencies and the pinned compiler:

```sh
python3 scripts/generate_notices.py
python3 scripts/generate_notices.py --check
```

The script runs `cargo metadata --locked --offline --format-version 1 --filter-platform x86_64-unknown-linux-gnu --manifest-path …` for both `Cargo.toml` and `example/Cargo.toml`. It copies original files byte for byte and stops if required notices are missing. [licenses/index.json](licenses/index.json) records both lockfile hashes, manifest origins, declared license expressions, authors, repositories, source filenames and file SHA-256 hashes. No machine-specific registry paths are recorded.

`OR` preserves the upstream license choice; `AND` identifies an additional license component; `WITH` includes its stated exception. All supplied alternatives and supplemental notices are retained, including Unicode terms and the LLVM exception.

## Rust dependency inventory

| Package | Declared license | Use in dependency graph | Source repository | Included notices |
| --- | --- | --- | --- | --- |
| autocfg 1.5.2 | Apache-2.0 OR MIT | Build time | [Repository](https://github.com/cuviper/autocfg) | [LICENSE-APACHE](licenses/autocfg-1.5.2/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/autocfg-1.5.2/LICENSE-MIT) |
| bitflags 2.13.2 | MIT OR Apache-2.0 | Runtime | [Repository](https://github.com/bitflags/bitflags) | [LICENSE-APACHE](licenses/bitflags-2.13.2/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/bitflags-2.13.2/LICENSE-MIT) |
| cairo-rs 0.22.11 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk-rs-core) | [COPYRIGHT](licenses/cairo-rs-0.22.11/COPYRIGHT)<br>[LICENSE](licenses/cairo-rs-0.22.11/LICENSE) |
| cairo-sys-rs 0.22.9 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk-rs-core) | [LICENSE](licenses/cairo-sys-rs-0.22.9/LICENSE) |
| cfg-expr 0.20.11 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/EmbarkStudios/cfg-expr) | [LICENSE-APACHE](licenses/cfg-expr-0.20.11/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/cfg-expr-0.20.11/LICENSE-MIT) |
| equivalent 1.0.3 | Apache-2.0 OR MIT | Build time | [Repository](https://github.com/indexmap-rs/equivalent) | [LICENSE-APACHE](licenses/equivalent-1.0.3/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/equivalent-1.0.3/LICENSE-MIT) |
| field-offset 0.3.7 | MIT OR Apache-2.0 | Runtime | [Repository](https://github.com/Diggsey/rust-field-offset) | [LICENSE-APACHE](licenses/field-offset-0.3.7/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/field-offset-0.3.7/LICENSE-MIT) |
| futures-channel 0.3.34 | MIT OR Apache-2.0 | Runtime | [Repository](https://github.com/rust-lang/futures-rs) | [LICENSE-APACHE](licenses/futures-channel-0.3.34/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/futures-channel-0.3.34/LICENSE-MIT) |
| futures-core 0.3.34 | MIT OR Apache-2.0 | Runtime | [Repository](https://github.com/rust-lang/futures-rs) | [LICENSE-APACHE](licenses/futures-core-0.3.34/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/futures-core-0.3.34/LICENSE-MIT) |
| futures-executor 0.3.34 | MIT OR Apache-2.0 | Runtime | [Repository](https://github.com/rust-lang/futures-rs) | [LICENSE-APACHE](licenses/futures-executor-0.3.34/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/futures-executor-0.3.34/LICENSE-MIT) |
| futures-io 0.3.34 | MIT OR Apache-2.0 | Runtime | [Repository](https://github.com/rust-lang/futures-rs) | [LICENSE-APACHE](licenses/futures-io-0.3.34/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/futures-io-0.3.34/LICENSE-MIT) |
| futures-macro 0.3.34 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/rust-lang/futures-rs) | [LICENSE-APACHE](licenses/futures-macro-0.3.34/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/futures-macro-0.3.34/LICENSE-MIT) |
| futures-task 0.3.34 | MIT OR Apache-2.0 | Runtime | [Repository](https://github.com/rust-lang/futures-rs) | [LICENSE-APACHE](licenses/futures-task-0.3.34/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/futures-task-0.3.34/LICENSE-MIT) |
| futures-util 0.3.34 | MIT OR Apache-2.0 | Runtime | [Repository](https://github.com/rust-lang/futures-rs) | [LICENSE-APACHE](licenses/futures-util-0.3.34/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/futures-util-0.3.34/LICENSE-MIT) |
| gdk-pixbuf 0.22.11 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk-rs-core) | [COPYRIGHT](licenses/gdk-pixbuf-0.22.11/COPYRIGHT)<br>[LICENSE](licenses/gdk-pixbuf-0.22.11/LICENSE) |
| gdk-pixbuf-sys 0.22.9 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk-rs-core) | [LICENSE](licenses/gdk-pixbuf-sys-0.22.9/LICENSE) |
| gdk4 0.11.5 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk4-rs) | [COPYRIGHT](licenses/gdk4-0.11.5/COPYRIGHT)<br>[LICENSE](licenses/gdk4-0.11.5/LICENSE) |
| gdk4-sys 0.11.5 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk4-rs) | [LICENSE](licenses/gdk4-sys-0.11.5/LICENSE) |
| gio 0.22.11 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk-rs-core) | [COPYRIGHT](licenses/gio-0.22.11/COPYRIGHT)<br>[LICENSE](licenses/gio-0.22.11/LICENSE) |
| gio-sys 0.22.11 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk-rs-core) | [LICENSE](licenses/gio-sys-0.22.11/LICENSE) |
| glib 0.22.11 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk-rs-core) | [COPYRIGHT](licenses/glib-0.22.11/COPYRIGHT)<br>[LICENSE](licenses/glib-0.22.11/LICENSE) |
| glib-macros 0.22.11 | MIT | Build time | [Repository](https://github.com/gtk-rs/gtk-rs-core) | [COPYRIGHT](licenses/glib-macros-0.22.11/COPYRIGHT)<br>[LICENSE](licenses/glib-macros-0.22.11/LICENSE) |
| glib-sys 0.22.11 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk-rs-core) | [LICENSE](licenses/glib-sys-0.22.11/LICENSE) |
| gobject-sys 0.22.9 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk-rs-core) | [LICENSE](licenses/gobject-sys-0.22.9/LICENSE) |
| graphene-rs 0.22.8 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk-rs-core) | [COPYRIGHT](licenses/graphene-rs-0.22.8/COPYRIGHT)<br>[LICENSE](licenses/graphene-rs-0.22.8/LICENSE) |
| graphene-sys 0.22.9 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk-rs-core) | [LICENSE](licenses/graphene-sys-0.22.9/LICENSE) |
| gsk4 0.11.5 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk4-rs) | [COPYRIGHT](licenses/gsk4-0.11.5/COPYRIGHT)<br>[LICENSE](licenses/gsk4-0.11.5/LICENSE) |
| gsk4-sys 0.11.5 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk4-rs) | [LICENSE](licenses/gsk4-sys-0.11.5/LICENSE) |
| gtk4 0.11.5 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk4-rs) | [COPYRIGHT](licenses/gtk4-0.11.5/COPYRIGHT)<br>[LICENSE](licenses/gtk4-0.11.5/LICENSE) |
| gtk4-macros 0.11.5 | MIT | Build time | [Repository](https://github.com/gtk-rs/gtk4-rs) | [COPYRIGHT](licenses/gtk4-macros-0.11.5/COPYRIGHT)<br>[LICENSE](licenses/gtk4-macros-0.11.5/LICENSE) |
| gtk4-sys 0.11.5 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk4-rs) | [LICENSE](licenses/gtk4-sys-0.11.5/LICENSE) |
| hashbrown 0.17.2 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/rust-lang/hashbrown) | [LICENSE-APACHE](licenses/hashbrown-0.17.2/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/hashbrown-0.17.2/LICENSE-MIT) |
| heck 0.5.0 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/withoutboats/heck) | [LICENSE-APACHE](licenses/heck-0.5.0/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/heck-0.5.0/LICENSE-MIT) |
| indexmap 2.15.0 | Apache-2.0 OR MIT | Build time | [Repository](https://github.com/indexmap-rs/indexmap) | [LICENSE-APACHE](licenses/indexmap-2.15.0/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/indexmap-2.15.0/LICENSE-MIT) |
| itoa 1.0.19 | MIT OR Apache-2.0 | Runtime | [Repository](https://github.com/dtolnay/itoa) | [LICENSE-APACHE](licenses/itoa-1.0.19/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/itoa-1.0.19/LICENSE-MIT) |
| libadwaita 0.9.2 | MIT | Runtime | [Repository](https://gitlab.gnome.org/World/Rust/libadwaita-rs) | [LICENCE](licenses/libadwaita-0.9.2/LICENCE) |
| libadwaita-sys 0.9.2 | MIT | Runtime | [Repository](https://gitlab.gnome.org/World/Rust/libadwaita-rs) | [LICENCE](licenses/libadwaita-sys-0.9.2/LICENCE) |
| libc 0.2.191 | MIT OR Apache-2.0 | Runtime | [Repository](https://github.com/rust-lang/libc) | [LICENSE-APACHE](licenses/libc-0.2.191/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/libc-0.2.191/LICENSE-MIT) |
| memchr 2.8.4 | Unlicense OR MIT | Runtime and build | [Repository](https://github.com/BurntSushi/memchr) | [COPYING](licenses/memchr-2.8.4/COPYING)<br>[LICENSE-MIT](licenses/memchr-2.8.4/LICENSE-MIT)<br>[UNLICENSE](licenses/memchr-2.8.4/UNLICENSE) |
| memoffset 0.9.1 | MIT | Runtime | [Repository](https://github.com/Gilnaa/memoffset) | [LICENSE](licenses/memoffset-0.9.1/LICENSE) |
| pango 0.22.9 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk-rs-core) | [COPYRIGHT](licenses/pango-0.22.9/COPYRIGHT)<br>[LICENSE](licenses/pango-0.22.9/LICENSE) |
| pango-sys 0.22.11 | MIT | Runtime | [Repository](https://github.com/gtk-rs/gtk-rs-core) | [LICENSE](licenses/pango-sys-0.22.11/LICENSE) |
| pin-project-lite 0.2.19 | Apache-2.0 OR MIT | Runtime | [Repository](https://github.com/taiki-e/pin-project-lite) | [LICENSE-APACHE](licenses/pin-project-lite-0.2.19/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/pin-project-lite-0.2.19/LICENSE-MIT) |
| pkg-config 0.3.34 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/rust-lang/pkg-config-rs) | [LICENSE-APACHE](licenses/pkg-config-0.3.34/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/pkg-config-0.3.34/LICENSE-MIT) |
| proc-macro-crate 3.5.0 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/bkchr/proc-macro-crate) | [LICENSE-APACHE](licenses/proc-macro-crate-3.5.0/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/proc-macro-crate-3.5.0/LICENSE-MIT) |
| proc-macro2 1.0.107 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/dtolnay/proc-macro2) | [LICENSE-APACHE](licenses/proc-macro2-1.0.107/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/proc-macro2-1.0.107/LICENSE-MIT) |
| quote 1.0.47 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/dtolnay/quote) | [LICENSE-APACHE](licenses/quote-1.0.47/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/quote-1.0.47/LICENSE-MIT) |
| serde 1.0.230 | MIT OR Apache-2.0 | Runtime | [Repository](https://github.com/serde-rs/serde) | [LICENSE-APACHE](licenses/serde-1.0.230/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/serde-1.0.230/LICENSE-MIT) |
| serde_core 1.0.230 | MIT OR Apache-2.0 | Runtime and build | [Repository](https://github.com/serde-rs/serde) | [LICENSE-APACHE](licenses/serde_core-1.0.230/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/serde_core-1.0.230/LICENSE-MIT) |
| serde_derive 1.0.230 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/serde-rs/serde) | [LICENSE-APACHE](licenses/serde_derive-1.0.230/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/serde_derive-1.0.230/LICENSE-MIT) |
| serde_json 1.0.157 | MIT OR Apache-2.0 | Runtime | [Repository](https://github.com/serde-rs/json) | [LICENSE-APACHE](licenses/serde_json-1.0.157/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/serde_json-1.0.157/LICENSE-MIT) |
| serde_spanned 1.1.3 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/toml-rs/toml) | [LICENSE-APACHE](licenses/serde_spanned-1.1.3/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/serde_spanned-1.1.3/LICENSE-MIT) |
| slab 0.4.12 | MIT | Runtime | [Repository](https://github.com/tokio-rs/slab) | [LICENSE](licenses/slab-0.4.12/LICENSE) |
| smallvec 1.16.6 | MIT OR Apache-2.0 | Runtime and build | [Repository](https://github.com/smallvec/smallvec) | [LICENSE-APACHE](licenses/smallvec-1.16.6/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/smallvec-1.16.6/LICENSE-MIT) |
| syn 3.0.10 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/dtolnay/syn) | [LICENSE-APACHE](licenses/syn-3.0.10/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/syn-3.0.10/LICENSE-MIT) |
| system-deps 7.0.8 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/gdesmott/system-deps) | [LICENSE-APACHE](licenses/system-deps-7.0.8/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/system-deps-7.0.8/LICENSE-MIT) |
| system-deps 9.0.1 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/gdesmott/system-deps) | [LICENSE-APACHE](licenses/system-deps-9.0.1/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/system-deps-9.0.1/LICENSE-MIT) |
| target-lexicon 0.13.5 | Apache-2.0 WITH LLVM-exception | Build time | [Repository](https://github.com/bytecodealliance/target-lexicon) | [LICENSE](licenses/target-lexicon-0.13.5/LICENSE) |
| toml 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/toml-rs/toml) | [LICENSE-APACHE](licenses/toml-1.2.3+spec-1.1.0/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/toml-1.2.3+spec-1.1.0/LICENSE-MIT) |
| toml_datetime 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/toml-rs/toml) | [LICENSE-APACHE](licenses/toml_datetime-1.1.3+spec-1.1.0/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/toml_datetime-1.1.3+spec-1.1.0/LICENSE-MIT) |
| toml_edit 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/toml-rs/toml) | [LICENSE-APACHE](licenses/toml_edit-0.25.22+spec-1.1.0/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/toml_edit-0.25.22+spec-1.1.0/LICENSE-MIT) |
| toml_parser 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/toml-rs/toml) | [LICENSE-APACHE](licenses/toml_parser-1.1.7+spec-1.1.0/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/toml_parser-1.1.7+spec-1.1.0/LICENSE-MIT) |
| toml_writer 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 | Build time | [Repository](https://github.com/toml-rs/toml) | [LICENSE-APACHE](licenses/toml_writer-1.2.0+spec-1.1.0/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/toml_writer-1.2.0+spec-1.1.0/LICENSE-MIT) |
| unicode-ident 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | Build time | [Repository](https://github.com/dtolnay/unicode-ident) | [LICENSE-APACHE](licenses/unicode-ident-1.0.27/LICENSE-APACHE)<br>[LICENSE-MIT](licenses/unicode-ident-1.0.27/LICENSE-MIT)<br>[LICENSE-UNICODE](licenses/unicode-ident-1.0.27/LICENSE-UNICODE) |
| version-compare 0.2.2 | MIT | Build time | [Repository](https://gitlab.com/timvisee/version-compare) | [LICENSE](licenses/version-compare-0.2.2/LICENSE) |
| winnow 1.0.5 | MIT | Build time | [Repository](https://github.com/winnow-rs/winnow) | [LICENSE-MIT](licenses/winnow-1.0.5/LICENSE-MIT) |
| zmij 1.0.23 | MIT | Runtime | [Repository](https://github.com/dtolnay/zmij) | [LICENSE-MIT](licenses/zmij-1.0.23/LICENSE-MIT) |

Author attributions are preserved in the original notices and the `authors` entries in the JSON index. Metadata is not a substitute for the original copyright statements.

## Rust standard library

The executables use the standard library supplied by **rustc 1.100.1 (20ddd0171 2026-11-25)**. Its complete upstream [COPYRIGHT-library.html](licenses/rust-standard-library/COPYRIGHT-library.html), [MIT text](licenses/rust-standard-library/MIT.txt) and [Apache-2.0 text](licenses/rust-standard-library/Apache-2.0.txt) are included unchanged. The upstream notice contains its own component attributions and exceptions and may cover platforms beyond this release. Source: [rust-lang/rust](https://github.com/rust-lang/rust).

A minimal toolchain may omit documentation. The generator can then reuse the included standard-library notices only if the exact compiler version and every recorded notice hash match. Changing the compiler requires its original notices. The compiler and Cargo executables are not bundled.

## System libraries supplied by the operating system

GTK4, Libadwaita and their native dependencies are dynamically linked system libraries, not copied into these archives. This includes GLib/GObject/GIO, Pango, Cairo, GdkPixbuf, Graphene and ordinary system runtime libraries. Their operating-system packages supply their own license and copyright notices. The Rust binding licenses listed above do not replace the separate native-library licenses.

## Collection status

Original notice files were found for all 67 selected package versions. The exact compiler's standard-library notices are included. No missing files were identified in this collection.

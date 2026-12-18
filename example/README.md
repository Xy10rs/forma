# Exported Forma application

This directory contains a standalone Rust / GTK4 application and a snapshot of
your Forma project. The project is embedded into the binary at build time.

## Build and run

Install Rust with Cargo, a C compiler/linker, pkg-config, and the GTK4 (4.6 or
newer) and Libadwaita development packages in the same environment. The first
build needs access to Cargo dependencies, or an existing Cargo cache.

From this directory, run:

```sh
cargo run --locked
```

To build without opening the application, run `cargo build --locked`. A release
build is available with `cargo build --release --locked`. The package name in
Cargo.toml determines the binary name inside target/debug or target/release.
If Forma has already built this export, run `./forma_output` directly.

Build and run in the same environment as your Rust and GTK development tools.
Forma's build.log records build output.

## Project and custom code

project.json uses Forma project format v6 and preserves its signal language.
Open it in Forma to continue editing. Changes to project.json require a rebuild;
changes to the exported Rust source do not automatically update the editor.
User labels and source code are preserved exactly as authored.

Application variables marked persistent are stored separately from project.json
in the user data directory. Preview data uses a separate namespace. Keep the
project data identity stable when updating an application so it can find its
existing records. Never distribute another user's runtime data with your source.

Python blocks require python3 and any modules used by your code. Rust blocks
require rustc. Code runs with your user permissions. Each event has a 10-second
execution limit, Rust compilation has a 30-second limit, and combined stdout
and stderr are limited to 1 MiB. These limits are resource controls, not a
security sandbox. Only run code you intend to execute.

The generated runtime source is provided under the included MIT license.
Your own project content and custom code remain yours.

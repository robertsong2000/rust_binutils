# rust-binutils

Rust implementations of a practical subset of common binutils-style tools.
The tools are designed to build and run on macOS without external crates.

## Tools

- `rust-strings`: print printable strings from binary files
- `rust-size`: print text/data/bss totals for Mach-O and ELF objects
- `rust-nm`: list Mach-O and ELF symbols
- `rust-objdump`: print file headers, section tables, and hex dumps
- `rust-readelf`: inspect ELF headers, sections, and symbols
- `rust-ar`: list, extract, create, and append Unix archive members

## Build

```sh
cargo build --release
```

The binaries are written to `target/release/`.

## Examples

```sh
cargo run --bin rust-strings -- Cargo.toml
cargo run --bin rust-size -- /bin/ls
cargo run --bin rust-nm -- /bin/ls
cargo run --bin rust-objdump -- -h /bin/ls
cargo run --bin rust-ar -- t libexample.a
```

This is not a byte-for-byte replacement for GNU binutils. It implements a
portable, dependency-free subset with useful Mach-O support for macOS and ELF
support for cross-compiled or downloaded objects.

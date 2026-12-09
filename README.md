# Advent of Code 2026 in Rust 2024

* Assumes all input is valid
    * Has large swathes of unwraps() and unreachable!()
* Almost definitely sub-optimal in a lot of cases
* Probably not idiomatic Rust
* Most solutions are self-contained in a single file, so should be easy enough to read

## Notes

Day 07 uses Z3 and is assuming the library is installed in the default homebrew install directory on macOS.
You may need to adjust the env vars in ./.cargo/config.toml for this to compile.

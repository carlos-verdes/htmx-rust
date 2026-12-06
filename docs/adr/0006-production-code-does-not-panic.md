# Production code does not panic

Production code is the library and everything that runs in an app built on it, the demo included. It does not panic and does not end the process: no `panic!`, `unwrap`, `expect`, `assert!`, `std::process::exit` or any other instruction of that kind, at startup or while a request is served. What can fail returns an error to its caller.

A `panic!` inside a `const` block is not a panic of production code: the compiler alone evaluates it, so it is a build error.

Tests are not production code: a test fails by panicking.

The list of instructions that clippy refuses is kept once, for every crate of the workspace, so a new crate is held to the rule without copying anything.

## Considered Options

- **The list in the first lines of each crate**: a crate that leaves them out is not checked, and nothing says so.

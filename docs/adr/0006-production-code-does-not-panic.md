# Production code does not panic

Production code is the library and everything that runs in an app built on it, the demo included. It does not panic: no `panic!`, `unwrap`, `expect`, `assert!` or any other instruction of that kind, at startup or while a request is served. What can fail returns an error to its caller. `cargo no-panic` has clippy refuse the instructions it can find, in every crate of the workspace, and CI runs it.

Tests are not production code: a test fails by panicking.

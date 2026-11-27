# DevBootstrap

DevBootstrap checks whether common development tools are available on `PATH`
and creates starter project structures for Python, Rust, and Node.js.

## Usage

```text
devbootstrap doctor
devbootstrap new <python|rust|node> <directory>
```

The doctor checks Git, Python, Rust (`rustc`), Cargo, Tcl/Tk, Node.js, and npm.
Tcl/Tk is considered available when both `tclsh` and `wish` are on `PATH`.
The command exits with a nonzero status if any tool is missing.

The `new` command creates a starter project with a README, source file, and
basic test setup. It refuses to write to a destination that already exists.
For example:

```text
devbootstrap new rust ./hello-rust
```

Generated project commands:

| Language | Run | Test |
| --- | --- | --- |
| Python | `python main.py` | `python -m unittest` |
| Rust | `cargo run` | `cargo test` |
| Node.js | `npm start` | `npm test` |

In Windows PowerShell, use `npm.cmd` instead of `npm` if script execution
policy blocks the `npm.ps1` launcher.

Build and run from this directory with:

```text
cargo run -- doctor
```

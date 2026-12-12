# M4.R3 Errors without exceptions

Module 4: Types as memory guarantees. Context and Python contrast: `../README.md`.

Task: read a config file of `key=value` lines and parse each value as an integer. Define `enum ConfigError { Io(std::io::Error), Parse { line: usize, key: String, value: String }, Format { line: usize, text: String } }` with `From<std::io::Error>`, so `?` works. Print valid entries and report each bad line, then continue.

Input, `config.txt`:

```
port=8080
workers=four
timeout
retries=3
```

Expected output:

```
port = 8080
error at line 2: invalid number "four" for key "workers"
error at line 3: missing '=' in "timeout"
retries = 3
```

Expected output, with `missing.txt` as the path:

```
error: cannot read missing.txt: No such file or directory (os error 2)
```

Rules: no `unwrap`, `expect`, or `panic!` outside `main`; no error crates.

Explain: what `?` expands to; the difference between returning `Err` and calling `panic!`; how a Python exception reaches its handler, compared to a `Result`.

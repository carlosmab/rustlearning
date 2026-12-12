# M0.R2 Binary anatomy

Module 0: Toolchain and what the compiler produces. Context and Python contrast: `../README.md`.

Task: build a program that prints `hello` and measure the binary in four configurations: debug, release, release with `strip = true`, and release with `strip = true` plus `panic = "abort"`.

Input: the four build profiles in `Cargo.toml`.

Expected output, a table in `NOTES.md`:

```
debug:                <N> KB
release:              <N> KB
release+strip:        <N> KB
release+strip+abort:  <N> KB
dynamic deps:         <list from ldd or otool -L>
```

The property that must hold: each line is smaller than the one above it.

Explain: what the stripped bytes contained; what `panic = "abort"` removes; which libraries the binary still loads at runtime.

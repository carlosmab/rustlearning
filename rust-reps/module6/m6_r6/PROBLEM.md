# M6.R6 FFI boundary

Module 6: Unsafe Rust and classic memory bugs. Context and Python contrast: `../README.md`.

Task: call C's `strlen` and `qsort` through `extern "C"`, passing a Rust `extern "C" fn` as the `qsort` comparator. Then call `strdup` to get a C-allocated string, convert it with `CStr`, print it, and free it with `free`.

Input: `"memory safety"` for `strlen`; `[5, 3, 9, 1, 7]` (`i32`) for `qsort`; `"hello from C"` for `strdup`.

Expected output:

```
strlen: 13
qsort: [1, 3, 5, 7, 9]
from C: hello from C
```

Rules: the program runs clean under AddressSanitizer.

Explain: who owns each buffer at each moment; why a C string must be freed by `free` and not by Rust's allocator; why a panic must not unwind out of the comparator; how this matches what a CPython C extension does.

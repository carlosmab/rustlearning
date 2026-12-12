# M6.R3 Safe abstraction

Module 6: Unsafe Rust and classic memory bugs. Context and Python contrast: `../README.md`.

Task: implement `fn my_split_at_mut<T>(s: &mut [T], mid: usize) -> (&mut [T], &mut [T])` with `as_mut_ptr`, `ptr.add`, and `slice::from_raw_parts_mut`. Split, set `left[0] = 10` and `right[0] = 30`, and print the slice. Then split at a position past the end.

Input: `[1, 2, 3, 4, 5]` split at 2; then the same slice split at 6.

Expected output:

```
left: [1, 2] right: [3, 4, 5]
after writes: [10, 2, 30, 4, 5]
```

Expected for split at 6: a panic with the message `mid > len`.

Rules: a `// SAFETY:` comment on every `unsafe` block naming each invariant it relies on; tests pass under Miri.

Explain: why the function is sound with the bounds `assert!` and unsound without it, given that it is a safe function.

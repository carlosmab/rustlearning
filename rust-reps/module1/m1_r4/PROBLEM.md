# M1.R4 Drop order

Module 1: Memory model, values, moves and drop. Context and Python contrast: `../README.md`.

Task: define `struct Noisy(&'static str)` whose `Drop` prints `drop <name>`. In `main`, in this order: `let _a = Noisy("a");`, `let b = Noisy("b");`, a `Pair { first: Noisy("p1"), second: Noisy("p2") }`, a `vec![Noisy("v1"), Noisy("v2")]`, the statement `let _len = Noisy("temp").0.len();`, then `drop(b);`, then `println!("end of main");`.

Input: the sequence above.

Expected output:

```
drop temp
drop b
end of main
drop v1
drop v2
drop p1
drop p2
drop a
```

Rules: write your predicted output in `NOTES.md` before running the program.

Explain: why locals drop in reverse order but fields and vector elements drop in forward order; when the temporary dies; why `std::mem::forget` is a safe function.

# M2.R4 Predict the borrow checker

Module 2: Ownership and borrowing. Context and Python contrast: `../README.md`.

Task: predict, for each snippet, whether it compiles or which error code it raises. Then compile each one.

Input:

```
// a
let mut v = vec![1]; let r = &v; println!("{r:?}"); v.push(2);
// b
let mut v = vec![1]; let r = &v; v.push(2); println!("{r:?}");
// c
fn add(v: &mut Vec<i32>) { v.push(1); }
let mut v = vec![]; let m = &mut v; add(m); add(m);
// d
let mut s = String::new(); let a = &mut s; let b = &mut s; a.push('x'); b.push('y');
// e
struct P { name: String, hits: u32 }
let mut p = P { name: "x".into(), hits: 0 }; let n = &p.name; p.hits += 1; println!("{n}");
```

Expected output:

```
a: compiles
b: E0502
c: compiles
d: E0499
e: compiles
```

Rules: write all five predictions in `NOTES.md` before compiling anything.

Explain: why `a` compiles and `b` does not (non-lexical lifetimes); why `c` can use `m` twice when `&mut` is not `Copy` (implicit reborrow); why `e` compiles (disjoint field borrows).

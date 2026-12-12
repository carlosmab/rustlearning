# M9.R2 Dyn compatibility

Module 9: Compiler restrictions and type-level design. Context and Python contrast: `../README.md`.

Task: define `trait Shape { fn area(&self) -> f64; fn scaled(&self, k: f64) -> Self; fn write_to<W: std::io::Write>(&self, w: &mut W); }` with `Circle` and `Square`. Try to build `Vec<Box<dyn Shape>>` and record the error. Make it compile by adding `where Self: Sized` to the two offending methods, then print each area.

Input: `Circle { r: 1.0 }`, `Square { side: 2.0 }`

Expected compiler error, first version: `E0038` (the trait `Shape` is not dyn compatible).

Expected output:

```
circle area: 3.14
square area: 4.00
```

Explain: why a vtable cannot hold a generic method or a method returning `Self`; what `where Self: Sized` removes from the vtable; what `?Sized` means.

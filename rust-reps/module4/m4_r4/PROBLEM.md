# M4.R4 Static vs dynamic dispatch

Module 4: Types as memory guarantees. Context and Python contrast: `../README.md`.

Task: define `trait Shape { fn area(&self) -> f64; }` for `Circle(r)`, `Square(side)`, and `Rect(w, h)`. Build 1,000,000 shapes cycling Circle(1.0), Square(2.0), Rect(2.0, 3.0). Sum areas twice: as `Vec<Box<dyn Shape>>`, and as three `Vec<T>` summed by `fn total<T: Shape>(v: &[T]) -> f64`. Time both in release mode.

Input: 333,334 circles, 333,333 squares, 333,333 rectangles.

Expected output:

```
dyn total: 4380529.65 in <ms> ms
generic total: 4380529.65 in <ms> ms
size_of::<&dyn Shape>() = 16
size_of::<&Circle>() = 8
```

The property that must hold: the generic version is faster.

Explain: what the second word of `&dyn Shape` points to; how many copies of `total` exist in the binary; why the generic loop can inline `area` and the `dyn` loop cannot.

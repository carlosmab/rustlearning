# M1.R2 Heap growth

Module 1: Memory model, values, moves and drop. Context and Python contrast: `../README.md`.

Task: start with `String::new()`, push the character `'a'` 100 times, and print a line every time the capacity changes. Then print the address of a local integer, of the `String` struct, of its heap buffer (`as_ptr`), of a string literal, and of a `static`.

Input: 100 pushes of `'a'`.

Expected output:

```
len 1: cap 8
len 9: cap 16
len 17: cap 32
len 33: cap 64
len 65: cap 128
local int:      <addr>
String struct:  <addr>
heap buffer:    <addr>
literal:        <addr>
static:         <addr>
```

The property that must hold: the local int and the `String` struct are close together (stack); the literal and the `static` are close together (binary data); the heap buffer is in a third region.

Explain: why capacity doubles instead of growing by one; what happens to a reference into the old buffer when the capacity changes; which region each address belongs to.

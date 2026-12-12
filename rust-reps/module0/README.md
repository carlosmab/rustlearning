# Module 0: Toolchain and what the compiler produces

Rust compiles ahead of time to native machine code with no runtime and no garbage collector. Source passes through stages (HIR, MIR, LLVM IR, assembly), and the borrow checker runs on MIR. This module builds the habit of looking at the output.

**Python contrast**: CPython compiles source to bytecode at import time and interprets it in a virtual machine loop, with reference counting plus a cycle collector managing memory. Type and attribute errors surface when the line runs. Rust reports those errors before a binary exists, and the binary carries no interpreter.

**Recall drill**

1. Name the compilation stages from source to machine code, and where the borrow checker runs.
2. What happens on integer overflow in debug and in release?
3. What does a Rust binary contain at runtime, and what does a Python program need at runtime?
4. Where does a move appear in MIR?

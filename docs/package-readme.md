# cinch-wasm

Checks that bytes are a well-formed WebAssembly module, by the binary format of the WebAssembly
Core Specification 3.0. It is written in Cinch, a language whose compiler checks proofs.

```python
import cinch_wasm
cinch_wasm.check(module)   # raises CinchError, its `code` set, when the module is refused
```

```rust
cinch_wasm::check(&module)?;   // Err(Error { code }) when it is refused
```

Well-formed does not mean valid: types, indices and limits are not checked, and nothing is
run. An accepted module gives an empty byte string, which Python counts as false: rely on the
exception, not on the value.

| Code | The bytes were refused because |
| --- | --- |
| 1 | the file ends inside a part of it |
| 2 | a section or function body does not match its stated size |
| 3, 4 | the header is not WebAssembly's, or its version is not 1 |
| 5, 6 | an integer is longer, or larger, than its type allows |
| 7 | a name is not UTF-8 |
| 8, 9 | a section is unknown, out of order or repeated |
| 10, 11, 12 | a type, limits or an instruction is encoded in a way the format does not have |
| 13 | a flag, kind or reserved byte has a value the format does not give it |
| 14 | an `else` belongs to no `if` |
| 15 | a function declares 2^32 locals or more |
| 16 | the function and code sections differ in length |
| 17, 18 | the data count is wrong, or missing where it is needed |
| 64 to 70 | it uses threads, wide arithmetic, compact imports, stack switching, custom page sizes, custom descriptors, or the exceptions 3.0 replaced: none is in the specification |
| 71 | it is a component, not a module |

This is a pre-release. Apache-2.0; not affiliated with the W3C, the WebAssembly Community Group
or the Cinch project.

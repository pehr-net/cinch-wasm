# cinch-wasm

A reader of WebAssembly modules in Cinch: it says whether a file is a well-formed module, and
gives its sections, types, functions and instructions without copying the file. It does not
run modules, and it does not check their types: a well-formed module can still be invalid.

**Status: written, not yet compiled.** The check of a whole module, its first tests and its
export to Rust and Python (`check`) are in the repository. Nothing is proved, and neither the
official test suite nor another reader has judged it yet.

**Threads are refused.** A module with shared memory or atomic instructions gets its own
refusal, number 64, because no release of the specification includes them. They will be read
once one does. "Refused by name", below, lists the others.

## Scope

**The format** is the binary format of the WebAssembly Core Specification 3.0, chapter 5, at
`wg-3.0` (upstream.json), the newest release. "Malformed" means what that chapter means by it.

| Part | State |
| --- | --- |
| The header, the 14 sections, their order, their sizes, and custom sections as raw bytes | Written |
| Types: recursive groups, subtypes, functions, structs, arrays, reference and heap types | Written |
| Imports, exports, tables, memories (32 and 64 bits), tags, globals, start | Written |
| Element and data segments in every form, and the data count | Written |
| Code: locals, every instruction of 3.0 with its immediates, and blocks that close | Written |
| The names section, for a tool that prints names | After those |
| Validation: types, indices, constant expressions, limits | Not planned; the answer never claims it |
| Text format, execution, components | Not planned |

**In, all of 3.0**: extended constants, tail calls, exceptions, several memories, 64-bit
memories, typed references, garbage collection, relaxed vector instructions, and all of 2.0.

**Refused by name**. These are not in 3.0. Where one's encoding is recognised, the refusal
names it instead of saying "unknown opcode": threads (phase 4), wide arithmetic (phase 4),
compact imports (phase 4), stack switching, custom page sizes, custom descriptors, the
exceptions that 3.0 replaced, and components (told from a module by the header). An encoding
nobody has assigned is refused as malformed. Branch hints and other tools' data live in custom
sections, which a reader must pass over whatever they hold.

**What it returns**: a module value holding where each section lies in the caller's bytes and
how many entries it has, and readers that walk a section's entries in place.

## How it will be judged

- The specification's own test suite at the pin: every `module` must be accepted, every
  binary `assert_malformed` refused, and every `assert_invalid` accepted, since it is
  well-formed. Malformed text is left out, there being no text reader here.
- Two readers that share no code with this one or each other: the specification's reference
  interpreter (OCaml) and wasmparser (Rust, set to its 3.0 features). Both also judge damaged
  copies of the suite's modules, and wasmparser compares what each section holds.
- Most of the suite's modules are text, and the reference interpreter is also what turns them
  into binary. For those its answer "well-formed" is close to certain whatever we do, so the
  real checks there are wasmparser and what the suite itself expects.
- Where the two disagree, the specification's text decides, and the case is listed here.

## What will be proved

Stated with the first code, each with programs that must be refused: `effects/pure-core`,
`effects/foreign-listed`, `parser/terminates` on every input, `parser/bounds`, and
`parser/bounded-resources`: no recursion on the input, and an open-block stack no longer than
the file.

## Licence

Apache-2.0 ([LICENSE](LICENSE)); [NOTICE](NOTICE) says what is whose.

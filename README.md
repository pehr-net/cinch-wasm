# cinch-wasm

A reader of WebAssembly modules in Cinch: it says whether a file is a well-formed module, and
where its sections lie, without copying the file. It does not run modules, and it does not
check their types: a well-formed module can still be invalid.

**Status: reads whole modules; five claims proved; the second judge does not pass yet.** The reader's
check of a whole module passes its own 115 tests on both compilers and gives the verdict the
official test suite expects on all 810 modules the suite holds in binary ("Conformance").
wasmparser, the second judge, disagrees in 11 cases ("The second judge"). Its speed is
unmeasured, and its export to Rust and Python (`check`) has not been run.

**Threads are refused.** A module with shared memory or atomic instructions gets its own
refusal, number 64, because no release of the specification includes them. They will be read
once one does. "Refused by name", below, lists the others.

## Scope

**The format** is the binary format of the WebAssembly Core Specification 3.0, chapter 5, at
`wg-3.0` (upstream.json), the newest release. "Malformed" means what that chapter means by it.

| Part | State |
| --- | --- |
| The header, the 14 sections, their order, their sizes, and custom sections as raw bytes | Built and tested |
| Types: recursive groups, subtypes, functions, structs, arrays, reference and heap types | Built and tested |
| Imports, exports, tables, memories (32 and 64 bits), tags, globals, start | Built and tested |
| Element and data segments in every form, and the data count | Built and tested |
| Code: locals, every instruction of 3.0 with its immediates, and blocks that close | Built and tested |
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

## Conformance

```
run.py fetch         # the specification's repository at its pin, once
run.py conformance
```

The specification's own test suite at the pin gives some of its modules as bytes. All 810 get
the verdict it expects (2026-12-25, Cinch dd48b4847 with no patch of ours, `--opt 2`;
`conformance/result.json`):

| Modules given as bytes | Cases | Must be |
| --- | --- | --- |
| Well-formed and valid | 88 | accepted |
| Under `assert_invalid`: they break only a typing rule | 11 | accepted |
| Under `assert_malformed` | 711 | refused |

- 528 of the malformed ones are names that are not UTF-8, so the other rules rest on 183.
- The suite says why a module is malformed and the step prints our reason beside it, for a
  person to compare; a different reason does not fail a case.
- What it leaves out: the suite's other 6,318 modules, which are text. Its scripts for
  single instructions and for garbage collection are nearly all written that way, so this
  result says little of those; the tests in `tests/` are what covers them now. The 1,229 malformed texts will stay out, there
  being no text reader here.

### The second judge

`run.py judge` compares the verdict with wasmparser 0.264.0 on 2,000 generated modules and 100,000
damaged copies of them. It fails (2026-12-25): all 2,000 generated modules are accepted, and 11
damaged copies break a rule of the comparison.

- Ten are valid to wasmparser and refused here with number 64, threads. The one printed holds a
  shared memory, which 3.0 does not have; the other nine have not been looked at.
- One is accepted here and unreadable to wasmparser, whose reason is a type index above its own
  implementation limit. Whether the specification calls that module malformed is not yet checked.
- 249 more were refused here and readable to wasmparser, though not valid. The comparison allows
  these, and they have not been looked at.

### Judges still to come

- Two readers that share no code with this one or each other: the specification's reference
  interpreter (OCaml) and wasmparser (Rust, set to its 3.0 features). Both also judge damaged
  copies of the suite's modules, and wasmparser compares what each section holds.
- Most of the suite's modules are text, and the reference interpreter is also what turns them
  into binary. For those its answer "well-formed" is close to certain whatever we do, so the
  real checks there are wasmparser and what the suite itself expects.
- Where the two disagree, the specification's text decides, and the case is listed here.

## What is proved

`run.py prove` on Cinch dd48b4847 with no patch of ours (2026-12-25, `proofs/result.json`). Each
claim's false programs are refused:

- `effects/pure-core`, `effects/capability-only`, `effects/foreign-listed`
- `parser/bounds`, in part: `port.json` says which part
- `parser/terminates`

**Not claimed yet:** `parser/bounded-resources`, an open-block stack no longer than the file. That
an expression is walked without recursion on the input is read from the source and is not proved:
the compiler accepts a false `#[recursion("none")]` without a message, so no attribute can carry
it. The claim will prove the depth by a precondition, or say that it rests on reading and on a
test with a deeply nested module.

## Licence

Apache-2.0 ([LICENSE](LICENSE)); [NOTICE](NOTICE) says what is whose.

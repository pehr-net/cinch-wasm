# cinch-wasm

A reader of WebAssembly modules in Cinch: it says whether a file is a well-formed module, and
where its sections lie, without copying the file. It does not run modules, and it does not
check their types: a well-formed module can still be invalid.

**Status: reads whole modules; five claims proved; two judges agree with it.** The reader's
check of a whole module passes its own 115 tests on both compilers and gives the verdict the
official test suite expects on all 810 modules the suite holds in binary ("Conformance").
wasmparser, the second judge, agrees on 102,002 modules, generated, damaged and long, one of them
past a limit of its own ("The second judge"). Its export `check` gives Rust and Python the same
right answers ("Called from Rust and Python"). Its speed is unmeasured.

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

```
run.py fetch         # wasmparser and wasm-smith 0.264.0, once
run.py judge
```

wasmparser, set to 3.0's features, on 2,000 generated modules, 100,000 damaged copies of them and
two modules of a million bytes, one of 250,000 functions and one with a body of a million
instructions (2026-12-25, `conformance/wasmparser.json`). Every module it finds valid is accepted here, and
every module accepted here is one it can read, but for one: a type index above wasmparser's own
implementation limit, which the format allows. The step counts such modules apart.

- 249 modules are refused here though wasmparser can read them; none is valid. Its readers check
  less than the format asks (the sections' order, counts that must agree, blocks that close), so
  these are allowed. They have not been looked at one by one.
- 2,270 are accepted here and not valid: this reader does not check types.

### Judges still to come

- The specification's reference interpreter (OCaml), which shares no code with this reader or with
  wasmparser. Both will also judge damaged copies of the suite's modules, and wasmparser will
  compare what each section holds.
- Most of the suite's modules are text, and the reference interpreter is also what turns them
  into binary. For those its answer "well-formed" is close to certain whatever we do, so the
  real checks there are wasmparser and what the suite itself expects.
- Where the two disagree, the specification's text decides, and the case is listed here.

## Called from Rust and Python

```
run.py exports
```

`check` (`cinch-wasm.cinch`), built as a wheel and a crate and called as their users call it
(2026-12-25, Cinch dd48b4847 with no patch of ours; `conformance/routes/result.json`):

- All 33 cases get the right answer from both languages, and nothing is leaked. They hold a refusal
  for each reason but the two for integers, whose cases are in `tests/reader.cinch`, and the two
  modules of a million bytes.
- They run on a 2 MiB stack, as does an input of 16 MiB, which is refused without a crash.
- 7 checks at the edges of the memory lent, and 20 calls while another thread writes to it, find no
  fault.

Neither package is published.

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

## Feature coverage

<!-- coverage:begin -->
Counted by feature, so roughly, against the binary format of the WebAssembly specification 3.0, and the Rust crate wasmparser 0.264.0 by its published documentation (its source is not opened while this port is written): 69 public features.

| | of all features |
|---|---|
| Code | 46% (32 of 69) |
| Tests | 23% (16 of 69) |
| Proved in bounds | 0% (0 of 69) |
| Proved never to trap | 0% (0 of 69) |
| Proved to end | 44% (31 of 69) |
| Proved right | 0% (0 of 69) |

Code: we have it, for a program in Cinch; what Rust and Python can call is said elsewhere on this page. Tests: its answers were compared with the reference or an official test set. The three proofs of safety are counted apart: in bounds (every read and write by index stays inside its buffer), never to trap (running out of memory or stack is not counted as one), and always to end. All three hold of 0% (0 of 69), which is the one figure the results page gives. Proved right: that it gives the right answer is proved. A proof is of the port's own code: what that calls in the standard library is outside it, unless the claim says otherwise. A function with no read by index, or nothing that can trap, is ticked only where a claim covers it, and a type or a constant has nothing to prove and is not. Computed from the committed list and results, never typed in.

**Not written yet:** `Entries as values: types`, `Entries as values: imports`, `Entries as values: functions`, `Entries as values: tables`, `Entries as values: memories`, `Entries as values: tags`, `Entries as values: globals`, `Entries as values: exports`, `Entries as values: the start function`, `Entries as values: element segments`, `Entries as values: data segments`, `Entries as values: function bodies and their locals`, `Entries as values: instructions with their immediates`, `Entries as values: custom sections, by name and bytes`, `The name section`, `A module that arrives in pieces`, `A choice of the features to accept`, `Validation: types, functions and instructions`, `Validation: indices and constant expressions`, `Validation: limits, and names exported twice`, `Validation: the types it finds, for a compiler`, `Threads and atomic instructions`, `Shared-everything threads`, `Wide arithmetic`, `Compact imports`, `Stack switching`, `Custom page sizes`, `Custom descriptors`, `The exceptions that 3.0 replaced`, `Memory control`, `Multibyte array access`, `Components, and all their sections`, `The producers section`, `Dynamic linking sections`, `Linking and relocation sections`, `Branch hints`, `Core dumps`.
<!-- coverage:end -->

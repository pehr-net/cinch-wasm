//! wasmparser judging cinch-wasm's reader (README, "Conformance").
//!
//!     cinch-wasm-judge PROGRAM RESULT DATE
//!
//! PROGRAM is conformance.cinch built. The modules are wasm-smith's, valid by construction and
//! using all of 3.0 and nothing past it, and copies of them with one to three changes. wasmparser
//! answers twice for each: `reads`, whether its readers get through every part of the file, and
//! `valid`, whether its validator accepts it. The first leaves out what its readers do not check
//! (the sections' order, counts that must agree, blocks that close), and the second adds the
//! typing rules, so well-formed lies between the two:
//!
//! - a module that is `valid` must be accepted by PROGRAM;
//! - a module PROGRAM accepts must be one that `reads`.
//!
//! The section `long` is the two route cases of a million bytes (conformance/long_cases.py), which must
//! be valid.
//!
//! Its features are its WASM3 set less threads, which 3.0 does not have. A module it turns away for
//! passing an implementation limit of its own is not a failure, since the specification sets none
//! there: such modules are counted as `limits`.
//!
//! Exit status 0 when both hold for every module and neither rule was vacuous.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::process::{Command, ExitCode, Stdio};

use wasmparser::{
    ConstExpr, DataKind, ElementItems, ElementKind, Encoding, FromReader, Parser, Payload,
    SectionLimited, TableInit, Validator, WasmFeatures,
};

const GENERATED: usize = 2_000;
const COPIES: usize = 50;
const LONG: [&str; 2] = ["many-functions", "long-body"];
type Read_<T> = Result<T, String>;

fn text(e: wasmparser::BinaryReaderError) -> String {
    e.message().to_string()
}

fn expression(e: &ConstExpr) -> Read_<()> {
    let mut ops = e.get_operators_reader();
    while !ops.eof() {
        ops.read().map_err(text)?;
    }
    ops.finish().map_err(text)
}

fn each<'a, T: FromReader<'a>>(r: SectionLimited<'a, T>, f: impl Fn(T) -> Read_<()>) -> Read_<()> {
    r.into_iter().try_for_each(|x| f(x.map_err(text)?))
}

/// Whether wasmparser's readers get through every part of `module`.
fn reads(module: &[u8]) -> Read_<()> {
    let mut parser = Parser::new(0);
    parser.set_features(features());
    for payload in parser.parse_all(module) {
        match payload.map_err(text)? {
            Payload::Version { encoding: Encoding::Module, .. } => {}
            Payload::Version { .. } => return Err("a component".into()),
            Payload::TypeSection(r) => each(r, |_| Ok(()))?,
            Payload::ImportSection(r) => r.into_imports().try_for_each(|i| i.map(drop).map_err(text))?,
            Payload::FunctionSection(r) => each(r, |_| Ok(()))?,
            Payload::TableSection(r) => each(r, |t| match &t.init {
                TableInit::Expr(e) => expression(e),
                TableInit::RefNull => Ok(()),
            })?,
            Payload::MemorySection(r) => each(r, |_| Ok(()))?,
            Payload::TagSection(r) => each(r, |_| Ok(()))?,
            Payload::GlobalSection(r) => each(r, |g| expression(&g.init_expr))?,
            Payload::ExportSection(r) => each(r, |_| Ok(()))?,
            Payload::ElementSection(r) => each(r, |e| {
                if let ElementKind::Active { offset_expr, .. } = &e.kind {
                    expression(offset_expr)?;
                }
                match e.items {
                    ElementItems::Functions(fs) => each(fs, |_| Ok(())),
                    ElementItems::Expressions(_, es) => each(es, |x| expression(&x)),
                }
            })?,
            Payload::DataSection(r) => each(r, |d| match &d.kind {
                DataKind::Active { offset_expr, .. } => expression(offset_expr),
                DataKind::Passive => Ok(()),
            })?,
            Payload::CodeSectionEntry(body) => {
                body.get_locals_reader().map_err(text)?.into_iter().try_for_each(|l| l.map(drop).map_err(text))?;
                let mut ops = body.get_operators_reader().map_err(text)?;
                while !ops.eof() {
                    ops.read().map_err(text)?;
                }
                ops.finish().map_err(text)?;
            }
            Payload::UnknownSection { id, .. } => return Err(format!("section {id}")),
            _ => {}
        }
    }
    Ok(())
}

/// The features of the specification's 3.0, which has no shared memory and no atomic instructions.
fn features() -> WasmFeatures {
    WasmFeatures::WASM3.difference(WasmFeatures::THREADS)
}

fn valid(module: &[u8]) -> Read_<()> {
    Validator::new_with_features(features()).validate_all(module).map(drop).map_err(text)
}

fn generated(r: &mut fastrand::Rng, i: usize) -> Vec<u8> {
    let config = wasm_smith::Config {
        threads_enabled: false,
        compact_imports_enabled: false,
        custom_descriptors_enabled: false,
        custom_page_sizes_enabled: false,
        wide_arithmetic_enabled: false,
        generate_custom_sections: true,
        max_memories: 4,
        max_tables: 4,
        // Integers written with more bytes than they need, which the format allows.
        min_uleb_size: 1 + (i % 5) as u8,
        ..wasm_smith::Config::default()
    };
    loop {
        let entropy: Vec<u8> = (0..r.usize(64..8192)).map(|_| r.u8(..)).collect();
        if let Ok(m) = wasm_smith::Module::new(config.clone(), &mut arbitrary::Unstructured::new(&entropy)) {
            return m.to_bytes();
        }
    }
}

fn damaged(r: &mut fastrand::Rng, from: &[u8]) -> Vec<u8> {
    let mut m = from.to_vec();
    for _ in 0..r.usize(1..=3) {
        if m.is_empty() {
            break;
        }
        let at = r.usize(..m.len());
        match r.u8(..10) {
            0..=4 => m[at] = r.u8(..),
            5 | 6 => m[at] ^= 1 << r.u8(..8),
            7 => m.insert(at, r.u8(..)),
            8 => drop(m.remove(at)),
            _ => m.truncate(at),
        }
    }
    m
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [program, result, date] = &args[..] else {
        eprintln!("usage: cinch-wasm-judge PROGRAM RESULT DATE");
        return ExitCode::from(2);
    };
    let mut child = Command::new(program).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("the program starts");
    let (mut input, mut output) = (child.stdin.take().unwrap(), child.stdout.take().unwrap());
    let mut ask = |m: &[u8]| -> (i64, i64) {
        input.write_all(&(m.len() as u32).to_le_bytes()).and_then(|()| input.write_all(m)).expect("the program reads");
        let mut a = [0; 16];
        output.read_exact(&mut a).expect("the program answers");
        (i64::from_le_bytes(a[..8].try_into().unwrap()), i64::from_le_bytes(a[8..].try_into().unwrap()))
    };
    let mut r = fastrand::Rng::with_seed(0x7761_736d);
    // For each section: modules, both accept, both refuse, well-formed by PROGRAM alone or by
    // `reads` alone (each allowed), and the failures.
    let mut counts = BTreeMap::<&str, [usize; 5]>::new();
    let mut faults = BTreeMap::<String, (usize, String)>::new();
    let mut refusals = BTreeMap::<i64, usize>::new();
    let (mut bytes, mut limits) = (0, 0);
    let long = LONG.map(|n| std::fs::read(format!("conformance/routes/{n}.wasm")).expect(n));
    for i in 0..GENERATED + LONG.len() {
        let whole = if i < GENERATED { generated(&mut r, i) } else { long[i - GENERATED].clone() };
        for copy in 0..=(if i < GENERATED { COPIES } else { 0 }) {
            let (section, m) = match copy {
                0 if i < GENERATED => ("generated", whole.clone()),
                0 => ("long", whole.clone()),
                _ => ("damaged", damaged(&mut r, &whole)),
            };
            bytes += m.len();
            let (reads, valid) = (reads(&m), valid(&m));
            let (reason, offset) = ask(&m);
            *refusals.entry(reason).or_default() += 1;
            let fault = match (&reads, &valid) {
                (_, Ok(())) if reason != 0 => Some(format!("valid, and refused with {reason}")),
                (Err(e), _) if reason == 0 && e.contains("implementation limit") => {
                    limits += 1;
                    None
                }
                (Err(e), _) if reason == 0 => Some(format!("accepted, and wasmparser cannot read it: {e}")),
                _ => None,
            };
            let c = counts.entry(section).or_default();
            c[0] += 1;
            match (reason == 0, valid.is_ok(), reads.is_ok()) {
                (true, true, _) => c[1] += 1,
                (true, false, _) => c[2] += 1,
                (false, _, false) => c[3] += 1,
                (false, _, true) => c[4] += 1,
            }
            if let Some(why) = fault {
                let hex: String = m.iter().take(400).map(|b| format!("{b:02x}")).collect();
                faults.entry(why).or_insert((0, format!("offset {offset} of {}: {hex}", m.len()))).0 += 1;
            }
        }
    }
    drop(input);
    let ended = child.wait().expect("the program ends");
    let failed: usize = faults.values().map(|f| f.0).sum();
    for (why, (n, first)) in &faults {
        println!("FAIL {n} times: {why}\n  {first}");
    }
    println!("refusals by number: {refusals:?}");
    println!("{bytes} bytes in all; accepted, and past a limit of wasmparser's own: {limits}");
    let mut lines = vec![];
    for (section, [n, valid, invalid, both, ours]) in &counts {
        println!("{section}: {n} modules; accepted: {valid} valid, {invalid} not valid; refused: {both} wasmparser cannot read, {ours} it can");
        lines.push(format!("  \"{section}\": {{\n   \"cases\": {n},\n   \"accepted, valid\": {valid},\n   \"accepted, not valid\": {invalid},\n   \"refused, unreadable by wasmparser\": {both},\n   \"refused, readable by wasmparser\": {ours}\n  }}"));
    }
    let total: usize = counts.values().map(|c| c[0]).sum();
    std::fs::write(result, format!(
        "{{\n \"judge\": \"wasmparser 0.264.0, on wasm-smith's modules and damaged copies\",\n \"passed\": {},\n \"total\": {total},\n \"limits\": {limits},\n \"date\": \"{date}\",\n \"sections\": {{\n{}\n }}\n}}\n",
        total - failed, lines.join(",\n"))).expect("the result is written");
    let (g, d, l) = (counts["generated"], counts["damaged"], counts["long"]);
    let sound = g[1] == g[0] && l[1] == l[0] && d[1] > 0 && d[3] > 0 && ended.success();
    if !sound {
        println!("the cases are one-sided, or the program did not end well ({ended})");
    }
    if failed == 0 && sound { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

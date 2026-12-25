"""The specification's own test suite judging the reader (README, "Conformance").

    suite.py PROGRAM TESTS RESULT

PROGRAM is conformance.cinch built; TESTS is the suite's test/core. Of its .wast scripts this
takes each module written as bytes, `(module binary "...")`, wherever it stands: one under
`assert_malformed` must be refused, and every other accepted, one under `assert_invalid`
included, since a module that breaks only the typing rules is well-formed. Modules given as
text are counted and left out, there being no text reader here. RESULT is written in the form
cinch-ports' tally reads, with $PORT_COMMIT, where it is set, as the code the cases ran on.
Exit status 0 when every module has its verdict.
"""
import collections
import datetime
import json
import os
import pathlib
import re
import struct
import subprocess
import sys

TOKEN = re.compile(rb'''\s+|;;[^\n]*|(?P<open>\()|(?P<close>\))|(?P<string>"(?:[^"\\]|\\.)*")|(?P<atom>[^\s()";]+|;)''')
ESCAPES = {b'n': b'\n', b't': b'\t', b'r': b'\r', b'"': b'"', b"'": b"'", b'\\': b'\\'}


def comment_end(text, at):
    """The end of the block comment that starts at `at`; they nest."""
    depth = 0
    for m in re.compile(rb'\(;|;\)').finditer(text, at):
        depth += 1 if m.group() == b'(;' else -1
        if not depth:
            return m.end()
    raise SystemExit('a block comment does not end')


def content(literal):
    """The bytes a string literal stands for."""
    def one(m):
        if m[1]:
            return bytes([int(m[1], 16)])
        return chr(int(m[2], 16)).encode() if m[2] else ESCAPES[m[3]]
    return re.sub(rb'\\(?:([0-9a-fA-F]{2})|u\{([0-9a-fA-F_]+)\}|(.))', one, literal[1:-1], flags=re.S)


def forms(text):
    """A script's top-level forms: lists of lists, atoms as str, string literals as bytes."""
    stack, at = [[]], 0
    while at < len(text):
        if text.startswith(b'(;', at):
            at = comment_end(text, at)
            continue
        m = TOKEN.match(text, at)
        if not m:
            raise SystemExit(f'no token at byte {at}: {text[at:at + 40]!r}')
        at = m.end()
        if m['open']:
            stack.append([])
        elif m['close']:
            done = stack.pop()
            stack[-1].append(done)
        elif m['string']:
            stack[-1].append(content(m['string']))
        elif m['atom']:
            stack[-1].append(m['atom'].decode())
    if len(stack) != 1:
        raise SystemExit('a parenthesis does not close')
    return stack[0]


def modules(form, under=None):
    """(kind, bytes, the assertion it stands under, its message) of each module in a form."""
    if not isinstance(form, list) or not form or str(form[0]).startswith('@'):
        return  # an atom, or an annotation, which stands for nothing
    if form[0] == 'module':
        words = [x for x in form[1:4] if isinstance(x, str) and not x.startswith('$') and x != 'definition']
        kind = words[0] if words and words[0] in ('binary', 'quote', 'instance') else 'text'
        if kind != 'instance':
            data = b''.join(x for x in form if isinstance(x, bytes)) if kind == 'binary' else None
            yield kind, data, under[0] if under else 'module', under[1] if under else ''
        return
    if form[0].startswith('assert_') if isinstance(form[0], str) else False:
        texts = [x.decode() for x in form if isinstance(x, bytes)]
        under = form[0], texts[-1] if texts else ''
    for x in form:
        yield from modules(x, under)


def main():
    program, tests, result = sys.argv[1:]
    cases, left_out = [], collections.Counter()
    scripts = sorted(pathlib.Path(tests).rglob('*.wast'))
    for script in scripts:
        for form in forms(script.read_bytes()):
            for kind, data, under, message in modules(form):
                if kind == 'binary':
                    cases.append((script.relative_to(tests), data, under, message))
                else:
                    left_out[under] += 1
    ran = subprocess.run([program], input=b''.join(struct.pack('<I', len(c[1])) + c[1] for c in cases),
                         stdout=subprocess.PIPE)
    if ran.returncode or len(ran.stdout) != 16 * len(cases):
        sys.exit(f'the program ended {ran.returncode} with {len(ran.stdout)} bytes for {len(cases)} modules')
    sections = {k: {'passed': 0, 'total': 0} for k in ('well-formed', 'invalid', 'malformed')}
    reasons = collections.Counter()
    for (script, data, under, message), (reason, offset) in zip(cases, struct.iter_unpack('<qq', ran.stdout)):
        section = {'assert_malformed': 'malformed', 'assert_invalid': 'invalid'}.get(under, 'well-formed')
        good = (reason != 0) == (section == 'malformed')
        sections[section]['total'] += 1
        sections[section]['passed'] += good
        if section == 'malformed':
            reasons[message, reason] += 1
        if not good:
            print(f'FAIL {script}: {under} "{message}": answered {reason} at {offset}: {data[:60].hex()}')
    for (message, reason), n in sorted(reasons.items()):
        print(f'{n:5}  refusal {reason:2}  the suite says "{message}"')
    print(f'{len(scripts)} scripts; left out, given as text: {dict(left_out)}')
    passed, total = (sum(s[k] for s in sections.values()) for k in ('passed', 'total'))
    print(f'{passed} of {total} have the suite\'s verdict: {sections}')
    commit = os.environ.get('PORT_COMMIT')
    pathlib.Path(result).write_text(json.dumps({
        'suite': "WebAssembly 3.0's own test suite, the modules it gives as bytes",
        'passed': passed, 'total': total, 'date': datetime.date.today().isoformat(),
        **({'port_commit': commit} if commit else {}),
        'sections': sections | {'left out, given as text': {'skipped': sum(left_out.values()), **left_out}}}, indent=1) + '\n')
    sys.exit(bool(passed < total or not all(s['total'] for s in sections.values())))


main()

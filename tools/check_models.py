"""Run the worked Rust calculations from the checked-in workshops on the host.

Compile the literal bodies of only these lesson programs, not editor input. Do not
use this on untrusted repositories. Each expected answer is authored separately.
"""
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def main():
    source = ROOT / 'crates' / 'liyab-core' / 'lessons' / 'workshops.json'
    lessons = json.loads(source.read_text(encoding='utf-8'))
    output = ROOT / 'scratch' / 'host-models'
    output.mkdir(exist_ok=True, parents=True)
    lines = ['fn main() {']
    expected = []
    seen = set()
    for item in lessons:
        if 'code' not in item:
            continue
        program = item['code']['model']['kit']
        start = '    loop {\n'
        end = '        wait_ms(1000);\n'
        if program.count(start) != 1 or program.count(end) != 1 or item['id'] in seen:
            raise ValueError(item['id'])
        seen.add(item['id'])
        body = program.split(start, 1)[1].split(end, 1)[0]
        lines.extend(['    {', '        println!("' + item['id'] + '");', body, '    }'])
        expected.extend([item['id'], item['expected_output']])
    if len(seen) < 62:
        raise ValueError('Missing worked programs')
    lines.append('}')
    path = output / 'models.rs'
    program = output / 'models.exe'
    path.write_text('\n'.join(lines), encoding='utf-8')
    subprocess.run(['rustc', '--edition=2024', '-Dwarnings', path, '-o', program],
                   cwd=ROOT, check=True, timeout=180)
    actual = subprocess.run([program], cwd=output, text=True, encoding='utf-8',
                            capture_output=True, check=True, timeout=15).stdout
    if actual != '\n'.join(expected) + '\n':
        import difflib
        raise ValueError('\n'.join(difflib.unified_diff('\n'.join(expected).splitlines(), actual.splitlines())))
    print(f'{len(seen)} host models passed. All output lines matched.')



def coach_checks():
    """The question is input only. Compile only bounded snippets from approved coach cases."""
    import os
    import hashlib
    import re
    import itertools

    out = ROOT / 'scratch' / 'host-models'
    checker = Path(os.environ.get('CARGO_TARGET_DIR', ROOT / 'target')) / 'release' / 'liyab-check.exe'
    env = os.environ.copy()
    for name in list(env):
        if name.upper().startswith('LIYAB_'):
            del env[name]
    env['CARGO_NET_OFFLINE'] = 'true'
    env['LIYAB_HOME'] = str(ROOT / 'scratch' / 'home')
    examples = []
    records = []

    def ask(question, board='rp2040-zero'):
        output = subprocess.run([checker, 'ask', question, '--board', board], cwd=ROOT,
                                env=env, capture_output=True, text=True, encoding='utf-8',
                                check=True, timeout=45).stdout
        lines = [line[5:] for line in output.splitlines() if line.startswith('  |  ')]
        code = '\n'.join(lines)
        if not code or 'voice: ask/coach-' not in output:
            raise ValueError(f'Not a generated exercise: {question}: {output[:150]}')
        if any(word in code for word in ('unsafe', 'extern ', 'include!', 'include_str!', 'include_bytes!', 'std::')):
            raise ValueError('Only the closed lesson subset belongs in the harness')
        records.append({'question':question, 'board':board, 'body':code})
        examples.append(code)
        return code, output

    def require(condition, message):
        if not condition:
            raise ValueError(message)

    for times, (on, off) in itertools.product([1, 2, 4, 7, 12, 31], [(11, 37), (125, 375), (50, 50)]):
        body, _ = ask(f'Blink my light {times} times with {on}ms on and {off}ms off')
        require(f'0..{times} ' in body, 'wrong repeat count')
        require(re.findall(r'wait_ms\((\d+)\)', body) == [str(on), str(off)], 'wrong phase order')
    for hz, seconds in [(1, 8), (2, 3), (5, 7), (10, 2), (25, 1)]:
        body, _ = ask(f'Make the LED green at {hz} Hz for {seconds} seconds')
        require(f'0..{hz * seconds} ' in body, 'wrong number of frequency cycles')
        require(body.count(f'wait_ms({500 // hz})') == 2, 'wrong half period')
    for color, args in [('red', '16, 0, 0'), ('green', '0, 16, 0'), ('blue','0, 0, 16')]:
        body, _ = ask(f'Set my onboard NeoPixel to dim {color}')
        require(f'color({args})' in body, 'wrong RGB channels')
    for value in (15, 42, 127, 255):
        for base, style in [('hexadecimal', 'X'), ('binary', 'b'), ('octal', 'o')]:
            _, output = ask(f'Print {value} in {base}')
            require('Serial output: ' + format(value, style) in output, 'wrong base')
    ask('Why does 700 microamps show zero milliamps on my INA219?')
    ask('What is the difference between dec(42) and temperature.dec()?')
    ask('How do I blink an LED every 250 ms without blocking the button?', 'esp32-c3-supermini')
    station, _ = ask('Sample analog every 100 ms and toggle the LED every 650 ms while checking a button',
                     'esp32-c3-supermini')
    stream, _ = ask('How do I send a sensor reading every 250 ms over a WebSocket from my ESP32-C3?',
                    'esp32-c3-supermini')

    # Compile the unedited suggestions against the exact Liyab host library.
    lib_target = out / 'kit'
    subprocess.run(['cargo','build','--frozen','--manifest-path',ROOT / 'crates/liyab-core/kit/Cargo.toml',
                    '--target-dir', lib_target], cwd=ROOT, env=env, check=True, timeout=480)
    crate = lib_target / 'debug' / 'libliyab.rlib'
    code = ['#![no_std]', '#![allow(unused)]', 'use liyab::prelude::*;']
    for i, example in enumerate(examples):
        code.append(f'fn generated_{i}(mut board: Board) {{\n{example}\n}}')
    rust = out / 'generated.rs'
    rust.write_text('\n'.join(code), encoding='utf-8')
    subprocess.run(['rustc','--edition=2024','--crate-type=lib',rust,'--extern',f'liyab={crate}',
                    '-L',f'dependency={lib_target / "debug" / "deps"}', '-o', out / 'generated.rlib'],
                   cwd=ROOT, env=env, check=True, timeout=180)

    # Only run the two closed, reviewed scheduler patterns, with synthetic inputs.
    require(station.count('loop {') == 1 and 'wait_ms' not in station, 'not a cooperative loop')
    bounded = station.replace('loop {', 'for tick in 0..=1300 { NOW.with(|n| n.set(tick));')
    harness = r"""
use std::cell::Cell;
thread_local! { static NOW: Cell<u32> = const { Cell::new(0) }; }
fn now() -> u32 { NOW.with(|n| n.get()) }
struct Every { next: u32, period: u32 }
impl Every {
    fn ms(period:u32) -> Self { Self { next: period, period } }
    fn is_due(&mut self) -> bool {
        if now() < self.next { return false; }
        self.next += self.period;
        true
    }
}
struct Input;
impl Input { #[allow(non_snake_case)] fn milVolts(&mut self) -> u32 { now() } }
struct Led(Vec<u32>);
impl Led { fn toggle(&mut self) { self.0.push(now()); } }
struct Button(usize);
impl Button { fn was_pressed(&mut self) -> bool { self.0 += 1; now() == 33 } }
struct Board { led: Led, button: Button }
const ANALOG: u8 = 0;
impl Board { fn analog(&mut self,_:u8) -> Input { Input } }
fn main() {
    let mut board = Board { led: Led(vec![]), button: Button(0) };
""" + bounded + r"""
    assert_eq!(board.led.0, [650, 1300]);
    assert_eq!(board.button.0, 1301);
    NOW.with(|n| n.set(0));
""" + stream + r"""
    let mut sent = Vec::new();
    for ms in 0..=1000 {
        NOW.with(|n| n.set(ms));
        poll_sample(&mut due, now, |bytes| {
            sent.push(u32::from_be_bytes(bytes.try_into().unwrap()));
            Ok::<(), ()>(())
        }).unwrap();
    }
    assert_eq!(sent, [250,500,750,1000]);
    NOW.with(|n| n.set(1250));
    assert_eq!(poll_sample(&mut due, now, |_| Err("closed")), Err("closed"));
}
"""
    sim_source = out / 'simulation.rs'
    sim_exe = out / 'simulation.exe'
    sim_source.write_text(harness, encoding='utf-8')
    subprocess.run(['rustc','--edition=2024',sim_source,'-o',sim_exe],cwd=out,env=env,check=True,timeout=180)
    result = subprocess.run([sim_exe],cwd=out,env=env,capture_output=True,check=True,timeout=10,text=True)
    expected = ['pressed'] + [f'{n} mV' for n in range(100,1301,100)]
    require(result.stdout.splitlines() == expected, 'wrong sensor timestamps or button count')
    digest = hashlib.sha256((ROOT / 'crates/liyab-core/training/intents.tsv').read_bytes()).hexdigest()
    import datetime
    stamp = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds')
    summary = dict(time=stamp, corpus=digest, generated=len(examples), verified_schedules=2)
    receipt = dict(summary, questions=records)
    (out / 'practice.json').write_text(json.dumps(receipt, indent=2), encoding='utf-8')
    with (out / 'practice-history.jsonl').open('a', encoding='utf-8') as history:
        history.write(json.dumps(summary) + '\n')
    print(f'{len(examples)} generated examples compiled against the kit. Two simulated schedules passed.')


if __name__ == '__main__':
    main()
    coach_checks()

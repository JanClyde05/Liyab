"""Check Liyab's seed lock files (crates/liyab-core/locks) against the Cargo cache.

Two things must hold before a desktop or full verification, or a student's first build:

1. Every crate version in the lock files is downloaded. The verifier builds offline, and
   offline Cargo chooses only versions it already has. On 19 December 2026 new lock files
   named 12 versions this computer had never downloaded, and every firmware build failed an
   hour into the run ("locked to 2.0.9 ... offline mode").
2. Every dependency in a lock file is a version the depending crate accepts. A lock file
   holds one version of each line, and Cargo keeps a dependency on that version whenever it
   fits, without choosing again. The same run found two that did not fit: ssd1306 0.10.0
   asks for maybe-async-cfg =0.2.4 and the ESP set held 0.2.5, embedded-graphics-core 0.4.1
   asks for az ~1.2 and the RP2040 set held 1.3.0. A sketch with an OLED and a BME280 could
   not be resolved. Such versions are kept back with `HELD` in crates/liyab-core/src/locks.rs.

    python tools/check_locks.py            check both; exit 1 on any problem
    python tools/check_locks.py --fetch    first download the missing versions (internet)

What a crate asks for is read from its own Cargo.toml inside the downloaded .crate file.
Standard library only. --fetch writes nothing but scratch/fetch-locks and the Cargo cache.
"""

from __future__ import annotations

import argparse
from collections import defaultdict
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
LOCKS = ROOT / 'crates' / 'liyab-core' / 'locks'
WORK = ROOT / 'scratch' / 'fetch-locks'
# Where Cargo 1.85 and later keep crates.io downloads. Older Cargo used another folder
# (index.crates.io-6f17d22bba15001f), which the boards' toolchains (1.95) never read.
CACHE = Path('registry') / 'cache' / 'index.crates.io-1949cf8c6b5b557f'
REGISTRY = 'registry+https://github.com/rust-lang/crates.io-index'


def cargo_home(env=None) -> Path:
    value = (os.environ if env is None else env).get('CARGO_HOME')
    return Path(value) if value else Path.home() / '.cargo'


def read_locks(locks: Path | None = None) -> dict[str, list[dict]]:
    return {path.stem: tomllib.loads(path.read_text(encoding='utf-8')).get('package', [])
            for path in sorted((locks or LOCKS).glob('*.lock'))}


def missing(home: Path, locks: Path | None = None) -> list[str]:
    """The versions without a downloaded .crate file, as 'name version', sorted."""
    found = {(package['name'], package['version'])
             for packages in read_locks(locks).values() for package in packages
             if package.get('source') == REGISTRY}
    return sorted(f'{name} {version}' for name, version in found
                  if not (home / CACHE / f'{name}-{version}.crate').is_file())


# Version requirements, as Cargo reads them.

def _version(text: str) -> tuple[tuple[int, int, int], str]:
    numbers, _, pre = text.split('+')[0].partition('-')
    parts = [int(part) for part in numbers.split('.')]
    return tuple(parts + [0] * (3 - len(parts))), pre


def _pre_key(pre: str) -> tuple:
    if not pre:
        return (1,)
    return (0, tuple((0, int(part), '') if part.isdigit() else (1, 0, part) for part in pre.split('.')))


def _key(numbers: tuple[int, int, int], pre: str) -> tuple:
    return numbers + (_pre_key(pre),)


COMPARATOR = re.compile(r'(>=|<=|=|>|<|~|\^)?\s*(\d+|[*xX])(?:\.(\d+|[*xX]))?(?:\.(\d+|[*xX]))?'
                        r'(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?')


def _bounds(comparator: str):
    """(lowest, includes it, highest, includes it, release a pre-release may belong to)."""
    match = COMPARATOR.fullmatch(comparator.strip())
    if not match:
        raise ValueError(f'cannot read the requirement {comparator!r}')
    op, *parts, pre = match.groups()
    pre = pre or ''
    given = []
    for part in parts:
        if part is None or part in '*xX':
            break
        given.append(int(part))
    wildcard = len(given) < 3 and any(part is not None and part in '*xX' for part in parts)
    if not given:
        return None
    full = tuple(given + [0] * (3 - len(given)))

    def up(level):
        return tuple(full[:level]) + (full[level] + 1,) + (0,) * (2 - level)

    low = _key(full, pre)
    exact_pre = full if pre else None
    op = op or ('=' if wildcard else '^')
    if op == '^':
        level = 0 if full[0] or len(given) == 1 else 1 if full[1] or len(given) == 2 else 2
        return low, True, _key(up(level), ''), False, exact_pre
    if op == '~':
        return low, True, _key(up(1 if len(given) >= 2 else 0), ''), False, exact_pre
    if op == '=':
        if len(given) == 3:
            return low, True, low, True, exact_pre
        return low, True, _key(up(len(given) - 1), ''), False, None
    if op == '>=':
        return low, True, None, False, exact_pre
    if op == '>':
        if len(given) == 3:
            return low, False, None, False, exact_pre
        return _key(up(len(given) - 1), ''), True, None, False, None
    if op == '<':
        return None, False, low, False, exact_pre
    if len(given) == 3:  # '<='
        return None, False, low, True, exact_pre
    return None, False, _key(up(len(given) - 1), ''), False, None


def satisfies(version: str, requirement: str) -> bool:
    numbers, pre = _version(version)
    key = _key(numbers, pre)
    pre_allowed = False
    for comparator in filter(str.strip, requirement.split(',')):
        if comparator.strip() == '*':
            continue
        bounds = _bounds(comparator)
        if bounds is None:
            continue
        low, low_in, high, high_in, exact_pre = bounds
        pre_allowed |= exact_pre == numbers
        if low is not None and (key < low or (key == low and not low_in)):
            return False
        if high is not None and (key > high or (key == high and not high_in)):
            return False
    return not pre or pre_allowed


def requirements(home: Path, name: str, version: str) -> dict[str, list[str]]:
    """What one downloaded crate asks for, by the name of each crate it may depend on."""
    with tarfile.open(home / CACHE / f'{name}-{version}.crate', 'r:gz') as archive:
        member = archive.extractfile(f'{name}-{version}/Cargo.toml')
        manifest = tomllib.loads(member.read().decode('utf-8'))
    found: dict[str, list[str]] = defaultdict(list)
    tables = [manifest.get('dependencies'), manifest.get('build-dependencies')]
    for target in (manifest.get('target') or {}).values():
        tables += [target.get('dependencies'), target.get('build-dependencies')]
    for table in tables:
        for key, spec in (table or {}).items():
            if isinstance(spec, str):
                found[key].append(spec)
            elif 'version' in spec or 'path' not in spec:
                found[spec.get('package', key)].append(spec.get('version', '*'))
    return found


def edge_problems(home: Path, locks: Path | None = None) -> tuple[int, list[str]]:
    """How many dependencies were checked, and each one whose version its crate refuses."""
    checked = 0
    problems = []
    for pack, packages in read_locks(locks).items():
        versions = defaultdict(list)
        for package in packages:
            versions[package['name']].append(package['version'])
        for package in packages:
            if package.get('source') != REGISTRY:
                continue
            wanted = requirements(home, package['name'], package['version'])
            for reference in package.get('dependencies', []):
                words = reference.split(' ')
                version = words[1] if len(words) > 1 else versions[words[0]][0]
                checked += 1
                asks = wanted.get(words[0], [])
                if not any(satisfies(version, requirement) for requirement in asks):
                    problems.append(f'{pack}: {package["name"]} {package["version"]} asks for '
                                    f'{words[0]} {" or ".join(asks) or "nothing"}, the lock file has {version}')
    return checked, problems


def stable_cargo() -> Path:
    """The cargo of the installed stable toolchain, named in full. Never `cargo +stable`:
    rustup installs a toolchain it is asked for and does not have."""
    rustup_home = Path(os.environ.get('RUSTUP_HOME') or Path.home() / '.rustup')
    for toolchain in sorted((rustup_home / 'toolchains').glob('stable-*')):
        cargo = toolchain / 'bin' / ('cargo.exe' if os.name == 'nt' else 'cargo')
        if cargo.is_file():
            return cargo
    raise SystemExit('No stable Rust toolchain in ' + str(rustup_home / 'toolchains'))


def fetch(home: Path, wanted: list[str]) -> None:
    """Each version alone, in a project of its own: a merged lock file is the union of many
    builds, and one project cannot depend on all of it."""
    cargo = stable_cargo()
    env = {key: value for key, value in os.environ.items()
           if key not in ('CARGO_NET_OFFLINE', 'CARGO_TARGET_DIR', 'RUSTUP_TOOLCHAIN')}
    env.update(CARGO_HOME=str(home), CARGO_TERM_COLOR='never',
               RUSTC=str(cargo.with_name(cargo.name.replace('cargo', 'rustc'))))
    for item in wanted:
        name, version = item.split(' ')
        folder = WORK / re.sub(r'[^a-z0-9]+', '-', item.lower())
        shutil.rmtree(folder, ignore_errors=True)
        (folder / 'src').mkdir(parents=True)
        (folder / 'src' / 'lib.rs').write_text('', encoding='utf-8')
        # The empty [workspace] keeps it out of Liyab's own workspace.
        (folder / 'Cargo.toml').write_text(
            '[workspace]\n\n[package]\nname = "fetch-one"\nversion = "0.0.0"\nedition = "2021"\n'
            f'publish = false\n\n[dependencies]\nwanted = {{ package = "{name}", version = "={version}", '
            'default-features = false }\n', encoding='utf-8', newline='\n')
        job = subprocess.run([str(cargo), 'fetch'], cwd=folder, env=env, stdin=subprocess.DEVNULL,
                             capture_output=True, text=True, timeout=900, check=False)
        last = (job.stdout + job.stderr).strip().splitlines()[-1:] or ['']
        print(f'  {item}: {"fetched" if job.returncode == 0 else "FAILED: " + last[0]}', flush=True)
        if job.returncode == 0:
            shutil.rmtree(folder, ignore_errors=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--fetch', action='store_true', help='download missing versions first (internet)')
    options = parser.parse_args()
    home = cargo_home()
    absent = missing(home)
    if absent and options.fetch:
        print(f'Fetching {len(absent)} versions into {home}:')
        fetch(home, absent)
        absent = missing(home)
    if absent:
        print(f'{len(absent)} versions are not in {home / CACHE}:')
        print('\n'.join('  ' + item for item in absent))
        print('Run python tools/check_locks.py --fetch once, with the internet.')
        return 1
    checked, problems = edge_problems(home)
    print(f'Every version is downloaded. {checked:,} dependencies checked, {len(problems)} refused.')
    print('\n'.join('  ' + problem for problem in problems))
    return 1 if problems else 0


if __name__ == '__main__':
    sys.exit(main())

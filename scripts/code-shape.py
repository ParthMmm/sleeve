"""Checks the shape of the code under src/, as Rune and Hex check theirs:
  - a source file holds at most 800 lines, not counting the last `#[cfg(test)] mod` block at
    column 0; a test file (tests.rs, *_tests.rs) at most 1,000;
  - `x.rs` beside two or more `x_*.rs`, or three or more `x_*.rs` alone, belong in `x/`;
  - a folder holds at most 60 source files.
Files already over the limit keep a ceiling in OVER until they are split. Each ceiling is the
file's count: when the file shrinks, lower it, and when the file is within the limit, remove it. Prints each file or folder over, and exits 1. Usage: python3 -I scripts/code-shape.py"""

import re
import sys
from collections import defaultdict
from pathlib import Path

SOURCE, TESTS, FOLDER = 800, 1000, 60
# Over the limit before this check existed. Split them, then delete their line here.
OVER = {"src/update.rs": 1239, "src/ui/deck.rs": 804}
root = Path(__file__).resolve().parent.parent / "src"
bad = []


def is_test(path):
    return path.name == "tests.rs" or path.name.endswith("_tests.rs")


def code_lines(path):
    lines = path.read_text().splitlines()
    starts = [i for i, line in enumerate(lines) if line.startswith("#[cfg(test)]") and i + 1 < len(lines) and re.match(r"mod \w+ \{", lines[i + 1])]
    return starts[-1] if starts else len(lines)


for name, ceiling in OVER.items():
    if not (root.parent / name).is_file():
        bad.append(f"{name}: in OVER, but there's no such file; remove it from OVER")


folders = defaultdict(list)
for path in sorted(root.rglob("*.rs")):
    folders[path.parent].append(path)
    rel = path.relative_to(root.parent)
    if is_test(path):
        n = len(path.read_text().splitlines())
        if n > TESTS:
            bad.append(f"{rel}: {n} lines; a test file holds at most {TESTS}")
    else:
        n = code_lines(path)
        ceiling = OVER.get(str(rel))
        if ceiling is not None and n <= SOURCE:
            bad.append(f"{rel}: {n} lines of code, within {SOURCE}; remove it from OVER")
        elif ceiling is not None and n < ceiling:
            bad.append(f"{rel}: {n} lines of code; lower OVER[{str(rel)!r}] to {n}")
        elif n > (ceiling or SOURCE):
            bad.append(f"{rel}: {n} lines of code; at most {ceiling or SOURCE}. Make it a folder, one file per part (mod.rs keeps the state and `pub use`s each part)")

for folder, paths in folders.items():
    sources = [p for p in paths if not is_test(p)]
    if len(sources) > FOLDER:
        bad.append(f"{folder.relative_to(root.parent)}/: {len(sources)} source files; at most {FOLDER}")
    stems = {p.stem for p in sources}
    family = defaultdict(list)
    for p in sources:
        if "_" in p.stem:
            family[p.stem.split("_")[0]].append(p.name)
    for base, members in family.items():
        if len(members) >= 3 or (len(members) >= 2 and (base in stems or (folder / base).is_dir())):
            bad.append(f"{folder.relative_to(root.parent)}/: {', '.join(sorted(members))} belong in {base}/")

for line in bad:
    print(line)
sys.exit(1 if bad else 0)

"""Puts the parts' CSV files together: join.py PARTS OUT."""
import collections, pathlib, sys
parts, out = map(pathlib.Path, sys.argv[1:])
out.mkdir(exist_ok=True)
files = collections.defaultdict(list)
for file in sorted(parts.rglob("*.csv")):
    files[file.name].append(file.read_text().splitlines())
for name, texts in files.items():
    assert len({text[0] for text in texts}) == 1, name
    (out / name).write_text("\n".join([texts[0][0]] + [line for text in texts for line in text[1:]]) + "\n")
    print(name, len(texts), "parts", sum(len(text) - 1 for text in texts), "rows")

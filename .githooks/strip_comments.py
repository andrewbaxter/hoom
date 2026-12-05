#!/usr/bin/env python3
import os
import re
import subprocess
import sys
import tomllib

TOKEN_START = " \t:-[{,"
BLOCK_INDICATOR = re.compile(r"(^|\s)[|>][-+1-9]{0,2}$")


def finish(lines, keep):
    out = []
    for line, fixed in zip(lines, keep):
        if fixed and out and out[-1] == "" and line == "":
            continue
        out.append(line)
    while out and out[0] == "":
        out.pop(0)
    while out and out[-1] == "":
        out.pop()
    return "\n".join(out) + "\n" if out else ""


def strip_toml(text):
    lines = []
    keep = []
    multiline = None
    for line in text.split("\n"):
        i = 0
        cut = None
        while i < len(line):
            if multiline is not None:
                if multiline == '"""' and line[i] == "\\":
                    i += 2
                    continue
                if line.startswith(multiline, i):
                    i += 3
                    multiline = None
                    continue
                i += 1
                continue
            c = line[i]
            if c == "#":
                cut = i
                break
            if line.startswith('"""', i) or line.startswith("'''", i):
                multiline = line[i:i + 3]
                i += 3
                continue
            if c == '"':
                i += 1
                while i < len(line) and line[i] != '"':
                    i += 2 if line[i] == "\\" else 1
                i += 1
                continue
            if c == "'":
                end = line.find("'", i + 1)
                i = len(line) if end < 0 else end + 1
                continue
            i += 1
        if cut is None:
            lines.append(line.rstrip() if multiline is None else line)
            keep.append(multiline is None)
            continue
        stripped = line[:cut].rstrip()
        if stripped == "" and line.strip() != "":
            continue
        lines.append(stripped)
        keep.append(True)
    out = finish(lines, keep)
    if tomllib.loads(out) != tomllib.loads(text):
        raise ValueError("stripping changed the parsed TOML")
    return out


def indent_of(line):
    return len(line) - len(line.lstrip(" "))


def strip_yaml(text):
    lines = []
    keep = []
    block = None
    quote = None
    for line in text.split("\n"):
        if block is not None:
            parent, content = block
            if line.strip() == "":
                lines.append(line)
                keep.append(False)
                continue
            if content is None and indent_of(line) > parent:
                block = (parent, indent_of(line))
                content = indent_of(line)
            if content is not None and indent_of(line) >= content:
                lines.append(line)
                keep.append(False)
                continue
            block = None
        i = 0
        cut = None
        while i < len(line):
            c = line[i]
            if quote == "'":
                if line.startswith("''", i):
                    i += 2
                    continue
                if c == "'":
                    quote = None
                i += 1
                continue
            if quote == '"':
                if c == "\\":
                    i += 2
                    continue
                if c == '"':
                    quote = None
                i += 1
                continue
            at_token_start = i == 0 or line[i - 1] in TOKEN_START
            if c == "#" and (i == 0 or line[i - 1] in " \t"):
                cut = i
                break
            if c in "'\"" and at_token_start:
                quote = c
            i += 1
        stripped = line if cut is None else line[:cut].rstrip()
        if cut is not None and stripped == "" and line.strip() != "":
            continue
        if quote is None:
            stripped = stripped.rstrip()
            if BLOCK_INDICATOR.search(stripped):
                block = (indent_of(line), None)
        lines.append(stripped)
        keep.append(quote is None)
    return finish(lines, keep)


def strip(path, text):
    if path.endswith(".toml"):
        return strip_toml(text)
    return strip_yaml(text)


def git(*args, stdin=None):
    return subprocess.run(["git", *args], input=stdin, capture_output=True, check=True).stdout


def main():
    repo = git("rev-parse", "--show-toplevel").decode().strip()
    os.chdir(repo)
    committing = "GIT_INDEX_FILE" in os.environ
    relevant = lambda path: path.endswith((".yml", ".yaml", ".toml"))
    failed = False
    if committing:
        for entry in git("ls-files", "--stage", "-z").decode().split("\0"):
            if "\t" not in entry:
                continue
            meta, path = entry.split("\t", 1)
            if not relevant(path):
                continue
            mode = meta.split()[0]
            source = git("show", ":" + path).decode()
            try:
                fixed = strip(path, source)
            except ValueError as e:
                print(f"{path}: {e}")
                failed = True
                continue
            if fixed == source:
                continue
            blob = git("hash-object", "-w", "--stdin", "--path", path, stdin=fixed.encode()).decode().strip()
            git("update-index", "--cacheinfo", f"{mode},{blob},{path}")
            try:
                with open(path) as f:
                    unstaged = f.read() != source
            except FileNotFoundError:
                unstaged = True
            if not unstaged:
                with open(path, "w") as f:
                    f.write(fixed)
            print(f"stripped comments: {path}")
    else:
        listed = git("ls-files", "--cached", "--others", "--exclude-standard", "-z").decode().split("\0")
        for path in sorted(set(p for p in listed if relevant(p) and os.path.isfile(p))):
            with open(path) as f:
                source = f.read()
            try:
                fixed = strip(path, source)
            except ValueError as e:
                print(f"{path}: {e}")
                failed = True
                continue
            if fixed != source:
                with open(path, "w") as f:
                    f.write(fixed)
                print(f"stripped comments: {path}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())

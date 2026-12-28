#!/usr/bin/env python3
"""Fail when an SDK calls an endpoint that is not in openapi.json.

Every quoted path literal in the SDK sources (tests, docs and examples excluded) is
normalised (placeholders -> {}) and must match a path of the User API spec in
openapi.json with the same HTTP method. Run from the repository root:

    python3 tools/check_spec_paths.py            # all languages
    python3 tools/check_spec_paths.py go python  # some languages
    python3 tools/check_spec_paths.py mcp        # another top-level directory

Kiểm mọi endpoint SDK gọi phải có trong openapi.json (đúng path và method).
"""
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SOURCE_EXT = (
    ".go", ".py", ".ts", ".js", ".rs", ".java", ".rb", ".cs", ".kt", ".swift", ".dart",
    ".php", ".c", ".h", ".m", ".clj", ".fs", ".jl", ".ml", ".psm1", ".ps1", ".R", ".r", ".sh",
)
SKIP_DIR = re.compile(r"(^|/)(\.git|node_modules|vendor|target|build|dist|bin|obj|\.build|\.dart_tool|tests?|Tests|spec|examples?|docs?)(/|$)")
SKIP_FILE = re.compile(r"(_test\.go|_test\.py|\.test\.ts|\.spec\.ts|Test\.java|Tests?\.cs|_test\.dart|Test\.kt|Tests?\.swift|_spec\.rb|_test\.rb|Test\.php)$")
METHODS = ("GET", "POST", "PUT", "DELETE", "PATCH")
# a call such as .get( / .PostAsync( / Method::GET / request("GET" / -Method Get / -X GET
METHOD_TOKEN = re.compile(
    r"""(?:\.|->|::|\b|[-_$])(get|post|put|delete|patch)(?:Async|_json|Json)?(?:\s*[(<,:]|\s+(?=["'$@(:a-z]))"""
    r"""|Method::(GET|POST|PUT|DELETE|PATCH)\b"""
    r"""|["'`:](GET|POST|PUT|DELETE|PATCH)["'`]"""
    r"""|-Method\s+['"]?(Get|Post|Put|Delete|Patch)\b"""
    r"""|-X\s*['"]?(GET|POST|PUT|DELETE|PATCH)\b""",
    re.IGNORECASE,
)
LITERAL = re.compile(r"""(?P<q>["'`])(?P<p>/[a-z][A-Za-z0-9_\-./%{}()\\$#@:]*)(?P=q)""")
COMMENT = re.compile(r"\s*(//|#|\*|/\*|;;|--|\(\*|%)")
# Literals that are not User API paths (helpers and doc strings).
IGNORE = re.compile(r"^/(api)?/?$|^/(v1|v2)$|\.(json|md|txt|html|xml|yaml|yml)$|^/(tmp|usr|etc|dev|bin|home|var)/")


def norm(p):
    p = re.sub(r"\\\([^)]*\)+", "{}", p)  # Swift \(seg(x))
    p = re.sub(r"\$\{[^}]*\}|#\{[^}]*\}|%\{[^}]*\}|\{[^}]*\}|%[sdv]|\$\([^)]*\)|\$[A-Za-z_][A-Za-z0-9_]*|@[A-Za-z_]+", "{}", p)
    p = re.sub(r"^/api(?=/|$)", "", p.split("?")[0])
    return p.rstrip("/") or "/"


def load_spec(path):
    spec = json.load(open(path, encoding="utf-8"))
    base = (spec.get("basePath") or "").rstrip("/")
    idx = set()
    for raw, ops in spec["paths"].items():
        p = raw if raw.startswith("/") else "/" + raw
        if base and p.startswith(base + "/"):
            p = p[len(base):]
        for m in ops:
            if m.upper() in METHODS:
                idx.add((m.upper(), norm(p)))
    return idx


def dynamic_match(method, p, idx):
    # a placeholder the SDK fills with one of several fixed words, e.g. /service/{}/{action}
    # (action = poweron|poweroff|reboot), matches any spec path of that shape
    if "{}" not in p:
        return False
    rx = re.compile("^" + re.escape(p).replace(r"\{\}", "[^/]+") + "$")
    return any(m == method and rx.match(pp) for (m, pp) in idx)


def php_concat(text):
    # '/service/' . $id . '/pbs'  ->  '/service/{}/pbs'
    pat = re.compile(r"""'(/[^']*)'\s*\.\s*(?:\$[\w\->\[\]'"]+|\(?[a-z_]+\([^)]*\)\)?|rawurlencode\([^)]*\)|urlencode\([^)]*\))(?:\s*\.\s*'([^']*)')?""")
    prev = None
    while prev != text:
        prev = text
        text = pat.sub(lambda m: "'" + m.group(1) + "{}" + (m.group(2) or "") + "'", text)
    return text


def scan(lang_dir, idx):
    problems, calls = [], 0
    for d, dirs, files in os.walk(lang_dir):
        rel = os.path.relpath(d, ROOT)
        if SKIP_DIR.search(os.path.relpath(d, lang_dir)):
            dirs[:] = []
            continue
        for f in sorted(files):
            if not f.endswith(SOURCE_EXT) or SKIP_FILE.search(f):
                continue
            text = open(os.path.join(d, f), encoding="utf-8", errors="ignore").read()
            if f.endswith(".php"):
                text = php_concat(text)
            for m in LITERAL.finditer(text):
                raw = m.group("p")
                if IGNORE.search(raw):
                    continue
                line_start = text.rfind("\n", 0, m.start()) + 1
                if COMMENT.match(text, line_start):
                    continue
                window = text[max(0, m.start() - 160):m.start() + 1]
                tokens = list(METHOD_TOKEN.finditer(window))
                if not tokens:
                    continue  # not an HTTP call (constant, comment, ...)
                t = tokens[-1]
                method = next(g for g in t.groups() if g).upper()
                calls += 1
                p = norm(raw)
                if (method, p) not in idx and not dynamic_match(method, p, idx):
                    line = text.count("\n", 0, m.start()) + 1
                    known = sorted(mm for (mm, pp) in idx if pp == p)
                    why = f"method not in spec (spec has {', '.join(known)})" if known else "path not in spec"
                    problems.append(f"{rel}/{f}:{line}: {method} {p}: {why}")
    return problems, calls


def main(argv):
    idx = load_spec(os.path.join(ROOT, "openapi.json"))
    sdk = os.path.join(ROOT, "sdk")
    langs = argv or sorted(x for x in os.listdir(sdk) if os.path.isdir(os.path.join(sdk, x)))
    failed = False
    for lang in langs:
        target = os.path.join(sdk, lang)
        if not os.path.isdir(target):
            target = os.path.join(ROOT, lang)  # e.g. "mcp"
        problems, calls = scan(target, idx)
        print(f"{lang}: {calls} calls checked, {len(problems)} not in openapi.json")
        for p in problems:
            print("  " + p)
        failed |= bool(problems)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

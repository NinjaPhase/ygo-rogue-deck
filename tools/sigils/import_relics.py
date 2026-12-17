"""Build tools/sigils/relics.json, the catalog of ygo-rogue-duelist's relics (our sigils).

ygo-rogue-duelist (CC0) builds its relic list in Python at import time: content.py calls
artifact(key, name, price, text, art, ...) directly, in loops, and through each module's
install(artifact) (approved_relics, artifact_expansion, archetype_relics, variant_relics,
relics_dec9, relics_dec9b, relic_fusions with relics_dec10/dec13's fused relics, pure_chaos).
This script does not run that code: it reads the modules' syntax trees and follows those
calls with a small interpreter that only knows literals, names, loops and simple
expressions, so nothing in the other repo executes here.

On top of the definitions come, as in the game's reload_tuning: data/tuning.json (name,
price, text and art of the relics it lists), then data/relic-art-overrides.json (art).
Retired relics (content.RETIRED_ARTIFACTS, approved_relics.REMOVED) are left out.

Each relic's picture is the one the game shows (android/web/ui-art.js relicImage):
assets/relics/<file> when data/relic-custom-art.json lists the relic, otherwise
assets/relics/<card id>.jpg, a crop of the art card (tools/generate_art_crops.py).

Each entry also gets "file", the name its art has here: the relic's name in title case,
letters and digits only (Diamond Ankh -> DiamondAnkh), or its id's when the name is taken.

Usage (from the repo root):
    python tools/sigils/import_relics.py [--commit <sha>] [--src <local checkout>] [--out tools/sigils/relics.json]
"""

import argparse
import ast
import json
import re
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REPO = "Thronior/ygo-rogue-duelist"
COMMIT = "f8db07955bbc5d0c297e858390d9a1cca1df5ef4"
RAW = "https://raw.githubusercontent.com/{repo}/{commit}/{path}"
USER_AGENT = "yugioh-sigil-importer/1.0"

MODULES = ["content", "approved_relics", "artifact_expansion", "archetype_relics", "variant_relics",
           "relics_dec9", "relics_dec9b", "relics_dec10", "relics_dec13", "relic_fusions", "pure_chaos"]
DATA = ["data/tuning.json", "data/relic-art-overrides.json", "data/relic-custom-art.json",
        "data/era-cards.json", "data/custom-cards.json"]


class Source:
    """Files of the other repo, from a local checkout or fetched at a commit."""

    def __init__(self, src: Path | None, commit: str):
        self.src, self.commit, self.cache = src, commit, {}

    def text(self, path: str) -> str:
        if path not in self.cache:
            if self.src:
                self.cache[path] = (self.src / path).read_text(encoding="utf-8")
            else:
                url = RAW.format(repo=REPO, commit=self.commit, path=path)
                req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
                with urllib.request.urlopen(req, timeout=60) as resp:
                    self.cache[path] = resp.read().decode("utf-8")
        return self.cache[path]

    def json(self, path: str):
        return json.loads(self.text(path))


# ---- a tiny interpreter over the relic modules' syntax trees ----------------------------

class Unknown(Exception):
    """An expression this interpreter can't work out (a file read, a call into game code...)."""


UNK = object()  # an element of a list or tuple that couldn't be worked out


class Continue(Exception):
    pass


class Func:
    def __init__(self, node: ast.FunctionDef, module: "Module"):
        self.node, self.module = node, module


class Module:
    def __init__(self, name: str, env: dict):
        self.name, self.env = name, env


DEFAULTS = {"effect": "", "amount": 0, "tag": "economy", "filter": ""}


class Sink:
    """Stands in for content.artifact: records every relic defined."""

    def __init__(self):
        self.relics: dict[str, dict] = {}

    def __call__(self, args: list):
        fields = ["key", "name", "price", "text", "art", "effect", "amount", "tag", "filter"]
        row = {f: (None if v is UNK else v) for f, v in zip(fields, args)}
        for f, default in DEFAULTS.items():  # content.artifact's own defaults
            row.setdefault(f, default)
        if isinstance(row.get("key"), str) and isinstance(row.get("name"), str):
            self.relics[row["key"]] = row


class Interp:
    def __init__(self, source: Source, sink: Sink):
        self.source, self.sink, self.modules = source, sink, {}

    def load(self, name: str) -> Module:
        if name in self.modules:
            return self.modules[name]
        mod = Module(name, {"artifact": self.sink})
        self.modules[name] = mod
        if name in MODULES:
            tree = ast.parse(self.source.text(f"{name}.py"))
            self.block(tree.body, mod.env, mod, top=True)
        return mod

    # statements
    def block(self, stmts, env, mod, top=False):
        for s in stmts:
            try:
                self.stmt(s, env, mod, top)
            except Continue:
                raise
            except Unknown:
                pass

    def stmt(self, s, env, mod, top):
        if isinstance(s, ast.FunctionDef):
            if s.name != "artifact":  # content.artifact itself: the sink stands in for it
                env[s.name] = Func(s, mod)
        elif isinstance(s, ast.ImportFrom) and s.module in MODULES:
            other = self.load(s.module)
            for a in s.names:
                if a.name in other.env:
                    env[a.asname or a.name] = other.env[a.name]
        elif isinstance(s, ast.Import):
            for a in s.names:
                if a.name in MODULES:
                    env[a.asname or a.name] = self.load(a.name)
        elif isinstance(s, ast.Assign):
            value = self.expr(s.value, env)
            for t in s.targets:
                self.bind(t, value, env)
        elif isinstance(s, ast.AugAssign) and isinstance(s.op, ast.Add) and isinstance(s.target, ast.Name):
            env[s.target.id] = self.add(self.expr(s.target, env), self.expr(s.value, env))
        elif isinstance(s, ast.Expr) and isinstance(s.value, ast.Call):
            self.call(s.value, env)
        elif isinstance(s, ast.For):
            for item in self.expr(s.iter, env):
                self.bind(s.target, item, env)
                try:
                    self.block(s.body, env, mod)
                except Continue:
                    continue
        elif isinstance(s, ast.If):
            self.block(s.body if self.expr(s.test, env) else s.orelse, env, mod)
        elif isinstance(s, ast.Continue):
            raise Continue
        elif isinstance(s, (ast.Try, ast.With)):
            self.block(s.body, env, mod)

    def bind(self, target, value, env):
        if isinstance(target, ast.Name):
            env[target.id] = value
        elif isinstance(target, (ast.Tuple, ast.List)):
            if value is UNK:
                value = [UNK] * len(target.elts)
            value = list(value)
            star = next((i for i, e in enumerate(target.elts) if isinstance(e, ast.Starred)), None)
            if star is None:
                if len(value) != len(target.elts):
                    raise Unknown
                for t, v in zip(target.elts, value):
                    self.bind(t, v, env)
            else:
                after = len(target.elts) - star - 1
                for t, v in zip(target.elts[:star], value):
                    self.bind(t, v, env)
                self.bind(target.elts[star].value, value[star:len(value) - after], env)
                for t, v in zip(target.elts[star + 1:], value[len(value) - after:]):
                    self.bind(t, v, env)
        else:
            raise Unknown

    def call(self, node: ast.Call, env):
        fn = self.expr(node.func, env)
        args = []
        for a in node.args:
            try:
                args.append(self.expr(a, env))
            except Unknown:
                args.append(UNK)
        kwargs = {}
        for k in node.keywords:
            try:
                kwargs[k.arg] = self.expr(k.value, env)
            except Unknown:
                kwargs[k.arg] = UNK
        if isinstance(fn, Sink):
            fn(args)
        elif isinstance(fn, Func):
            fenv = dict(fn.module.env)
            params = fn.node.args.args
            defaults = fn.node.args.defaults
            for p, d in zip(params[len(params) - len(defaults):], defaults):
                fenv[p.arg] = self.expr(d, fenv)
            for p, v in zip(params, args):
                fenv[p.arg] = v
            fenv.update(kwargs)
            self.block(fn.node.body, fenv, fn.module)
        else:
            return self.builtin(node, fn, args, env)

    # expressions
    def expr(self, n, env):
        try:
            return self._expr(n, env)
        except (Unknown, Continue):
            raise
        except Exception as e:  # a KeyError, TypeError... in the expression itself
            raise Unknown from e

    def _expr(self, n, env):
        if isinstance(n, ast.Constant):
            return n.value
        if isinstance(n, ast.Name):
            if n.id in env:
                return env[n.id]
            if n.id in ("True", "False", "None"):
                return {"True": True, "False": False, "None": None}[n.id]
            if n.id in BUILTINS:
                return BUILTINS[n.id]
            raise Unknown
        if isinstance(n, (ast.Tuple, ast.List)):
            out = []
            for e in n.elts:
                if isinstance(e, ast.Starred):
                    out.extend(self.expr(e.value, env))
                    continue
                try:
                    out.append(self.expr(e, env))
                except Unknown:
                    out.append(UNK)
            return tuple(out) if isinstance(n, ast.Tuple) else out
        if isinstance(n, ast.Set):
            return {self.expr(e, env) for e in n.elts}
        if isinstance(n, ast.Dict):
            out = {}
            for k, v in zip(n.keys, n.values):
                if k is None:
                    out.update(self.expr(v, env))
                else:
                    try:
                        out[self.expr(k, env)] = self.expr(v, env)
                    except Unknown:
                        pass
            return out
        if isinstance(n, ast.JoinedStr):
            return "".join(str(self.expr(v.value, env)) if isinstance(v, ast.FormattedValue) else v.value
                           for v in n.values)
        if isinstance(n, ast.BinOp):
            a, b = self.expr(n.left, env), self.expr(n.right, env)
            if isinstance(n.op, ast.Add):
                return self.add(a, b)
            if isinstance(n.op, ast.BitOr) and isinstance(a, (set, frozenset, dict)):
                return a | b
            if isinstance(n.op, ast.Mult):
                return a * b
            raise Unknown
        if isinstance(n, ast.IfExp):
            return self.expr(n.body if self.expr(n.test, env) else n.orelse, env)
        if isinstance(n, ast.Compare) and len(n.ops) == 1:
            a, b, op = self.expr(n.left, env), self.expr(n.comparators[0], env), n.ops[0]
            ops = {ast.In: lambda: a in b, ast.NotIn: lambda: a not in b, ast.Eq: lambda: a == b,
                   ast.NotEq: lambda: a != b, ast.Is: lambda: a is b, ast.IsNot: lambda: a is not b}
            if type(op) in ops:
                return ops[type(op)]()
            raise Unknown
        if isinstance(n, ast.BoolOp):
            vals = [self.expr(v, env) for v in n.values]
            return all(vals) if isinstance(n.op, ast.And) else next((v for v in vals if v), vals[-1])
        if isinstance(n, ast.UnaryOp) and isinstance(n.op, ast.Not):
            return not self.expr(n.operand, env)
        if isinstance(n, ast.UnaryOp) and isinstance(n.op, ast.USub):
            return -self.expr(n.operand, env)
        if isinstance(n, ast.Attribute):
            base = self.expr(n.value, env)
            if isinstance(base, Module):
                if n.attr in base.env:
                    return base.env[n.attr]
                raise Unknown
            if isinstance(base, str) and n.attr in ("lower", "upper", "title", "strip", "replace", "split"):
                return getattr(base, n.attr)
            if isinstance(base, dict) and n.attr in ("get", "items", "keys", "values"):
                return getattr(base, n.attr)
            raise Unknown
        if isinstance(n, ast.Subscript):
            base = self.expr(n.value, env)
            if isinstance(n.slice, ast.Slice):
                lo = self.expr(n.slice.lower, env) if n.slice.lower else None
                hi = self.expr(n.slice.upper, env) if n.slice.upper else None
                return base[lo:hi]
            return base[self.expr(n.slice, env)]
        if isinstance(n, (ast.GeneratorExp, ast.ListComp, ast.SetComp)) and len(n.generators) == 1:
            g = n.generators[0]
            out = []
            for item in self.expr(g.iter, env):
                inner = dict(env)
                self.bind(g.target, item, inner)
                if all(self.expr(c, inner) for c in g.ifs):
                    out.append(self.expr(n.elt, inner))
            return set(out) if isinstance(n, ast.SetComp) else out
        if isinstance(n, ast.DictComp) and len(n.generators) == 1:
            g = n.generators[0]
            out = {}
            for item in self.expr(g.iter, env):
                inner = dict(env)
                self.bind(g.target, item, inner)
                if all(self.expr(c, inner) for c in g.ifs):
                    out[self.expr(n.key, inner)] = self.expr(n.value, inner)
            return out
        if isinstance(n, ast.Call):
            out = self.call(n, env)
            if out is None and not isinstance(self.expr(n.func, env), (Sink, Func)):
                raise Unknown
            return out
        raise Unknown

    def builtin(self, node, fn, args, env):
        if any(a is UNK for a in args) or not callable(fn):
            raise Unknown
        if fn in BUILTINS.values() or getattr(fn, "__self__", None) is not None:
            return fn(*args)
        raise Unknown

    @staticmethod
    def add(a, b):
        if isinstance(a, (str, list, tuple, int, float)) and type(a) is type(b):
            return a + b
        if isinstance(a, list) and isinstance(b, tuple):
            return a + list(b)
        raise Unknown


BUILTINS = {"tuple": tuple, "list": list, "set": set, "frozenset": frozenset, "str": str,
            "len": len, "sorted": sorted, "dict": dict}


# ---- the catalog ---------------------------------------------------------------------

def title(text: str) -> str:
    """"Broke Man's Rulebook" -> "BrokeMansRulebook"."""
    words = re.split(r"[^A-Za-z0-9]+", text.replace("'", "").replace("’", ""))
    return "".join(w[0].upper() + w[1:] for w in words if w)


def build(source: Source) -> dict:
    sink = Sink()
    interp = Interp(source, sink)
    content = interp.load("content")
    # reload_tuning adds DNA Rewrite, Divine Might and the newer fused relics after the tuning pass.
    reload = content.env.get("reload_tuning")
    if isinstance(reload, Func):
        fenv = dict(content.env, force=True)
        interp.block(reload.node.body, fenv, content)
    relics = sink.relics

    retired = set(content.env.get("RETIRED_ARTIFACTS") or ())
    retired |= set(interp.load("approved_relics").env.get("REMOVED") or ())
    fusions = interp.load("relic_fusions").env.get("RECIPES") or {}

    tuning = source.json("data/tuning.json").get("relics", {})
    for key, row in tuning.items():
        if key in relics:
            r = relics[key]
            r.update(name=row["name"], price=row["price"], text=row["description"], art=row["art"])
    for key, art in source.json("data/relic-art-overrides.json").items():
        if key in relics:
            relics[key]["art"] = art
    # A fused relic costs its pieces together (relic_fusions.install): every REQUIRED piece, then the
    # cheapest of the rest up to NEEDED. Fused pieces of fused relics are priced first.
    fenv = interp.load("relic_fusions").env
    needed, required = fenv.get("NEEDED") or {}, fenv.get("REQUIRED") or {}
    for _ in range(len(fusions)):
        for key, pieces in fusions.items():
            prices = {p: relics.get(p, {}).get("price") for p in pieces}
            if key in relics and relics[key]["price"] is None and None not in prices.values():
                need = required.get(key, ())
                rest = sorted(v for p, v in prices.items() if p not in need)
                relics[key]["price"] = sum(prices[p] for p in need) + sum(rest[:needed.get(key, len(pieces)) - len(need)])
    # Its tag is its first piece's that isn't "economy".
    for key, pieces in fusions.items():
        if key in relics and relics[key]["tag"] is None:
            tags = [relics.get(p, {}).get("tag") for p in pieces]
            relics[key]["tag"] = next((t for t in tags if t and t != "economy"), "economy")
    custom = source.json("data/relic-custom-art.json")
    by_name = {}
    for path in ("data/era-cards.json", "data/custom-cards.json"):  # campaign_expansion: g.CARDS
        data = source.json(path)
        for c in data if isinstance(data, list) else data.get("cards", []):
            by_name.setdefault(c["name"], c["id"])

    out, taken, problems = {}, set(), []
    for key, r in relics.items():
        if key in retired:
            continue
        kind = "fused" if key in fusions else "shadow" if key.startswith("cursed_") else "regular"
        if key in custom:
            image = f"assets/relics/{custom[key]}"
        elif isinstance(r["art"], int):
            image = f"assets/relics/{r['art']}.jpg"
        elif r["art"] in by_name:
            image = f"assets/relics/{by_name[r['art']]}.jpg"
        else:
            image = None
            problems.append(f"{key}: no picture for art {r['art']!r}")
        name = title(r["name"]) or title(key.replace("_", " "))
        if name in taken:
            name = title(key.replace("_", " "))
        taken.add(name)
        entry = {"name": r["name"], "kind": kind, "price": r["price"], "text": r["text"], "art": r["art"],
                 "image": image, "file": f"{name}.png", "effect": r.get("effect") or "",
                 "amount": r.get("amount"), "tag": r.get("tag"), "filter": r.get("filter") or ""}
        if kind == "fused":
            entry["pieces"] = list(fusions[key])
        out[key] = entry
    return {"source": f"https://github.com/{REPO}/tree/{source.commit}", "commit": source.commit,
            "relics": out}, problems


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--commit", default=COMMIT, help="ygo-rogue-duelist commit to read")
    ap.add_argument("--src", type=Path, help="a local checkout to read instead of GitHub")
    ap.add_argument("--out", type=Path, default=ROOT / "tools" / "sigils" / "relics.json")
    args = ap.parse_args()
    catalog, problems = build(Source(args.src, args.commit))
    for p in problems:
        print("  " + p, file=sys.stderr)
    args.out.write_text(json.dumps(catalog, indent=1, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    kinds = {}
    for r in catalog["relics"].values():
        kinds[r["kind"]] = kinds.get(r["kind"], 0) + 1
    print(f"{len(catalog['relics'])} relics ({', '.join(f'{n} {k}' for k, n in sorted(kinds.items()))}) -> {args.out}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())

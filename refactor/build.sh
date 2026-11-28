#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

echo "Running workspace headless tests..."
cargo test --workspace -- --test-threads=1

echo "Running workspace Clippy checks..."
cargo clippy --workspace --all-targets -- -D warnings

echo "Running wasm32 Clippy checks (including wasm_bridge.rs)..."
CC_wasm32_unknown_unknown=clang \
CFLAGS_wasm32_unknown_unknown="-nostdlib" \
cargo clippy -p app-web --target wasm32-unknown-unknown -- -D warnings

echo "Building app-web for wasm32-unknown-unknown (release)..."
CC_wasm32_unknown_unknown=clang \
CFLAGS_wasm32_unknown_unknown="-nostdlib" \
cargo build -p app-web --target wasm32-unknown-unknown --release

mkdir -p web
cp target/wasm32-unknown-unknown/release/app_web.wasm web/app.wasm

echo "Verifying Wasm binary imports..."
python3 - <<'PY'
import re
from pathlib import Path

wasm = Path("web/app.wasm").read_bytes()
html = Path("web/index.html").read_text(encoding="utf-8")

assert wasm[:8] == b"\x00asm\x01\x00\x00\x00", "Invalid Wasm magic/version header"

pos = 8
def read_u32_leb(data, idx):
    res, shift = 0, 0
    while True:
        b = data[idx]
        idx += 1
        res |= (b & 0x7F) << shift
        if (b & 0x80) == 0:
            return res, idx
        shift += 7

def read_str(data, idx):
    ln, idx = read_u32_leb(data, idx)
    return data[idx : idx + ln].decode("utf-8"), idx + ln

imports = []
while pos < len(wasm):
    sec_id = wasm[pos]
    pos += 1
    sec_len, pos = read_u32_leb(wasm, pos)
    end = pos + sec_len
    if sec_id == 2:  # Import section
        count, p = read_u32_leb(wasm, pos)
        for _ in range(count):
            mod, p = read_str(wasm, p)
            name, p = read_str(wasm, p)
            kind = wasm[p]
            p += 1
            if kind == 0:  # func
                _, p = read_u32_leb(wasm, p)
            elif kind == 1:  # table
                p += 1
                flags, p = read_u32_leb(wasm, p)
                _, p = read_u32_leb(wasm, p)
                if flags & 1:
                    _, p = read_u32_leb(wasm, p)
            elif kind == 2:  # mem
                flags, p = read_u32_leb(wasm, p)
                _, p = read_u32_leb(wasm, p)
                if flags & 1:
                    _, p = read_u32_leb(wasm, p)
            elif kind == 3:  # global
                p += 2
            else:
                raise SystemExit(f"Unsupported Wasm import kind {kind} for {mod}.{name}")
            imports.append((mod, name, kind))
        break
    pos = end

non_env = [imp for imp in imports if imp[0] != "env"]
if non_env:
    raise SystemExit(f"Unexpected non-'env' Wasm imports: {non_env}")

env_block_match = re.search(r"const envImports\s*=\s*\{(.*?)\n\s*\};", html, re.S)
assert env_block_match, "Could not locate envImports object in web/index.html"
env_block = env_block_match.group(1)
defined_keys = set(re.findall(r"(?m)^\s*([A-Za-z_][A-Za-z0-9_]*)\s*(?::|\()", env_block))

missing = [name for (_, name, _) in imports if name not in defined_keys]
if missing:
    raise SystemExit(f"Imported symbols missing from envImports in web/index.html: {missing}")

print(f"Verified {len(imports)} Wasm imports (all from 'env', all defined in envImports):")
for mod, name, kind in imports:
    print(f"  - {mod}.{name} (kind={kind})")
PY

echo "Built web/app.wasm ($(wc -c < web/app.wasm | tr -d ' ') bytes)"

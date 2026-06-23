#!/usr/bin/env bash
set -euo pipefail

wasm-pack build blog-wasm --target web --out-dir pkg

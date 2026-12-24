#!/usr/bin/env bash
set -euo pipefail

echo "==> Nettoyage..."
rm -rf dist/

echo "==> Compilation Rust et génération des wheels..."
maturin build --release --out dist

echo "==> Publication sur PyPI..."
uv publish dist/*

echo "==> Publication terminée !"
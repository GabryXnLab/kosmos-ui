#!/usr/bin/env bash
# gpui-fast 0.1.24 usa std::mem::DropGuard, instabile in rustc 1.99: ne fa una copia accanto al workspace con la guardia
# di `scopeguard`. Con un rustc che ha DropGuard stabile non serve (togliere `[patch.crates-io]` da Cargo.toml).
set -euo pipefail
cd "$(dirname "$0")"
da=$(echo "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/gpui-fast-0.1.24)
rm -rf gpui-fast-toppa && cp -r "$da" gpui-fast-toppa && chmod -R u+w gpui-fast-toppa && cd gpui-fast-toppa
sed -i 's/mem::{self, DropGuard},/mem,/; s/guard: DropGuard<(Lease/guard: scopeguard::ScopeGuard<(Lease/; s/DropGuard::new((lease, app), |(lease, app)| {/scopeguard::guard((lease, app), |(lease, app)| {/' src/app.rs
grep -q '^\[dependencies.scopeguard\]' Cargo.toml || printf '\n[dependencies.scopeguard]\nversion = "1"\n' >>Cargo.toml

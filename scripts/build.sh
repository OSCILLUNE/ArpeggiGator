#!/bin/sh
# Build the universal ArpeggiGator SD autorun zip for LAB QA verification
# (supports MPC Sample 1.3.0.12 legacy autorun/ and 1.4.0.8 Developer Mode autorun.sh).
# Never touches any physical MPC or SD card.
set -eu
if [ -f "$HOME/.cargo/env" ]; then
    . "$HOME/.cargo/env"
elif [ -d "$HOME/.cargo/bin" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
    export PATH
fi
if ! command -v cargo >/dev/null 2>&1 && command -v rustup >/dev/null 2>&1; then
    RUSTUP_CARGO=$(rustup which cargo 2>/dev/null || true)
    [ -z "$RUSTUP_CARGO" ] || PATH="$(dirname "$RUSTUP_CARGO"):$PATH"
    export PATH
fi
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
. "$root/scripts/privacy-build-env.sh"
sdk=$(
    cargo metadata --format-version 1 --manifest-path Cargo.toml |
    python3 -c 'import json,pathlib,sys; d=json.load(sys.stdin); print(pathlib.Path(next(p for p in d["packages"] if p["name"]=="mpc-sample-sdk")["manifest_path"]).parent)'
)
env MPC_MOD_FEATURES=native-audio sh "$sdk/build-mod.sh" \
    --manifest-path "$root/Cargo.toml" \
    --package arpeggigator --name arpeggigator \
    --output-dir "$root/build" \
    --pack \
    --require-symbol g_probe --require-symbol GATOR_NATIVE_AUDIO \
    --firmware-sha256 44507c7a7d3029c411b2e3780ea286ca3e08b7e3ffd7b5047d52f73bf5299d1f \
    --firmware-sha256 2b1ce171e951c90bf08cf375d7db9065f1782745b07a436bb2d22fdaabba0af0 \
    --display-name "ArpeggiGator"

so="$root/build/arpeggigator.so"
python3 "$root/scripts/verify-release-privacy.py" "$so"
strings "$so" | grep -q "Bombardino Aligatorro Bengero" || { echo "regression guard failed: missing Bombardino (0.1.1.3 base)" >&2; exit 1; }
strings "$so" | grep -q "v0.1.3.0" || { echo "regression guard failed: missing v0.1.3.0 label" >&2; exit 1; }
if strings "$so" | grep -q -E "v0\.1\.1\.4|v0\.0\.8\.5"; then
    echo "regression guard failed: forbidden legacy version marker present" >&2
    exit 1
fi

python3 "$root/scripts/normalize-release-zip.py" "$root/build/arpeggigator.zip"

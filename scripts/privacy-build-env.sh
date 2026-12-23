# Source from build wrappers after setting `root`.
# Preserve caller flags and make compiler source/panic paths stable and nonpersonal.
CARGO_ENCODED_RUSTFLAGS=$(python3 - "$root" <<'PY'
import os, shlex, sys
sep = '\x1f'
encoded = os.environ.get('CARGO_ENCODED_RUSTFLAGS')
flags = encoded.split(sep) if encoded else shlex.split(os.environ.get('RUSTFLAGS',''))
home = os.path.expanduser('~')
root = sys.argv[1]
cargo = os.environ.get('CARGO_HOME', os.path.join(home,'.cargo'))
# rustc evaluates matching remaps in reverse order. Broad first, then specific.
remaps = {}
for source, neutral in ((home, '/build/user'), (root, '/build/arpeggigator'), (cargo, '/build/cargo'), (os.path.join(cargo,'registry','src'), '/build/cargo/registry/src')):
    for variant in (os.path.abspath(source), os.path.realpath(source)):
        remaps[variant] = neutral
for source, neutral in sorted(remaps.items(), key=lambda x: len(x[0])):
    flags.append('--remap-path-prefix=' + source + '=' + neutral)
print(sep.join(flags), end='')
PY
)
export CARGO_ENCODED_RUSTFLAGS

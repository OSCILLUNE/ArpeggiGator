#!/usr/bin/env python3
"""Add the verified ExecStopPost pad-cleanup hook to both 1.3 and 1.4 autorun scripts."""
import hashlib
from pathlib import Path
import zipfile
import subprocess
import sys

root = Path(__file__).resolve().parents[1]
package = root / 'build/arpeggigator.zip'
with zipfile.ZipFile(package) as z:
    entries = {info.filename: (info, z.read(info)) for info in z.infolist()}

needle = b'systemctl daemon-reload\n'

# 1.3 entry (autorun/autorun.sh)
name13 = 'autorun/autorun.sh'
info13, script13 = entries[name13]
if script13.count(needle) != 1:
    raise SystemExit('unexpected SDK autorun/autorun.sh script; refusing to modify package')
if b'ExecStopPost=-/run/arpeggigator-pads-off.sh' not in script13:
    addition13 = (
        b'cp "$DIR/pads-off.sh" /run/arpeggigator-pads-off.sh || exit 0\n'
        b'chmod 755 /run/arpeggigator-pads-off.sh\n'
        b"printf '[Service]\\nExecStopPost=-/run/arpeggigator-pads-off.sh\\n' > /run/systemd/system/ac50.service.d/zz-arpeggigator-pads-off.conf\n"
    )
    script13 = script13.replace(needle, addition13 + needle)
    entries[name13] = (info13, script13)

# 1.4 entry (root autorun.sh)
name14 = 'autorun.sh'
if name14 in entries:
    info14, script14 = entries[name14]
    if script14.count(needle) != 1:
        raise SystemExit('unexpected root autorun.sh script; refusing to modify package')
    if b'ExecStopPost=-/run/arpeggigator-pads-off.sh' not in script14:
        addition14 = (
            b'PADS="$DIR/autorun/pads-off.sh"\n'
            b'[ -f "$PADS" ] || PADS="$DIR/pads-off.sh"\n'
            b'if [ -f "$PADS" ]; then\n'
            b'    cp "$PADS" /run/arpeggigator-pads-off.sh || exit 0\n'
            b'    chmod 755 /run/arpeggigator-pads-off.sh\n'
            b"    printf '[Service]\\nExecStopPost=-/run/arpeggigator-pads-off.sh\\n' > /run/systemd/system/ac50.service.d/zz-arpeggigator-pads-off.conf\n"
            b'fi\n'
        )
        script14 = script14.replace(needle, addition14 + needle)
        entries[name14] = (info14, script14)

check_info, _ = entries['autorun/autorun.check']
check = hashlib.sha256(
    entries['autorun/autorun.json'][1] + entries[name13][1] + b'f7bed1c9-7e90-4731-9194-c996666b4331'
).hexdigest().encode()
entries['autorun/autorun.check'] = (check_info, check)

temporary = package.with_suffix('.zip.new')
with zipfile.ZipFile(temporary, 'w') as z:
    for info, contents in entries.values():
        z.writestr(info, contents)
    if 'autorun/pads-off.sh' not in entries:
        z.write(root / 'scripts/pads-off.sh', 'autorun/pads-off.sh')
temporary.replace(package)

subprocess.run([sys.executable, str(root / "scripts/normalize-release-zip.py"), str(package)], check=True)

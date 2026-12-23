#!/usr/bin/env python3
"""Fail closed on accidental host filesystem paths or credential-like tokens in a release ELF."""
import os, pathlib, re, sys
path = pathlib.Path(sys.argv[1])
b = path.read_bytes()
assert b.startswith(b'\x7fELF'), 'not an ELF'
markers = [rb'/Users/[^\x00/]+/', rb'/private/var/folders/', rb'/Volumes/[^\x00/]+/', rb'-----BEGIN (?:OPENSSH |RSA |EC |DSA |ENCRYPTED )?PRIVATE KEY-----', rb'\b(?:gh[pousr]_[A-Za-z0-9]{30,255}|github_pat_[A-Za-z0-9_]{40,255}|AIza[0-9A-Za-z_-]{35}|ya29\.[0-9A-Za-z_-]{40,}|sk-[A-Za-z0-9_-]{32,})\b']
home = os.path.expanduser('~')
if home not in ('/', '/root'):
    markers.append(re.escape(home.encode()) + rb'(?:/|\x00)')
assert not any(re.search(p,b) for p in markers), 'privacy guard: host path or credential-like token (value withheld)'
print('ELF privacy guard PASS')

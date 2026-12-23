#!/usr/bin/env python3
"""Repack an SD ZIP deterministically without host UID/GID, comments or xattrs."""
import pathlib, sys, tempfile, zipfile
p = pathlib.Path(sys.argv[1]); members = []
with zipfile.ZipFile(p) as z:
    assert z.testzip() is None
    for i in z.infolist():
        q = pathlib.PurePosixPath(i.filename)
        assert not q.is_absolute() and '..' not in q.parts and '\\' not in i.filename
        n = zipfile.ZipInfo(i.filename,(2000,1,1,0,0,0)); n.create_system=3; n.external_attr=i.external_attr; n.internal_attr=i.internal_attr
        members.append((n,z.read(i),i.is_dir()))
with tempfile.NamedTemporaryFile(dir=p.parent,prefix='.normalized-',delete=False) as t:
    tmp=pathlib.Path(t.name)
try:
    with zipfile.ZipFile(tmp,'w') as z:
        for n,b,directory in members:
            z.writestr(n,b,compress_type=zipfile.ZIP_STORED if directory else zipfile.ZIP_DEFLATED,compresslevel=9)
    with zipfile.ZipFile(tmp) as z:
        assert z.testzip() is None and not z.comment
        assert all(not i.extra and not i.comment for i in z.infolist())
        assert [z.read(i) for i in z.infolist()]==[b for _,b,_ in members]
    tmp.replace(p)
finally:
    tmp.unlink(missing_ok=True)
print('ZIP metadata normalization PASS')

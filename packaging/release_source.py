"""Package only known release inputs (never include a developer's home or projects)."""
import hashlib
import os
from pathlib import Path
import tomllib
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED


def package_source(root, dest):
    inputs = {}
    def add(name, file):
        inputs[str(name)] = file.read_bytes()
    for name in ('LICENSE','LICENSING.md','Cargo.toml','Cargo.lock','build.rs','README.md','README.nl.md','website/examples/tag.scad','voorbeelden/Blok met gat.scadje','voorbeelden/Gatvoorbeeld.scadje','voorbeelden/Werkvlak.scadje'):
        add(name,root/name)
    for directory in ('src','assets','licenses','locales','packaging/pages','website/assets'):
        for f in (root/directory).rglob('*'):
            if f.is_file(): add(f.relative_to(root).as_posix(),f)
    for f in (root/'packaging').iterdir():
        if f.is_file(): add(f.relative_to(root).as_posix(),f)
    # Record upstream license metadata and notices for cached dependencies. Include
    # the exact MPL library source, with its crates.io checksum from Cargo.lock.
    cache=Path(os.environ.get('CARGO_HOME', Path.home()/'.cargo'))/'registry'
    manifest=[]
    for dep in tomllib.loads((root/'Cargo.lock').read_text())['package']:
        if 'source' not in dep: continue
        ident=dep['name']+'-'+dep['version']; src=next((cache/'src').glob('*/'+ident),None)
        if src is None: continue  # optional/other-target crates not used in this build
        pkg=tomllib.loads((src/'Cargo.toml').read_text())['package']; prefix='third-party/'+ident+'/'
        manifest.append(f"{ident}\t{pkg.get('license', pkg.get('license-file',''))}\t{pkg.get('repository','')}")
        for f in src.iterdir():
            if f.is_file() and (f.name.upper().startswith(('LICENSE','LICENCE','COPYING','NOTICE','COPYRIGHT','UNLICENSE')) or f.name==pkg.get('license-file')): add(prefix+f.name,f)
        if 'MPL' in pkg.get('license',''):
            crate=next((cache/'cache').glob('*/'+ident+'.crate'))
            assert hashlib.sha256(crate.read_bytes()).hexdigest()==dep['checksum']
            add(prefix+crate.name,crate)
    assert any(k.startswith('third-party/boolmesh-') and k.endswith('.crate') for k in inputs)
    inputs['third-party/INDEX.txt']=('\n'.join(sorted(manifest))+'\n').encode()
    dest.parent.mkdir(parents=True,exist_ok=True); tmp=dest.with_suffix('.tmp')
    try:
        with ZipFile(tmp,'w') as archive:
            for name,data in sorted(inputs.items()):
                archive.writestr(ZipInfo(name),data,compress_type=ZIP_DEFLATED)
        if dest.exists() and dest.read_bytes()!=tmp.read_bytes(): raise ValueError(f'Do not replace published source: {dest}')
        if not dest.exists(): tmp.replace(dest)
    finally: tmp.unlink(missing_ok=True)

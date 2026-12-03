"""Render separate NL/EN pages and package the static site. No network needed."""
import argparse
import base64
import hashlib
import json
import re
import shutil
import tomllib
from release_source import package_source
from datetime import date
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urlsplit
from zipfile import ZipFile, ZIP_DEFLATED

root = Path(__file__).resolve().parents[1]
site = root / 'website'
source = root / 'packaging'
version = tomllib.loads((root / 'Cargo.toml').read_text())['package']['version']
msi = f'downloads/SimpleCAD-{version}-win-x64.msi'
# Keep the last actually built Linux release available when staging Windows first.
linux_version = '0.1.3' if version=='0.1.4' and not (site/f'downloads/SimpleCAD-{version}-linux-x86_64.flatpak').exists() else version
linux = f'downloads/SimpleCAD-{linux_version}-linux-x86_64.flatpak'
src_zip = f'downloads/SimpleCAD-{version}-source.zip'
commands = ('flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo\n'
            'flatpak install --user flathub org.freedesktop.Platform//25.08\n'
            f'flatpak install --user --bundle ./{Path(linux).name}\nflatpak run nl.nexsys.SimpleCAD')
assets = ['assets/' + n + '.png' for n in ('editor', 'lesson-1', 'lesson-2', 'lesson-3', 'profiles', 'lettering')]
branding = ('favicon.ico','logo.png','logo-tekst.png')
assets.extend('assets/' + name for name in branding)
example = 'examples/tag.scad'
pages = []

def render():
    for name in branding:
        shutil.copyfile(root/'assets'/'branding'/name,site/'assets'/name)
    template = (source / 'index.template.html').read_text(encoding='utf-8')
    for lang, labels in [('nl', ['Start', 'Handleiding', 'Lessen']), ('en', ['Home', 'User guide', 'Lessons'])]:
        nl = lang == 'nl'
        prefix, other, rel = ('', 'en/', '') if nl else ('en/', '../', '../')
        nav = ' '.join(f'<a href="{name}.html">{label}</a>' for name,label in zip(('index','help','lessons'),labels))
        privacy = 'Privacyverklaring' if nl else 'Privacy notice'
        for page, title in [*zip(('index','help','lessons'),labels), ('privacy',privacy)]:
            body = (source/'pages'/lang/(page+'.html')).read_text(encoding='utf-8')
            credit = ('Code: MPL-2.0. Eigen handleiding, lessen en lesmodellen: CC BY 4.0. Vermeld SimpleCAD en wijzigingen. Naam en logo’s uitgezonderd.' if nl else 'Code: MPL-2.0. Original guides, lessons and teaching models: CC BY 4.0. Credit SimpleCAD and indicate changes. Name and logos excluded.')
            source_label = 'Broncode en licenties' if nl else 'Source and licenses'
            html = template.replace('@BODY@', body).replace('</footer>', f'<p>{credit} <a href="{rel}{src_zip}">{source_label} ({version})</a> · <a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a></p></footer>')
            for k,v in dict(ROOT=rel,PRIVACY=privacy,VERSION=version, LINUXVERSION=linux_version, TITLE=title, LANG=lang, OTHERLANG='en' if nl else 'nl',
                            OTHER=other+page+'.html', SWITCH='English' if nl else 'Nederlands',
                            NAV=nav,NAVLABEL='Navigatie' if nl else 'Navigation',RELEASE='Releasegegevens' if nl else 'Release metadata',
                            MSI=rel+msi,LINUX=rel+linux,COMMANDS=commands).items():
                html = html.replace('@'+k+'@',v)
            if re.search(r'@[A-Z]+@',html): raise ValueError(page)
            path=prefix+page+'.html'; pages.append(path);(site/path).parent.mkdir(parents=True,exist_ok=True);(site/path).write_text(html,encoding='utf-8')

def offline_help():
    # Future Windows installers embed standalone illustrated guides in both languages.
    out=source/'offline';out.mkdir(exist_ok=True)
    for lang, prefix, name in [('nl','','help.html'),('en','en/','help-en.html')]:
        html=(site/(prefix+'help.html')).read_text(encoding='utf-8')
        html=re.sub(r'((?:src|href)=")(?:\.\./)?(assets/[\w-]+\.(?:png|ico))"',lambda m:m[1]+'data:'+('image/png' if m[2].endswith('.png') else 'image/x-icon')+';base64,'+base64.b64encode((site/m[2]).read_bytes()).decode()+'"',html)
        html=html.replace('href="en/help.html"','href="help-en.html"').replace('href="../help.html"','href="help.html"')
        if lang=='en': html=html.replace('href="help.html">User guide','href="help-en.html">User guide')
        html=html.replace(f'href="{"../" if prefix else ""}{src_zip}"',f'href="https://www.nexsys.nl/simplecad/{src_zip}"')
        for dest in ('index.html','lessons.html','privacy.html','update.json'):
            html=html.replace(f'href="{dest}"',f'href="https://www.nexsys.nl/simplecad/{prefix if dest!="update.json" else ""}{dest}"').replace('href="../update.json"','href="https://www.nexsys.nl/simplecad/update.json"')
        (out/name).write_text(html,encoding='utf-8')

class Links(HTMLParser):
    def __init__(self):super().__init__();self.links=[];self.ids=set();self.lang=None
    def handle_starttag(self,tag,attrs):
        a=dict(attrs)
        if tag=='html':self.lang=a['lang']
        if 'id' in a:self.ids.add(a['id'])
        if tag=='img' and not a.get('alt'):raise ValueError('Missing image description')
        self.links.extend(a[k] for k in ('href','src') if k in a)

def package(site_only=False):
    archive=root/'dist'/'SimpleCAD-website.zip'
    archive.parent.mkdir(exist_ok=True)
    if site_only:
        # Reuse the exact release already packaged, including corresponding source.
        with ZipFile(archive) as previous:
            for f in (msi,linux,src_zip,'update.json'):
                if previous.read(f)!=(site/f).read_bytes(): raise ValueError(f'Not a website-only change: {f}')
    else:
        package_source(root,site/src_zip)
    payload=(site/msi).read_bytes(); sha=hashlib.sha256(payload).hexdigest()
    if not payload.startswith(bytes.fromhex('d0cf11e0a1b11ae1')):raise ValueError('Not an MSI')
    path=site/'update.json'; manifest=json.loads(path.read_text()) if path.exists() else {}
    if manifest.get('version')==version:
        if manifest['sha256']!=sha:raise ValueError('Do not replace an existing release')
    else:
        manifest=dict(version=version,platform='windows-x64',released=date.today().isoformat(),download_url='https://www.nexsys.nl/simplecad/'+msi,size_bytes=len(payload),sha256=sha,release_notes={'nl':'Instellingen met hulp en licenties; Boolean maken heet nu Samenvoegen.','en':'Settings includes help and licensing; the Boolean command is now called Merge.'})
        path.write_text(json.dumps(manifest,indent=2,ensure_ascii=False)+'\n',encoding='utf-8')
    assert manifest['download_url'].endswith('/'+msi) and manifest['size_bytes']==len(payload)
    files=[*pages,*assets,example,msi,linux,src_zip,'update.json']; docs={}
    for page in pages:
        doc=Links();doc.feed((site/page).read_text(encoding='utf-8'));docs[(site/page).resolve()]=doc
        assert doc.lang==('en' if page.startswith('en/') else 'nl')
    for p,doc in docs.items():
        for link in doc.links:
            url=urlsplit(link)
            if url.scheme:continue
            target=(p.parent/url.path).resolve() if url.path else p
            assert target.relative_to(site).as_posix() in files,(p,link)
            if url.fragment:assert url.fragment in docs[target].ids,(p,link)
    tmp=archive.with_suffix('.pending')
    with ZipFile(tmp,'w',ZIP_DEFLATED) as z:
        for f in files:z.write(site/f,f)
    with ZipFile(tmp) as z:assert z.testzip() is None and hashlib.sha256(z.read(msi)).hexdigest()==sha
    tmp.replace(archive);print(f'{archive}: {len(files)} files, {len(pages)} pages and all local links verified.')

if __name__=='__main__':
    parser=argparse.ArgumentParser();mode=parser.add_mutually_exclusive_group();mode.add_argument('--docs-only',action='store_true');mode.add_argument('--site-only',action='store_true');args=parser.parse_args();render()
    if args.docs_only:offline_help()
    else:package(args.site_only)

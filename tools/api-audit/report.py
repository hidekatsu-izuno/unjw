"""Join attributed source references to the platform inventory and build portable reports."""
import base64
import gzip
import json
import re
import zipfile
from collections import Counter, defaultdict
from pathlib import Path

work = Path('target/api-review')
dest = Path('docs/api-audit')
dest.mkdir(parents=True, exist_ok=True)
cases = json.loads((work/'cases.json').read_text())
units = json.loads((work/'units.json').read_text())
host = json.loads((work/'host.json').read_text())
host_methods = {(tag, re.split(r'[(\[]', name)[0]) for tag, ids in host.items() for _,name in ids}
executed = {(tag, m) for tag, ids in cases.items() for m, _ in ids}
inventory = (work/'inventory.tsv').read_text().splitlines()
apis = [r.split('\t') for r in inventory[1:]]
index = {tuple(a[3:7]): i for i, a in enumerate(apis, 1)}
assert len(index) == len(apis) > 0
classes = {k[0]: i for k, i in index.items() if k[1] == 'class'}

def table(name, header):
    f = (work/(name+'.tsv')).open('w')
    print(header, file=f)
    return f

def row(f, *fields):
    print(*fields, sep='\t', file=f)

stats = defaultdict(lambda: defaultdict(set))
examples = {}
def record(i, category, context, location, example):
    s = stats[i]
    s[category].add(location)
    if category in ('junit','fixture','inline'):
        s['direct'].add(location)
        if context != 'use':
            s['signals'].add(location)
            s[context].add(location)
    rank = (category not in ('junit','fixture','inline'), context == 'use', context == 'output', example)
    if i not in examples or rank < examples[i]:
        examples[i] = rank

diagnostics = {}
by_file = defaultdict(list)
sources = {}
for path, (src, offset, kind, tag, fq) in units.items():
    by_file[src].append(path)
    if kind in ('junit','reference'):
        sources[tag] = src
assert cases.keys() <= sources.keys() == host.keys()
with table('reference_cases','class\towner\tname\tsource') as f:
    for tag in sorted(host):
        for owner, name in host[tag]:
            row(f, tag, owner, name.replace('\\','\\\\').replace('\n',r'\n').replace('\t',r'\t'), sources[tag])
with table('cases','class\tmethod\tjupiter_id\tsource') as f:
    for tag in sorted(cases):
        for method, uid in cases[tag]:
            row(f, tag, method, uid, sources[tag])

def checked_refs():
    # Each unit ends with its own diagnostic counts. Select one result per source.
    retries = json.loads((work/'retry.json').read_text())
    alternatives = {}
    for filename in ('isolated.tsv','refs.tsv'):
        lines = []
        for line in (work/filename).open():
            t, path, *r = line.rstrip('\n').split('\t')
            if filename == 'isolated.tsv':
                path = retries[path]
            if t != 'unit':
                lines.append((t,path,r))
                continue
            errors,missing = map(int,r)
            score = (errors < 0,missing,errors)
            lines.append((t,path,r))
            if filename == 'isolated.tsv':
                alternatives[path] = (score,lines)
            else:
                if path in alternatives and alternatives[path][0] < score:
                    lines = alternatives[path][1]
                    retried.add(path)
                yield from lines
            lines = []

retried = set()
with table('references','id\tclass_id\tcategory\tcontext\tsource\tline\towner\tmethod\tunit') as f:
    for t,path,r in checked_refs():
        if t == 'unit':
            diagnostics[path] = tuple(map(int,r))
            continue
        src, offset, category, tag, fq = units[path]
        ln, owner, method, kind, cls, name, desc, context = r
        i = index.get((cls,kind,name,desc))
        if not i:
            continue
        ln = offset if category in ('compile','reference-input') else offset + int(ln)
        location = src
        if category == 'junit':
            if src.endswith('.compile.java'):
                category = 'harness'
            elif (tag,method) in executed and (owner == tag or owner.startswith(tag+'$')):
                location = tag+'#'+method
            elif (tag,method) in host_methods:
                category = 'reference'
            else:
                category = 'helper'
        if kind == 'class':
            context = 'type'
            if category in ('junit','fixture','inline'):
                category = 'type'
        example = src+':'+str(ln)
        cid = classes[cls]
        record(i,category,context,location,example)
        if i != cid:
            record(cid,category,context,location,example)
        row(f,i,cid,category,context,src,ln,owner,method,path)
assert diagnostics.keys() == units.keys(), len(units.keys()-diagnostics.keys())
with table('units','unit\tsource\toffset_or_fixture_line\tkind\tclass_or_file\terrors\tunresolved_calls\tisolated') as f:
    for path,(src,offset,kind,tag,_) in units.items():
        row(f,path,src,offset,kind,tag,*diagnostics[path],int(path in retried))
for k in sorted(set(v[2] for v in units.values())):
    group = [diagnostics[p] for p,u in units.items() if u[2] == k]
    print(k,len(group),'with diagnostics',sum(bool(e or n) for e,n in group),'errors',sum(e for e,n in group),'unresolved',sum(n for e,n in group))

# Script, resource and string mentions can suggest indirect coverage but cannot prove a call.
pattern = re.compile(rb'(?<![\w$])(?:java|javax|jdk|jakarta|org|com|sun)(?:[./][\w$]+){2,}')
with table('files','source\tunits\tclass_names') as f, table('mentions','class_id\tsource') as hints:
    for file in sorted(Path('tests').rglob('*')):
        if not file.is_file():
            continue
        src = str(file)
        hits = set()
        for token in set(pattern.findall(file.read_bytes())):
            cls = token.decode().replace('/','.')
            while '.' in cls and cls not in classes:
                cls = cls.rsplit('.',1)[0]
            if cls in classes:
                hits.add(classes[cls])
        for i in sorted(hits):
            row(hints,i,src)
            record(i,'mention','type',src,src)
        row(f,src,len(by_file[src]),len(hits))

levels = ['none','indirect','use','single','multiple']
columns = ['junit','fixture','inline','assert','guard','output','signals','type','helper','compile','harness','tool','mention','reference','reference-input']
header = 'id\t'+inventory[0]+'\tlevel\t'+'\t'.join(columns)+'\texample'
packages = defaultdict(Counter)
totals = defaultdict(Counter)
with table('apis',header) as f, table('gaps',header) as gaps, table('no_direct',header) as missing:
    for i,a in enumerate(apis,1):
        s = stats.get(i,{})
        n = len(s.get('signals',()))
        level = ('multiple' if n > 1 else 'single' if n else 'use' if s.get('direct') else 'indirect' if s else 'none')
        data = [i,*a,level,*(len(s.get(k,())) for k in columns),examples[i][-1] if s else '']
        row(f,*data)
        if a[8] in ('java-se','jakarta') and a[9] == 'yes' and level != 'multiple':
            row(gaps,*data)
            if level in ('none','indirect'):
                row(missing,*data)
        for counts in (packages[(a[8],a[9],a[2],a[4])], totals[(a[8],a[9],a[4])]):
            counts[level] += 1
for name,counts,keys in [('packages',packages,'scope\tdeclaration\tpackage\tkind'),('totals',totals,'scope\tdeclaration\tkind')]:
    with table(name,keys+'\ttotal\t'+'\t'.join(levels)) as f:
        for key,c in sorted(counts.items()):
            row(f,*key,sum(c.values()),*(c[l] for l in levels))
    (dest/(name+'.tsv')).write_bytes((work/(name+'.tsv')).read_bytes())
with zipfile.ZipFile(dest/'api-audit.zip','w') as z:
    for name in 'apis gaps no_direct totals packages cases reference_cases units references files mentions'.split():
        file = work/(name+'.tsv')
        z.writestr(zipfile.ZipInfo(file.name), file.read_bytes(), compress_type=zipfile.ZIP_DEFLATED,compresslevel=9)
template = Path(__file__).with_name('viewer.html')
if template.exists():
    data = base64.b64encode(gzip.compress((work/'apis.tsv').read_bytes(),mtime=0)).decode()
    (dest/'index.html').write_text(template.read_text().replace('PAYLOAD',data))

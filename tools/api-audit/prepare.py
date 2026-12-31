"""Build a source manifest using the completed JUnit executions and Maven class paths."""
import collections, csv, json, re, xml.etree.ElementTree as ET
from pathlib import Path

work = Path('target/api-review')
junit = Path('target/junit-all')
wanted = {r['class']:r for r in csv.DictReader((junit/'summary.tsv').open(), delimiter='\t')}
cases = collections.defaultdict(list)
resumed = {c:junit/'resume'/(c+'.log') for c in wanted if (junit/'resume'/(c+'.log')).exists()}
for f in [*sorted(junit.glob('*-[0-9]*.log')), *resumed.values()]:
    name = None
    for line in f.open(errors='replace'):
        if line.startswith('BEGIN '):
            name = line[6:].strip()
        if not line.startswith('CASE SUCCESSFUL ') or (f.parent == junit and name in resumed):
            continue
        method = re.search(r'\[(?:method|test-template):([^\](]+)',line)
        assert name in wanted and method, line
        cases[name].append([method[1],line.strip().split(' ',2)[2]])
assert all(len(cases[c]) == int(row['expected']) == int(row['passed']) for c,row in wanted.items())
host = collections.defaultdict(list)
modules = {}
cp = {}
for mod in ('openjdk','jakartaeetcl'):
    reports = sorted(Path(f'java/{mod}/target/surefire-reports').glob('TEST-*.xml'))
    for report in reports:
        suite = ET.parse(report).getroot()
        assert all(int(suite.get(k)) == 0 for k in ('failures','errors','skipped'))
        tag = suite.get('name').split('$')[0]
        modules[tag] = mod
        for test in suite.findall('testcase'):
            host[tag].append([test.get('classname'),test.get('name')])
    cp[mod] = ET.parse(reports[0]).find('.//property[@name="java.class.path"]').get('value')
cp['fixtures'] = ':'.join([str(work/'runtime'), cp['jakartaeetcl'], cp['openjdk']])
metadata = {}
batches = collections.defaultdict(list)
def add(file, origin, line, kind, tag, fq, group):
    path = str(file)
    assert path not in metadata, path
    metadata[path] = [str(origin), line, kind, tag, fq]
    isolate = path if file.name == 'module-info.java' else ''
    for seen, paths in batches[group, isolate]:
        if fq not in seen and len(paths) < 100:
            break
    else:
        seen, paths = set(), []
        batches[group, isolate].append((seen, paths))
    seen.add(fq)
    paths.append(path)

def package(src):
    m = re.search(r'(?m)^\s*package\s+([\w.]+)\s*;',src)
    return m[1]+'.' if m else ''

def embedded(origin, offset, kind, tag, filename, text, group):
    p = work/'embedded'/str(len(metadata))/Path(filename).name
    p.parent.mkdir(parents=True,exist_ok=True)
    p.write_text(text)
    add(p,origin,offset,kind,tag,package(text)+p.stem,group)

selected = {}
for mod in ('openjdk','jakartaeetcl'):
    root = Path('java',mod,'src/test/java')
    patterns = ET.parse(Path('java',mod,'pom.xml')).findall('.//{*}testInclude')
    for f in sorted({f for pattern in patterns for f in root.glob(pattern.text)}):
        text = f.read_text(errors='replace')
        if f.name.endswith('.compile.java'):
            found = re.search(r'class (Compile\w+Test) extends',text)
            if not found: continue
            c = found[1]
        else:
            c = package(text)+f.stem
        if modules.get(c) != mod or not host[c]: continue
        if c in selected: raise ValueError((c, f, selected[c]))
        selected[c] = str(f)
        add(f,f,0,'junit' if c in wanted else 'reference',c,c,mod)
        if f.name.endswith('.compile.java'):
            for m in re.finditer(r'fixture\("([^"]+\.java)",\s*((?:"(?:[^"\\]|\\.)*"[,\s]*)+)\);',text):
                try:
                    src = ''.join(json.loads(s) for s in re.findall(r'"(?:[^"\\]|\\.)*"',m[2]))
                except ValueError:
                    continue
                embedded(f,text[:m.start()].count('\n')+1,'compile' if c in wanted else 'reference-input',c,m[1],src,'compile')
assert set(wanted) <= set(selected)
assert all(len(host[c]) >= len(ids) for c,ids in cases.items())
assert not set(host)-set(selected), sorted(set(host)-set(selected))[:5]
(work/'host.json').write_text(json.dumps(host))
print('JUnit sources',len(selected),'missing', sorted(set(wanted)-set(selected))[:20])

for f in sorted(Path('tests').rglob('*')):
    if not f.is_file(): continue
    text = f.read_text(errors='replace')
    if f.suffix == '.java':
        kind = 'fixture' if f.parts[1] in ('fixtures','rest') else 'tool'
        add(f,f,0,kind,str(f),package(text)+f.stem,'fixtures')
    elif f.suffix == '.sh':
        for m in re.finditer(r'''(?m)^([^\n]*?<<-?\s*['"]?(\w+)['"]?[^\n]*)\n([\s\S]*?)^\s*\2\s*$''',text):
            header, marker, src = m.groups()
            if not ('.java' in header or 'JAVA' in marker) or not re.search(r'\b(class|interface|record|enum|module)\s+\w+',src):
                continue
            filename = re.search(r'([\w$-]+\.java)\b',header)
            decl = re.search(r'\bpublic\s+(?:(?:static|final|abstract)\s+)*(?:class|interface|record|enum)\s+(\w+)',src)
            name = filename[1] if filename else (decl[1] if decl else 'Snippet')+'.java'
            embedded(f,text[:m.start(3)].count('\n'),'inline',str(f),name,src,'inline')
cp['inline'] = cp['fixtures']
cp['compile'] = cp['openjdk']
with (work/'batches.tsv').open('w') as out:
    for (group, _), jobs in batches.items():
        for _, files in jobs:
            print(cp[group],*files,sep='\t',file=out)
print('source units',collections.Counter(r[2] for r in metadata.values()))
(work/'units.json').write_text(json.dumps(metadata))
(work/'cases.json').write_text(json.dumps(cases))

"""Recheck isolated fixtures with the reference APIs first on the class path."""
import json
import re
from pathlib import Path

work = Path('target/api-review')
units = json.loads((work/'units.json').read_text())
cp = next(r.split('\t')[0] for r in (work/'batches.tsv').read_text().splitlines()
          if r.startswith(str(work/'runtime')+':'))
# Keep runtime declarations first for legacy servlet methods removed from Servlet 6.
alternate = cp.split(':',1)[1]+':'+str(work/'runtime')
legacy = re.compile(r'(?m)^(\s*import\s+(?:static\s+)?)javax\.(servlet|websocket|ws\.rs|json|validation|xml\.bind)\.')
mapping = {}
with (work/'retry.tsv').open('w') as out:
    for line in (work/'refs.tsv').open():
        if not line.startswith('unit\t'):
            continue
        _,p,e,n = line.rstrip().split('\t')
        if units[p][2] not in ('fixture','inline') or (e == '0' and n == '0'):
            continue
        src = Path(p)
        text = src.read_text(errors='replace')
        replaced = legacy.sub(r'\1jakarta.\2.',text)
        if text != replaced:
            src = work/'legacy'/str(len(mapping))/src.name
            src.parent.mkdir(parents=True,exist_ok=True)
            src.write_text(replaced)
        mapping[str(src)] = p
        print(cp if text != replaced else alternate,src,sep='\t',file=out)
(work/'retry.json').write_text(json.dumps(mapping))

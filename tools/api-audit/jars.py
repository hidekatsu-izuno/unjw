"""Resolve the same versioned reference JARs as compare-jakarta-api.sh --packages."""
import os
from pathlib import Path
import re
import subprocess

work = Path('target/api-review')
repo = Path(os.getenv('MAVEN_REPO_LOCAL',Path.home()/'.m2/repository'))/'jakarta'
cache = work/'jars'
cache.mkdir(exist_ok=True)
sources = [Path('tests')/name for name in ('compare-jakarta-api.sh','jakarta-extension-jars.sh')]
paths = re.findall(r'([a-z/]+/jakarta\.[\w.-]+/[\d.]+/[\w.-]+\.jar)', '\n'.join(p.read_text() for p in sources))
assert len(paths) == 16
with (work/'jars.txt').open('w') as out:
    for path in paths:
        path = path.removeprefix('repo/')
        file = repo/path
        if not file.exists():
            file = Path(os.getenv('UNJW_JAKARTA_API_DIR',cache))/file.name
        if not file.exists():
            file = cache/file.name
            if not file.exists():
                url = 'https://repo.maven.apache.org/maven2/jakarta/'+path
                subprocess.run(['curl','-LfsS','--max-time','25',url,'-o',str(file)+'.part'],check=True)
                Path(str(file)+'.part').rename(file)
        print(file,file=out)

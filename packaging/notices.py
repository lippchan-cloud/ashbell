"""Collect dependency license notices from the locked local Rust sources."""
from pathlib import Path
import subprocess,json
deps=json.loads(subprocess.check_output(['cargo','metadata','--format-version','1','--locked','--offline']))['packages']
with Path('docs/NOTICES.txt').open('w') as fp:
    print('Ashbell • Third-party notices\nNoto Serif SC subset • SIL Open Font License 1.1 (see accompanying OFL text)\n',file=fp)
    for dep in deps:
        if dep['name']=='ashbell': continue
        path=Path(dep['manifest_path']).parent
        print('\n'+'='*64,dep['name']+' '+dep['version'],dep['license'],dep['repository'] or 'https://crates.io/crates/'+dep['name'],sep='\n',file=fp)
        for f in sorted(path.iterdir()):
            if f.is_file() and f.name.lower().startswith(('license','copying','notice','unlicense','copyright')):
                print('\n'+f.name+'\n'+f.read_text(errors='replace'),file=fp)

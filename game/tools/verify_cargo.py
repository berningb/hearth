"""Wait for cargo itself, writing each stream directly to a file. Never issue a verification stamp."""
import hashlib
import json
import subprocess,time,sys,os
from pathlib import Path

def source_hash(root):
    paths = [root / 'Cargo.toml', root / 'Cargo.lock', root / 'definitions/defaults.json']
    # Batch compiler options are part of the verified build inputs.
    if (root / 'tools' / 'verify.ps1').is_file():
        paths.append(root / 'tools' / 'verify.ps1')
    for folder in ('src', 'assets'):
        paths.extend(p for p in (root / folder).rglob('*') if p.is_file() and 'node_modules' not in p.parts)
    hashes = {p.relative_to(root).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
              for p in paths}
    return hashlib.sha256(json.dumps(hashes, sort_keys=True, ensure_ascii=False).encode()).hexdigest()


def run(argv,base,timeout):
    start=time.monotonic()
    with open(str(base)+'.out','wb') as out,open(str(base)+'.err','wb') as err:
        p=subprocess.Popen(argv,stdout=out,stderr=err,stdin=subprocess.DEVNULL,creationflags=subprocess.CREATE_NO_WINDOW)
        finished=None
        try:
            while True:
                elapsed=time.monotonic()-start
                if elapsed>=timeout:
                    raise TimeoutError(f'Exceeded {timeout}s. Inspect {base}.err and {base}.out')
                try:return p.wait(timeout=min(15,timeout-elapsed))
                except subprocess.TimeoutExpired:
                    if base.name=='test.log':
                        with open(str(base)+'.out','rb') as reader:
                            reader.seek(max(0,os.fstat(out.fileno()).st_size-4096))
                            if b'test result:' in reader.read():
                                finished=finished or time.monotonic()
                                if time.monotonic()-finished>=60:raise TimeoutError('Tests reported completion but Cargo did not exit. No build stamp issued.')
                            else:finished=None
                    print(f'{base.stem} {time.monotonic()-start:.0f}s, pid {p.pid}, {os.fstat(out.fileno()).st_size+os.fstat(err.fileno()).st_size} log bytes',flush=True)
        finally:
            if p.poll() is None:
                subprocess.run(['taskkill.exe','/PID',str(p.pid),'/T','/F'],capture_output=True,creationflags=subprocess.CREATE_NO_WINDOW)
                if p.poll() is None:p.kill()
                p.wait()

if __name__=='__main__':
    if sys.argv[1:] == ['sources']:
        print(source_hash(Path(__file__).resolve().parent.parent))
        sys.exit(0)
    sys.exit(run(sys.argv[3:],Path(sys.argv[1]),int(sys.argv[2])))

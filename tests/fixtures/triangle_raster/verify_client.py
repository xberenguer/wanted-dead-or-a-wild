"""Optional source provenance check against the unmodified downloaded client."""
import hashlib,json,sys
from pathlib import Path
root=Path(__file__).resolve().parent
fixture=json.loads((root/'source.json').read_text())
blob=Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(blob).hexdigest()==fixture['client_sha256']
source=blob.decode('utf-8')
for name,entry in fixture['functions'].items():
    assert source[entry['offset']:entry['offset']+len(entry['source'])]==entry['source'],name
    assert hashlib.sha256(entry['source'].encode()).hexdigest()==entry['sha256'],name
print('PASS pinned original client and all three literal GL functions')

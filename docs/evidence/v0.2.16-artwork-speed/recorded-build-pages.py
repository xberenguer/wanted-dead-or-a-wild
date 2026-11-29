from pathlib import Path
import hashlib,json,struct
W=Path(__file__).resolve().parent;B=W.parents[1];R=B/'outputs/wanted-round'
assert W.resolve().is_relative_to(B/'work')
atlas=(B/'work/animation-reference/symbols.rgba').read_bytes();assert hashlib.sha256(atlas).hexdigest()=='c4cd138999a52ea6b1ca2b4f23cb16183a5d2d7f75d7d59359f0a79d19ad26a9'
sparse=(R/'tests/fixtures/gpu_artwork/texels.bin').read_bytes();n=struct.unpack_from('<I',sparse,8)[0];keys=[struct.unpack_from('<I',sparse,20+i*8)[0]for i in range(n)]
pages=sorted({(k//2048//16)*128+(k%2048//16)for k in keys});assert len(pages)==1770
directory=[65535]*(128*128);payload=bytearray()
for page in pages:
 directory[page]=len(payload)//1024;x0=page%128*16;y0=page//128*16
 for y in range(y0,y0+16):payload.extend(atlas[(y*2048+x0)*4:(y*2048+x0+16)*4])
data=b'WTPAGE01'+struct.pack('<IIII',2048,2048,16,len(pages))+struct.pack('<'+str(len(directory))+'H',*directory)+payload
for i,key in enumerate(keys):
 x=key%2048;y=key//2048;page=directory[y//16*128+x//16];at=24+len(directory)*2+page*1024+((y%16)*16+x%16)*4
 assert data[at:at+4]==sparse[24+i*8:28+i*8]==atlas[key*4:key*4+4]
p=W/'pages.bin';assert not p.exists();p.write_bytes(data)
(W/'pages.json').write_text(json.dumps({'scope':'Exact original RGBA8 source pages resident for the declared artwork workload; missing pages are errors, not transparent output','original_atlas_sha256':hashlib.sha256(atlas).hexdigest(),'sparse_texel_sha256':hashlib.sha256(sparse).hexdigest(),'source_texels_checked':n,'page_edge':16,'resident_pages':len(pages),'directory_bytes':len(directory)*2,'full_source_page_payload_bytes':len(payload),'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()},indent=2)+'\n')
print(json.dumps({'bytes':len(data),'resident_pages':len(pages),'every_sparse_texel_matches_source':True}))

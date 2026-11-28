from pathlib import Path
import json
D=json.loads((Path(__file__).parent/'shader-audit.json').read_text());V=D['vars']
def name(i):return V[str(i)]['name']if i else 'null'
def expr(e,indent=''):
 if e is None:return ''
 if 'constant'in e:return repr(e['constant'])
 if 'var'in e:return name(e['var'])
 if 'global'in e:return e['global']
 if 'parenthesis'in e:return '('+expr(e['parenthesis'])+')'
 if 'swizzle'in e:return expr(e['expr'])+'.'+e['swizzle']
 if 'block'in e:return '{\n'+''.join(indent+'  '+expr(v,indent+'  ')+';\n'for v in e['block'])+indent+'}'
 if 'op'in e:return '('+expr(e['left'])+' '+e['op']+' '+expr(e['right'])+')'
 if 'unary'in e:return 'unary'+str(e['unary'])+'('+expr(e['expr'])+')'
 if 'decl'in e:return 'var '+name(e['decl'])+' = '+expr(e['value'])
 if 'call'in e:return expr(e['call'])+'('+','.join(map(expr,e['args']))+')'
 if 'if'in e:return 'if '+expr(e['if'])+' '+expr(e['then'],indent)+(' else '+expr(e['else'],indent)if e['else']is not None else'')
 if 'return'in e:return 'return '+expr(e['return'])
 if 'array'in e:return expr(e['array'])+'['+expr(e['index'])+']'
 if 'field'in e:return expr(e['field'])+'.'+e['name']
 if 'for'in e:return 'for '+name(e['for'])+' in '+expr(e['iter'])+' '+expr(e['body'],indent)
 if 'discard'in e:return 'discard'
 raise ValueError(e)
text='\n'.join(f"{f['kind']} {name(f['ref'])}({','.join(map(name,f['args']))}) {expr(f['body'])}"for f in D['functions'])+'\n'
p=Path(__file__).parent/'shader-readable.txt'
assert p.read_text()==text,'Readable shader drift'
print('PASS readable shader:',len(D['functions']),'functions')

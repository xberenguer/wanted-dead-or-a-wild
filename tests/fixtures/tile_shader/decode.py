"""Independent decoder for the frozen original MultiTileTextureShader payload.
Compare every byte/variable/type/expression; no network or golden writes.
"""
from pathlib import Path
import base64
import hashlib
import json
import re
import struct

ROOT=Path(__file__).resolve().parent
meta=json.loads((ROOT/'shader-audit.json').read_text())
parser=json.loads((ROOT/'parser-source.json').read_text())
payload=meta['shader_encoded'];data=base64.b64decode(payload+'='*((-len(payload))%4))
bops=parser['enums']['ux'];globals_=parser['enums']['Te'];kinds=parser['enums']['cA'];function_kinds=parser['enums']['mA']
position = 0
variables = {}
types = {}


def byte():
    global position
    value = data[position]
    position += 1
    return value


def unpack(fmt, size):
    global position
    value = struct.unpack_from(fmt, data, position)[0]
    position += size
    return value


def varint():
    value = byte()
    return unpack('<i', 4) if value == 255 else ((value & 127) << 8 | byte()) if value >= 128 else value


def string():
    global position
    size = varint()
    value = data[position:position + size].decode()
    position += size
    return value


def type_():
    value = byte()
    if value in [0, 1, 2, 3, 4, 6, 7, 8, 12, 14, 18]:
        return {0: 'void', 1: 'int', 2: 'bool', 3: 'float', 4: 'string', 6: 'mat3', 7: 'mat4', 8: 'mat3x4', 12: 'mat2', 14: 'function', 18: 'textureHandle'}[value]
    if value == 5:
        vector = byte()
        return ['int', 'float', 'bool'][vector >> 3] + str(vector & 7)
    if value == 10:
        v=byte();return {'sampler':v>>1,'array':bool(v&1)}
    if value == 15:
        t=type_();v=variable();return {'array':t,'size':{'var':v}if v is not None else {'constant':varint()}}
    if value == 13:
        index = varint()
        if index not in types:
            types[index] = [variable() for _ in range(varint())]
        return {'struct': index}
    raise ValueError(('unhandled type in captured MultiTileTextureShader', value, position))


def variable():
    index = varint()
    if index == 0:
        return None
    if index not in variables:
        variables[index] = {'id': index, 'name': string()}
        variables[index]['type'] = type_()
        variables[index]['kind'] = kinds[byte()]
        variables[index]['parent'] = variable()
        qualifiers = []
        for _ in range(byte()):
            qualifier = byte()
            if qualifier in [0, 9]:
                qualifiers.append({'code': qualifier, 'value': unpack('<i', 4)})
            elif qualifier == 7:
                qualifiers.append({'range':[unpack('<d',8),unpack('<d',8)]})
            elif qualifier in [1, 2, 3, 5, 8, 13, 14]:
                qualifiers.append(qualifier)
            else:
                raise ValueError(('unneeded qualifier', qualifier, position))
        variables[index]['qualifiers'] = qualifiers
    return index


def constant():
    value = byte()
    if value == 0:
        return None
    if value == 1:
        return bool(byte())
    if value == 2:
        return unpack('<i', 4)
    if value == 3:
        return unpack('<d', 8)
    if value == 4:
        return string()
    raise ValueError(('invalid constant', value, position))


def expression():
    kind = byte()
    if kind == 0:
        return None
    kind -= 1
    if kind == 0:
        result = {'constant': constant()}
    elif kind == 1:
        result = {'var': variable()}
    elif kind == 2:
        result = {'global': globals_[byte()]}
    elif kind == 3:
        result = {'parenthesis': expression()}
    elif kind == 4:
        result = {'block': [expression() for _ in range(varint())]}
    elif kind == 5:
        op = byte()
        result = {'op': 'AssignOp:' + bops[op & 127] if op >= 128 else bops[op], 'left': expression(), 'right': expression()}
    elif kind == 6:
        result = {'unary': byte(), 'expr': expression()}
    elif kind == 7:
        result = {'decl': variable(), 'value': expression()}
    elif kind == 8:
        call = expression()
        result = {'call': call, 'args': [expression() for _ in range(varint())]}
    elif kind == 9:
        result = {'expr': expression()}
        swizzle = unpack('<H', 2)
        result['swizzle'] = ''.join('xyzw'[(swizzle >> (2 * i + 2)) & 3] for i in range(1 + (swizzle & 3)))
    elif kind == 10:
        result = {'if': expression(), 'then': expression(), 'else': expression()}
    elif kind == 11:
        result = {'discard': True}
    elif kind == 12:
        result = {'return': expression()}
    elif kind == 13:
        result={'for':variable(),'iter':expression(),'body':expression()}
    elif kind == 16:
        result={'array':expression(),'index':expression()}
    elif kind == 21:
        result={'field':expression(),'name':string()}
    else:
        raise ValueError(('unneeded expression', kind, position))
    result['type'] = type_()
    return result


assert byte() == 0x1d and byte() == 0x74 and byte() == 140
module = string()
source_variables = [variable() for _ in range(varint())]
functions = []
for _ in range(varint()):
    kind = function_kinds[byte()]
    ref = variable()
    args = [variable() for _ in range(varint())]
    ret = type_()
    body = expression()
    functions.append(dict(kind=kind, ref=ref, args=args, ret=ret, body=body))
assert position == len(data)
assert hashlib.sha256(data).hexdigest()==meta['binary_sha256']
assert module==meta['module'] and len(data)==meta['binary_bytes']
canonical=lambda x:json.dumps(json.loads(json.dumps(x)),sort_keys=True)
assert canonical(variables)==canonical(meta['vars']) and canonical(types)==canonical(meta['types']) and canonical(functions)==canonical(meta['functions'])
import argparse
ap=argparse.ArgumentParser(description='Compare independent HXSL decode and optionally original client source');ap.add_argument('--client',type=Path);args=ap.parse_args()
if args.client:
 source=args.client.read_text();assert hashlib.sha256(source.encode()).hexdigest()==meta['client_sha256'];assert re.search(r'ku.SRC="([^\"]+)"',source)[1]==payload
 assert source[parser['offset']:parser['offset']+len(parser['source'])]==parser['source']
 for f in json.loads((ROOT/'glsl-source.json').read_text())['functions'].values():assert source[f['offset']:f['offset']+len(f['source'])]==f['source']
print('PASS independent decode:',len(data),'bytes,',len(variables),'variables,',len(functions),'functions')

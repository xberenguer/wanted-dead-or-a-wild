"""Exact-rational bounds for the opaque RGBA8 byte-output certificate.

This is an executable check of the stated IEEE binary32/RNE error argument,
not an exhaustive emulator or proof of arbitrary compiler/FP environments.
"""
from fractions import Fraction as F
from pathlib import Path
import json,struct
u=F(1,2**17);C=F(8421505,2**31)
assert struct.unpack('<f',struct.pack('<I',0x3b808081))[0].as_integer_ratio()==(C.numerator,C.denominator)
assert C-F(1,255)==F(127,255*2**31)
# Tap subtraction is exact: integer difference in [-255,255]. Each first row
# has at most one product RN and one sum RN, each <=u. Rounded rows lie inside
# [-2u,255+2u]. Their difference/products remain strictly below256 in magnitude.
assert 255+4*u<256
row_error=2*u
# The exact outer interpolation of rounded rows propagates their input errors
# convexly (<=2u). Its subtraction, product and sum add <=3u.
lerp_error=row_error+3*u
assert 255+lerp_error<256
# Normalization may lie just outside[0,1], but remains |value|<2. Its RN error
# is <=2^-24. Clamp is nonexpansive relative to ideal/255 in[0,1]. A final *255
# RN contributes <=u. Adding2^23 implements the final RNE integer conversion.
assert (255+lerp_error)*C<2
error=(lerp_error*C+255*(C-F(1,255))+F(1,2**24))*255+u
assert error<F(1,2**13)<F(1,2**12)
# Opaque alpha: exact constant255 lerps; 255*C differs from1 by127/2^31,
# strictly less than the half-ULP above1,128/2^31. Thus RN gives exactly1.
assert 255*C-1==F(127,2**31)<F(1,2**24)
# Checked u64 bounds: first Q24 rows<2^32; Q48 ideal<2^56; no overflow.
Q=2**24;assert 255*Q<2**32 and 255*Q*Q+2**47<2**56
# Guard high16 includes every ideal fractional part at distance<=2^-12 from
# 1/2. Accepted lower buckets end before0x7ff0/65536; accepted upper buckets
# begin at0x8011/65536. Neither can cross a rounding boundary under the bound.
assert F(1,2)-F(0x7ff0,65536)==F(1,4096)>error
assert F(0x8011,65536)-F(1,2)>F(1,4096)>error
report={'passed':True,'scope':'Exact-rational binary32/RNE error bound under the stated finite opaque-sample assumptions; not arbitrary compiler or scene certification','raw_byte_error_bound':str(error),'raw_byte_error_bound_decimal':float(error),'exclusion_radius':str(F(1,4096)),'normalization':str(C),'opaque_alpha_rounds_to_one':True,'u64_overflow_excluded':True,'fraction_quantization_allowed':False}
(Path(__file__).resolve().parent/'proof.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report))

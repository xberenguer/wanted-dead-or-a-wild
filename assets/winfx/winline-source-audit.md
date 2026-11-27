# Genuine Winline geometry and reveal shader

The shader is resolved from original client1.75.1, not estimated. `xr.SRC` at `main.js` offset2788967 contains630bytes of serialized HXSL. An independent binary decoder consumed every byte. Executing the **original** `zm.prototype` parser methods with spy AST/type factories produces the identical entire AST. The JSON records the payload, hash, decoded tree, original parser methods, and source anchors.

The centered source plane has canvas709×34, then scale.7. Its mesh UVs are lower-left(0,1), lower-right(1,1), upper-left(0,0), upper-right(1,0). Fixed dimensions divide by reference512. The linear segment transform scales both axes by world endpoint distance, rotates local+X along the tangent, and positions at the midpoint. Therefore set `A=709*.7/512=.9693359375`, `B=34*.7/512=.046484375`. For target endpoint difference `(Dx,Dy)` with world→target scales `Sx=61/.55`, `Sy=55/.5`:

```
U = A*(Dx,Dy)
V = B*(-Dy*Sx/Sy,Dx*Sy/Sx)
TL = (p0+p1)/2 - (U+V)/2
```

Sample original restored PNG at normalized `(u,v)` on `TL+u*U+v*V`. This preserves the source anisotropic target projection instead of rotating a pre-scaled rectangular strip in screen space. The source Full mode draws4segments across the5column centers, even for a3symbol win. Canonical target anchor is `(31,27)` from `win_side/2+win_origin_delta`, giving first center `(111,130)`. Relative lattice source is `.55×.5`; the target integer anchor is explicitly a conversion. Use existing shared anchor, not half-pitch `(30.5,27.5)`.

The literal HXSL is:

```
tuv = input.uv;
tuv.x = (1-u) + (2*u-1)*step(direction.x,-.1);
tuv.y = (1-v) + (2*v-1)*step(direction.y,-.1);
progressEdge = abs(direction)*(1-progress);
pixelColor.a *= smoothstep(progressEdge.x-s,progressEdge.x+s,tuv.x)
              * smoothstep(progressEdge.y-s,progressEdge.y+s,1-tuv.y);
```

Default `s=1/256`, `direction=(1,0)`. Reveal progress0→1 gives an alpha X factor `smoothstep(1-p-s,1-p+s,1-u)` and grows left→right. End tweens set direction(−1,0), then progress1→0; X becomes `smoothstep(1-p-s,1-p+s,u)`, erasing left→right. The Y factor `smoothstep(-s,s,v)` remains active. The extreme UV edge can remain half alpha at progress0 due to the soft band; a hard threshold is a different effect. 240 full-AST evaluations equal these reduced formulas over directions/progress/UV cases; examples are in JSON.

Presentation lifetimes remain governed by the original serial/summarized start/end futures and registered filter variants, not the shader alone. Also preserve actual depth/order: source Winline offset is−.01 plus.001 per segment. This investigation does not establish that drawing every line last in a CPU pass reproduces source layer ordering.

GPU mip/linear filtering, KTX2 color-space treatment, and target RGB565/raster conversion are separate validation limits. No production code, firmware build, or device change was made.

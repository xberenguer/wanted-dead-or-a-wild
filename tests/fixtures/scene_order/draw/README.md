# Wanted draw-order source audit

This work-only audit corrects the earlier inference that row-major sticky **creation/start** proves row-major alpha **drawing**. It does not. No production or device changes were made.

Run `python3 work/sticky-draw-order/extract.py`, `node work/sticky-draw-order/probe.cjs`, and `node work/sticky-draw-order/material-probe.cjs`. The current result is eleven literal camera/grid/depth-sort cases plus three source material-path cases, three actual animation declarations and symbol/animation stencil-copy assertions, all passing. The scripts operate on cached client 1.75.1 only; there is no browser session or network request.

## Concrete ordering result

The original Wanted configuration defaults to SortDirection.TopLeftToBottomRight, zPos=0 for all configured symbols, animationZOffset=.001, and a camera at (0,0,10), target (-.00001,0,0), right-handed with up (0,1,0). The actual Scene.render sets screenRatio from the render target before updating camera matrices. The square 466×466 camera, including the original matrix inverse, is exported in `square-camera.json`.

For cell index i=row*5+column, `getSymbolZ` is `(24-i)*MIN_DEPTH_PRECISON`, where the literal constant is `15259021896696422e-21` (about .000015259). `sortGrid` gives stickies another .002. A bring-to-front activation sets the holder to `restingZPosition+.001`. It also reparents and eagerly updates z/NT before incrementing the active-map reference; UID ordering is an update concern, not this draw key.

The original H3D alpha pass sorts by pass.layer, then projected camera depth back-to-front. Under the audited equal-layer, planar Wanted conditions:

| Visible object | Holder/segment Z |
| --- | --- |
| Original cabinet/reel background | −.020 |
| Original green winline segment s=0..3 | −.010+.001*s |
| Ordinary settled static cell i | epsilon*(24-i) |
| Ordinary cell in a bring-to-front presentation | epsilon*(24-i)+.001 |
| Sticky before its selected animation actor starts | epsilon*(24-i)+.002 |
| Activated sticky, including its static face during the .1 tile delay | epsilon*(24-i)+.003 |

Within an equal-stage cell tier, cells draw 24→0: bottom-right first, top-left last. Source sortGrid's own `(a.z-b.z)|0` comparator truncates these small cell differences to zero, retaining reparent order; the later alpha camera-depth sort is the operation that establishes their visible stacking.

The mixed fixture sorts one joint list including the original cabinet, ordinary static/active cells, a sticky pending on its static face, a running glow, a controlled resting sticky and four original winline segment depths. It covers **both** keepSymbolState branches. This shows why reversing only a later glow loop is insufficient.

Actual FreespinTrainResultState.act uses keepSymbolState=false: it creates a separate sticky and leaves the original visible backing in the ordinary tier, still visible. In the different keep=true reuse/SpinProps branch, a distinct backing clone is created and initially hidden under the actual hideSymbolsUnderSticky=true default. That hide is conditional on the reuse branch; it must not be applied to every Train sticky. The activated sticky's own static face during the .1 delay already belongs to the sticky tier. The controlled resting-before-actor object in the fixture is an explicit state probe, not a claim that the client normally renders a frame in that transient state.

The table does not include Spine/VS, transformed foreign modes, attention overlays, text or cross-scene scheduling. Their actual world matrices and passes must be supplied before extending the comparator's result.

## Runtime comparator and exact ties

The `ordered(camera, objects)` helper exported by `probe.cjs` uses literal original emitPass and depthSort. Each object supplies name, optional layer (default0), and absPos._41/_42/_43 as actual world coordinates. It returns source emission order, the prepended pass list, and final draw entries/depths. Requiring the module currently also runs its work-only verification and writes its trace.

For normal reverseDepth=false, source depthSort calculates:

```
r = x*m._13 + y*m._23 + z*m._33 + m._43
l = x*m._14 + y*m._24 + z*m._34 + m._44
depth = l > 0 ? r/l : -r/l
```

Order layer ascending, then larger depth first. With reverseDepth enabled, use the original comparator and correspondingly updated camera matrix; the fixture verifies that physical back-to-front cell ordering remains the same. No guessed camera-near metric replaces the source formula.

`RenderContext.emitPass` prepends each emitted mesh. Stable depth-sort ties retain that prepended order, hence reverse **mesh emission** order for exactly equal layer and projected depth. Same world Z alone is insufficient: the original camera's tiny negative-X target produces nonzero projected-depth X coefficients. Glyph origins and owner translations can have different depths even at the same Z. A separate font/compositor fixture must use real child transforms. Do not group whole owners, cells or line instances merely to improve caching.

For lines, literal getMidPoints produces the segment's common offset −.01 plus .001 per segment, from 2D source spline points. createWinlineSegment uses that transform, attaches the component below model.owner, and original RenderingSystem places it under the same Reel F ancestor used by symbol holders. The Wanted Reel ancestor offset (.01,−.07,0) is included in the mixed fixture. Multiple candidate lines at one segment/column can have exact depth ties; use the source emission/creation chronology for those ties rather than a birth-ascending grouped pass.

Each h3d.scene.Scene owns its RenderContext and processes its own pass list. Wanted creates background, reels and countup as separate 3D scenes. This is not one global depth sort across those scenes. Background/cabinet and top-level countup compositing need their own scene scheduler evidence.

## Actual material paths

`material-probe.cjs` follows the actual source resource creator into literal TileElementConfig defaults, TileElement constructor, TileMaterial.create, Material defaults/refresh, and blend methods, stopping only at the mesh-creation leaf. It does not merely assume generic H3D defaults.

| Property | Static / original sticky tile | Winline TilePlane→TileElement |
| --- | --- | --- |
| Blend/pass | Alpha / alpha | Alpha / alpha |
| Depth test | Always, passed explicitly by Wanted getSymbolConfigs→rr.fromTile | LessEqual, retained by actual Sa→Yu default path |
| Depth write | true | true |
| Culling | Back | Back |
| Pass layer | 0 | 0 |
| RGB blend | SrcAlpha / OneMinusSrcAlpha | SrcAlpha / OneMinusSrcAlpha |
| Alpha blend | One / OneMinusSrcAlpha | One / OneMinusSrcAlpha |
| Cast/receive shadows | false / false | false / false |

Literal Wanted getAnimations/cc declarations verify LOW_1 and WILD are 35 FPS nonlooping, while WILD_STICKY is 30 FPS looping; all three use overlay=false and keepStencil=false. Actual SymbolAnimator Ja.playTileAnimation (838,823), rather than the separate generic Animator's earlier same-named method, reuses the original symbol tile/material for this non-overlay path and contains no stencil assignment. The delayed interval retains that tile's static face. These profile results do not claim the material of an independent Spine/overlay is identical.

ForwardRenderer's alpha branch passes backToFront explicitly. The pass draw performs shader setup before that sort, then walks the resulting linked list to draw; shader/material selection reuse does not establish a second grouped order afterward. GPU shader execution and raster precision have not been captured here.

## Stencil and proof limits

Wanted's actual StencilProps construction keeps the source default keepSymbolsStenciled=false. setGrid applies that state to the visible assets selected by its update mask; this is not proof that every existing sticky outside that visible-asset update has the same current state. Source set_stenciled(false) removes each affected symbol pass's stencil, while true installs Equal(1,1,0). Ja.stencilActiveAnimations (838,399) copies the original base mesh's current stencil or null into active meshes; it does not create Equal on its own.

The direct conditional conclusion is: after an original tile has been set_stenciled(false), its pending static face and subsequent settled non-overlay WILD_STICKY loop have no additional Equal installation path in showStickies, the actual cc flags, actual Ja.playTileAnimation, or stencilActiveAnimations copying that null base. The fixture verifies both null and pre-existing-Equal copy inputs. The companion `work/pool-bridge/LIFECYCLE.md` then closes normal Train call-target history: actual keep=false creates a separate null-stencil sticky; all moving-grid stencil mutations select visible/fresh/filler assets; retained separate stickies are not those recipients. A controlled two-wave callback fixture records the old loop remaining null while its visible backing cycles Equal→null. This is source dataflow plus callback-state proof, not a full spin-timing replay.

Literal GlDriver.selectMaterial additionally confirms that a null pass stencil disables GL_STENCIL_TEST; it does not inherit a previously enabled mask. The renderer's separate useStencil=true mask creation is not proof that every settled sticky or line is globally clipped. The exact addReelBackground path is also preserved: the cabinet is Alpha/Always at y=.15,z=−.02, added under the same reels-scene child as the reel renderer. The mixed alpha oracle draws it before lines/symbols, so it is not a foreground cover for normal Train spill. Other scene effects, VS and arbitrary overlay clipping still require their own evidence; do not generalize this normal Train path to all modes. The fixture does not rasterize the stencil mask, cabinet or original GPU shader output.

The line depth and the alpha sort support drawing original winlines behind the audited symbols. This is not an independent per-pixel GPU occlusion golden: depth buffer precision, shader discard, stencil transitions, alpha output and RGB565 conversion remain compositor concerns. The fixture uses controlled planar geometry, equal common-parent transformations and leaf storage spies; it does not load the full scene, GPU, original shader bytecode or real animation pixels.

Source snippets/offsets are in `source.json`; `trace.json`, `material-trace.json` and `square-camera.json` are frozen numerical outputs. `extract.py` depends on cached `work/animation-reference/main.js`; probes need only the copied JSON and Node standard library. Source URL: https://static-live.hacksawgaming.com/1067/1.75.1/main.js . SHA-256: `2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`.

The cabinet material is independently exercised through actual Ma→Sa→Yu construction: Alpha/Always, same layer/write/blend/cull profile as the original symbol tile. Feature setTile swaps retain its holder transform. The separate `work/win-compositor/source-goldens.json` covers real-font glyph-origin projected depths using this exported camera/sorter; it establishes that equal owner Z alone does not justify owner grouping.

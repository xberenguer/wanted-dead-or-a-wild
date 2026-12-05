# Separate result scenery and cabinet

This lossless embedded pack supplies the three feature modes' source-projected backgrounds and cabinets. It retains the original projection and every RGB888/RGBA8888 color; cabinets use exact16-bit palette indices, not color quantization. Scenery and cabinet alpha are independent, allowing the cabinet to disappear before the result dialog.

The pack is2,724,196bytes in application ROM. It adds no framebuffer or PSRAM arena and leaves ordinary spins on the existing cached-background path. The app must still pass the documented OTA0 capacity check. Frame rate and physical acceptance require hardware testing.

`source/projection.json` retains resource URLs/hashes, source client identity, the original projection and decoded layer hashes. These PNGs were previously checked against every old baked background pixel. [Independent source/pixel checks](../../tests/fixtures/result_actors/README.md) distinguish this CPU RGB565 output from original GPU identity.

Header32bytes: magic `WNRESBG1`,u32version1,display466,mode_count3,total_bytes,directory32,reserved0. Three32-byte entries follow: background_offset,index_offset,palette_offset,palette_colors (u32), cabinet x,y,width,height (u16), raw_cabinet_bytes,reserved0 (u32). Backgrounds are466×466 RGB888, cabinets are cropped row-majoru16 indices into their exact RGBA8888 palettes. Order: Train,Duel,Dead.

Regenerate with Pillow installed:

```sh
python3 tools/pack_result_layers.py --check
```

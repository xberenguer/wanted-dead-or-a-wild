# Attribution and asset scope

This independent Rust simulator references **Wanted Dead or a Wild** by **Hacksaw Gaming**. It is not an official Hacksaw release. [Official game](https://www.hacksawgaming.com/games/wanted-dead-or-a-wild)

The reference client/assets are the official public demo, version1.75.1. Its recorded client SHA256 is `2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`.

| Material | Repository records |
|---|---|
| Backgrounds, cabinets, symbols, local font conversions and mono audio | [assets/manifest.json](../assets/manifest.json) |
| Original symbol animation frames | [assets/win-animations.json](../assets/win-animations.json) |
| VS body, glyphs and source-derived metadata | [assets/vs/manifest.json](../assets/vs/manifest.json) |
| Sticky/green-line art and literal presentation evidence | [assets/winfx/PORT.md](../assets/winfx/PORT.md) |
| Original countup numeral textures | [assets/countup/provenance.json](../assets/countup/provenance.json) |
| Bonus-buy art | [assets/feature-buy/sources.json](../assets/feature-buy/sources.json) |
| Static source-fitted Duel introduction/fonts/layout | [assets/feature-intro/README.md](../assets/feature-intro/README.md) |
| Literal original-client code excerpts used as test evidence | `tests/fixtures/`, source/provenance JSON in `assets/` |

These original assets, fonts, audio, animation and source excerpts are not newly authored simulator artwork/code. Public availability for the demo is provenance, not a recorded redistribution license. This repository does not apply the driver licenses or a newly invented blanket license to those materials. Original rights remain with their respective owners; the repository has not recorded a separate game-asset redistribution grant. The present publication policy is private by default, not an assertion of public distribution clearance.

The Rust project has not yet selected a project-wide source-code license. That choice is separate from asset availability. An asset-free source release would need build/test fixtures or an explicit acquisition path because current tests embed converted game packs.

Vendored board support retains its own upstream licenses and local patch records:

- [esp-hal attribution](../firmware/hal-patch/NOTICE.md), [MIT](../firmware/hal-patch/LICENSE-MIT), [Apache-2.0](../firmware/hal-patch/LICENSE-APACHE), [local patch](../firmware/hal-patch/STARDUST-PATCH.md).
- [esp-storage attribution](../firmware/storage-patch/NOTICE.md), [MIT](../firmware/storage-patch/LICENSE-MIT), [Apache-2.0](../firmware/storage-patch/LICENSE-APACHE), [local patch](../firmware/storage-patch/WANTED-PATCH.md).

Hardware RGB565 conversion, scaling, audio conversion and other deliberate adaptations are documented in [fidelity.json](../assets/fidelity.json). Reference attribution does not establish completed graphical, mathematical or behavioral parity.

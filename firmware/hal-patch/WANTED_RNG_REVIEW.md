# Wanted offline ESP32-S3 entropy review

This patch applies only to the pinned esp-hal 1.2.2 S3 configuration. The Wanted
source owns ADC1 and ADC2 for its lifetime, and does not enable Wi-Fi/Bluetooth
or any other ADC consumer. Revisit this review if that changes.

Primary reference bytes read during the review:

| Espressif IDF v5.4.2 file | SHA-256 |
|---|---|
| [bootloader_random_esp32s3.c](https://github.com/espressif/esp-idf/blob/v5.4.2/components/bootloader_support/src/bootloader_random_esp32s3.c) | `8a0536dffbe5f7606fd3cde904ca2913472695aee723fc53b6490815b240eb4f` |
| [hw_random.c](https://github.com/espressif/esp-idf/blob/v5.4.2/components/esp_hw_support/hw_random.c) | `def2590e896c0854ae6eb65f03555081b5a1f45e972dffab969c6f3e4e294d10` |

The original HAL source used timer target 3, set the ENT_RTC/DTEST_RTC analog
fields to 1, and did not release the reset asserted by the bootloader's disable
routine. Its generated esp32s3 metadata specifies a generic 16-cycle reader wait.

The S3 patch releases SAR reset, uses timer target 70 and clears forced start,
sets ENCAL_REF/ENT_TSENS to 1 and ENT_RTC/DTEST_RTC to 0, and returns ADC1 to RTC
control on disable. The timer/sample divider ratio now matches the reference
requirement of at least 35 SAR samples per digital read. The RNG reader uses
1,778 APB cycles per 32-bit word, matching Espressif's S3-specific approximately
45 kHz limit at 80 MHz. The existing HAL mutex still serializes the last-read
counter. The official enable helper's clock set/clear sequence is intentional
and retained; reset release is handled separately.

`TrngSource::is_source_configured` reads back clock enable/selection/dividers,
reset, SAR power/controller/timer/pattern/filter/arbiter and analog-selection
fields. Wanted checks it around each 48-byte capture and allows 100µs of source
settling after activation. Its reader drops before the source lease. A failed
configuration or unavailable source reports an error to the cryptographic
controller; no raw RNG or deterministic fallback exists in the device path.

[Espressif's RNG documentation](https://docs.espressif.com/projects/esp-idf/en/stable/esp32s3/api-reference/system/random.html)
requires an active primary noise source for the true-random guarantee. These
configuration checks are not independent physical min-entropy measurement or
certification. The patch has compiled/linked on the target; actual boot/capture
and timing checks remain pending. Installed v0.2.9 does not contain this patch.

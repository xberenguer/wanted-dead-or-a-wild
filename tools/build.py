#!/usr/bin/env python3
"""Build the tested Rust firmware and convert its ELF into an ESP32-S3 image."""
from pathlib import Path
import os,subprocess,sys
root=Path(__file__).resolve().parents[1]
cargo=os.environ.get('CARGO',str(Path.home()/'.cargo/bin/cargo'))
esptool=os.environ.get('ESPTOOL_PY','/Users/xyz/.platformio/packages/tool-esptoolpy/esptool.py')
python=os.environ.get('ESP_PYTHON','/Users/xyz/Documents/Codex/2026-11-10/i-want/work/build-venv/bin/python')
build=root.parents[1]/'work/firmware-build'
env=dict(os.environ,CARGO_TARGET_DIR=str(build))
subprocess.run([cargo,'build','--release','--offline'],cwd=root/'firmware',env=env,check=True)
(root/'release').mkdir(exist_ok=True)
subprocess.run([python,esptool,'--chip','esp32s3','elf2image','--flash_mode','dio','--flash_freq','80m','--flash_size','32MB','--elf-sha256-offset','0xb0','-o',str(root/'release/wanted-waveshare.bin'),str(build/'xtensa-esp32s3-none-elf/release/wanted-waveshare')],check=True)
assert (root/'release/wanted-waveshare.bin').stat().st_size<0x110000

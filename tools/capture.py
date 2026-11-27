#!/usr/bin/env python3
"""Read a frozen RGB565 device framebuffer through Wanted's USB protocol."""
import argparse,time
from pathlib import Path
import serial
p=argparse.ArgumentParser();p.add_argument('output',type=Path);p.add_argument('--port',default='/dev/cu.usbmodem1101');a=p.parse_args()
s=serial.Serial();s.port=a.port;s.baudrate=115200;s.timeout=.1;s.dtr=False;s.rts=False;s.open();s.reset_input_buffer()
# A port open can reset USB-JTAG boards. Wait for a rendered canvas before
# requesting a snapshot, rather than capturing the initialized zero buffer.
s.write(b'?');s.flush();boot=bytearray();ready_deadline=time.monotonic()+6
while time.monotonic()<ready_deadline:
 boot.extend(s.read(8192))
 if b'panel_frames=' in boot:
  import re
  frames=re.findall(rb'panel_frames=(\d+)',boot)
  if frames and int(frames[-1])>0:break
s.reset_input_buffer();s.write(b'f');s.flush()
header=b'WANTED_FRAME 466 466 RGB565LE\n';buf=bytearray();deadline=time.monotonic()+20;needed=466*466*2;found=False
while time.monotonic()<deadline:
 buf.extend(s.read(16384))
 if not found:
  at=buf.find(header)
  if at>=0:del buf[:at+len(header)];found=True
 if found and len(buf)>=needed:break
s.close()
if not found or len(buf)<needed:raise SystemExit(f'Incomplete snapshot: header={found}, bytes={len(buf)}')
raw=buf[:needed];rgb=bytearray()
for i in range(0,needed,2):
 v=raw[i]|raw[i+1]<<8;rgb.extend((((v>>11)&31)*255//31,((v>>5)&63)*255//63,(v&31)*255//31))
a.output.parent.mkdir(parents=True,exist_ok=True);a.output.write_bytes(b'P6\n466 466\n255\n'+rgb);print('Saved frozen device framebuffer:',a.output)

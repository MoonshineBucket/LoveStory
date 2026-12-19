"""Regenerate the embedded bilingual alpha atlas (developer-only, Pillow + DejaVu)."""
from PIL import Image, ImageDraw, ImageFont
from pathlib import Path
import struct
root=Path(__file__).resolve().parents[1]
src=Path('/usr/share/fonts/truetype/dejavu')
fonts=[('DejaVuSans.ttf',14,21),('DejaVuSans.ttf',19,28),
       ('DejaVuSans-Bold.ttf',16,23),('DejaVuSerif.ttf',33,44),
       ('DejaVuSerif.ttf',62,77),('DejaVuSans.ttf',12,18)]
chars=sorted(set(''.join(map(chr,range(32,127)))+''.join(map(chr,range(0x410,0x450)))+'Ёё—–«»…•×№→←↑↓✓♥'))
out=bytearray(b'LSF1'+b'\0'*(4*len(fonts)))
for i,(name,size,line) in enumerate(fonts):
 f=ImageFont.truetype(src/name,size)
 start=len(out)
 struct.pack_into('<I',out,4+4*i,start)
 out.extend(struct.pack('<HH',len(chars),line))
 table=len(out)
 out.extend(b'\0'*(12*len(chars)))
 for j,ch in enumerate(chars):
  x0,y0,x1,y1=f.getbbox(ch)
  w,h=x1-x0,y1-y0
  alpha=Image.new('L',(max(w,1), max(h,1)))
  ImageDraw.Draw(alpha).text((-x0,-y0),ch,font=f,fill=255)
  px=alpha.tobytes() if w and h else b''
  struct.pack_into('<HIBBbbBB',out,table+j*12,ord(ch),len(out),w,h,x0,y0,round(f.getlength(ch)),0)
  out.extend(px)
(root/'assets/ui.atlas').write_bytes(out)

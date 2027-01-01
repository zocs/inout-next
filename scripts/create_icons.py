#!/usr/bin/env python3
"""Generate the vector transfer mark and platform icon containers deterministically."""
from pathlib import Path
import struct
import zlib

PROVENANCE = "Origin: scripts/create_icons.py. Code-derived light document outline and opposing transfer arrows, informed by FileInfra style. No external artwork or raster model."
BACKGROUND = (247,248,251)
INK = (37,39,42)
BLUE = (48,91,200)
FOLD = (229,234,243)
FRAME = [(256,192,656,192),(656,192,792,328),(792,328,792,824),(792,824,240,824),(240,824,240,192),(240,192,256,192),(656,192,656,328),(656,328,792,328)]
UP = [(416,624,416,432),(352,488,416,424),(416,424,480,488)]
DOWN = [(616,424,616,616),(552,560,616,624),(616,624,680,560)]

def rounded(x, y, left, top, right, bottom, radius):
    dx = max(left + radius - x, 0, x - (right - radius))
    dy = max(top + radius - y, 0, y - (bottom - radius))
    return left <= x <= right and top <= y <= bottom and dx * dx + dy * dy <= radius * radius

def line_distance(x, y, line):
    ax, ay, bx, by = line
    dx, dy = bx-ax, by-ay
    t = max(0, min(1, ((x-ax)*dx+(y-ay)*dy)/(dx*dx+dy*dy)))
    return (x-ax-t*dx)**2+(y-ay-t*dy)**2

def pixel(x, y, masked, small=False):
    if masked and not rounded(x,y,64,64,960,960,188): return (0,0,0,0)
    color = BACKGROUND
    if 656 <= x <= 792 and 192 <= y <= 328 and y >= x-464: color = FOLD
    if any(line_distance(x,y,line) <= (20 if small else 14)**2 for line in FRAME): color=INK
    if any(line_distance(x,y,line) <= (40 if small else 32)**2 for line in UP): color=BLUE
    if any(line_distance(x,y,line) <= (40 if small else 32)**2 for line in DOWN): color=INK
    return (*color,255)

def png(size, masked=False):
    rows = bytearray(); offsets = (.25,.75)
    for y in range(size):
        rows.append(0)
        for x in range(size):
            samples = [pixel((x+ox)*1024/size,(y+oy)*1024/size,masked,size<=48) for oy in offsets for ox in offsets]
            visible = [sample for sample in samples if sample[3]]
            color = tuple(round(sum(sample[channel] for sample in visible)/len(visible)) if visible else 0 for channel in range(3))
            rows.extend(color)
            rows.append(round(len(visible)*255/4) if masked else 255)
    def chunk(kind,data): return struct.pack(">I",len(data))+kind+data+struct.pack(">I",zlib.crc32(kind+data)&0xffffffff)
    return b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",size,size,8,6,0,0,0))+chunk(b"tEXt",b"impeccable:prompt\0"+PROVENANCE.encode())+chunk(b"IDAT",zlib.compress(bytes(rows),9))+chunk(b"IEND",b"")

def svg():
    paths=lambda lines: ''.join('<path d="M%d %dL%d %d"/>'%line for line in lines)
    return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024"><rect width="1024" height="1024" fill="#f7f8fb"/><path fill="#e5eaf3" d="M656 192L792 328H656Z"/><g fill="none" stroke-linecap="round" stroke-linejoin="round"><g stroke="#25272a" stroke-width="28">'+paths(FRAME)+'</g><g stroke="#305bc8" stroke-width="64">'+paths(UP)+'</g><g stroke="#25272a" stroke-width="64">'+paths(DOWN)+'</g></g></svg>\n'

def main():
    root=Path(__file__).resolve().parents[1]
    directory=root/'apps/desktop/src-tauri/icons'; directory.mkdir(parents=True,exist_ok=True)
    (root/'config/app-icon.svg').write_text(svg())
    (root/'apps/web/src/generated/app-icon.svg').write_text(svg())
    resource=root/'apps/desktop/src-tauri/gen/android/app/src/main/res'
    paths=lambda lines: ''.join('<path android:fillColor="#00000000" android:strokeColor="%s" android:strokeWidth="%d" android:strokeLineCap="round" android:strokeLineJoin="round" android:pathData="M%d,%dL%d,%d"/>'%(color,width,*line) for lines,color,width in [(FRAME,'#25272a',28),(UP,'#305bc8',64),(DOWN,'#25272a',64)] for line in lines)
    foreground='<vector xmlns:android="http://schemas.android.com/apk/res/android" android:width="108dp" android:height="108dp" android:viewportWidth="1024" android:viewportHeight="1024"><group android:pivotX="512" android:pivotY="512" android:scaleX=".8" android:scaleY=".8">'+paths(None)+'</group></vector>'
    (resource/'drawable-v24/ic_launcher_foreground.xml').write_text(foreground)
    (resource/'drawable/ic_launcher_background.xml').write_text('<vector xmlns:android="http://schemas.android.com/apk/res/android" android:width="108dp" android:height="108dp" android:viewportWidth="108" android:viewportHeight="108"><path android:fillColor="#f7f8fb" android:pathData="M0,0h108v108H0z"/></vector>')
    mono='<vector xmlns:android="http://schemas.android.com/apk/res/android" android:width="24dp" android:height="24dp" android:viewportWidth="24" android:viewportHeight="24"><path android:fillColor="#00000000" android:strokeColor="#ffffffff" android:strokeWidth="1.7" android:strokeLineCap="round" android:strokeLineJoin="round" android:pathData="M6,2H15L20,7V21H4V2zM15,2V7H20M9,16V10M7,12L9,10L11,12M15,10V16M13,14L15,16L17,14"/></vector>'
    (resource/'drawable/ic_sharing.xml').write_text(mono)
    (directory/'icon.png').write_bytes(png(1024))
    (directory/'icon-desktop.png').write_bytes(png(256, True))
    sizes=(16,24,32,48,64,128,256)
    images=[png(size,True) for size in sizes]
    offset=6+16*len(images); entries=[]
    for size,data in zip(sizes,images):
        entries.append(struct.pack('<BBBBHHII',size if size<256 else 0,size if size<256 else 0,0,0,1,32,len(data),offset)); offset+=len(data)
    (directory/'icon.ico').write_bytes(struct.pack('<HHH',0,1,len(images))+b''.join(entries)+b''.join(images))
    blocks=[]
    for size,tag in [(128,b'ic07'),(256,b'ic08'),(512,b'ic09'),(1024,b'ic10')]:
        data=png(size,True); blocks.append(tag+struct.pack('>I',len(data)+8)+data)
    data=b''.join(blocks); (directory/'icon.icns').write_bytes(b'icns'+struct.pack('>I',len(data)+8)+data)
    print('Vector and multi-resolution platform icons generated.')
if __name__=='__main__': main()

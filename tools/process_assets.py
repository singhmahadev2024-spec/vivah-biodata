#!/usr/bin/env python3
"""Regenerates assets/motifs from assets/src (user-supplied artwork).
Line-art/solid motifs are traced to vector (potrace) so they stay crisp at any size;
coloured paintings are upscaled (Lanczos + sharpen) and given a transparent background."""
import subprocess, re, sys, os
from PIL import Image, ImageFilter, ImageOps, ImageChops
import numpy as np
SRC='assets/src'; OUT='assets/motifs'
def trace(name, scale=4, thr=60, blur=1.2, turd=8):
    im=Image.open(f'{SRC}/{name}.jpg').convert('RGB')
    im=im.resize((im.width*scale, im.height*scale), Image.LANCZOS).filter(ImageFilter.GaussianBlur(blur))
    a=np.asarray(im).astype(int)
    dist=255-a.min(axis=2)            # distance from white
    mask=(dist>thr)
    # ink = True -> black in pbm
    Image.fromarray((~mask*255).astype('uint8')).convert('1').save(f'/tmp/{name}.pbm')
    subprocess.check_call(['potrace','-s','-t',str(turd),'-a','1.1','-O','0.6','-u','10','--flat','-o',f'{OUT}/{name}.svg',f'/tmp/{name}.pbm'])
    s=open(f'{OUT}/{name}.svg').read()
    s=re.sub(r'<\?xml.*?\?>|<!DOCTYPE.*?>|<metadata>.*?</metadata>','',s,flags=re.S)
    s=re.sub(r'\s+',' ',s).replace('> <','><').strip()
    s=s.replace('fill="#000000"','fill="#000"')
    open(f'{OUT}/{name}.svg','w').write(s)
    print(name, len(s))
def raster(name, crop=None, scale=3, out=None):
    im=Image.open(f'{SRC}/{name}.jpg').convert('RGB')
    if crop: im=im.crop(crop)
    im=im.resize((im.width*scale, im.height*scale), Image.LANCZOS)
    im=im.filter(ImageFilter.UnsharpMask(radius=2,percent=110,threshold=2))
    a=np.asarray(im).astype(float)
    # white -> transparent with soft edge
    d=255-a.min(axis=2)
    alpha=np.clip((d-12)/40,0,1)
    rgba=np.dstack([a,alpha*255]).astype('uint8')
    Image.fromarray(rgba,'RGBA').save(f'{OUT}/{out or name}.webp',quality=88,method=6)
    print(out or name, os.path.getsize(f'{OUT}/{out or name}.webp'))
def layer(mask, fill, turd=6):
    Image.fromarray((~mask*255).astype('uint8')).convert('1').save('/tmp/l.pbm')
    subprocess.check_call(['potrace','-s','-t',str(turd),'-a','1.1','-O','0.6','-u','10','--flat','-o','/tmp/l.svg','/tmp/l.pbm'])
    g=re.search(r'<g .*</g>',open('/tmp/l.svg').read(),re.S).group(0)
    return re.sub(r'\s+',' ',g).replace('fill="#000000"',f'fill="{fill}"')

def banner(scale=4):
    """Yellow festive banner (flat colours): two vector layers, cropped to the banner."""
    im=Image.open(f'{SRC}/m20.jpg').convert('RGB')
    big=np.asarray(im.resize((im.width*scale,im.height*scale),Image.LANCZOS).filter(ImageFilter.GaussianBlur(.8))).astype(int)
    r,g,b=big[...,0],big[...,1],big[...,2]
    yellow=(r>235)&(g>180)&(g<228)&(b<90)          # saturated yellow
    pale=(r>240)&(g>238)&(b>140)&(b<192)&~yellow   # circle + ganesha
    ys,xs=np.where(yellow|pale); y0,y1,x0,x1=ys.min(),ys.max(),xs.min(),xs.max()
    sub=lambda m:m[y0:y1+1,x0:x1+1]
    w,h=x1-x0+1,y1-y0+1
    svg=f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}">'+layer(sub(yellow),'#f7c80f',turd=60)+layer(sub(pale),'#fff3b0',turd=60)+'</svg>'
    open(f'{OUT}/m20.svg','w').write(svg); print('m20',len(svg))

def garland(scale=3):
    """Marigold strands + namaste badge from the wallpaper, as one tintable layer."""
    im=Image.open(f'{SRC}/m5.jpg').convert('RGB')
    big=np.asarray(im.resize((im.width*scale,im.height*scale),Image.LANCZOS).filter(ImageFilter.GaussianBlur(.8))).astype(int)
    r,g,b=big[...,0],big[...,1],big[...,2]
    dark=(r<225)&(b<150)&(r-b>60)&(np.arange(big.shape[0])[:,None]<big.shape[0]*0.22)
    cols=np.arange(big.shape[1])[None,:]
    dark&=~((cols>big.shape[1]*0.33)&(cols<big.shape[1]*0.67))
    ys,xs=np.where(dark); y0,y1=ys.min(),ys.max()
    m=dark[y0:y1+1]
    svg=f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {big.shape[1]} {m.shape[0]}">'+layer(m,'#000',turd=20)+'</svg>'
    open(f'{OUT}/m5.svg','w').write(svg); print('m5',len(svg))

if __name__=='__main__':
    for n in ['m1','m4','m12','m18','m19']: trace(n)
    raster('m2'); raster('m17',scale=2)
    banner(); garland()

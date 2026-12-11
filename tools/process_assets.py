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
if __name__=='__main__':
    for n in ['m1','m4','m12','m18','m19']: trace(n)
    raster('m2'); raster('m17',scale=2)
    

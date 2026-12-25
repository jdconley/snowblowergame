#!/usr/bin/env python3
"""shots.py <takes> <prefix> <title.png> <garage.png> <out dir> <width> <height> <caption size>
Store screenshots: moments from the recorded rounds with a headline."""
import subprocess as sp,sys,os
T,P,TITLE,GAR,OUT,W,H,SZ=sys.argv[1:9]; D=os.environ['TOOLS']; HERE=os.path.dirname(os.path.abspath(__file__)); os.makedirs(OUT,exist_ok=True)
src=open(f'{HERE}/cut.py').read(); ns={}; exec(src[src.index('def slate'):src.index('R={k')],{'sp':sp},ns)
R={k:(ns['slate'](f'{T}/{P}{k}.mov'),ns['tall'](f'{T}/{P}{k}.mov')) for k in ('82','61')}
X=[('claim','61',float(os.environ.get('CLAIM','99.95')),'CLAIM|THE BLOCK'),('bury','82',float(os.environ.get('BURY','109')),'BURY|EVERYONE'),('zone','82',68.6,'FINISH|THE ZONE'),('fire','82',float(os.environ.get('FIRE','141')),'FEED|THE FIRE'),
   ('garage',None,GAR,'PAINT|YOUR RIDE'),('win','82',157.3,'WIN IT|ALL'),('title',None,TITLE,None)]
c=f'{T}/shotcaps_{P}'; os.makedirs(c,exist_ok=True)
sp.run([f'{D}/capsbin',os.environ['FONT'],c,W,H,SZ]+[f'{n}={t}' for n,_,_,t in X if t],check=True)
X=[x for x in X if x[2]!='-']
for i,(n,k,s,t) in enumerate(X,1):
    a=['ffmpeg','-v','error','-y']; fl=''
    if k: off,tr=R[k]; a+=['-ss',str(s+off),'-i',f'{T}/{P}{k}.mov']; fl='transpose=2,' if tr else ''
    else: a+=['-i',s]
    cr=f"crop={os.environ['CROP']}," if k and os.environ.get('CROP') else ''; f=f'[0:v]{fl}{cr}scale={W}:{H}:flags=lanczos,setsar=1'
    if t: a+=['-i',f'{c}/{n}.png']; f+='[b];[b][1:v]overlay=0:0'
    if os.path.exists(f'{OUT}/tmp.png'): os.remove(f'{OUT}/tmp.png') # past the end of a take, ffmpeg writes nothing and says nothing
    sp.run(a+['-frames:v','1','-filter_complex',f+',format=rgb24','-c:v','png',f'{OUT}/tmp.png'],check=True)
    sp.run(['magick',f'{OUT}/tmp.png','-alpha','off','-sampling-factor','4:4:4','-quality','93',f'{OUT}/{i}-{n}.jpg'],check=True)
os.remove(f'{OUT}/tmp.png')

#!/usr/bin/env python3
"""cut.py <takes> <prefix> <title.png> <out.mp4> <width> <height> <caption size>
Cuts the store preview from the two recorded rounds. Times are game seconds.
CROP=w:h:x:y trims the source first, to lose the iPhone's Dynamic Island.
An upright size (1080 1920) takes rounds filmed with the phone held upright."""
import subprocess as sp,sys,os
T,P,TITLE,OUT,W,H,SZ=sys.argv[1:8]; W,H=int(W),int(H); D=os.environ['TOOLS']; HERE=os.path.dirname(os.path.abspath(__file__))
C=[('82',66.7,69.7,'CLEAR|SNOW'),('61',0.35,2.35,'START WITH|A SHOVEL'),('61',29.9,32.9,'FINISH|THE ZONE'),
   ('61',48.0,50.5,'UPGRADE|YOUR RIDE'),('82',50.2,52.7,'JAM|A RIVAL'),('82',107.5,110.5,'THEN|BURY THEM'),
   ('61',87.8,90.8,'GO BIG'),('82',137.7,141.7,'FEED|THE FIRE'),('82',155.4,158.4,'WIN IT|ALL')]
if H>W: C[-1]=C[-1][:3]+('WIN IT|ALL@0.79',) # above the results board, which fills an upright screen
END=2.5 # every cut lands on a beat of music.swift
def slate(f):
    b=sp.run(['ffmpeg','-v','error','-t','14','-i',f,'-vf','fps=60,crop=80:80:iw/2:ih/2,scale=1:1,format=rgb24','-f','rawvideo','-'],capture_output=True).stdout
    return next(i for i in range(0,len(b),3) if b[i]>200 and b[i+1]<70 and b[i+2]>200)/180
def tall(f):
    o=sp.run(['ffmpeg','-v','error','-i',f,'-frames:v','1','-f','image2pipe','-vcodec','ppm','-'],capture_output=True).stdout.split(b'\n',2)[1].split()
    return int(o[0])<int(o[1])
R={k:(slate(f'{T}/{P}{k}.mov'),W>H and tall(f'{T}/{P}{k}.mov')) for k in ('82','61')}; print(R)
caps=f'{T}/caps_{P}'; os.makedirs(caps,exist_ok=True)
sp.run([f'{D}/capsbin',os.environ['FONT'],caps,str(W),str(H),SZ]+[f'{i}={c[3]}' for i,c in enumerate(C)],check=True)
a=['ffmpeg','-y','-v','error','-nostats']; f=[]; n=0
crop=f"crop={os.environ['CROP']}," if os.environ.get('CROP') else ''
fit=f'scale={W}:{H}:force_original_aspect_ratio=increase:flags=lanczos,crop={W}:{H},setsar=1,fps=30'
for i,(k,s,e,_) in enumerate(C):
    off,tr=R[k]; d=e-s
    a+=['-ss',f'{s+off:.3f}','-t',f'{d:.3f}','-i',f'{T}/{P}{k}.mov','-loop','1','-t',f'{d:.3f}','-r','30','-i',f'{caps}/{i}.png',
        '-f','f32le','-ar','44100','-ac','2','-ss',f'{s:.3f}','-t',f'{d:.3f}','-i',f'{T}/{P}{k}.f32']
    f.append(f"[{n}:v]{'transpose=2,' if tr else ''}{crop}{fit},trim=duration={d:.3f},setpts=PTS-STARTPTS[b{i}];"
             f"[b{i}][{n+1}:v]overlay=x='-{W}*0.6*pow(max(0,1-t/0.22),3)':y=0:shortest=1,format=yuv420p[v{i}];"
             f"[{n+2}:a]asetpts=PTS-STARTPTS,highpass=f=140,afade=t=in:d=0.02,afade=t=out:st={d-0.03:.3f}:d=0.03,apad,atrim=duration={d:.3f}[a{i}]"); n+=3
i=len(C)
a+=['-loop','1','-t',str(END),'-r','30','-i',TITLE,'-f','lavfi','-t',str(END),'-i','anullsrc=r=44100:cl=stereo','-f','f32le','-ar','48000','-ac','2','-i',f'{D}/music.f32']
f.append(f"[{n}:v]{fit},trim=duration={END},setpts=PTS-STARTPTS,format=yuv420p[v{i}];[{n+1}:a]anull[a{i}]")
tot=sum(e-s for _,s,e,_ in C)+END; print('seconds',tot)
f.append(''.join(f'[v{j}][a{j}]' for j in range(i+1))+f'concat=n={i+1}:v=1:a=1[v][fx];[fx]volume={os.environ.get('FX','2.4')}[fx2];[{n+2}:a]aresample=44100,volume=0.62[mu];[fx2][mu]amix=inputs=2:normalize=0:duration=first,loudnorm=I=-15:TP=-1.5:LRA=9,aresample=48000,afade=t=out:st={tot-0.5:.2f}:d=0.5[a]')
sp.run(a+['-filter_complex',';'.join(f),'-map','[v]','-map','[a]','-r','30','-c:v','libx264','-profile:v','high','-level','4.0','-preset','slow','-b:v','11M','-maxrate','12M','-bufsize','24M','-pix_fmt','yuv420p',
  '-color_primaries','bt709','-color_trc','bt709','-colorspace','bt709','-c:a','aac','-b:a','256k','-ar','48000','-movflags','+faststart',OUT],check=True)

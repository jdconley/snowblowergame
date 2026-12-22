#!/usr/bin/env python3
"""media.py shots <display type> <file>... | media.py preview <preview type> <file> [poster HH:MM:SS:FF]
Replaces the media of that type on Plowdown 1.0's English listing."""
import json,subprocess as sp,sys,os,hashlib,time,tempfile
L='056bf090-59e4-4df5-af31-212cf17477cd'; kind,typ,files=sys.argv[1],sys.argv[2],sys.argv[3:]
files=[os.path.abspath(f) if os.path.exists(f) else f for f in files]; HERE=os.path.dirname(os.path.abspath(__file__)); os.chdir(tempfile.mkdtemp()); sp.run(['swiftc','-O',f'{HERE}/asc.swift','-o','asc'],check=True)
def call(m,p,b=None,n=0):
    a=['./asc',m,p]; f=f'body{os.getpid()}.json'
    if b is not None: open(f,'w').write(json.dumps(b)); a.append(f)
    r=sp.run(a,capture_output=True,text=True)
    if b is not None: os.remove(f)
    if ' 2' not in ' '+r.stderr:
        if n<3 and ' 5' in ' '+r.stderr: time.sleep(3); return call(m,p,b,n+1)
        sys.exit(f'{m} {p} {r.stderr} {r.stdout[:900]}')
    return json.loads(r.stdout or '{}')
S,I,A,rel=(('appScreenshotSets','appScreenshots','screenshotDisplayType','appScreenshotSet') if kind=='shots' else ('appPreviewSets','appPreviews','previewType','appPreviewSet'))
poster=files.pop() if kind=='preview' and len(files)>1 else None
sets=[x for x in call('GET',f'/v1/appStoreVersionLocalizations/{L}/{S}?limit=50')['data'] if x['attributes'][A]==typ]
sid=sets[0]['id'] if sets else call('POST',f'/v1/{S}',{'data':{'type':S,'attributes':{A:typ},'relationships':{'appStoreVersionLocalization':{'data':{'type':'appStoreVersionLocalizations','id':L}}}}})['data']['id']
for x in call('GET',f'/v1/{S}/{sid}/{I}')['data']: call('DELETE',f'/v1/{I}/{x["id"]}')
ids=[]
for f in files:
    b=open(f,'rb').read(); at={'fileName':os.path.basename(f),'fileSize':len(b)}
    if kind=='preview': at['mimeType']='video/mp4'; at.update({'previewFrameTimeCode':poster} if poster else {})
    d=call('POST',f'/v1/{I}',{'data':{'type':I,'attributes':at,'relationships':{rel:{'data':{'type':S,'id':sid}}}}})['data']
    for o in d['attributes']['uploadOperations']:
        c=['curl','-sS','-f','-X',o['method'],o['url'],'--data-binary','@-']
        for h in o['requestHeaders']: c+=['-H',f"{h['name']}: {h['value']}"]
        sp.run(c,input=b[o['offset']:o['offset']+o['length']],check=True,stdout=sp.DEVNULL)
    call('PATCH',f'/v1/{I}/{d["id"]}',{'data':{'type':I,'id':d['id'],'attributes':{'uploaded':True,'sourceFileChecksum':hashlib.md5(b).hexdigest()}}})
    ids.append(d['id']); print('sent',os.path.basename(f))
call('PATCH',f'/v1/{S}/{sid}/relationships/{I}',{'data':[{'type':I,'id':i} for i in ids]})
for _ in range(40):
    st=[(x['attributes']['fileName'],(x['attributes'].get('assetDeliveryState') or {})) for x in call('GET',f'/v1/{S}/{sid}/{I}')['data']]
    if all(s.get('state') in ('COMPLETE','FAILED') for _,s in st) or kind=='preview' and _>2: break
    time.sleep(3)
for n,s in st: print(n,s.get('state'),s.get('errors') or '')

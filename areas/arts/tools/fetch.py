# ids on stdin or as a file; keeps only what is needed of each item, one line of JSON each
import sys,json,urllib.request,time,os,threading,queue,gzip
ids=[l.split()[0] for l in open(sys.argv[1])]; out=sys.argv[2]; N=int(sys.argv[3]) if len(sys.argv)>3 else 3
have=set()
if os.path.exists(out):
    for l in open(out): have.add(json.loads(l)['q'])
P='P31 P57 P50 P170 P86 P175 P676 P58 P161 P136 P495 P407 P364 P195 P276 P186 P826 P144 P674 P1441 P135 P577 P571 P580 P582 P1191 P2047 P2048 P2049 P6570 P1113 P2437 P166 P2142 P1431 P179 P361 P127 P750'.split()
f=open(out,'a'); lock=threading.Lock(); todo=queue.Queue(); [todo.put(i) for i in dict.fromkeys(ids) if i not in have]
print(todo.qsize(),'to fetch',flush=True)
def slim(s):
    m=s['mainsnak']; r={'r':s['rank'][0],'v':m.get('datavalue',{}).get('value') if m['snaktype']=='value' else m['snaktype']}
    if isinstance(r['v'],dict) and 'id' in r['v']: r['v']=r['v']['id']
    elif isinstance(r['v'],dict) and 'amount' in r['v']: r['v']=[r['v']['amount'],r['v']['unit'].rsplit('/',1)[-1]]
    elif isinstance(r['v'],dict) and 'time' in r['v']: r['v']=[r['v']['time'],r['v']['precision'],r['v']['calendarmodel'][-7:]]
    q={}
    for k in ('P580','P582','P585','P1365','P1366','P1545','P1686','P642','P1268','P1534','P1480','P1319','P1326','P4100','P518','P2937'):
        for x in s.get('qualifiers',{}).get(k,[]):
            v=x.get('datavalue',{}).get('value') if x['snaktype']=='value' else x['snaktype']
            if isinstance(v,dict): v=v.get('id') or ([v['time'],v['precision'],v['calendarmodel'][-7:]] if 'time' in v else v.get('amount'))
            q.setdefault(k,[]).append(v)
    if q: r['q']=q
    return r
def one(i):
    rq=urllib.request.Request(f'https://www.wikidata.org/wiki/Special:EntityData/{i}.json',headers={'User-Agent':'arts-table-builder/1.0','Accept-Encoding':'gzip'})
    for k in range(5):
        try:
            with urllib.request.urlopen(rq,timeout=60) as r: b=r.read(); b=gzip.decompress(b) if b[:2]==b'\x1f\x8b' else b
            break
        except urllib.error.HTTPError as e:
            if e.code==404: return None
            time.sleep(int(e.headers.get('Retry-After') or 5)*(k+1))
        except Exception as e: time.sleep(3*(k+1))
    else: print('failed',i,flush=True); return None
    e=list(json.loads(b)['entities'].values())[0]
    lab=e.get('labels',{}); L=lab.get('en',lab.get('mul',{})).get('value','')
    al=[a['value'] for l in('en','mul') for a in e.get('aliases',{}).get(l,[])]
    sl=e.get('sitelinks',{})
    return dict(q=i,id=e['id'],n=sum(1 for s in sl if s.endswith('wiki')),l=L,mul=lab.get('mul',{}).get('value',''),a=al,d=e.get('descriptions',{}).get('en',{}).get('value',''),t=sl.get('enwiki',{}).get('title',''),mod=e.get('modified'),c={p:[slim(s) for s in e['claims'][p] if s['rank']!='deprecated'] for p in P if p in e.get('claims',{})})
def work():
    while True:
        try: i=todo.get_nowait()
        except queue.Empty: return
        r=one(i)
        if r:
            with lock: f.write(json.dumps(r,ensure_ascii=False)+'\n'); f.flush()
        time.sleep(0.25)
T=[threading.Thread(target=work) for _ in range(N)]; [t.start() for t in T]; [t.join() for t in T]; print('done',flush=True)

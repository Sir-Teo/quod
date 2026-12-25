# keeps all claims of a few properties, with units
import sys,json,urllib.request,time,os,threading,queue,gzip
ids=[l.split()[0] for l in open(sys.argv[1])]; out=sys.argv[2]; P=sys.argv[3].split(',')
have={json.loads(l)['q'] for l in open(out)} if os.path.exists(out) else set()
f=open(out,'a'); lock=threading.Lock(); todo=queue.Queue(); [todo.put(i) for i in dict.fromkeys(ids) if i not in have]
print(todo.qsize(),'to fetch',flush=True)
def val(x):
    if x['snaktype']!='value': return x['snaktype']
    v=x['datavalue']['value']
    if isinstance(v,dict):
        if 'id' in v: return v['id']
        if 'time' in v: return [v['time'],v['precision']]
        if 'amount' in v: return {'n':v['amount'],'u':v['unit'].split('/')[-1]}
        if 'latitude' in v: return [v['latitude'],v['longitude']]
        if 'text' in v: return v['text']
    return v
def slim(s):
    r={'r':s['rank'][0],'v':val(s['mainsnak'])}
    q={k:[val(x) for x in v] for k,v in s.get('qualifiers',{}).items() if k in ('P585','P580','P582','P518','P459','P1013','P805','P1480','P642','P3831','P2701','P462','P560','P366','P1310','P2241')}
    if q: r['q']=q
    return r
def one(i):
    rq=urllib.request.Request(f'https://www.wikidata.org/wiki/Special:EntityData/{i}.json',headers={'User-Agent':'dataset-script/1.0 (python-urllib)','Accept-Encoding':'gzip'})
    for k in range(5):
        try:
            with urllib.request.urlopen(rq,timeout=60) as r: b=r.read(); b=gzip.decompress(b) if b[:2]==b'\x1f\x8b' else b
            break
        except urllib.error.HTTPError as e:
            if e.code==404: return None
            time.sleep(int(e.headers.get('Retry-After') or 5)*(k+1))
        except Exception as e: time.sleep(3*(k+1))
    else: print('failed',i,flush=True); return None
    e=list(json.loads(b)['entities'].values())[0]; lab=e.get('labels',{}); sl=e.get('sitelinks',{})
    return dict(q=i,n=sum(1 for s in sl if s.endswith('wiki')),l=lab.get('en',lab.get('mul',{})).get('value',''),a=[a['value'] for l in('en','mul') for a in e.get('aliases',{}).get(l,[])],d=e.get('descriptions',{}).get('en',{}).get('value',''),t=sl.get('enwiki',{}).get('title',''),c={p:[slim(s) for s in e['claims'][p] if s['rank']!='deprecated'] for p in P if p in e.get('claims',{})})
def work():
    while True:
        try: i=todo.get_nowait()
        except queue.Empty: return
        r=one(i)
        if r:
            with lock: f.write(json.dumps(r,ensure_ascii=False)+'\n'); f.flush()
        time.sleep(0.1)
T=[threading.Thread(target=work) for _ in range(3)]; [t.start() for t in T]; [t.join() for t in T]; print('done',flush=True)

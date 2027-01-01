import subprocess
ROWS=[]
class F:
    def __init__(s,name): s.name=name
    def __call__(s,level,style,q,truth,how,tol='exact'):
        assert level in('easy','middle','hard') and style in('L','S')
        r=[s.name,q,str(truth),f'[{level}] {how}',tol]
        assert all(c and '\t' not in c and '\n' not in c for c in r),r
        ROWS.append((level,style,r))
def gp(c): return subprocess.run(['gp','-q','-f'],input=c+'\n',capture_output=True,text=True,timeout=60).stdout.strip()
def maxima(c): return subprocess.run(['maxima','--very-quiet','--batch-string',"display2d:false$ "+c],capture_output=True,text=True,timeout=60).stdout.strip().splitlines()[-1].strip()
def near(a,b,t=1e-9): assert abs(a-b)<=t*max(1,abs(b)),(a,b); return True

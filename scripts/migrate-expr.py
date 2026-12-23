#!/usr/bin/env python3
"""Move code written for the old Expr (which dereferenced to Node) to `node()`.

usage: migrate-expr.py <workspace> [extra cargo arguments, such as -p quod-sums]

It asks rustc where the old forms are and changes only those places: `match &**e` becomes `match e.node()`, and
`.clone()` of borrowed arguments or text becomes `.to_vec()` or `.to_string()`. Errors it does not know are printed;
fix them by hand. The usual one is `let mut v = a.clone()` on arguments, which needs `a.to_vec()`.
Commit first: files are changed in place. On the engine it rewrote 90 places and left 2.
"""
import json,re,subprocess,sys
root=sys.argv[1]; edits=0
BASE=r'((?:\w|::)+(?:\((?:[^()]|\([^()]*\))*\))?(?:\.\w+(?:\((?:[^()]|\([^()]*\))*\))?|\[[^\]]*\])*)'
for _ in range(15):
    p=subprocess.run(['cargo','check','--all-targets','--offline','--keep-going','--message-format=json',*sys.argv[2:]],cwd=root,capture_output=True,text=True)
    todo,rest={},[]
    for l in p.stdout.splitlines():
        try:m=json.loads(l).get('message')
        except ValueError:continue
        if not isinstance(m,dict) or m.get('level')!='error' or not m.get('spans'):continue
        s=next(x for x in m['spans'] if x['is_primary']);t=m['message'];lab=s.get('label') or ''
        k=(f"{root}/{s['file_name']}",s['line_start'],s['column_start']-1)
        if 'cannot be dereferenced' in t and 'Expr`' in t:todo[k]='deref'
        elif t=='mismatched types' and '&[Expr]' in lab and 'Vec<Expr>' in lab:todo[k]='vec'
        elif t=='mismatched types' and '&str' in lab and 'String' in lab:todo[k]='str'
        else:rest.append(m['rendered'])
    n=0
    for (f,line,c),kind in sorted(todo.items(),reverse=True):
        src=open(f).read().split('\n');l=src[line-1]
        if kind=='deref':
            q=len(l[:c]) # columns are characters
            i=q
            while i>0 and l[i-1] in '&*':i-=1
            if l[i:i+1]=='*' and '&' not in l[i:q]: z=re.sub(r'^\*+'+BASE,r'*\1.node()',l[i:],count=1)
            else: z=re.sub(r'^&?\*+'+BASE,r'\1.node()',l[i:],count=1)
            new=l[:i]+z
        else:new=l[:c]+l[c:].replace('.clone()','.to_vec()' if kind=='vec' else '.to_string()',1)
        if new!=l:src[line-1]=new;open(f,'w').write('\n'.join(src));n+=1
    edits+=n
    if not n:break
print(edits,'places rewritten;',len(set(rest))+len(todo),'left')
for r in sorted(set(rest)):print(r)
for t in todo:print(t)

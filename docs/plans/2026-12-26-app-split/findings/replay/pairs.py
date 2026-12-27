import subprocess,re,collections,itertools,os
R='C:/Development/kiln/.claude/worktrees/lane-e'
A=os.path.expanduser('~/AppData/Local/Temp/claude/s/635022674059/scratchpad/pairs05/attrs')
def g(*a):
    return subprocess.run(['git','-C',R,'-c','core.attributesFile='+A]+list(a),capture_output=True,text=True,encoding='utf-8',errors='replace').stdout
B,E='342b679','3696dbc'
br={n:set(g('rev-list',f'{B}..local/sp-{n:02d}').split()) for n in range(1,48)}
touch=collections.defaultdict(lambda:collections.defaultdict(set))
for c in g('rev-list','--no-merges',f'{B}..{E}').split():
    own=[n for n in br if c in br[n]]
    if not own: continue
    n=min(own,key=lambda n:(len(br[n]),n)); f=None
    for l in g('show','-U0','--format=',c).split('\n'):
        if l.startswith('+++ '): f=l[6:]
        m=re.match(r'@@ .*? @@ ?(.*)',l)
        if m and f and f.startswith('crates/app/src/') and f.endswith('.rs') and '/e2e' not in f and '/smoke' not in f:
            touch[f][n].add(m[1].strip()[:80])
sp=sorted({n for f in touch.values() for n in f})
def pairs(skip=()):
    s=collections.defaultdict(set)
    for f,t in touch.items():
        if f in skip: continue
        for p in itertools.combinations(sorted(t),2): s[p].add(f)
    return s
P=pairs(); tot=len(sp)*(len(sp)-1)//2
print('sub-plans touching app source',len(sp),'pairs',tot,'pairs sharing a file',len(P))
same=set()
byf=collections.defaultdict(lambda:[0,0])
for p,fs in P.items():
    for f in fs:
        byf[f][0]+=1
        if touch[f][p[0]]&touch[f][p[1]]: byf[f][1]+=1; same.add(p)
print('pairs sharing a function or item',len(same))
print('file | writers | pairs | pairs on the same item')
for f,(a,b) in sorted(byf.items(),key=lambda x:-x[1][0])[:16]: print(f[15:],len(touch[f]),a,b)
skip=[]
for _ in range(10):
    b=min((f for f in touch if f not in skip),key=lambda f:len(pairs(skip+[f])))
    skip.append(b); print('without',b[15:],'->',len(pairs(skip)))
pre='crates/app/src/'
six=[pre+x for x in ('app.rs','settings_view.rs','terminal_area.rs','cards_panel.rs','ticker.rs','sidebar.rs')]
print('--without six views',len(pairs(six)),'and cards_model',len(pairs(six+[pre+'cards_model.rs'])),'and phone/api',len(pairs(six+[pre+'cards_model.rs',pre+'phone/api.rs'])))
def items(noimp):
    s=set()
    for f,t in touch.items():
        for a,b in itertools.combinations(sorted(t),2):
            x=t[a]&t[b]
            if noimp: x={i for i in x if i}
            if x: s.add((a,b))
    return len(s)
print('--same item, file head left out',items(True))
c=collections.Counter()
for f in six+[pre+'cards_model.rs',pre+'phone/api.rs']:
    for i in {i for s in touch[f].values() for i in s}:
        n=sum(i in s for s in touch[f].values())
        if n>2: c[(f[15:],i or '(file head)')]=n
for k,n in c.most_common(22): print(n,*k)
import json,os
json.dump({f:{str(n):sorted(i) for n,i in t.items()} for f,t in touch.items()},open('C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/shared-items.json','w',encoding='utf8',newline='\n'),indent=0,sort_keys=True)

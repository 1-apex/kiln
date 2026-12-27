# Replay of replay.py's pair set with "features register themselves" (findings 08).
# Run: cd docs/plans/2026-12-26-app-split/findings/replay && python registration.py
import os,sys,subprocess,tempfile,collections,re,itertools
sys.dont_write_bytecode=True
HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE); os.chdir(HERE)
exec(open('replay.py').read().split('for split in')[0])
# hunks, attributed as pairs.py does (same range, branches, rust hunk headers)
W='C:/Development/kiln/.claude/worktrees/lane-e'
fd,A=tempfile.mkstemp(); os.write(fd,b'*.rs diff=rust\n'); os.close(fd)
def g(*a): return subprocess.run(['git','-C',W,'-c','core.attributesFile='+A]+list(a),capture_output=True,text=True,encoding='utf-8',errors='replace',check=True).stdout
br={n:set(g('rev-list',f'342b679..local/sp-{n:02d}').split()) for n in range(1,48)}
H=[]
for c in g('rev-list','--no-merges','342b679..3696dbc').split():
    own=[n for n in br if c in br[n]]
    if not own: continue
    sp=min(own,key=lambda n:(len(br[n]),n)); f=cur=None
    for l in g('show','-U0','--format=',c).split('\n'):
        if l.startswith('diff '): cur=None
        if l.startswith('+++ '): f=l[6:]; continue
        m=re.match(r'@@ .*? @@ ?(.*)',l)
        if m:
            cur=None
            if f and f.startswith(PRE) and f.endswith('.rs') and '/e2e' not in f and '/smoke' not in f:
                i=m[1].strip()[:80]; cur=[]; H.append((f[len(PRE):-3],str(sp),nm(i) if i else '',cur))
        elif cur is not None and l[:1] in '+-' and not l.startswith('---'): cur.append(l)
os.remove(A)
want={(f[len(PRE):-3],sp,nm(i) if i else '') for f,v in D.items() for sp,x in v.items() for i in x}
assert {h[:3] for h in H}==want, 'hunks differ from shared-items.json'
# main struct, new, render, dispatchers: the RULE's own set, plus the window host's render
CORE={'app':'AppView new render','settings_view':'SettingsView new render','terminal_area':'TerminalArea new render',
 'cards_panel':'CardsPanel new render handle','ticker':'Ticker new render','sidebar':'TicketsSidebar new render',
 'phone/api':'sections post get handle'}
HOST={'terminal_window':'render'}
# lists a feature appends to
LISTS={'terminal_area':'AreaEvent','cards_panel':'CardCmd bind_keys','sidebar':'bind_keys','todo_panel':'bind_keys',
 'terminal_area/keymap':'bind_keys default_chord','assets':'macro_rules! icon {','settings_view/registry':'every_key_of_settings_has_one_row',
 'ticker_model':'TickerAction build','top_bar':'TopItem'}
def inset(S,k,n):
    v=S.get(k,'')
    return n==v if '!' in v else n in v.split()
def imp(body):
    br=0
    for l in body:
        s=l[1:].strip()
        if not s or s.startswith(('//','#[cfg','#[path')): continue
        if br: br+=s.count('{')-s.count('}'); continue
        if re.match(r'(pub(\([^)]*\))? )?(use|mod) ',s): br=s.count('{')-s.count('}'); continue
        if re.match(r'^[\w:]+(::\{)?[\w: ,{}*]*[,;}]?$',s): continue
        return False
    return True
onlyimp={}
for f,sp,i,b in H:
    if not i: onlyimp[(f,sp)]=onlyimp.get((f,sp),True) and imp(b)
# head: 'keep' = keep top-of-file hunks, 'imp' = drop use/mod-only ones, 'all' = drop every header-less hunk (the rule's way)
def reg(split,head,sets=(CORE,HOST,LISTS),rule=False,drop=()):
    t=collections.defaultdict(lambda:collections.defaultdict(set))
    for f,v in D.items():
        k=f[len(PRE):-3]
        for sp,items in v.items():
            for i in items:
                n=nm(i) if i else ''
                if not i:
                    if head=='all' or (head=='imp' and onlyimp[(k,sp)]): continue
                elif any(inset(S,k,n) for S in sets): continue
                if (k,sp,n) in drop: continue
                g=which(k,n) if split and k in M and i else k
                t[g][sp].add(n)
    s=collections.defaultdict(set)
    for g,w in t.items():
        for p in itertools.combinations(sorted(w),2): s[p].add(g)
    return s
# JUDGED, by reading the hunks: (file, sub-plan, items) that change existing shared behaviour or a signature.
# Every other unit that decides a removed pair was judged "a feature adds, edits or removes its own entry".
NOT="""terminal_area 16 TerminalArea new
terminal_area 20 TerminalArea new
terminal_area 33 new
settings_view/registry 35 every_key_of_settings_has_one_row
app 23 AppView new render
ticker 26 Ticker new render
ticker 43 new
phone/api 3 sections
phone/api 6 sections
phone/api 7 sections
phone/api 40 sections"""
KEPT={(l.split()[0],l.split()[1],n) for l in NOT.split('\n') for n in l.split()[2:]}
def n(split,head,sets=(CORE,HOST,LISTS),drop=()): return len(reg(split,head,sets,drop=drop))
def corrected(split,head,sets=(CORE,HOST,LISTS)):
    # remove the same units as the raw run, but put the NOT units back
    keep=D
    s=collections.defaultdict(set); t=collections.defaultdict(lambda:collections.defaultdict(set))
    for f,v in D.items():
        k=f[len(PRE):-3]
        for sp,items in v.items():
            for i in items:
                m=nm(i) if i else ''
                if not i:
                    if head=='all' or (head=='imp' and onlyimp[(k,sp)]): continue
                elif (k,sp,m) not in KEPT and any(inset(S,k,m) for S in sets): continue
                t[which(k,m) if split and k in M and i else k][sp].add(m)
    for x,w in t.items():
        for p in itertools.combinations(sorted(w),2): s[p].add(x)
    return s
base=[len(run(a,b)[1]) for a,b in ((0,0),(1,0),(0,1),(1,1))]
print('COUNTED as is %d, split %d, rule %d, rule+split %d'%tuple(base))
print('%-22s %-10s %-10s %s'%('variant (raw COUNTED / corrected JUDGED)','head-kept','use/mod-gone','headerless-gone'))
for name,sp in (('registration',0),('registration + split',1)):
    print('%-40s'%name,'   '.join('%d/%d'%(n(sp,h),len(corrected(sp,h))) for h in ('keep','imp','all')))
print('rule set only, headerless gone (must equal rule):',n(0,'all',(CORE,)),n(1,'all',(CORE,)))
print('registration without host render:',[n(0,h,(CORE,LISTS)) for h in ('keep','imp','all')])
print('registration without lists:',[n(0,h,(CORE,HOST)) for h in ('keep','imp','all')])
rule=set(run(0,1)[1])
for h in ('keep','all'):
    b=set(reg(0,h)); print('head',h,'pairs only rule removes',len(b-rule),'; only registration removes',len(rule-b))
one=n(0,'all',(CORE,))
for k,v in list(LISTS.items())+list(HOST.items()):
    x=one-n(0,'all',(CORE,{k:v}))
    if x: print('  adding',k,v,'to the rule set saves',x)
for h in ('keep','all'):
    none=set(reg(0,h,())); raw=none-set(reg(0,h)); cor=none-set(corrected(0,h))
    print('head',h,': pairs registration removes, raw',len(raw),'; still removed after judging',len(cor&raw))
print('corrected (JUDGED) rule, rule+split:',len(corrected(0,'all',(CORE,))),len(corrected(1,'all',(CORE,))))
if '--list' in sys.argv:
    for sets in (CORE,HOST,LISTS):
        for k,v in sets.items():
            names={'ICONS'} if '!' in v else set(v.split())
            L=open(W+'/'+PRE+k+'.rs',encoding='utf-8').read().split('\n')
            for i,l in enumerate(L,1):
                m=re.match(r'\s{0,4}(?:pub(?:\([^)]*\))? )?(?:fn|struct|enum|const) (\w+)',l)
                if m and m[1] in names: print(f'{k}.rs:{i} {m[1]}',end='; ')
            print()

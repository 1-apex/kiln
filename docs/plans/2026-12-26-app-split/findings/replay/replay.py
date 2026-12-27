from split import *
D=json.load(open('C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/shared-items.json'))
PRE='crates/app/src/'
STRUCT={'app':'AppView','settings_view':'SettingsView','terminal_area':'TerminalArea','cards_panel':'CardsPanel','ticker':'Ticker','sidebar':'TicketsSidebar'}
DISP={'cards_panel':{'handle'},'phone/api':{'sections','post','get','handle'}}
def run(split,excl,drop=()):
    t=collections.defaultdict(lambda:collections.defaultdict(set)); miss=set()
    for f,v in D.items():
        k=f[len(PRE):-3]
        for sp,items in v.items():
            for i in items:
                n=nm(i) if i else ''
                if excl and (not i or (k in M and (n in {STRUCT.get(k),'new','render'} and STRUCT.get(k) or n in DISP.get(k,())))): continue
                if k in drop: continue
                g=k
                if split and k in M and i: g=which(k,n)
                if k in M and i and g==k and n not in {x for x,_,_ in leaves(k)[1]}: miss.add((k,n))
                t[g][sp].add(n)
    s=collections.defaultdict(set); same=set()
    for g,w in t.items():
        for a,b in itertools.combinations(sorted(w),2):
            s[(a,b)].add(g)
            if w[a]&w[b]-{''}: same.add((a,b))
    return t,s,same,miss
import functools
leaves=functools.lru_cache(None)(leaves)
for split in (0,1):
  for ex in (0,1):
    t,s,same,miss=run(split,ex)
    print('split',split,'excl',ex,'pairs',len(s),'same item',len(same))
    if split:
        c=collections.Counter(g for fs in s.values() for g in fs)
        only=collections.Counter(next(iter(fs)) for fs in s.values() if len(fs)==1)
        for g,n in c.most_common(22):
            it=collections.Counter(i or 'HEAD' for sp,x in t[g].items() for i in x)
            print('  ',g,'writers',len(t[g]),'pairs',n,'only-here',only[g],[x for x in it.most_common(4) if x[1]>1])
    if split and ex: print('unmatched',sorted(miss))

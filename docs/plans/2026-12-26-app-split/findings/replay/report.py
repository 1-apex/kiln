exec(open('replay.py').read().split('for split in')[0])
P=lambda s:len(s)
def line(ex,split,drop=()):
    r=run(split,ex,drop); return len(r[1])
print('pairs sharing an app file          today  after')
print('(a) as is                           %5d  %5d'%(line(0,0),line(0,1)))
print('(b) no small places, no imports     %5d  %5d'%(line(1,0),line(1,1)))
print('(a) cards_model files not app files %5s  %5d'%('-',line(0,1,('cards_model',))))
print('(b) cards_model files not app files %5s  %5d'%('-',line(1,1,('cards_model',))))
print('all eight files ignored             %5d'%line(0,0,tuple(M)))
print('same function or item               %5d  %5d'%(len(run(0,0)[2]),len(run(1,0)[2])))
full=dict(M)
for k in full:
    M.clear(); M[k]=full[k]
    print('split only %-13s (a) %d (b) %d'%(k,line(0,1),line(1,1)))
M.clear(); M.update(full)
t,s,same,miss=run(1,1)
c=collections.Counter(g for fs in s.values() for g in fs)
print('(b) after split, files with most pairs:',', '.join(f'{g} {n}' for g,n in c.most_common(9)))

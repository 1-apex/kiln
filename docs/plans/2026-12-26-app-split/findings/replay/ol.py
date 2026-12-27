import re,sys
R='C:/Development/kiln/.claude/worktrees/lane-e/crates/app/src/'
P=re.compile(r'^( *)(?:pub(?:\([a-z]+\))? )?(?:async )?(?:const )?(fn|struct|enum|impl|mod|trait|const|static|type|actions!)\b(.*)')
def items(f):
    L=open(R+f+'.rs',encoding='utf-8').read().split('\n'); out=[]; skipto=-1
    for i,l in enumerate(L):
        m=P.match(l)
        if not m or len(m[1])>8: continue
        ind,k,rest=len(m[1]),m[2],m[3]
        if ind==8 : continue
        s=i
        while s>0 and re.match(r' *(///|#\[|//)',L[s-1]): s-=1
        e=i
        if not l.rstrip().endswith((';','{}')):
            while e<len(L)-1:
                e+=1
                if re.match(' '*ind+r'(\}|[\)\]];)',L[e]): break
        out.append((ind,l.strip(),s+1,e+1))
    return L,out
if __name__=='__main__':
    f=sys.argv[1]; L,o=items(f)
    for ind,l,s,e in o:
        if ind>0 and l.startswith(('const','#')) : continue
        n=re.sub(r'(?<!pub)\(.*','',l) if 'fn ' in l else l
        print(f"{'.' if ind else ''}{n[:62]} {s}-{e}")

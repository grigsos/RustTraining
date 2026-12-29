import re,glob,os,sys
B=sys.argv[1] if len(sys.argv)>1 else os.path.join(os.path.dirname(os.path.abspath(__file__)),'../python-book/src'); os.chdir(B)
def slug(h):
    h=re.sub(r'\[([^\]]*)\]\([^)]*\)',r'\1',h); h=re.sub(r'[`*]','',h).strip().lower()
    return re.sub(r'\s','-',''.join(c for c in h if c.isalnum() or c in ' -_'))
heads={}
for f in glob.glob('*.md'):
    s=re.sub(r'(?ms)^\s*```.*?^\s*```','',open(f).read()); heads[f]={slug(m) for m in re.findall(r'(?m)^#+ (.*)$',s)}
bad=0
for f in sorted(glob.glob('*.md')):
    s=re.sub(r'(?ms)^\s*```.*?^\s*```','',open(f).read())
    for t,a in re.findall(r'\]\(([\w.-]+\.md)?(#[^)]+)?\)',s):
        t=t or f
        if t not in heads: print('MISSING',f,t); bad+=1
        elif a and a[1:] not in heads[t]: print('ANCHOR',f,t+a); bad+=1
print('broken links:',bad); sys.exit(bad>0)

import sys,subprocess
def tlv(b,i):
    l=b[i+1]; h=2
    if l&0x80:
        n=l&0x7f; l=int.from_bytes(b[i+2:i+2+n],'big'); h=2+n
    return i+h, i+h+l
def parts(path):
    d=subprocess.check_output(['openssl','x509','-in',path,'-outform','DER'])
    s,_=tlv(d,0); s,e=tlv(d,s)            # tbsCertificate
    f=[]; i=s
    while i<e:
        a,z=tlv(d,i); f.append((a,z,d[i])); i=z
    if f[0][2]==0xa0: f=f[1:]
    subj=d[f[4][0]:f[4][1]]; spki=d[f[5][0]:f[5][1]]
    return subj,spki
old,new,binp=sys.argv[1:4]
b=open(binp,'rb').read()
for o,n in zip(parts(old),parts(new)):
    assert len(o)==len(n),(len(o),len(n)); c=b.count(o); assert c>=1,c
    b=b.replace(o,n); print('replaced',len(o),'x',c)
open(binp,'wb').write(b)

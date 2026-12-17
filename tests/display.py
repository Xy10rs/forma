"""Isolated single-client Wayland test fixture. No input devices."""
import socket,os,struct,sys,subprocess,time,zlib,binascii
a,b=socket.socketpair()
p=subprocess.Popen(sys.argv[1:],pass_fds=[b.fileno()],env=dict(os.environ,WAYLAND_SOCKET=str(b.fileno()),GDK_BACKEND='wayland',GSK_RENDERER='cairo',GTK_A11Y='none'))
b.close()
def u(i):return struct.pack('I',i&0xffffffff)
def string(s):
 x=s.encode()+b'\0'
 return u(len(x))+x+b'\0'*(-len(x)%4)
def send(i,op,*args):
 x=b''.join(u(j) if isinstance(j,int) else string(j) for j in args)
 a.sendmsg([u(i)+u((8+len(x))*65536+op)+x])
def png(w,h,stride,data):
 def chunk(t,v):return struct.pack('>I',len(v))+t+v+struct.pack('>I',binascii.crc32(t+v))
 raw=bytearray()
 for y in range(h):
  row=data[y*stride:y*stride+w*4]
  rgb=bytearray(w*3)
  for j in range(3):rgb[j::3]=row[2-j::4]
  raw+=b'\0'+rgb
 open(f'frame-{w}.png','wb').write(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw,1))+chunk(b'IEND',b''))
objects={1:'display'}
globals_=['wl_compositor','wl_shm','xdg_wm_base','wl_output','wl_subcompositor','wl_data_device_manager','wl_seat']
fds=[];pools={};buffers={};attached={};xdg={};tops={};buf=b''
while True:
 data,anc,*_=a.recvmsg(65536,4096)
 if not data:break
 for _,_,v in anc:fds.extend(struct.unpack('I'*(len(v)//4),v))
 buf+=data
 while len(buf)>=8:
  i,op,n=struct.unpack('IHH',buf[:8])
  if len(buf)<n:break
  v=struct.unpack('I'*((n-8)//4),buf[8:n]);buf=buf[n:]
  t=objects.get(i)
  if t=='display' and op==1:
   objects[v[0]]='registry'
   for j,name in enumerate(globals_):send(v[0],0,j+1,name,[4,1,1,2,1,3,5][j])
  elif t=='display' or (t=='surface' and op==3):
   send(v[0],0,int(time.monotonic()*1000));send(1,1,v[0])
  elif t=='registry':
   k=v[-1];objects[k]=globals_[v[0]-1]
   if v[0]==7:send(k,0,0);send(k,1,'test')
   if v[0]==2:send(k,0,0);send(k,0,1)
   if v[0]==4:send(k,0,0,0,340,220,0,'Test','Virtual',0);send(k,1,3,1600,1000,60000);send(k,3,1);send(k,2)
  elif t=='wl_compositor':objects[v[0]]='surface' if op==0 else 'region'
  elif t=='xdg_wm_base' and op==2:xdg[v[1]]=v[0];objects[v[0]]='xdg'
  elif t=='xdg' and op==1:tops[i]=v[0]
  elif t=='wl_shm':objects[v[0]]='pool';pools[v[0]]=fds.pop(0)
  elif t=='pool' and op==0:buffers[v[0]]=(pools[i],*v[1:5])
  elif t=='surface' and op==1:attached[i]=v[0]
  elif t=='surface' and op==6:
   x=xdg.get(i)
   if x in tops:send(tops.pop(x),0,0,0,0);send(x,0,42)
   k=attached.pop(i,0)
   if k:
    fd,off,w,h,stride=buffers[k]
    png(w,h,stride,os.pread(fd,h*stride,off));send(k,0)
sys.exit(p.wait())

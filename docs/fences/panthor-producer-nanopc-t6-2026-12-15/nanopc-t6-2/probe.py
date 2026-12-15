# Read-only DRM probe for the panthor render node (python3 ctypes, run via stdin; nothing stored on the board).
# GET_VERSION, GET_CAP(SYNCOBJ, SYNCOBJ_TIMELINE), one syncobj create -> export sync_file -> close -> destroy.
import os, fcntl, ctypes, struct, glob, errno
def IOWR(nr, size): return (3 << 30) | (size << 16) | (ord('d') << 8) | nr
node = None
for n in sorted(glob.glob('/dev/dri/renderD*')):
    node = n
print('node', node)
fd = os.open(node, os.O_RDWR)
nm = ctypes.create_string_buffer(64); dt = ctypes.create_string_buffer(64); ds = ctypes.create_string_buffer(128)
v = struct.pack('iiiiQQQQQQ', 0,0,0,0, 64, ctypes.addressof(nm), 64, ctypes.addressof(dt), 128, ctypes.addressof(ds))
buf = bytearray(v)
fcntl.ioctl(fd, IOWR(0x00, 64), buf)
maj, mi, pl, _, l1, _, l2, _, l3, _ = struct.unpack('iiiiQQQQQQ', bytes(buf))
print('GET_VERSION', nm.value.decode(), '%d.%d.%d' % (maj, mi, pl), 'date', dt.value.decode(), 'desc', ds.value.decode())
for name, cap in (('DRM_CAP_SYNCOBJ', 0x13), ('DRM_CAP_SYNCOBJ_TIMELINE', 0x14)):
    b = bytearray(struct.pack('QQ', cap, 0))
    try:
        fcntl.ioctl(fd, IOWR(0x0c, 16), b); print(name, struct.unpack('QQ', bytes(b))[1])
    except OSError as e: print(name, 'error', errno.errorcode[e.errno])
b = bytearray(struct.pack('II', 0, 0))
try:
    fcntl.ioctl(fd, IOWR(0xBF, 8), b); h = struct.unpack('II', bytes(b))[0]; print('SYNCOBJ_CREATE ok (unsignaled, never submitted)')
except OSError as e:
    print('SYNCOBJ_CREATE error', errno.errorcode[e.errno]); h = None
if h:
    b = bytearray(struct.pack('IIiIQ', h, 1, -1, 0, 0))
    try:
        fcntl.ioctl(fd, IOWR(0xC1, 24), b); sfd = struct.unpack('IIiIQ', bytes(b))[2]
        print('HANDLE_TO_FD EXPORT_SYNC_FILE ok'); os.close(sfd)
    except OSError as e: print('HANDLE_TO_FD EXPORT_SYNC_FILE error', errno.errorcode[e.errno])
    fcntl.ioctl(fd, IOWR(0xC0, 8), bytearray(struct.pack('II', h, 0))); print('SYNCOBJ_DESTROY ok')
os.close(fd)

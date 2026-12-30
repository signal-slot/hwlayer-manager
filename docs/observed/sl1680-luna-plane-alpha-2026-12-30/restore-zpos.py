"""Put back one recorded plane property: plane 32 (id 34, zpos) = 2.

Session tool, run once on the board after the runs. m2scene had left the
value at 1. DRM_IOCTL_MODE_OBJ_SETPROPERTY; needs DRM master, which the open
gets when nobody holds it. Stops nothing.
"""
import fcntl, os, struct
PLANE, PROP, VALUE = 32, 34, 2
fd = os.open("/dev/dri/card0", os.O_RDWR | os.O_CLOEXEC)
fcntl.ioctl(fd, 0xC01864BA, struct.pack("=QIIII", VALUE, PROP, PLANE, 0xEEEEEEEE, 0))
print(f"RESTORED plane={PLANE} prop={PROP} (zpos) value={VALUE}")
os.close(fd)

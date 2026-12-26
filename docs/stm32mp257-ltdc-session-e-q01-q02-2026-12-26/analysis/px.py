import sys, os, importlib.util
spec = importlib.util.spec_from_file_location("cc", os.path.join(sys.argv[1], "camera-check.py"))
cc = importlib.util.module_from_spec(spec); spec.loader.exec_module(cc)
img = cc.load_image(sys.argv[2]); X=int(sys.argv[3]); Y=int(sys.argv[4])
for y in range(Y-4, Y+5):
    print(y, " ".join("%02x%02x%02x" % img.px(x, y) for x in range(X-3, X+6)))

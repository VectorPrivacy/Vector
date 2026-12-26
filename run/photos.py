"""Ten generated 12 MP photos as JPEG XL, as detailed as a phone camera's."""
import os, subprocess, numpy as np
from PIL import Image

os.makedirs("photos", exist_ok=True)
W, H = 4000, 3000

def layer(rng, cells):
    small = rng.integers(0, 256, (H // cells + 2, W // cells + 2, 3), dtype=np.uint8)
    return np.asarray(Image.fromarray(small).resize((W, H), Image.BICUBIC), dtype=np.uint16)

for i in range(10):
    rng = np.random.default_rng(i)
    px = layer(rng, 900) * 5 + layer(rng, 160) * 2 + layer(rng, 24) + rng.integers(0, 40, (H, W, 1), dtype=np.uint16)
    Image.fromarray(np.minimum(px // 8, 255).astype(np.uint8)).save("photos/t.png", compress_level=1)
    subprocess.run(["cjxl", "photos/t.png", f"photos/p{i}.jxl", "-d", "1", "-e", "5", "--quiet"], check=True)
os.remove("photos/t.png")

# Small files that unpack into huge pictures, one per format.
big = Image.new("RGB", (11000, 11000), (70, 120, 200))
big.save("photos/h0.png")
big.save("photos/h1.jpg", quality=80)
big.save("photos/h2.webp", quality=50)
big.convert("P").save("photos/h3.gif")
big.convert("RGBA").save("photos/h4.png")
subprocess.run(["cjxl", "photos/h0.png", "photos/h5.jxl", "-d", "1", "-e", "3", "--quiet"], check=True)

# Originals from a 48 MP camera.
for i, ext in enumerate(("jxl", "webp", "jpg")):
    small = np.random.default_rng(90 + i).integers(0, 256, (300, 400, 3), dtype=np.uint8)
    img = Image.fromarray(small).resize((8000, 6000), Image.BICUBIC)
    if ext == "jxl":
        img.save("photos/t.png", compress_level=1)
        subprocess.run(["cjxl", "photos/t.png", "photos/b0.jxl", "-d", "1", "-e", "4", "--quiet"], check=True)
        os.remove("photos/t.png")
    else:
        img.save(f"photos/b{i}.{ext}", quality=85)

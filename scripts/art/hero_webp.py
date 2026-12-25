"""python scripts/art/hero_webp.py <folder of hero.py>  (needs pillow and numpy)"""
import sys, glob
import numpy as np
from PIL import Image, ImageFilter
def fade(image, share=.05):
    """The shadows on the floor end softly, so that the picture has no visible border on the page."""
    a = np.asarray(image.convert('RGBA')).astype(np.uint8).copy(); h, w = a.shape[:2]; n = int(w * share)
    x = np.minimum(1, np.minimum(np.arange(w), np.arange(w)[::-1]) / n); y = np.minimum(1, np.minimum(np.arange(h), np.arange(h)[::-1]) / n)
    a[..., 3] = (a[..., 3] * (y[:, None] * x[None, :])).astype(np.uint8); return a
folder = sys.argv[1]
Image.fromarray(fade(Image.open(folder + '/still.png'))).save('art/hero-still.webp', quality=86, method=6, alpha_quality=90)
# The animation is flattened onto the table colour (--table of styles.css): a moving alpha channel would be five times the size.
# Only the constant fade at the border stays transparent.
frames, last, edge = [], None, None
for name in sorted(glob.glob(folder + '/a[0-9]*.png')):
    image = Image.open(name).convert('RGBA'); table = Image.new('RGBA', image.size, '#1f4ab3')
    if edge is None: edge = Image.fromarray(fade(table)[..., 3])
    table.alpha_composite(image); frame = np.asarray(table.convert('RGB'))
    if last is not None:
        # Render noise is not motion: an area that hardly changed keeps its old pixels, which also keeps the file small.
        change = np.minimum(255, np.abs(frame.astype(np.int16) - last).max(axis=2) * 8).astype(np.uint8)
        change = np.asarray(Image.fromarray(change).filter(ImageFilter.BoxBlur(4)).filter(ImageFilter.MaxFilter(9)))
        frame = np.where((change < 16)[..., None], last, frame)
    last = frame; picture = Image.fromarray(frame); picture.putalpha(edge); frames.append(picture)
frames[0].save('art/hero-move.webp', save_all=True, append_images=frames[1:], duration=[700] + [42] * (len(frames) - 2) + [1000], loop=1, quality=86, alpha_quality=100, method=4, kmin=100, kmax=200)

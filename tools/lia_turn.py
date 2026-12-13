"""Lia's motion assets. Run only for artwork changes; the IDE needs none of these tools.

The locked portrait is recoverable with just Python + Pillow. Rebuilding motion
also needs NumPy, SciPy, PyAV and both user-supplied videos (verified by hash).
The indexed sheets are runtime-ready, without source paths, audio or video.
"""
import argparse
import base64
import hashlib
import io
import json
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / 'assets' / 'lia'
PICTURES = ROOT / 'docs' / 'pictures'
RECORD = ASSETS / 'character.json'


def digest(data):
    return hashlib.sha256(data).hexdigest()


def portrait(record):
    for name, layer in record['rasters'].items():
        data = base64.b64decode(layer['png_base64'], validate=True)
        raster = Image.open(io.BytesIO(data))
        if (digest(raster.tobytes()) != layer['sha256_pixels']
                or list(raster.size) != layer['size'] or raster.mode != layer['mode']):
            raise ValueError(f'Invalid raster: {name}')
        if name == 'approved_rgb':
            original = raster
    source = record['source']
    if digest(original.tobytes()) != source['sha256_rgb']:
        raise ValueError('Mismatched approved artwork')
    comparison = ROOT / source['comparison']
    if comparison.exists():
        tile = Image.open(comparison).convert('RGB').crop(source['crop_ltrb_exclusive'])
        if original.tobytes() != tile.tobytes():
            raise ValueError('Reference tile differs from the locked portrait')
    return original


def studio_palette(colors):
    # Reserve 0 for transparency. Duplicating ink there would make it vanish.
    values = [255, 0, 255]
    for role in colors.values():
        for hex_code in role:
            values.extend(bytes.fromhex(hex_code))
    if len(values) > 768:
        raise ValueError('Too many colours for the atlas')
    palette = Image.new('P', (1, 1))
    palette.putpalette(values)
    return palette


def matte(rgb):
    import numpy as np
    from scipy import ndimage as ndi

    # Warm skin and hair, dark clothing and outlines. The reflection on
    # the ground is a much cooler grey. Include disconnected limbs where
    # the animation briefly opens a slit at the waist.
    r, g, b = rgb.astype(np.int16).transpose(2, 0, 1)
    warm = (r > g+11) & (r > b+13)
    dark = (r < 148) & (g < 146) & (b < 165)
    mask = warm | dark
    labels, _ = ndi.label(mask, np.ones((3, 3), dtype=bool))
    sizes = np.bincount(labels.ravel())
    sizes[0] = 0
    mask = sizes[labels] > 72
    mask = ndi.minimum_filter(ndi.maximum_filter(mask, 3), 3)

    # Distinguish bright iris highlights, the crab, sailor piping and white
    # sparkles from genuine holes between locks, fingers, shoes and sleeves.
    cavities, _ = ndi.label(~mask)
    areas = np.bincount(cavities.ravel())
    cool = (b > r+4) & (b < r+68) & (r > 138) & (r < 231)
    sky = np.bincount(cavities.ravel(), weights=cool.ravel(), minlength=len(areas))
    fill = (areas < 32) | (sky < areas*.4)
    fill[0] = False
    fill[cavities[0, :]] = False
    fill[cavities[-1, :]] = False
    fill[cavities[:, 0]] = False
    fill[cavities[:, -1]] = False
    return mask | fill[cavities]


def sprite(rgb, size, palette):
    import numpy as np
    from scipy import ndimage as ndi

    mask = matte(rgb)
    layer = Image.fromarray(rgb)
    layer.putalpha(Image.fromarray(mask))
    # Resize with premultiplied alpha: no pale sky fringe on the dark IDE.
    layer = layer.resize(size, Image.Resampling.LANCZOS)
    alpha = np.asarray(layer.getchannel('A'))
    solid = alpha >= 123
    outline = solid & ~ndi.binary_erosion(solid, border_value=1)
    color = layer.convert('RGB').filter(ImageFilter.UnsharpMask(1.2, 122, 3))
    rgb = np.array(color)
    rgb[outline & (alpha < 201)] = [21, 23, 45]
    rgb[outline & (rgb[:, :, 2] > 151)] = [38, 22, 37]
    pixel = Image.fromarray(rgb).quantize(palette=palette, dither=Image.Dither.NONE)
    pixel.paste(0, mask=Image.fromarray(~solid))
    pixel.info['transparency'] = 0
    return pixel



def make_sheet(record, name, source):
    import av

    motion = record['motion']
    spec = motion['sheets'][name]
    if digest(source.read_bytes()) != spec['sha256_video']:
        raise ValueError(f'Wrong {name} reference. Expected {spec["source"]}')
    cols = motion['columns']
    w, h = spec['tile']
    left, top, right, bottom = spec['crop']
    palette = studio_palette(motion['colors'])
    sheet = Image.new('P', (cols*w, math.ceil(spec['frames']/cols)*h))
    sheet.putpalette(palette.getpalette())
    sheet.info['transparency'] = 0
    count = 0
    with av.open(str(source)) as movie:
        video = movie.streams.video[0]
        if [video.width,video.height] != spec['canvas'] or video.average_rate != motion['fps']:
            raise ValueError('Reference video geometry or rate changed')
        for index, frame in enumerate(movie.decode(video)):
            rgb = frame.to_ndarray(format='rgb24')[top:bottom, left:right]
            tile = sprite(rgb, (w,h), palette)
            sheet.paste(tile, (w*(index%cols), h*(index//cols)))
            count += 1
    if count != spec['frames']:
        raise ValueError(f'Incomplete animation: {count} of {spec["frames"]}')
    # A take is not shown as it is: `lia_trace.py` makes the sheets the build packs from it.
    (ASSETS / 'source').mkdir(exist_ok=True)
    sheet.save(ASSETS / 'source' / spec['file'], bits=8, transparency=0, compress_level=7)
    return sheet


def tile_at(sheet, spec, index):
    w, h = spec['tile']
    cols = sheet.width//w
    x, y = (index%cols)*w, (index//cols)*h
    return sheet.crop((x, y, x+w, y+h))


def preview(record, sheets):
    motion = record['motion']
    palette = studio_palette(motion['colors'])
    colors = [code for ramp in motion['colors'].values() for code in ramp]

    def ink(code):
        return 1+colors.index(code)

    # Phase-align the two performances at the marked poses in the turn.
    # The IDE instead plays each original take at its native cadence.
    keys = [(0, 0, 10), (17, 18, 23)]
    for a,b in zip(motion['sheets']['close']['turn'], motion['sheets']['body']['turn']):
        keys.append((a, a, b))
    keys.extend([(145,149,100),(151,156,105),(152,157,135),
                 (184,180,167),(203,195,186),(231,222,224)])
    frames = []
    for t in range(0, 232, 2):
        j = next(i for i in range(1,len(keys)) if t <= keys[i][0])
        a,b = keys[j-1], keys[j]
        fraction = (t-a[0])/(b[0]-a[0])
        pose = [round(a[i]+fraction*(b[i]-a[i])) for i in (1,2)]
        canvas = Image.new('P', (844,480), ink('d3e1ec'))
        canvas.putpalette(palette.getpalette())
        draw = ImageDraw.Draw(canvas)
        draw.rectangle((544,0,843,479), fill=ink('e4edf7'))
        draw.line((543,0,543,479), fill=ink('ffffff'), width=2)
        for i,(x,y) in enumerate([(52,107),(106,61),(453,154),(485,328),(34,276),
                                  (375,37),(585,120),(799,88),(797,314),(594,367)]):
            r = int(6+3*math.sin(i*1.6+t*.105))
            draw.line((x-r,y,x+r,y), ink('ffffff'), 2)
            draw.line((x,y-r,x,y+r), ink('ffffff'), 2)
            draw.rectangle((x-2,y-2,x+2,y+2),fill=ink('ffffff'))
        draw.ellipse((618,442,769,457),fill=ink('c2d8ed'))
        for name, number, point, size in [('close',pose[0],(0,0),(544,480)),
                                           ('body',pose[1],(544,15),(300,450))]:
            tile = tile_at(sheets[name], motion['sheets'][name], number)
            tile = tile.resize(size, Image.Resampling.NEAREST)
            canvas.paste(tile, point, tile.point([0]+[255]*255, mode='L'))
        frames.append(canvas)
    durations = [80 if n%3 != 2 else 90 for n in range(len(frames))]
    durations[-1] = 740
    frames[0].save(PICTURES / 'lia-spin.gif', save_all=True, append_images=frames[1:],
                   duration=durations, loop=0, disposal=1, optimize=False)

"""Generate a batch of sprites with PixelLab's pixen model from one spec file, skipping ones already made.

python3 tools/art/batch.py art/pixellab/hearthvale/spec.json
Spec: {"style": "...", "items": {"name": [width, height, "description", {"view", "seed", "style": key}], ...}}
Outputs <name>.png next to the spec. Token from PIXELLAB_TOKEN.
"""
import base64, json, os, sys
from concurrent.futures import ThreadPoolExecutor
from pixellab import call

PALETTE = os.path.join(os.path.dirname(__file__), "..", "..", "art", "palette", "palette32.png")

def one(folder, spec, name, w, h, desc, opts=None):
    opts = opts or {}
    style = spec[opts.get("style", "style")]
    out = os.path.join(folder, name + ".png")
    if os.path.exists(out):
        return name, "kept"
    body = {"description": desc + " " + style, "image_size": {"width": w, "height": h}, "no_background": True,
            "view": opts.get("view", "low top-down"), "direction": "south", "outline": "single color outline", "detail": "low detail",
            "seed": opts.get("seed", 5)}
    endpoint = "/create-image-pixen"
    if min(w, h) < 32 and w != h:  # pixen needs square canvases below 32 px; bitforge doesn't
        endpoint = "/create-image-bitforge"
        body.update(shading="basic shading", negative_description="background, ground, shadow, noise",
                    color_image={"type": "base64", "format": "png",
                                 "base64": base64.b64encode(open(PALETTE, "rb").read()).decode()})
    res = call(endpoint, body)
    open(out, "wb").write(base64.b64decode(res["image"]["base64"].split(",")[-1]))
    return name, res.get("usage")

if __name__ == "__main__":
    spec_path = sys.argv[1]
    spec = json.load(open(spec_path))
    folder = os.path.dirname(os.path.abspath(spec_path))
    with ThreadPoolExecutor(int(os.environ.get("JOBS", "1"))) as pool:
        for name, usage in pool.map(lambda kv: one(folder, spec, kv[0], *kv[1]), spec["items"].items()):
            print(name, usage)

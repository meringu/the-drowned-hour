"""Make characters with PixelLab's v3 character model (from a description, 8 directions).

python3 tools/art/characters.py art/pixellab/hearthvale/characters.json
Spec: {"style": "...", "size": 32, "items": {"name": "description", ...}}
Writes <name>_<direction>.png into a `characters` folder next to the spec; skips names already made.
"""
import json, os, sys, time, urllib.request
from pixellab import API, token, call

def get(path):
    req = urllib.request.Request(API + path, headers={"Authorization": "Bearer " + token()})
    try:
        return json.load(urllib.request.urlopen(req, timeout=60))
    except urllib.error.HTTPError as e:
        if e.code == 423:
            return {"status": "processing"}
        raise

def download(url, path):
    req = urllib.request.Request(url, headers={"User-Agent": "curl/8"})
    open(path, "wb").write(urllib.request.urlopen(req, timeout=60).read())

if __name__ == "__main__":
    spec_path = sys.argv[1]
    spec = json.load(open(spec_path))
    out = os.path.join(os.path.dirname(os.path.abspath(spec_path)), "characters")
    os.makedirs(out, exist_ok=True)
    for name, desc in spec["items"].items():
        if os.path.exists(os.path.join(out, f"{name}_south.png")):
            continue
        s = spec.get("size", 32)
        res = call("/create-character-v3", {"description": desc + " " + spec["style"],
                                            "image_size": {"width": s, "height": s}, "view": "low top-down",
                                            "outline": "single color black outline", "detail": "low detail",
                                            "seed": spec.get("seed", 5)})
        cid = res["character_id"]
        for _ in range(60):
            time.sleep(6)
            g = get(f"/characters/{cid}")
            if g.get("status") == "completed":
                break
        for d, url in g["rotation_urls"].items():
            if url:
                download(url, os.path.join(out, f"{name}_{d}.png"))
        print(name, res.get("usage"))

"""Has PixelLab redraw the pictures that are laid out in code (buildings.py, props.py, build.py), which fix each one's size, doors,
windows and front view: python3 tools/art/redraw.py. Skips the ones already in art/pixellab/redrawn (delete one to have it drawn again), then run make.py.

art/pixellab/redrawn/spec.json has what each one shows. About 3 US cents a picture. Token from PIXELLAB_TOKEN; JOBS=5 for several at once."""
import base64, io, json, os, sys, time, urllib.request
from concurrent.futures import ThreadPoolExecutor
from PIL import Image
import build
from common import ROOT, T
from pixellab import API, call, token

RAW = os.path.join(ROOT, "art", "pixellab", "redrawn")
MARGIN = 4


def padded(im):
    """On a canvas PixelLab takes: some room all round, at least 32 px, sides a multiple of 4."""
    w, h = (max(32, -(-(side + 2 * MARGIN) // 4) * 4) for side in im.size)
    out = Image.new("RGBA", (w, h))
    out.alpha_composite(im, (MARGIN, MARGIN))
    return out


def picture(answer):
    """The first picture in a job's answer."""
    if isinstance(answer, dict) and "base64" in answer:
        return Image.open(io.BytesIO(base64.b64decode(answer["base64"].split(",")[-1]))).convert("RGBA")
    parts = answer.values() if isinstance(answer, dict) else answer if isinstance(answer, list) else []
    return next((p for p in map(picture, parts) if p), None)


def redraw(layout, description, seed):
    data = io.BytesIO()
    padded(layout).save(data, "PNG")
    job = call("/edit-image-pro-flash", {"image": {"type": "base64", "format": "png", "base64": base64.b64encode(data.getvalue()).decode()},
                                         "description": description, "no_background": True, "seed": seed})["background_job_id"]
    for _ in range(100):
        time.sleep(3)
        req = urllib.request.Request(f"{API}/background-jobs/{job}", headers={"Authorization": "Bearer " + token()})
        state = json.load(urllib.request.urlopen(req))
        if state["status"] == "completed":
            return picture(state["last_response"]).crop((MARGIN, MARGIN, MARGIN + layout.width, MARGIN + layout.height))
        if state["status"] == "failed":
            break
    sys.exit(f"no picture: {description[:60]}")


def main():
    build.main(redrawn=False)
    spec = json.load(open(os.path.join(RAW, "spec.json")))

    def one(item):
        name, what = item
        what, seed = what if isinstance(what, list) else (what, 5)
        out = os.path.join(RAW, name + ".png")
        if not os.path.exists(out):
            os.makedirs(os.path.dirname(out), exist_ok=True)
            redraw(T(name + ".png"), f"{spec['style']} It is {what}. {spec['look']}", seed).save(out)
            print(name, flush=True)
    with ThreadPoolExecutor(int(os.environ.get("JOBS", "1"))) as pool:
        list(pool.map(one, spec["items"].items()))


if __name__ == "__main__":
    main()

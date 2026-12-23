"""Minimal PixelLab client. Token from PIXELLAB_TOKEN.

python3 pixellab.py <out.png> <json request file>
Images in the request may be given as {"path": "file.png"}; they are sent as base64.
"""
import base64, json, os, sys, urllib.request

API = "https://api.pixellab.ai/v2"

def b64(path):
    return {"type": "base64", "base64": base64.b64encode(open(path, "rb").read()).decode(), "format": "png"}

def expand(v, base):
    if isinstance(v, dict):
        if set(v) == {"path"}:
            return b64(os.path.join(base, v["path"]))
        return {k: expand(x, base) for k, x in v.items()}
    if isinstance(v, list):
        return [expand(x, base) for x in v]
    return v

def token():
    return os.environ["PIXELLAB_TOKEN"]

def call(endpoint, body):
    req = urllib.request.Request(API + endpoint, data=json.dumps(body).encode(), method="POST",
                                 headers={"Authorization": "Bearer " + token(),
                                          "Content-Type": "application/json"})
    for attempt in range(20):
        try:
            return json.load(urllib.request.urlopen(req, timeout=300))
        except urllib.error.HTTPError as e:
            if e.code == 429 and attempt < 19:  # too many jobs at once: wait and retry
                import time
                time.sleep(10)
                continue
            sys.exit(f"{e.code}: {e.read().decode()[:500]}")

if __name__ == "__main__":
    out, reqfile = sys.argv[1], sys.argv[2]
    spec = json.load(open(reqfile))
    endpoint = spec.pop("endpoint")
    res = call(endpoint, expand(spec, os.path.dirname(os.path.abspath(reqfile))))
    data = res["image"]["base64"].split(",")[-1]
    open(out, "wb").write(base64.b64decode(data))
    print(out, res.get("usage"))

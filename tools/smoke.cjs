// The browser smoke test: opens the built game at saved moments, one or more on every map, and takes a screenshot of each with
// the phone sideways and upright, before and after the moment's "do" (talk to someone, look at something, open the notebook,
// roll an ending). It fails on a crash, a page error, a missing file, or a view that doesn't fill the window. It is for looks:
// the story itself is played in `cargo test`.
//
//   trunk build --release
//   node tools/smoke.cjs [dist] [out-dir]
//
//   ONLY=square,surgery   just these moments
//   WORKERS=3             how many browsers at once
//
// The page is opened with #test: the game then writes its state to local storage and takes orders from it (src/debug.rs).
const { chromium } = require("playwright");
const http = require("http");
const fs = require("fs");
const path = require("path");

const dist = path.resolve(process.argv[2] || path.join(__dirname, "../dist"));
const out = process.argv[3] || "/tmp/drowned-smoke";
fs.mkdirSync(out, { recursive: true });

const facts = [...fs.readFileSync(path.join(__dirname, "../src/story/facts.rs"), "utf8").matchAll(/^ {4}f\("(\w+)"/gm)].map((m) => m[1]);

// where, when, in which kind of hour; `shots` are taps into the talk to stop and look at, `keys` are pressed after the "do"
const moments = [
  { name: "title", title: true },
  { name: "opening", first: true, now: 2, map: "square", opening: true },
  { name: "first-flood", first: true, now: 5, map: "inn", flags: ["asked"], do: "talk:nell", shots: [2, 3, 4, 5, 6, 7, 8] },
  { name: "square", map: "square", now: 3, do: "talk:wren" },
  { name: "square-along", map: "square", now: 9, flags: ["along", "trust"], do: "door:mill_road" },
  { name: "lane", map: "lane", now: 10, do: "talk:wren_lane" },
  { name: "inn", map: "inn", now: 4, do: "talk:nell" },
  { name: "inn-late", map: "inn", now: 32, do: "talk:crake_inn" },
  { name: "post", map: "post", now: 8, do: "talk:ivy" },
  { name: "police", map: "police", now: 3, do: "look:note" },
  { name: "tower", map: "tower", now: 5, do: "talk:tamblin_ladder" },
  { name: "surgery", map: "surgery", now: 36, do: "talk:doctor" },
  { name: "bedroom", map: "bedroom", now: 20, do: "talk:pearl" },
  { name: "yard", map: "yard", now: 8, do: "look:office_window" },
  { name: "office", map: "office", now: 5, do: "talk:crake" },
  { name: "office-robbed", map: "office", now: 20, do: "look:safe" },
  { name: "bank", map: "bank", now: 12, do: "talk:sedge" },
  { name: "foot", map: "foot", now: 14, flags: ["fitted", "handle"], do: "door:gallery" },
  { name: "cottage", map: "cottage", now: 46, do: "talk:fenn_cottage" },
  { name: "gallery", map: "gallery", now: 33, flags: ["fitted", "handle", "unlocked", "confessed"], do: "look:lever" },
  { name: "top", map: "top", now: 15, do: "talk:fenn" },
  { name: "notebook", map: "square", now: 3, do: "book", keys: ["Space", "ArrowRight", "ArrowRight", "ArrowRight", "ArrowRight", "Space", "Space"] },
  { name: "end-midnight", map: "gallery", now: 38, do: "end:midnight" },
  { name: "end-hour", map: "gallery", now: 38, do: "end:hour" },
  { name: "end-quarter", map: "gallery", now: 38, do: "end:quarter" },
];

const spawn = (m) => JSON.parse(fs.readFileSync(path.join(__dirname, `../assets/maps/${m.map}.json`))).spawn;
const saved = (m) => JSON.stringify({
  version: 1,
  story: {
    map: m.map, position: spawn(m), hour: m.opening ? 1 : m.first ? 0 : 6, now: m.now, flags: m.opening ? [] : ["up", ...(m.flags || [])], ever: m.first ? [] : ["crossed"],
    facts: m.first ? [] : facts, fresh: [], heard: [], hints: {},
  },
});

const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".png": "image/png",
  ".json": "application/json", ".wav": "audio/wav", ".webmanifest": "application/manifest+json" };
const missing = new Set();
const base = "/the-drowned-hour/";  // where GitHub Pages serves it: paths must not start at the root
const server = http.createServer((req, res) => {
  let p = decodeURIComponent(req.url.split("?")[0]);
  if (p === "/favicon.ico") { res.writeHead(204); return res.end(); }  // asked for by the browser, not the page
  const f = path.join(dist, p.startsWith(base) ? p.slice(base.length) || "index.html" : "/nowhere");
  if (!f.startsWith(dist) || !fs.existsSync(f)) { missing.add(p); res.writeHead(404); return res.end(); }
  res.writeHead(200, { "Content-Type": types[path.extname(f)] || "application/octet-stream" });
  fs.createReadStream(f).pipe(res);
});

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const sideways = { width: 844, height: 390 };
const upright = { width: 390, height: 844 };

async function look(browser, m, port) {
  const t = Date.now();
  const context = await browser.newContext({ viewport: sideways, deviceScaleFactor: 1.5, hasTouch: true, serviceWorkers: "block" });
  await context.addInitScript(() => { delete ResizeObserverEntry.prototype.devicePixelContentBoxSize; });
  const page = await context.newPage();
  const errors = [];  // a panic stops the wasm, so the game would only look frozen
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (c) => { if (c.type() === "error") errors.push(c.text()); });
  const state = async () => JSON.parse((await page.evaluate(() => localStorage.getItem("the-drowned-hour/test"))) || "null");
  const until = async (what, test, seconds = 40) => {
    for (let i = 0; i < seconds * 10; i++) {
      const s = await state();
      if (s && test(s)) return s;
      if (errors.length) break;
      await sleep(100);
    }
    await page.screenshot({ path: `${out}/stuck-${m.name}.png` });
    throw new Error(`${m.name}: waiting for ${what}: ${JSON.stringify(await state())} ${errors.join("; ").slice(0, 600)}`);
  };
  const key = async (k) => { await page.keyboard.down(k); await sleep(90); await page.keyboard.up(k); await sleep(150); };
  const both = async (name) => {
    for (const [label, size] of [["upright", upright], ["sideways", sideways]]) {
      await page.setViewportSize(size);
      await until(`the view to fill ${label}`, ({ rect: [x0, y0, x1, y1] }) => x1 - x0 >= size.width * 0.95 && y1 - y0 >= size.height * 0.95 && x1 <= size.width + 1 && y1 <= size.height + 1);
      await sleep(400);
      await page.screenshot({ path: `${out}/${name}-${label}.png` });
    }
  };
  const url = `http://localhost:${port}${base}`;
  await page.goto(`${url}manifest.webmanifest`);
  if (!m.title) await page.evaluate((s) => localStorage.setItem("the-drowned-hour/slot0", s), saved(m));
  await page.goto(`${url}#test`);
  await until("the title", (s) => s.mode === "Title", 90);
  if (m.title) {
    await sleep(6000);
    await both(m.name);
  } else if (m.opening) {
    for (let i = 0; i < 200 && (await state()).mode === "Title"; i++) await key("Enter");
    await until("the bus", (s) => s.mode === "Talk");
    await sleep(800);
    await both(m.name);
  } else {
    for (let i = 0; i < 200 && (await state()).mode === "Title"; i++) await key("Enter");
    for (let i = 0; i < 100 && (await state()).mode === "Talk"; i++) await key((await state()).choice ? "Digit1" : "Space");
    let s = await until("walking about", (s) => s.mode === "Explore");
    if (s.map !== m.map) throw new Error(`${m.name}: loaded on ${s.map}`);
    await sleep(500);
    await both(m.name);
    await page.evaluate((o) => localStorage.setItem("the-drowned-hour/do", o), m.do);
    s = await until(m.do, (s) => s.mode !== "Explore");
    await sleep(700);
    await both(`${m.name}-do`);
    for (let tap = 1; s.mode === "Talk" && tap <= Math.max(3, ...(m.shots || [])); tap++) {
      if ((await state()).mode !== "Talk" || (await state()).choice) break;
      await key("Space"); await key("Space");
      await sleep(300);
      if ((m.shots || []).includes(tap)) await page.screenshot({ path: `${out}/${m.name}-tap${tap}.png` });
    }
    if (s.mode === "Talk" && !m.shots) await both(`${m.name}-then`);
    for (const [i, k] of (m.keys || []).entries()) { await key(k); await sleep(200); await both(`${m.name}-key${i}`); }
    if (s.mode === "Credits") { await key("Space"); await sleep(600); await both(`${m.name}-over`);
      for (let i = 0; i < 20 && (await state()).mode === "Credits"; i++) await key("Space");
      await until("the title again", (s) => s.mode === "Title");
      for (let i = 0; i < 20 && (await state()).mode === "Title"; i++) await key("Enter");  // Continue
      s = await until("the bus after the end", (s) => s.mode === "Talk");
      if (s.map !== "square") throw new Error(`${m.name}: Continue starts in ${s.map}`);
      await sleep(600); await both(`${m.name}-continue`);
    }
  }
  if (errors.length) throw new Error(`${m.name}: ${errors.join("; ")}`);
  console.log(`${m.name}: ${((Date.now() - t) / 1000).toFixed(0)} s`);
  await context.close();
}

(async () => {
  await new Promise((r) => server.listen(0, r));
  const only = process.env.ONLY && process.env.ONLY.split(",");
  const queue = moments.filter((m) => !only || only.includes(m.name));
  const failed = [];
  await Promise.all([...Array(Number(process.env.WORKERS || 3))].map(async () => {
    const browser = await chromium.launch();
    for (let m; (m = queue.shift()); ) await look(browser, m, server.address().port).catch((e) => { failed.push(e.message); console.error(e.message); });
    await browser.close();
  }));
  server.close();
  if (missing.size) failed.push(`missing: ${[...missing].join(" ")}`);
  console.log(failed.length ? `FAILED: ${failed.join("\n")}` : `smoke: ok; screenshots in ${out}`);
  process.exit(failed.length ? 1 : 0);
})();

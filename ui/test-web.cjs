// Run against the packaged files using fresh, isolated browser profiles.
const assert = require("node:assert/strict");
const http = require("node:http");
const fs = require("node:fs");
const path = require("node:path");
const { before, after, test } = require("node:test");
const playwright = require("./build/browser/node_modules/playwright");

const site = path.join(__dirname, "build/web");
const files = new Set(fs.readdirSync(site));
const types = {
    ".html": "text/html",
    ".js": "text/javascript",
    ".wasm": "application/wasm",
    ".ttf": "font/ttf",
};
const server = http.createServer((request, response) => {
    const name = request.url === "/" ? "index.html" : request.url.slice(1);
    if (!files.has(name)) return response.writeHead(404).end();
    response.setHeader("Content-Type", types[path.extname(name)] || "text/plain");
    fs.createReadStream(path.join(site, name)).pipe(response);
});
before(() => new Promise((resolve) => server.listen(0, "127.0.0.1", resolve)));
after(() => server.close());

const browsers = process.argv.slice(2);
for (const name of browsers.length ? browsers : ["chromium"]) {
    test(name + " keyboard", { timeout: 90000 }, async (t) => {
        const browser = await playwright[name].launch();
        t.after(() => browser.close());
        const page = await browser.newPage({ viewport: { width: 390, height: 844 }, hasTouch: true });
        const errors = [];
        page.on("pageerror", (error) => errors.push(error.message));
        page.setDefaultTimeout(15000);
        await page.goto("http://127.0.0.1:" + server.address().port);
        const ready = () => page.getByText("On-device typing").waitFor();
        await ready();
        const pad = page.locator("#pad");
        const canvas = page.locator("canvas");
        const nextFrame = () =>
            page.evaluate(
                () =>
                    new Promise((resolve) =>
                        requestAnimationFrame(() => requestAnimationFrame(() => resolve())),
                    ),
            );
        async function tap(x, y) {
            const r = await canvas.boundingBox();
            await page.touchscreen.tap(r.x + (x * r.width) / 540, r.y + (y * r.height) / 270);
            await nextFrame();
        }
        assert.equal(
            await page.evaluate(async () => (await document.fonts.load("28px NoorSymbols")).length),
            1,
        );

        // A synthetic clock makes the same gesture independent of runner speed.
        const word = await page.evaluate(async () => {
            const { KeyboardView } = await import("./noortype.js");
            const keyboard = new KeyboardView("");
            let time = 1;
            keyboard.frame(time);
            const points = [
                [318, 135],
                [135, 81],
                [480, 135],
                [480, 135],
                [459, 81],
            ];
            keyboard.pointer(1, 0, ...points[0], time);
            for (let i = 1; i < points.length; ++i) {
                const [a, b] = points[i - 1],
                    [x, y] = points[i];
                for (let n = 1; n <= 8; ++n) {
                    time += 0.012;
                    keyboard.pointer(1, 1, a + ((x - a) * n) / 8, b + ((y - b) * n) / 8, time);
                    keyboard.frame(time);
                }
            }
            keyboard.pointer(1, 2, ...points.at(-1), time + 0.01);
            const result = JSON.parse(keyboard.frame(time + 0.4)).before;
            keyboard.free();
            return result;
        });
        assert.equal(word, "Hello");

        // Replace one surrogate pair with the touch keyboard, then undo and redo.
        await pad.fill("one 😀 three");
        await pad.evaluate((e) => e.setSelectionRange(4, 6));
        await nextFrame();
        await tap(493, 25);
        await tap(318, 135);
        assert.equal(await pad.inputValue(), "one h three");
        await tap(28, 25);
        await tap(91, 154);
        await tap(74, 80);
        assert.equal(await pad.inputValue(), "one 😀 three");
        await tap(182, 80);
        assert.equal(await pad.inputValue(), "one h three");
        await tap(338, 80);
        assert.deepEqual(await pad.evaluate((e) => [e.selectionStart, e.selectionEnd]), [0, 11]);

        // A theme survives reload. The draft and selection do not.
        await tap(500, 25);
        await tap(25, 25);
        await tap(268, 91);
        await tap(45, 91);
        await tap(502, 25);
        await page.reload();
        await ready();
        assert.equal(await pad.inputValue(), "");
        assert(await page.locator("body.light").count());
        // Use the empty-bar palette shortcut, edit a theme and import its download.
        await tap(113, 25);
        await tap(55, 185);
        await tap(337, 186);
        await tap(470, 67);
        await tap(29, 20);
        const exported = page.waitForEvent("download");
        await tap(204, 134);
        const file = await exported;
        const data = await fs.promises.readFile(await file.path());
        assert.match(data.toString(), /^NoorType theme/);
        await tap(31, 25);
        const picker = page.waitForEvent("filechooser");
        await tap(163, 185);
        await (
            await picker
        ).setFiles({ name: file.suggestedFilename(), mimeType: "text/plain", buffer: data });
        await page.waitForFunction(
            () => JSON.parse(localStorage.getItem("noortype.settings")).themes.own.length === 2,
        );
        await page.reload();
        await ready();
        await page.setViewportSize({ width: 760, height: 380 });
        await nextFrame();
        await tap(318, 135);
        assert.equal((await pad.inputValue()).toLowerCase(), "h");
        assert.deepEqual(errors, []);
    });
}

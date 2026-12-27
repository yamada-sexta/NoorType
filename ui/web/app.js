import init, { KeyboardView } from "./noortype.js";

const canvas = document.querySelector("canvas"), ctx = canvas.getContext("2d");
const pad = document.querySelector("#pad"), status = document.querySelector("#status");
const key = "noortype.settings";
let saved = "";
try { saved = localStorage.getItem(key) || ""; } catch {}
await init();
const app = new KeyboardView(saved);
const systemTheme = matchMedia("(prefers-color-scheme: dark)");
systemTheme.addEventListener("change", schedule);
let haptics = false, pending = false, lastText = "", lastCaret = 0, privateMode = false;
const time = () => (performance.timeOrigin + performance.now()) / 1000;
const persist = () => {
    const state = app.save();
    if (state) {
        try { localStorage.setItem(key, state); }
        catch { status.textContent = "Settings could not be saved"; }
    }
};
function schedule() {
    if (!pending) requestAnimationFrame(render);
    pending = true;
}
function sync() {
    const caret = pad.selectionStart;
    if (lastText === pad.value && lastCaret === caret) return;
    lastText = pad.value;
    lastCaret = caret;
    app.context(lastText.slice(0, caret), lastText.slice(caret));
    schedule();
}
async function copy() {
    try {
        await navigator.clipboard.writeText(pad.value);
        status.textContent = "Text copied";
    } catch { status.textContent = "Clipboard unavailable"; }
}
function transfer(file) {
    if (file.export) {
        const text = app.export_file(file.kind);
        if (text == null) return;
        const a = document.createElement("a");
        a.download = {swipes:"misread-swipes.txt", theme:"noortype-theme.txt", words:"noortype-words.txt"}[file.kind];
        a.href = URL.createObjectURL(new Blob([text], {type:"text/plain;charset=utf-8"}));
        a.click();
        setTimeout(() => URL.revokeObjectURL(a.href), 30000);
        return;
    }
    const input = document.createElement("input");
    input.type = "file";
    input.accept = ".txt,.tsv,text/plain";
    input.onchange = async () => {
        const item = input.files[0];
        if (!item) return;
        try {
            if (item.size > 8388608) throw new Error();
            app.import_file(file.kind, await item.text());
        } catch { app.file_failed(); }
        schedule();
    };
    input.click();
}
function render() {
    pending = false;
    app.system_dark(systemTheme.matches);
    app.landscape(innerWidth > innerHeight);
    const f = JSON.parse(app.frame(time()));
    if (f.file) transfer(f.file);
    haptics = f.haptics;
    document.body.classList.toggle("light", !f.dark);
    if (privateMode !== f.private || !lastText) {
        status.textContent = f.private ? "Private mode" : "On-device typing";
        privateMode = f.private;
    }
    if (f.command === "copy") copy();
    if (f.command === "paste") {
        navigator.clipboard?.readText().then(text => { app.paste(text); schedule(); })
            .catch(() => status.textContent = "Clipboard unavailable");
    }
    const text = f.before + f.after;
    if (text !== lastText || lastCaret !== f.before.length) {
        lastText = text;
        lastCaret = f.before.length;
        if (pad.value !== text) pad.value = text;
        pad.setSelectionRange(lastCaret, lastCaret);
        if (!f.after.length) pad.scrollTop = pad.scrollHeight;
    }
    canvas.style.setProperty("--scale", f.height);
    const box = canvas.getBoundingClientRect();
    const width = Math.round(box.width * devicePixelRatio), height = Math.round(box.height * devicePixelRatio);
    if (canvas.width !== width || canvas.height !== height) {
        canvas.width = width;
        canvas.height = height;
    }
    const sx = width/540, sy = height/270;
    ctx.setTransform(sx, 0, 0, sy, 0, 0);
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.lineCap = "round";
    const cssColor = rgba => 'rgba(' + [rgba&255,rgba>>8&255,rgba>>16&255,(rgba>>>24)/255].join(",") + ')';
    for (const command of f.draw) {
        const [kind, [x,y,a,b,c,rgba,last]] = Object.entries(command)[0];
        const color = cssColor(rgba);
        ctx.fillStyle = color;
        ctx.beginPath();
        if (kind === "Text") {
            ctx.font = '550 ' + a + 'px Quicksand, system-ui, sans-serif';
            ctx.setTransform(sy, 0, 0, sy, x*sx, y*sy);
            ctx.fillText(c, 0, 0, b*sx/sy);
            ctx.setTransform(sx, 0, 0, sy, 0, 0);
        } else if (kind === "Box" || kind === "Gradient") {
            if (kind === "Gradient") {
                const gradient = ctx.createLinearGradient(x,y,x,y+b);
                gradient.addColorStop(0,color);
                gradient.addColorStop(1,cssColor(last));
                ctx.fillStyle = gradient;
            }
            ctx.roundRect(x,y,a,b,c);
            ctx.fill();
        } else {
            ctx.strokeStyle = color;
            ctx.lineWidth = c;
            ctx.moveTo(x,y);
            ctx.lineTo(a,b);
            ctx.stroke();
        }
    }
    if (f.active) schedule();
    else persist();
}
for (const [phase,name] of ["pointerdown","pointermove","pointerup","pointercancel"].entries()) {
    canvas.addEventListener(name, e => {
        if (phase === 0) {
            if (e.button !== 0) return;
            e.preventDefault();
            if (haptics && e.pointerType === "touch") navigator.vibrate?.(8);
            canvas.setPointerCapture(e.pointerId);
            pad.focus({preventScroll:true});
            sync();
        } else if (!canvas.hasPointerCapture(e.pointerId)) return;
        const r = canvas.getBoundingClientRect();
        const samples = phase === 1 && e.getCoalescedEvents?.();
        for (const p of samples?.length ? samples : [e]) {
            app.pointer(e.pointerId, phase, (p.clientX-r.left)*540/r.width,
                (p.clientY-r.top)*270/r.height, (performance.timeOrigin+p.timeStamp)/1000);
        }
        schedule();
    });
}
canvas.oncontextmenu = e => e.preventDefault();
document.querySelector("#copy").onclick = copy;
document.querySelector("#clear").onclick = () => { pad.value = ""; sync(); pad.focus(); };
pad.oninput = pad.onkeyup = pad.onclick = sync;
window.addEventListener("blur", () => { app.cancel(); persist(); schedule(); });
window.addEventListener("pagehide", persist);
window.addEventListener("resize", schedule);
new ResizeObserver(schedule).observe(canvas);
document.fonts.load("550 26px Quicksand").then(schedule);
render();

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
let audio, strength = 0, sound = false, ticks = false;
const pressedAt = new Map();
function feedback(touch, tick) {
    if (strength && touch) navigator.vibrate?.(tick ? 4 : [0, 8, 5, 18][strength]);
    if (!sound || !window.AudioContext) return;
    audio ??= new AudioContext();
    const oscillator = audio.createOscillator(), gain = audio.createGain();
    const t = audio.currentTime;
    oscillator.frequency.value = tick ? 510 : 730;
    gain.gain.setValueAtTime(tick ? .015 : .055, t);
    gain.gain.exponentialRampToValueAtTime(.0001, t+.032);
    oscillator.connect(gain).connect(audio.destination);
    oscillator.start(t);
    oscillator.stop(t+.033);
}
let pending = false, lastText = "", lastCaret = 0, lastAnchor=0, privateMode = false;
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
    const backwards = pad.selectionDirection === "backward";
    const caret = backwards ? pad.selectionStart : pad.selectionEnd;
    const anchor = backwards ? pad.selectionEnd : pad.selectionStart;
    if (lastText === pad.value && lastCaret === caret && lastAnchor === anchor) return;
    lastAnchor = anchor;
    lastText = pad.value;
    lastCaret = caret;
    app.select(lastText.slice(0, caret), lastText.slice(caret), anchor);
    schedule();
}
async function copy(text = pad.value) {
    try {
        await navigator.clipboard.writeText(text);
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
    strength = f.haptics ? f.strength+1 : 0;
    sound = f.sound; ticks = f.ticks;
    document.body.classList.toggle("light", !f.dark);
    if (privateMode !== f.private || !lastText) {
        status.textContent = f.private ? "Private mode" : "On-device typing";
        privateMode = f.private;
    }
    if (f.command === "copy") copy(f.copy);
    if (f.command === "paste") {
        navigator.clipboard?.readText().then(text => { app.paste(text); schedule(); })
            .catch(() => status.textContent = "Clipboard unavailable");
    }
    const text = f.before + f.after;
    const anchor = f.anchor ?? f.before.length;
    if (text !== lastText || lastCaret !== f.before.length || lastAnchor !== anchor) {
        lastAnchor = anchor;
        lastText = text;
        lastCaret = f.before.length;
        if (pad.value !== text) pad.value = text;
        pad.setSelectionRange(Math.min(anchor,lastCaret),Math.max(anchor,lastCaret),anchor>lastCaret?"backward":"forward");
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
        const [kind, [x,y,a,b,c,rgba,last,points]] = Object.entries(command)[0];
        const color = cssColor(rgba);
        ctx.fillStyle = color;
        ctx.beginPath();
        if (kind === "Text" || kind === "Icon") {
            const unit = kind === "Icon" ? Math.min(sx,sy) : sy;
            ctx.font = kind === "Icon" ? a + "px NoorSymbols" : '550 ' + a + 'px ' + (f.round ? 'Quicksand, ' : '') + 'system-ui, sans-serif';
            ctx.setTransform(unit, 0, 0, unit, x*sx, y*sy);
            ctx.fillText(c, 0, 0, b*sx/unit);
            ctx.setTransform(sx, 0, 0, sy, 0, 0);
        } else if (kind === "Box" || kind === "Gradient" || kind === "Mesh") {
            if (last !== undefined && last !== rgba) {
                const gradient = ctx.createLinearGradient(x,y,x,y+b);
                gradient.addColorStop(0,color);
                gradient.addColorStop(1,cssColor(last));
                ctx.fillStyle = gradient;
            }
            if (points) {
                for (const [px,py] of points) ctx.lineTo(px,py);
                ctx.closePath();
            } else ctx.roundRect(x,y,a,b,c);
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
            pressedAt.set(e.pointerId, [e.clientX,e.clientY]);
            feedback(e.pointerType === "touch", false);
            canvas.setPointerCapture(e.pointerId);
            pad.focus({preventScroll:true});
            sync();
        } else if (!canvas.hasPointerCapture(e.pointerId)) return;
        const r = canvas.getBoundingClientRect();
        if (phase === 1 && ticks && pressedAt.has(e.pointerId)) {
            const [x,y] = pressedAt.get(e.pointerId);
            if (Math.hypot(e.clientX-x,e.clientY-y) > r.width/10) {
                feedback(e.pointerType === "touch", true);
                pressedAt.set(e.pointerId,[e.clientX,e.clientY]);
            }
        }
        if (phase >= 2) pressedAt.delete(e.pointerId);
        const samples = phase === 1 && e.getCoalescedEvents?.();
        for (const p of samples?.length ? samples : [e]) {
            app.pointer(e.pointerId, phase, (p.clientX-r.left)*540/r.width,
                (p.clientY-r.top)*270/r.height, (performance.timeOrigin+p.timeStamp)/1000);
        }
        schedule();
    });
}
canvas.oncontextmenu = e => e.preventDefault();
document.querySelector("#copy").onclick = () => copy();
document.querySelector("#clear").onclick = () => { pad.value = ""; sync(); pad.focus(); };
pad.onselect = pad.oninput = pad.onkeyup = pad.onclick = sync;
window.addEventListener("blur", () => { app.cancel(); persist(); schedule(); });
window.addEventListener("pagehide", persist);
window.addEventListener("resize", schedule);
new ResizeObserver(schedule).observe(canvas);
document.fonts.load("550 26px Quicksand").then(schedule);
document.fonts.load("28px NoorSymbols").then(schedule);
render();

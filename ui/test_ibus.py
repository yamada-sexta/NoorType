"""Synthetic IBus client. Run through test-ibus.sh, never on the host display."""

import ctypes as c
import os
from pathlib import Path
import subprocess
import time

import gi

gi.require_version("IBus", "1.0")
gi.require_version("Gdk", "3.0")
from gi.repository import IBus, GLib, Gdk  # noqa: E402


def spin(seconds):
    until = time.monotonic() + seconds
    while time.monotonic() < until:
        GLib.MainContext.default().iteration(False)
        time.sleep(0.005)


def main():
    x11 = c.CDLL("libX11.so.6")
    xtest = c.CDLL("libXtst.so.6")
    x11.XOpenDisplay.restype = c.c_void_p
    display = c.c_void_p(x11.XOpenDisplay(None))
    assert display

    def tap(x, y):
        xtest.XTestFakeMotionEvent(
            display, 0, 40 + round(x * 720 / 540), 280 + round(y * 360 / 270), 0
        )
        xtest.XTestFakeButtonEvent(display, 1, 1, 0)
        xtest.XTestFakeButtonEvent(display, 1, 0, 25)
        x11.XFlush(display)
        spin(0.6)

    IBus.init()
    bus = IBus.Bus()
    ctx = bus.create_input_context("noortype-test")
    ctx.set_capabilities(IBus.Capabilite.FOCUS | IBus.Capabilite.SURROUNDING_TEXT)
    ctx.focus_in()
    assert bus.set_global_engine("noortype")
    ctx.set_engine("noortype")
    commits = []
    erasures = []
    ctx.connect("commit-text", lambda _, t: commits.append(t.get_text()))
    ctx.connect(
        "delete-surrounding-text", lambda _, start, n: erasures.append((start, n))
    )
    spin(2)
    # Check the rendered pixels too. GTK can paint a blank surface over working keys.
    pix = Gdk.pixbuf_get_from_window(Gdk.get_default_root_window(), 40, 280, 720, 360)
    assert len(set(pix.get_pixels())) > 40
    tap(318, 135)
    assert commits == ["H"]
    ctx.set_surrounding_text(IBus.Text.new_from_string("H"), 1, 1)
    spin(0.2)
    tap(500, 190)
    assert erasures == [(-1, 1)]
    ctx.set_surrounding_text(IBus.Text.new_from_string(""), 0, 0)
    tap(318, 135)
    assert len(commits) == 2
    # Simulate moving the cursor into an unrelated part of the document.
    ctx.set_surrounding_text(IBus.Text.new_from_string("unrelated"), 3, 3)
    spin(0.2)
    tap(500, 190)
    assert erasures == [(-1, 1)]
    ctx.focus_out()
    spin(0.2)
    print("IBus rendering, commit, deletion and cursor guard passed")


if __name__ == "__main__":
    if not os.environ.get("NOORTYPE_TEST_PROFILE") or Path.home() != Path(
        os.environ["NOORTYPE_TEST_PROFILE"]
    ):
        raise SystemExit("Run ./test-ibus.sh in ui/")
    subprocess.run(
        ["ibus-daemon", "-dx", "--panel", "disable", "--config", "disable"], check=True
    )
    spin(1)
    with subprocess.Popen(["./ibus.py"]) as panel:
        try:
            spin(1)
            main()
        finally:
            panel.terminate()

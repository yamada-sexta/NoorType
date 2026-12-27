#!/usr/bin/python3
"""Register NoorType for this IBus session without changing the selected IME."""

import ctypes
import json
import os
from pathlib import Path
import subprocess
import sys

import cairo
import gi

gi.require_version("IBus", "1.0")
gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
gi.require_version("PangoCairo", "1.0")
from gi.repository import Gdk, GLib, Gtk, IBus, Pango, PangoCairo  # noqa: E402

BINARY = Path(__file__).parent / "noortype"
if not BINARY.is_file():
    BINARY = Path(__file__).parent / "target/debug/noortype"


def register_fonts():
    # Make the same subset available to Pango only inside the panel process.
    here = Path(__file__).resolve().parent
    if not (here / "symbols.ttf").exists():
        here = here.parent / "app/src/main/assets/font"
    config = ctypes.CDLL("libfontconfig.so.1")
    add_font = config.FcConfigAppFontAddFile
    add_font.argtypes = [ctypes.c_void_p, ctypes.c_char_p]
    for name in ("symbols.ttf", "quicksand.ttf"):
        if not add_font(None, os.fsencode(here / name)):
            sys.exit(f"Could not load {name}")


class Panel(Gtk.Window):
    def __init__(self, engine):
        super().__init__(type=Gtk.WindowType.POPUP)
        self.engine = engine
        self.set_title("NoorType™")
        self.set_accept_focus(False)
        self.set_keep_above(True)
        self.set_default_size(720, 360)
        self.add_events(
            Gdk.EventMask.TOUCH_MASK
            | Gdk.EventMask.BUTTON_PRESS_MASK
            | Gdk.EventMask.BUTTON_RELEASE_MASK
            | Gdk.EventMask.BUTTON1_MOTION_MASK
        )
        self.connect("event", self.pointer)
        self.connect("draw", self.paint)
        self.process = subprocess.Popen(
            [BINARY, "--ibus"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            encoding="utf-8",
        )
        self.commands = []
        self.before = self.after = ""
        self.timer = None
        self.contacts = {}
        self.scale = 1.0
        self.round = True

    def send(self, command):
        self.process.stdin.write(json.dumps(command) + "\n")
        self.process.stdin.flush()

    def stop(self):
        if self.timer:
            GLib.source_remove(self.timer)
            self.timer = None
        self.hide()
        self.contacts.clear()
        self.before = self.after = ""
        self.commands = []
        self.send("reset")

    def pointer(self, _, event):
        phases = {
            Gdk.EventType.BUTTON_PRESS: 0,
            Gdk.EventType.BUTTON_RELEASE: 2,
            Gdk.EventType.MOTION_NOTIFY: 1,
            Gdk.EventType.TOUCH_BEGIN: 0,
            Gdk.EventType.TOUCH_UPDATE: 1,
            Gdk.EventType.TOUCH_END: 2,
            Gdk.EventType.TOUCH_CANCEL: 3,
        }
        if event.type not in phases:
            return False
        phase = phases[event.type]
        sequence = event.get_event_sequence()
        if phase == 0:
            self.contacts[sequence] = max(self.contacts.values(), default=0) + 1
        if sequence not in self.contacts:
            return True
        w, h = self.get_size()
        self.send(
            {
                "pointer": [
                    self.contacts[sequence],
                    phase,
                    event.x * 540 / w,
                    event.y * 270 / h,
                ]
            }
        )
        if phase >= 2:
            del self.contacts[sequence]
        if not self.timer:
            self.tick()
        return True

    def tick(self):
        self.timer = None
        self.send("frame")
        line = self.process.stdout.readline()
        if not line:
            self.hide()
            return False
        frame = json.loads(line)
        if self.scale != frame["height"]:
            self.scale = frame["height"]
            self.engine.position_panel()
        self.round = frame["round"]
        self.commands = frame["draw"]
        self.queue_draw()
        left, right = frame["before"], frame["after"]
        if left != self.before and left + right == self.before + self.after:
            key = IBus.KEY_Left if len(left) < len(self.before) else IBus.KEY_Right
            for _ in range(abs(len(left) - len(self.before))):
                self.engine.forward_key_event(key, 0, 0)
        elif left != self.before:
            prefix = len(os.path.commonprefix([left, self.before]))
            count = len(self.before) - prefix
            if count and self.engine.surrounding:
                # A mouse click can move the cursor without a key event.
                # Only replace our suffix. Keep client text out of the helper.
                text, cursor, anchor = self.engine.get_surrounding_text()
                if cursor != anchor or not text.get_text()[:cursor].endswith(
                    self.before[prefix:]
                ):
                    self.engine.do_reset()
                    return False
                self.engine.delete_surrounding_text(-count, count)
            elif count:
                for _ in range(count):
                    self.forward_edit("edit0:15")
            if left[prefix:]:
                self.engine.commit_text(IBus.Text.new_from_string(left[prefix:]))
        self.before, self.after = left, right
        if frame["command"].startswith("edit"):
            self.forward_edit(frame["command"])
            self.before = self.after = ""
            self.send("edited")
            self.timer = GLib.timeout_add(16, self.tick)
            return False
        if frame["command"] == "copy":
            Gtk.Clipboard.get(Gdk.SELECTION_CLIPBOARD).set_text(left + right, -1)
        if frame["command"] == "paste":
            self.send(
                {
                    "paste": Gtk.Clipboard.get(Gdk.SELECTION_CLIPBOARD).wait_for_text()
                    or ""
                }
            )
        if frame["active"] or frame["command"] == "paste":
            self.timer = GLib.timeout_add(16, self.tick)
        return False

    def forward_edit(self, command):
        action = int(command[6:])
        keys = {
            0: IBus.KEY_Left,
            1: IBus.KEY_Up,
            2: IBus.KEY_Down,
            3: IBus.KEY_Right,
            4: IBus.KEY_c,
            6: IBus.KEY_Home,
            7: IBus.KEY_End,
            8: IBus.KEY_z,
            9: IBus.KEY_z,
            10: IBus.KEY_a,
            12: IBus.KEY_x,
            13: IBus.KEY_Left,
            14: IBus.KEY_Right,
            15: IBus.KEY_BackSpace,
        }
        if action not in keys:
            return
        mods = (
            IBus.ModifierType.CONTROL_MASK if action in (4, 8, 9, 10, 12, 13, 14) else 0
        )
        if action == 9 or command[4] == "1" and action in (0, 1, 2, 3, 6, 7, 13, 14):
            mods |= IBus.ModifierType.SHIFT_MASK
        self.engine.forward_key_event(keys[action], 0, mods)
        self.engine.forward_key_event(
            keys[action], 0, mods | IBus.ModifierType.RELEASE_MASK
        )

    def paint(self, widget, ctx):
        ctx.scale(
            widget.get_allocated_width() / 540, widget.get_allocated_height() / 270
        )
        ctx.set_line_cap(cairo.LINE_CAP_ROUND)
        layout = PangoCairo.create_layout(ctx)
        font = Pango.FontDescription("Quicksand" if self.round else "Sans")
        icons = Pango.FontDescription("NoorType Symbols")
        for cmd in self.commands:
            kind, (x, y, a, b, value, rgba, *rest) = next(iter(cmd.items()))
            ctx.set_source_rgba(*(c / 255 for c in rgba.to_bytes(4, "little")))
            if kind in ("Text", "Icon"):
                face = icons if kind == "Icon" else font
                face.set_absolute_size(a * Pango.SCALE)
                layout.set_font_description(face)
                layout.set_text(value, -1)
                w, h = layout.get_pixel_size()
                ctx.move_to(x - w / 2, y - h / 2)
                PangoCairo.show_layout(ctx, layout)
            elif kind in ("Box", "Gradient", "Mesh"):
                if rest and rest[0] != rgba:
                    gradient = cairo.LinearGradient(x, y, x, y + b)
                    for i, color in enumerate([rgba, rest[0]]):
                        gradient.add_color_stop_rgba(
                            i, *(c / 255 for c in color.to_bytes(4, "little"))
                        )
                    ctx.set_source(gradient)
                if kind == "Mesh":
                    ctx.new_sub_path()
                    for px, py in rest[1]:
                        ctx.line_to(px, py)
                    ctx.close_path()
                    ctx.fill()
                    continue
                r = min(value, a / 2, b / 2)
                ctx.new_sub_path()
                for i, (cx, cy) in enumerate(
                    (
                        (x + a - r, y + r),
                        (x + a - r, y + b - r),
                        (x + r, y + b - r),
                        (x + r, y + r),
                    )
                ):
                    ctx.arc(cx, cy, r, (i - 1) * 1.57079633, i * 1.57079633)
                ctx.close_path()
                ctx.fill()
            else:
                ctx.set_line_width(value)
                ctx.move_to(x, y)
                ctx.line_to(a, b)
                ctx.stroke()
        # The default Gtk.Window handler paints its background over this surface.
        return True


class Engine(IBus.Engine):
    def __init__(self, **kwargs):
        super().__init__(**kwargs)
        self.panel = Panel(self)
        self.focused = False
        self.sensitive = False
        self.surrounding = False

    def do_set_capabilities(self, caps):
        self.surrounding = bool(caps & IBus.Capabilite.SURROUNDING_TEXT)

    def do_set_content_type(self, purpose, hints):
        self.sensitive = purpose in (
            IBus.InputPurpose.PASSWORD,
            IBus.InputPurpose.PIN,
        ) or hints & (
            IBus.InputHints.PRIVATE
            | IBus.InputHints.HIDDEN_TEXT
            | IBus.InputHints.INHIBIT_OSK
        )
        if self.sensitive:
            self.panel.stop()
        elif self.focused:
            self.show_panel()

    def show_panel(self):
        if self.sensitive:
            return
        if self.surrounding:
            self.get_surrounding_text()
        self.position_panel()
        self.panel.show_all()
        if not self.panel.timer:
            self.panel.tick()

    def position_panel(self):
        monitor = self.panel.get_display().get_monitor(0).get_workarea()
        w = min(720, monitor.width)
        h = min(int(w * self.panel.scale / 2), int(monitor.height * 0.76))
        self.panel.resize(w, h)
        self.panel.move(
            monitor.x + (monitor.width - w) // 2, monitor.y + monitor.height - h
        )

    def do_focus_in(self):
        self.focused = True
        self.show_panel()

    def do_focus_out(self):
        self.focused = False
        self.panel.stop()

    def do_reset(self):
        self.panel.stop()
        if self.focused:
            self.show_panel()

    def do_process_key_event(self, keyval, keycode, state):
        if self.panel.before and not state & IBus.ModifierType.RELEASE_MASK:
            self.do_reset()
        return False

    def do_destroy(self):
        self.panel.stop()
        self.panel.process.stdin.close()
        self.panel.destroy()
        super().do_destroy()


def main():
    global BINARY
    if len(sys.argv) > 1:
        BINARY = Path(sys.argv[1]).resolve()
    if not BINARY.is_file():
        sys.exit("Build the desktop app first with cargo build")
    register_fonts()
    IBus.init()
    bus = IBus.Bus()
    if not bus.is_connected():
        sys.exit("IBus is not running")
    factory = IBus.Factory.new(bus.get_connection())
    factory.add_engine("noortype", Engine.__gtype__)
    component = IBus.Component.new(
        "org.freedesktop.IBus.NoorType",
        "NoorType™",
        "0.0.7",
        "GPL-3.0-or-later",
        "NoorType",
        "",
        "",
        "",
    )
    component.add_engine(
        IBus.EngineDesc.new(
            "noortype",
            "NoorType™",
            "Swipe keyboard",
            "en",
            "GPL-3.0-or-later",
            "NoorType",
            "",
            "default",
        )
    )
    if not bus.register_component(component):
        sys.exit("Could not register the IBus component")
    bus.connect("disconnected", lambda *_: Gtk.main_quit())
    Gtk.main()


if __name__ == "__main__":
    main()

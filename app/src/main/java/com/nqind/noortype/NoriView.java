package com.nqind.noortype;

import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.SharedPreferences;
import android.content.res.Configuration;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.LinearGradient;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.os.SystemClock;
import android.view.MotionEvent;
import android.view.View;
import android.view.inputmethod.InputConnection;
import android.view.KeyEvent;
import java.util.function.Supplier;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** Android hosts the canvas and text connection. Layout, gestures and controls belong to Nori. */
final class NoriView extends View {
    static { System.loadLibrary("noortype"); }
    static native String event(int view, int op, int id, float x, float y, double time, String left, String right);
    private static final int CREATE = 0, CLOSE = 1, FRAME = 2, CONTEXT = 3, SAVE = 4, PASTE = 5, CANCEL = 6;
    static final int SECURE = 1, PRIVATE = 2, ADDRESS = 4, NUMERIC = 8, LANDSCAPE = 16, CAP_SENTENCES = 64;
    static int night(Context context) {
        return (context.getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK)
                == Configuration.UI_MODE_NIGHT_YES ? 32 : 0;
    }
    private static int next;
    private final int handle = ++next;
    private final Supplier<InputConnection> editor;
    private final SharedPreferences prefs;
    private final android.graphics.Path mesh = new android.graphics.Path();
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final double epoch = (System.currentTimeMillis() - SystemClock.uptimeMillis()) / 1000.;
    private String before = "", after = "";
    private boolean ready, secure, ephemeral;
    private int feedbackMode = -1;
    private Feedback feedback;
    private float tickX, tickY;
    private final Typeface rounded, symbols;
    private float scale = 1;
    private int cursor;
    private boolean selected;
    private final Runnable enter;

    NoriView(Context context, Supplier<InputConnection> editor, Runnable enter) {
        super(context);
        this.editor = editor;
        this.enter = enter;
        prefs = context.getSharedPreferences("nori", Context.MODE_PRIVATE);
        symbols = Typeface.createFromAsset(context.getAssets(), "font/symbols.ttf");
        rounded = android.os.Build.VERSION.SDK_INT < 26
                ? Typeface.createFromAsset(context.getAssets(), "font/quicksand.ttf")
                : new Typeface.Builder(context.getAssets(), "font/quicksand.ttf").setFontVariationSettings("'wght' 550").build();
        paint.setTextAlign(Paint.Align.CENTER);
        paint.setStrokeCap(Paint.Cap.ROUND);
    }

    private String send(int op) {
        return event(handle, op, 0, 0, 0, epoch + SystemClock.uptimeMillis() / 1000., "", "");
    }

    void start(int flags, int position) {
        finish();
        secure = (flags & SECURE) != 0;
        ephemeral = (flags & (PRIVATE | SECURE)) != 0;
        cursor = position;
        if (getResources().getConfiguration().orientation == Configuration.ORIENTATION_LANDSCAPE)
            flags |= LANDSCAPE;
        event(handle, CREATE, flags | night(getContext()), 0, 0, epoch + SystemClock.uptimeMillis() / 1000., prefs.getString("state", ""), "");
        selected = false;
        ready = true;
        sync();
        invalidate();
    }

    private void save() {
        if (ephemeral) return;
        String state = send(SAVE);
        if (state != null) prefs.edit().putString("state", state).apply();
    }

    void finish() {
        if (!ready) return;
        save();
        send(CLOSE);
        ready = false;
        before = after = "";
    }

    @Override protected void onDetachedFromWindow() {
        finish();
        super.onDetachedFromWindow();
    }

    private static String string(CharSequence s) { return s == null ? "" : s.toString(); }

    private void sync() {
        if (secure) return;
        InputConnection ic = editor.get();
        if (ic == null) return;
        boolean selection = !android.text.TextUtils.isEmpty(ic.getSelectedText(0));
        if (selected != selection) {
            selected = selection;
            event(handle, 9, selected ? 1 : 0, 0, 0, 0, "", "");
        }
        String left = string(ic.getTextBeforeCursor(1024, 0)), right = string(ic.getTextAfterCursor(1024, 0));
        if (before.endsWith(left) && after.startsWith(right)
                && (left.length() == 1024 || left.equals(before)) && (right.length() == 1024 || right.equals(after))) return;
        before = left;
        after = right;
        event(handle, CONTEXT, 0, 0, 0, epoch + SystemClock.uptimeMillis() / 1000., before, after);
    }

    void selection(int position, int end) {
        if (!ready || position == cursor && (position != end) == selected) return;
        cursor = position;
        sync();
        invalidate();
    }

    private void edit(InputConnection ic, int action, boolean selecting) {
        int menu = 0;
        switch (action) {
            case 4: menu = android.R.id.copy; break;
            case 8: menu = android.R.id.undo; break;
            case 9: menu = android.R.id.redo; break;
            case 10: menu = android.R.id.selectAll; break;
            case 12: menu = android.R.id.cut; break;
        }
        if (menu != 0) {
            ic.performContextMenuAction(menu);
        } else {
            int[] keys = {KeyEvent.KEYCODE_DPAD_LEFT, KeyEvent.KEYCODE_DPAD_UP,
                    KeyEvent.KEYCODE_DPAD_DOWN, KeyEvent.KEYCODE_DPAD_RIGHT, 0, 0,
                    KeyEvent.KEYCODE_MOVE_HOME, KeyEvent.KEYCODE_MOVE_END, 0, 0, 0, 0, 0,
                    KeyEvent.KEYCODE_DPAD_LEFT, KeyEvent.KEYCODE_DPAD_RIGHT, KeyEvent.KEYCODE_DEL};
            if (action < 0 || action >= keys.length || keys[action] == 0) return;
            int meta = selecting && action != 15 ? KeyEvent.META_SHIFT_ON | KeyEvent.META_SHIFT_LEFT_ON : 0;
            if (action == 13 || action == 14) meta |= KeyEvent.META_CTRL_ON | KeyEvent.META_CTRL_LEFT_ON;
            long now = SystemClock.uptimeMillis();
            for (int phase : new int[]{KeyEvent.ACTION_DOWN, KeyEvent.ACTION_UP})
                ic.sendKeyEvent(new KeyEvent(now, now, phase, keys[action], 0, meta, android.view.KeyCharacterMap.VIRTUAL_KEYBOARD,
                        0, KeyEvent.FLAG_SOFT_KEYBOARD | KeyEvent.FLAG_KEEP_TOUCH_MODE));
        }
        post(() -> { if (ready) { sync(); invalidate(); } });
    }

    private void update(JSONObject frame) throws JSONException {
        InputConnection ic = editor.get();
        if (ic == null) return;
        String command = frame.getString("command");
        if (secure) {
            if (command.equals("back")) {
                ic.sendKeyEvent(new KeyEvent(KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_DEL));
                ic.sendKeyEvent(new KeyEvent(KeyEvent.ACTION_UP, KeyEvent.KEYCODE_DEL));
            } else if (command.equals("type\n")) enter.run();
            else if (command.startsWith("type")) ic.commitText(command.substring(4), 1);
            return;
        }
        if (command.startsWith("edit")) {
            edit(ic, Integer.parseInt(command.substring(6)), command.charAt(4) == '1');
            return;
        }
        if (command.equals("copy") || command.equals("paste")) {
            ClipboardManager clipboard = getContext().getSystemService(ClipboardManager.class);
            if (command.equals("copy")) clipboard.setPrimaryClip(ClipData.newPlainText("", before + after));
            else {
                ClipData clip = clipboard.getPrimaryClip();
                if (clip != null && clip.getItemCount() > 0) {
                    String text = string(clip.getItemAt(0).getText());
                    android.os.PersistableBundle extras = clip.getDescription().getExtras();
                    boolean sensitive = extras != null && extras.getBoolean("android.content.extra.IS_SENSITIVE");
                    event(handle, PASTE, sensitive ? 1 : 0, 0, 0, epoch + SystemClock.uptimeMillis() / 1000., text, "");
                    invalidate();
                }
            }
        }
        String left = frame.getString("before"), right = frame.getString("after");
        if (left.equals(before) && right.equals(after)) return;
        int delta = left.length() - before.length();
        if ((left + right).equals(before + after)) {
            if (cursor >= 0) {
                cursor += delta;
                before = left;
                after = right;
                ic.setSelection(cursor, cursor);
            }
            return;
        }
        if (left.equals(before + "\n") && right.equals(after)) {
            enter.run();
            sync();
            return;
        }
        int common = 0;
        while (common < before.length() && common < left.length() && before.charAt(common) == left.charAt(common)) ++common;
        if (common > 0 && Character.isHighSurrogate(before.charAt(common - 1))) --common;
        int erase = before.length() - common;
        // A different field or a host edit may have overtaken a queued frame.
        if (erase > 0 && !before.substring(common).equals(string(ic.getTextBeforeCursor(erase, 0)))) {
            sync();
            return;
        }
        String insert = left.substring(common);
        if (cursor >= 0) cursor += delta;
        before = left;
        after = right;
        ic.beginBatchEdit();
        try {
            if (erase > 0) ic.deleteSurroundingText(erase, 0);
            if (!insert.isEmpty()) ic.commitText(insert, 1);
        } finally { ic.endBatchEdit(); }
    }

    @Override protected void onMeasure(int width, int height) {
        int w = MeasureSpec.getSize(width);
        int screen = getResources().getDisplayMetrics().heightPixels;
        int wanted = (int)(Math.min(w * 0.61f, screen * 0.55f) * scale);
        setMeasuredDimension(w, resolveSize(Math.min((int)(screen * 0.72f), wanted), height));
    }

    private static int argb(int color) {
        return (color & 0xff00ff00) | ((color & 255) << 16) | ((color >> 16) & 255);
    }

    @Override protected void onDraw(Canvas canvas) {
        if (!ready) return;
        try {
            JSONObject frame = new JSONObject(send(FRAME));
            JSONObject file = frame.optJSONObject("file");
            if (file != null && !ephemeral) {
                save();
                NoriFiles.pick(getContext(), file.getString("kind"), file.getBoolean("export"));
            }
            Typeface letters = frame.getBoolean("round") ? rounded : Typeface.DEFAULT;
            int strength = frame.getBoolean("haptics") ? frame.getInt("strength") + 1 : 0;
            boolean sound = frame.getBoolean("sound"), ticks = frame.getBoolean("ticks");
            int mode = strength | (sound ? 4 : 0) | (ticks ? 8 : 0);
            if (feedbackMode != mode) {
                feedbackMode = mode;
                String[] effects = {"off", "system", "light", "strong"};
                feedback = new Feedback(getContext(), effects[strength], sound, ticks);
            }
            update(frame);
            float wanted = (float)frame.getDouble("height");
            if (scale != wanted) { scale = wanted; post(this::requestLayout); }
            float sx = getWidth() / 540f, sy = getHeight() / 270f;
            canvas.scale(sx, sy);
            // Scale key boxes in both directions but keep glyphs upright.
            paint.setTextScaleX(sy / sx);
            JSONArray draw = frame.getJSONArray("draw");
            for (int i = 0; i < draw.length(); i++) {
                JSONObject item = draw.getJSONObject(i);
                String kind = item.keys().next();
                JSONArray args = item.getJSONArray(kind);
                float x = (float)args.getDouble(0), y = (float)args.getDouble(1);
                float a = (float)args.getDouble(2), b = (float)args.getDouble(3);
                int color = (int)args.getLong(5);
                paint.setColor(argb(color));
                if (kind.equals("Text") || kind.equals("Icon")) {
                    boolean icon = kind.equals("Icon");
                    paint.setTypeface(icon ? symbols : letters);
                    if (icon) a *= Math.min(1f, sx / sy);
                    String label = args.getString(4);
                    paint.setTextSize(a);
                    float width = paint.measureText(label);
                    if (width > b) paint.setTextSize(a * b / width);
                    canvas.drawText(label, x, y - (paint.ascent() + paint.descent()) / 2, paint);
                } else {
                    float c = (float)args.getDouble(4);
                    if (kind.equals("Mesh")) {
                        JSONArray path = args.getJSONArray(7);
                        mesh.rewind();
                        for (int j = 0; j < path.length(); ++j) {
                            JSONArray point = path.getJSONArray(j);
                            float px = (float)point.getDouble(0), py = (float)point.getDouble(1);
                            if (j == 0) mesh.moveTo(px, py);
                            else mesh.lineTo(px, py);
                        }
                        mesh.close();
                        int end = (int)args.getLong(6);
                        if (end != color) {
                            paint.setAlpha(255);
                            paint.setShader(new LinearGradient(x, y, x, y + b, argb(color), argb(end), Shader.TileMode.CLAMP));
                        }
                        canvas.drawPath(mesh, paint);
                        paint.setShader(null);
                    } else if (kind.equals("Gradient")) {
                        paint.setAlpha(255);
                        paint.setShader(new LinearGradient(x, y, x, y + b, argb(color), argb((int)args.getLong(6)), Shader.TileMode.CLAMP));
                        canvas.drawRoundRect(x, y, x + a, y + b, c, c, paint);
                        paint.setShader(null);
                    } else if (kind.equals("Box")) canvas.drawRoundRect(x, y, x + a, y + b, c, c, paint);
                    else { paint.setStrokeWidth(c); canvas.drawLine(x, y, a, b, paint); }
                }
            }
            if (frame.getBoolean("active")) postInvalidateOnAnimation();
            else save();
        } catch (JSONException e) { throw new IllegalStateException("Invalid keyboard frame"); }
    }

    private void point(MotionEvent e, int i, int phase, int history) {
        float x = history < 0 ? e.getX(i) : e.getHistoricalX(i, history);
        float y = history < 0 ? e.getY(i) : e.getHistoricalY(i, history);
        long time = history < 0 ? e.getEventTime() : e.getHistoricalEventTime(history);
        event(handle, 10 + phase, e.getPointerId(i), x * 540 / getWidth(), y * 270 / getHeight(), epoch + time / 1000., "", "");
    }

    @Override public boolean onTouchEvent(MotionEvent e) {
        if (!ready) return false;
        int action = e.getActionMasked();
        if (action == MotionEvent.ACTION_DOWN) sync();
        if (feedback != null && (action == MotionEvent.ACTION_DOWN || action == MotionEvent.ACTION_POINTER_DOWN)) {
            tickX = e.getX();
            tickY = e.getY();
            feedback.press(this);
        } else if (feedback != null && action == MotionEvent.ACTION_MOVE
                && Math.hypot(e.getX() - tickX, e.getY() - tickY) > getWidth() / 10f) {
            tickX = e.getX();
            tickY = e.getY();
            feedback.tick(this);
        }
        if (action == MotionEvent.ACTION_CANCEL) send(CANCEL);
        else if (action == MotionEvent.ACTION_MOVE) {
            for (int h = 0; h < e.getHistorySize(); ++h)
                for (int i = 0; i < e.getPointerCount(); ++i) point(e, i, 1, h);
            for (int i = 0; i < e.getPointerCount(); ++i) point(e, i, 1, -1);
        } else point(e, e.getActionIndex(), action == MotionEvent.ACTION_UP || action == MotionEvent.ACTION_POINTER_UP ? 2 : 0, -1);
        invalidate();
        return true;
    }
}

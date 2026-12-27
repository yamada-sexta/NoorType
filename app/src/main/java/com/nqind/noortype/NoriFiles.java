package com.nqind.noortype;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.os.Bundle;
import android.widget.Toast;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;

/** The IME may close while a picker is open. Work from the saved state, never an editor connection. */
public final class NoriFiles extends Activity {
    private static final String[] NAMES = {"noortype-words.txt", "misread-swipes.txt", "noortype-theme.txt"};

    static void pick(Context context, String kind, boolean export) {
        Intent intent = new Intent(context, NoriFiles.class)
                .putExtra("kind", kind.equals("swipes") ? 1 : kind.equals("theme") ? 2 : 0).putExtra("export", export);
        if (!(context instanceof Activity)) intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        context.startActivity(intent);
    }

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        if (state != null) return;
        boolean export = getIntent().getBooleanExtra("export", false);
        Intent picker = new Intent(export ? Intent.ACTION_CREATE_DOCUMENT : Intent.ACTION_OPEN_DOCUMENT);
        picker.addCategory(Intent.CATEGORY_OPENABLE).setType(export ? "text/plain" : "*/*");
        if (export) picker.putExtra(Intent.EXTRA_TITLE, NAMES[getIntent().getIntExtra("kind", 0)]);
        startActivityForResult(picker, 1);
    }

    @Override protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (result != RESULT_OK || data == null || data.getData() == null) { finish(); return; }
        int kind = getIntent().getIntExtra("kind", 0);
        boolean export = getIntent().getBooleanExtra("export", false);
        SharedPreferences prefs = getSharedPreferences("nori", MODE_PRIVATE);
        new Thread(() -> {
            boolean done = false;
            try {
                if (export) {
                    String text = NoriView.event(0, 7, kind | NoriView.night(this), 0, 0, 0, prefs.getString("state", ""), "");
                    if (text == null) throw new IOException();
                    try (OutputStream out = getContentResolver().openOutputStream(data.getData(), "wt")) {
                        if (out == null) throw new IOException();
                        out.write(text.getBytes(StandardCharsets.UTF_8));
                    }
                } else {
                    ByteArrayOutputStream bytes = new ByteArrayOutputStream();
                    try (InputStream in = getContentResolver().openInputStream(data.getData())) {
                        if (in == null) throw new IOException();
                        byte[] buf = new byte[8192];
                        for (int n; (n = in.read(buf)) >= 0;) {
                            if (bytes.size() + n > 8388608) throw new IOException();
                            bytes.write(buf, 0, n);
                        }
                    }
                    String saved = prefs.getString("state", "");
                    String next = NoriView.event(0, 8, kind | NoriView.night(this), 0, 0, 0, saved, bytes.toString("UTF-8"));
                    if (next == null || !saved.equals(prefs.getString("state", ""))) throw new IOException();
                    if (!prefs.edit().putString("state", next).commit()) throw new IOException();
                }
                done = true;
            } catch (IOException | SecurityException ignored) {
                // Never log provider paths or file contents.
            }
            int message = done ? R.string.done : R.string.nori_file_error;
            runOnUiThread(() -> {
                Toast.makeText(this, message, Toast.LENGTH_SHORT).show();
                finish();
            });
        }).start();
    }
}

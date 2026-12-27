package com.nqind.noortype;

import android.app.Activity;
import android.content.Intent;
import android.os.Bundle;
import android.view.Gravity;
import android.view.inputmethod.EditorInfo;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;

/** Exercise the same InputConnection as the service without switching the system IME. */
public final class NoriActivity extends Activity {
    private NoriView keyboard;
    private EditText pad;

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        Button settings = new Button(this);
        settings.setText(R.string.nori_settings);
        settings.setOnClickListener(v -> startActivity(new Intent(this, SettingsActivity.class)));
        root.addView(settings, -1, -2);
        pad = new EditText(this) {
            @Override protected void onSelectionChanged(int start, int end) {
                super.onSelectionChanged(start, end);
                // Wait for any batch of InputConnection edits to finish.
                if (keyboard != null) post(() -> keyboard.selection(getSelectionStart(), getSelectionEnd()));
            }
        };
        pad.setShowSoftInputOnFocus(false);
        pad.setSaveEnabled(false);
        pad.setGravity(Gravity.TOP | Gravity.START);
        pad.setHint(R.string.nori_hint);
        pad.setTextSize(24);
        root.addView(pad, new LinearLayout.LayoutParams(-1, 0, 1));
        keyboard = new NoriView(this, () -> pad.onCreateInputConnection(new EditorInfo()),
                () -> pad.getText().replace(pad.getSelectionStart(), pad.getSelectionEnd(), "\n"));
        root.addView(keyboard, -1, -2);
        setContentView(root);
        pad.requestFocus();
    }

    @Override protected void onResume() {
        super.onResume();
        keyboard.start(NoriView.CAP_SENTENCES, pad.getSelectionStart());
    }

    @Override protected void onPause() {
        keyboard.finish();
        super.onPause();
    }
}

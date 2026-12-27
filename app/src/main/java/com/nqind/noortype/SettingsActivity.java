package com.nqind.noortype;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ComponentName;
import android.content.Intent;
import android.content.SharedPreferences;
import android.os.Bundle;
import android.os.FileObserver;
import android.os.Handler;
import android.os.Looper;
import android.preference.Preference;
import android.preference.PreferenceFragment;
import android.preference.SwitchPreference;
import android.provider.Settings.Secure;
import android.text.InputType;
import android.view.View;
import android.view.inputmethod.InputMethodInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.Button;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.Toast;
import java.io.BufferedReader;
import java.io.FileInputStream;
import java.io.FileReader;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;

/** The settings, with a field to try them: the keyboard shows changes at once. */
public final class SettingsActivity extends Activity {
    private Button enable, choose;

    public static final class Page extends PreferenceFragment {
        @Override
        public void onCreate(Bundle state) {
            super.onCreate(state);
            getPreferenceManager().setSharedPreferencesName("settings");
            addPreferencesFromResource(R.xml.settings);
            findPreference("words").setIntent(new Intent(getActivity(), WordsActivity.class));
            findPreference("themes").setIntent(new Intent(getActivity(), ThemesActivity.class));
            findPreference("night_themes").setIntent(new Intent(getActivity(), ThemesActivity.class).putExtra(ThemesActivity.NIGHT, true));
            findPreference("misread_file").setOnPreferenceClickListener(p -> {
                askAboutMisread();
                return true;
            });
        }

        // Swipes that were misread

        /** Switches that are also in the keyboard's menu */
        private final SharedPreferences.OnSharedPreferenceChangeListener switched = (all, name) -> {
            Preference p = findPreference(name);
            if (p instanceof SwitchPreference) ((SwitchPreference) p).setChecked(all.getBoolean(name, ((SwitchPreference) p).isChecked()));
            findPreference("period").setEnabled(all.getBoolean(Settings.COMPACT, false));
        };

        private FileObserver changes;  // the field above may add some

        @Override
        public void onResume() {
            super.onResume();
            SharedPreferences all = getPreferenceManager().getSharedPreferences();
            all.registerOnSharedPreferenceChangeListener(switched);
            findPreference("period").setEnabled(all.getBoolean(Settings.COMPACT, false));  // the opposite of what android:dependency does there
            Settings settings = new Settings(getActivity());
            findPreference("themes").setSummary(Themes.title(getActivity(), settings.theme));
            findPreference("night_themes").setSummary(settings.nightTheme.isEmpty() ? getString(R.string.same_theme) : Themes.title(getActivity(), settings.nightTheme));
            countMisread();
            Handler here = new Handler(Looper.getMainLooper());
            changes = new FileObserver(getActivity().getFilesDir().getPath(), FileObserver.CLOSE_WRITE | FileObserver.DELETE) {
                @Override
                public void onEvent(int event, String path) {
                    here.post(() -> {
                        if (isResumed()) countMisread();
                    });
                }
            };
            changes.startWatching();
        }

        @Override
        public void onPause() {
            super.onPause();
            changes.stopWatching();
            getPreferenceManager().getSharedPreferences().unregisterOnSharedPreferenceChangeListener(switched);
        }

        private void countMisread() {
            int count = 0;
            try (BufferedReader in = new BufferedReader(new FileReader(Misreadings.file(getActivity())))) {
                for (String line; (line = in.readLine()) != null;) if (line.startsWith("word\t")) ++count;
            } catch (IOException e) {
                // There is none.
            }
            findPreference("misread_file").setEnabled(count > 0);
            findPreference("misread_file").setSummary(count > 0 ? getString(R.string.misread_count, count) : getString(R.string.misread_none));
        }

        private void askAboutMisread() {
            new AlertDialog.Builder(getActivity()).setTitle(R.string.misread_file).setItems(new String[] {getString(R.string.export), getString(R.string.delete)}, (dialog, which) -> {
                if (which == 0) {
                    startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("text/plain")
                            .putExtra(Intent.EXTRA_TITLE, "misread-swipes.txt"), 0);
                } else {
                    Misreadings.file(getActivity()).delete();
                }
            }).show();
        }

        @Override
        public void onActivityResult(int request, int result, Intent data) {
            if (result != RESULT_OK || data == null) return;
            String message = getString(R.string.done);
            try (InputStream in = new FileInputStream(Misreadings.file(getActivity())); OutputStream out = getActivity().getContentResolver().openOutputStream(data.getData())) {
                out.write(Learned.readAll(in));
            } catch (IOException e) {
                message = e.getLocalizedMessage();
            }
            Toast.makeText(getActivity(), message, Toast.LENGTH_LONG).show();
        }
    }

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        LinearLayout column = new LinearLayout(this);
        column.setOrientation(LinearLayout.VERTICAL);
        int margin = Math.round(16 * getResources().getDisplayMetrics().density);

        enable = button(R.string.enable, () -> startActivity(new Intent(android.provider.Settings.ACTION_INPUT_METHOD_SETTINGS)));
        choose = button(R.string.choose, () -> getSystemService(InputMethodManager.class).showInputMethodPicker());
        column.addView(enable);
        column.addView(choose);
        column.addView(button(R.string.nori_preview, () -> startActivity(new Intent(this, NoriActivity.class))));

        EditText text = new EditText(this);
        text.setHint(R.string.try_it);
        text.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_MULTI_LINE | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES);
        text.setMaxLines(4);
        LinearLayout.LayoutParams place = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        place.setMargins(margin, margin / 2, margin, 0);
        // Keep the test field above the setup buttons when the IME fills a short screen.
        boolean wide = getResources().getConfiguration().orientation == android.content.res.Configuration.ORIENTATION_LANDSCAPE;
        column.addView(text, wide ? 0 : -1, place);

        FrameLayout page = new FrameLayout(this);
        page.setId(R.id.page);
        column.addView(page, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 0, 1));
        setContentView(column);
        if (state == null) getFragmentManager().beginTransaction().replace(R.id.page, new Page()).commit();
    }

    private Button button(int label, Runnable action) {
        Button button = new Button(this);
        button.setText(label);
        button.setOnClickListener(v -> action.run());
        return button;
    }

    /** The two steps go away when they are done. */
    @Override
    public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (!focused) return;
        boolean enabled = false;
        String id = new ComponentName(this, KeyboardService.class).flattenToShortString();
        for (InputMethodInfo i : getSystemService(InputMethodManager.class).getEnabledInputMethodList()) enabled |= i.getId().equals(id);
        boolean chosen = id.equals(Secure.getString(getContentResolver(), Secure.DEFAULT_INPUT_METHOD));
        enable.setVisibility(enabled ? View.GONE : View.VISIBLE);
        choose.setVisibility(!enabled || chosen ? View.GONE : View.VISIBLE);
    }
}

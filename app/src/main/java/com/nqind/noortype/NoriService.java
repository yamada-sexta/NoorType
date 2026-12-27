package com.nqind.noortype;

import android.inputmethodservice.InputMethodService;
import android.text.InputType;
import android.view.View;
import android.view.inputmethod.EditorInfo;

public final class NoriService extends InputMethodService {
    private NoriView keyboard;

    @Override public View onCreateInputView() {
        keyboard = new NoriView(this, this::getCurrentInputConnection, () -> {
            if (!sendDefaultEditorAction(true)) sendKeyChar('\n');
        });
        return keyboard;
    }

    @Override public void onStartInputView(EditorInfo info, boolean restarting) {
        super.onStartInputView(info, restarting);
        int type = info.inputType & InputType.TYPE_MASK_CLASS;
        int variation = info.inputType & InputType.TYPE_MASK_VARIATION;
        int flags = (info.inputType & InputType.TYPE_TEXT_FLAG_CAP_SENTENCES) != 0 ? NoriView.CAP_SENTENCES : 0;
        if (type == InputType.TYPE_CLASS_TEXT) {
            switch (variation) {
                case InputType.TYPE_TEXT_VARIATION_PASSWORD:
                case InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD:
                case InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD: flags |= NoriView.SECURE; break;
                case InputType.TYPE_TEXT_VARIATION_URI:
                case InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS:
                case InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS: flags |= NoriView.ADDRESS | NoriView.PRIVATE; break;
            }
        } else {
            flags |= NoriView.NUMERIC | NoriView.SECURE;
        }
        if ((info.imeOptions & EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING) != 0) flags |= NoriView.PRIVATE;
        keyboard.start(flags, info.initialSelStart);
    }

    @Override public void onUpdateSelection(int oldStart, int oldEnd, int start, int end, int a, int b) {
        super.onUpdateSelection(oldStart, oldEnd, start, end, a, b);
        if (keyboard != null) keyboard.selection(start, end);
    }

    @Override public void onFinishInputView(boolean finishing) {
        if (keyboard != null) keyboard.finish();
        super.onFinishInputView(finishing);
    }
}

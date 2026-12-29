package io.github.kappyra.temivu.showcase;

import android.content.Context;
import android.graphics.Color;
import android.text.InputType;
import android.view.View;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;

/**
 * Transparent, always-focusable text editor target layered over the native
 * surface. It never draws anything and never handles touches; it only gives
 * {@code InputMethodManager} a text-editor view to serve and an
 * {@link InputConnection} to talk to.
 */
final class ShowcaseImeView extends View {
    ShowcaseImeView(Context context) {
        super(context);
        setFocusable(true);
        setFocusableInTouchMode(true);
        setBackgroundColor(Color.TRANSPARENT);
        // The helper never exposes text to Android; keep it out of
        // accessibility and autofill so it is not announced as an empty field.
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        setImportantForAutofill(IMPORTANT_FOR_AUTOFILL_NO);
    }

    @Override
    public boolean onCheckIsTextEditor() {
        return true;
    }

    @Override
    public InputConnection onCreateInputConnection(EditorInfo outAttrs) {
        // The editor content lives in egui and is not mirrored here, so the IME
        // gets a neutral text field with a Done action and no fullscreen
        // extract UI. No suggestions/extraction hints are advertised.
        outAttrs.inputType = InputType.TYPE_CLASS_TEXT;
        outAttrs.imeOptions = EditorInfo.IME_ACTION_DONE | EditorInfo.IME_FLAG_NO_EXTRACT_UI;
        outAttrs.initialCapsMode = 0;
        outAttrs.initialSelStart = 0;
        outAttrs.initialSelEnd = 0;
        return new ShowcaseInputConnection(this);
    }

    @Override
    public boolean checkInputConnectionProxy(View view) {
        // android-activity asks InputMethodManager to show the keyboard for the
        // activity's decor view, while this view is the one actually served.
        // Treat the decor view as our proxy so showSoftInput()/hideSoftInput()
        // from winit keep working.
        return view != null && view == getRootView();
    }
}

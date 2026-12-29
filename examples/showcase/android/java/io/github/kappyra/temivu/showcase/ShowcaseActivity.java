package io.github.kappyra.temivu.showcase;

import android.app.NativeActivity;
import android.os.Bundle;
import android.view.KeyCharacterMap;
import android.view.KeyEvent;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.widget.FrameLayout;

/**
 * NativeActivity host for the Temivu Showcase.
 *
 * <p>NativeActivity's own content view is neither focusable nor a text editor, so
 * the input method serves the window's decor view without an
 * {@code InputConnection}: the soft keyboard falls back to injecting raw key
 * events, which only ever produce Latin characters and never carry IME
 * composition. This activity adds a tiny transparent text-editor view to the
 * window and lets it be the served view. Its {@code InputConnection} forwards
 * preedit text, commits and editing commands to Rust, which feeds them into
 * egui as {@code Event::Ime} and key events (see {@code android_ime.rs}).
 *
 * <p>The editor view is registered by name from Rust; see
 * {@code android_ime::install}. Keep the native method names and signatures in
 * sync with that module.
 */
public final class ShowcaseActivity extends NativeActivity {
    private ShowcaseImeView editor;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        // NativeActivity asks for the default soft-input state, which makes the
        // system show the keyboard as soon as an editable view is focused. The
        // editor view below is always focused (so the IME can connect when egui
        // wants it), so keep the keyboard hidden on launch and window focus;
        // winit's explicit showSoftInput()/hideSoftInput() still control it when
        // an egui text field gains or loses focus.
        WindowManager.LayoutParams attrs = getWindow().getAttributes();
        attrs.softInputMode =
                (attrs.softInputMode & ~WindowManager.LayoutParams.SOFT_INPUT_MASK_STATE)
                        | WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN;
        getWindow().setSoftInputMode(attrs.softInputMode);
        ViewGroup content = findViewById(android.R.id.content);
        if (content != null) {
            editor = new ShowcaseImeView(this);
            // One transparent pixel in the top-left corner. Touch input is
            // routed to the native input queue, so this view only exists to be
            // the focus and text-editor target for the input method.
            content.addView(editor, new FrameLayout.LayoutParams(1, 1));
            editor.requestFocus();
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        requestEditorFocus();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            requestEditorFocus();
        }
    }

    private void requestEditorFocus() {
        if (editor != null && !editor.isFocused()) {
            editor.requestFocus();
        }
    }

    @Override
    public boolean dispatchKeyEvent(KeyEvent event) {
        // With an InputConnection in place, keyboards deliver text and edits
        // through the connection. Some keyboards still send soft key events to
        // the window; forward those here and consume them so the native input
        // queue does not replay the same key as a winit keyboard event. Hardware
        // keyboards keep their normal path.
        if (isSoftKeyboardEvent(event)) {
            int keyCode = event.getKeyCode();
            int action = event.getAction();
            int unicode = event.getUnicodeChar(event.getMetaState());
            boolean mapped = isForwardedKey(keyCode);
            boolean printable = unicode > 0 && !Character.isISOControl(unicode);
            if (mapped || printable) {
                if (action == KeyEvent.ACTION_DOWN) {
                    String text = printable ? new String(Character.toChars(unicode)) : "";
                    nativeSoftKey(keyCode, action, text);
                }
                return true;
            }
        }
        return super.dispatchKeyEvent(event);
    }

    private static boolean isSoftKeyboardEvent(KeyEvent event) {
        if (event == null) {
            return false;
        }
        int deviceId = event.getDeviceId();
        return (event.getFlags() & KeyEvent.FLAG_SOFT_KEYBOARD) != 0
                || deviceId == 0
                || deviceId == KeyCharacterMap.VIRTUAL_KEYBOARD;
    }

    private static boolean isForwardedKey(int keyCode) {
        switch (keyCode) {
            case KeyEvent.KEYCODE_DEL:
            case KeyEvent.KEYCODE_FORWARD_DEL:
            case KeyEvent.KEYCODE_ENTER:
            case KeyEvent.KEYCODE_NUMPAD_ENTER:
            case KeyEvent.KEYCODE_DPAD_UP:
            case KeyEvent.KEYCODE_DPAD_DOWN:
            case KeyEvent.KEYCODE_DPAD_LEFT:
            case KeyEvent.KEYCODE_DPAD_RIGHT:
            case KeyEvent.KEYCODE_TAB:
            case KeyEvent.KEYCODE_MOVE_HOME:
            case KeyEvent.KEYCODE_MOVE_END:
                return true;
            default:
                return false;
        }
    }

    // Implemented in Rust (android_ime.rs), called from the UI thread.
    static native void nativePreedit(String text);

    static native void nativeCommit(String text);

    static native void nativeDeleteSurrounding(int beforeLength, int afterLength);

    static native void nativeEditorAction(int actionCode);

    static native void nativeSoftKey(int keyCode, int action, String text);
}

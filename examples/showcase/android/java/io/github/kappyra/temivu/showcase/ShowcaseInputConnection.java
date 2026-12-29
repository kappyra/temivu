package io.github.kappyra.temivu.showcase;

import android.view.KeyEvent;
import android.view.View;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.ExtractedText;
import android.view.inputmethod.ExtractedTextRequest;

/**
 * InputConnection that translates Android IME commands into the small event
 * protocol consumed by the Showcase's Rust side ({@code android_ime.rs}).
 *
 * <p>The real editor text lives in egui and is deliberately not mirrored
 * here. All text queries therefore report an empty buffer, and edits are
 * forwarded as they arrive. That is enough for on-screen keyboard text in any
 * language: composition is shown through preedit events, commits are inserted
 * by egui, and deletions are applied to the committed text.
 *
 * <p>Composition bookkeeping keeps the transitions consistent: while a preedit
 * is active egui replaces it on every update; {@code finishComposingText()}
 * makes the preedit permanent, and a following {@code commitText()} with the
 * very same text is treated as a duplicate (some IMEs report the accepted word
 * twice). A different {@code commitText()} after finishing is appended, just
 * as it would be in a normal Android editor.
 */
final class ShowcaseInputConnection extends BaseInputConnection {
    /** Text currently shown as IME composition (preedit). */
    private String composing = "";
    /** Text committed by finishComposingText(), for duplicate detection. */
    private String justFinished;

    ShowcaseInputConnection(View editor) {
        super(editor, true);
    }

    @Override
    public boolean beginBatchEdit() {
        return true;
    }

    @Override
    public boolean endBatchEdit() {
        return true;
    }

    @Override
    public boolean commitText(CharSequence text, int newCursorPosition) {
        String value = text == null ? "" : text.toString();
        boolean duplicate = justFinished != null && value.equals(justFinished);
        composing = "";
        justFinished = null;
        if (!duplicate && !value.isEmpty()) {
            ShowcaseActivity.nativeCommit(value);
        }
        return true;
    }

    @Override
    public boolean setComposingText(CharSequence text, int newCursorPosition) {
        String value = text == null ? "" : text.toString();
        composing = value;
        justFinished = null;
        ShowcaseActivity.nativePreedit(value);
        return true;
    }

    @Override
    public boolean setComposingRegion(int start, int end) {
        // An absolute composing region cannot be mapped onto text that is not
        // mirrored here. Accept it; later setComposingText() calls still drive
        // the preedit, and egui replaces the previous preedit as a whole.
        justFinished = null;
        return true;
    }

    @Override
    public boolean finishComposingText() {
        String value = composing;
        composing = "";
        justFinished = null;
        if (!value.isEmpty()) {
            justFinished = value;
            ShowcaseActivity.nativeCommit(value);
        }
        return true;
    }

    @Override
    public boolean deleteSurroundingText(int beforeLength, int afterLength) {
        int before = Math.max(0, beforeLength);
        int after = Math.max(0, afterLength);
        composing = "";
        justFinished = null;
        if (before > 0 || after > 0) {
            ShowcaseActivity.nativeDeleteSurrounding(before, after);
        }
        return true;
    }

    @Override
    public boolean deleteSurroundingTextInCodePoints(int beforeLength, int afterLength) {
        // Counts are code points here; egui counts chars. They agree for BMP
        // text (Latin, Cyrillic, Vietnamese, CJK). Surrogate pairs (emoji) are
        // passed through as their code-unit count, which is a known limit.
        return deleteSurroundingText(beforeLength, afterLength);
    }

    @Override
    public boolean sendKeyEvent(KeyEvent event) {
        if (event == null || event.getAction() != KeyEvent.ACTION_DOWN) {
            return true;
        }
        int keyCode = event.getKeyCode();
        if (keyCode == KeyEvent.KEYCODE_DEL && !composing.isEmpty()) {
            // Backspace during composition removes one preedit character; this
            // keeps egui in IME-composition mode instead of committing the
            // pending text with a raw Backspace key press.
            justFinished = null;
            int cut = composing.offsetByCodePoints(composing.length(), -1);
            composing = composing.substring(0, cut);
            ShowcaseActivity.nativePreedit(composing);
            return true;
        }
        int unicode = event.getUnicodeChar(event.getMetaState());
        String text = unicode > 0 && !Character.isISOControl(unicode)
                ? new String(Character.toChars(unicode))
                : "";
        commitPendingComposition();
        ShowcaseActivity.nativeSoftKey(keyCode, event.getAction(), text);
        return true;
    }

    @Override
    public boolean performEditorAction(int actionCode) {
        // Any IME action (Done, Go, Search, Next, ...) is treated as Enter by
        // the Showcase; the focused field decides what that means.
        commitPendingComposition();
        ShowcaseActivity.nativeEditorAction(actionCode);
        return true;
    }

    @Override
    public boolean setSelection(int start, int end) {
        // Positions refer to the editor text in egui, which is not mirrored.
        // Commits already place the cursor at the end of the inserted text.
        return true;
    }

    @Override
    public void closeConnection() {
        // BaseInputConnection.closeConnection() calls finishComposingText(),
        // which commits any pending preedit through our override.
        super.closeConnection();
        justFinished = null;
    }

    // The IME sees an empty text buffer: suggestions and autocorrect that need
    // surrounding text are unavailable, while composition and commits work for
    // every language.

    @Override
    public CharSequence getTextBeforeCursor(int length, int flags) {
        return "";
    }

    @Override
    public CharSequence getTextAfterCursor(int length, int flags) {
        return "";
    }

    @Override
    public CharSequence getSelectedText(int flags) {
        return null;
    }

    @Override
    public int getCursorCapsMode(int reqModes) {
        return 0;
    }

    @Override
    public ExtractedText getExtractedText(ExtractedTextRequest request, int flags) {
        return null;
    }

    private void commitPendingComposition() {
        String pending = composing;
        composing = "";
        justFinished = null;
        if (!pending.isEmpty()) {
            ShowcaseActivity.nativeCommit(pending);
        }
    }
}

# Android Showcase

The Android build uses the same Temivu showcase as the desktop app. It supports
64-bit ARM and x86 Android 8 or later with OpenGL ES 3.0. The video player
controls can be previewed on Android. Local video decoding in the showcase
uses the Linux backend. Android system screen-reader integration is pending.

## Text input and the IME bridge

`winit` 0.30 on Android forwards soft-keyboard key events from the native
input queue, but its NativeActivity backend never produces IME text events and
`android-activity` does not create an `InputConnection`. Typing in a text field
therefore only worked for keyboards that inject Latin key events; IME
composition (Russian, Vietnamese, Chinese, Japanese, Korean, ...) was dropped.

The Showcase works around this with an app-level bridge:

- `java/.../ShowcaseActivity.java` is a `NativeActivity` subclass. It adds a
  transparent one-pixel `ShowcaseImeView` (a focusable text-editor view) on top
  of the native surface, so the input method has a real editor to serve. The
  view accepts the decor view as an `InputConnection` proxy so
  `InputMethodManager.showSoftInput()` from `winit` keeps working.
- `ShowcaseInputConnection.java` forwards preedit, commits, deletions, editor
  actions and soft key events to static native methods, and reports an empty
  text buffer (the editor state lives in egui). It tracks composition so
  `finishComposingText()` followed by a duplicate `commitText()` does not double
  the text. `ShowcaseActivity.dispatchKeyEvent()` forwards soft-keyboard key
  events that reach the window and consumes them, so the native input queue
  never replays them as winit key events; physical keyboards with their own
  device IDs keep the normal path, while built-in/virtual keyboards (device ID
  zero) use the soft-key path.
- `examples/showcase/android_ime.rs` registers the natives from `android_main`
  (the library is loaded by NativeActivity, not `System.loadLibrary`, so
  exported `Java_*` symbols are not discovered automatically), queues events
  from the UI thread, and wakes egui. `Showcase::raw_input_hook` drains the
  queue into `egui::Event::Ime` preedit/commit/delete events, Enter for editor
  actions, and Backspace/arrows/Tab for soft keys.

Build the APK with the packaging script:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
python3 examples/showcase/android/package.py target/temivu-showcase.apk \
    --keystore "$HOME/.android/debug.keystore"
```

The script auto-detects the Android SDK, NDK, platform, build-tools and JDK
(including Android Studio's bundled JDK), compiles the Java bridge with
`javac`, dexes it with `d8` into `classes.dex`, and packages it with the native
libraries. Standard environment variables override detection:

- `ANDROID_HOME` (or `ANDROID_SDK_ROOT`): Android SDK root.
- `ANDROID_NDK_HOME` (or `ANDROID_NDK_ROOT`): a complete NDK with LLVM tools for
  the host (auto-detection skips incomplete NDK installs).
- `JAVA_HOME`: JDK used for `javac` and for the `d8`/`apksigner` wrappers.
- `ANDROID_PLATFORM` (for example `android-37.0`) and
  `ANDROID_BUILD_TOOLS` (for example `37.0.0`) pin a specific platform or
  build-tools version; otherwise the newest usable ones are used.
- `JAVA_RELEASE` overrides the Java language level passed to `javac` (default
  `11`).

The packaging script expects the standard Android debug keystore and includes
the project, Forui, font and Android-target dependency notices under
`assets/licenses/` in the APK.

## Testing on an emulator or device

```sh
adb install -r target/temivu-showcase.apk
adb shell am start -n io.github.kappyra.temivu.showcase/.ShowcaseActivity
```

Open **Controls**, tap the **Name** field and type with the on-screen keyboard.
Latin text arrives through commits; composition keyboards show preedit text and
commit it like on desktop. This was verified on the API 37 emulator with Gboard
in English and Russian: typing "привет", switching fields, committing, deleting
characters with Backspace, and Done (which hides the keyboard and blurs the
field) all work. Tapping a field reopens the keyboard after the system Back
button hides it, and the keyboard stays hidden at launch. `logcat` shows the
bridge's registration error, if any, as
`Temivu Showcase: could not register IME bridge natives`.

## Known limits

- The bridge does not mirror the egui text buffer back to Android. Text
  queries are empty, so IME suggestions, autocorrect and cursor-anchored
  candidate windows are limited; composition, commits, backspace and Done work.
- `deleteSurroundingTextInCodePoints()` lengths are passed through as character
  counts, so deleting a non-BMP character (emoji) may be off by one per
  surrogate pair.
- Text services that replace ranges via `replaceText()` or rely on extracted
  text are not supported; common keyboards use `commitText()`/preedit instead.

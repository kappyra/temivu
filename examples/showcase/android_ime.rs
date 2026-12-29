//! App-level Android IME bridge for the Showcase.
//!
//! `winit` 0.30 on Android forwards soft-keyboard key events from the native
//! input queue, but `android-activity`'s NativeActivity backend never produces
//! `InputEvent::TextEvent`; IME composition (Cyrillic, Vietnamese, CJK, ...)
//! travels through an `InputConnection` that native activities do not have.
//! The Showcase's `ShowcaseActivity` therefore layers a tiny text-editor view
//! over the native surface and forwards its `InputConnection` callbacks to the
//! static native methods registered here. Events are queued on the UI thread
//! and drained into egui's `RawInput` from `Showcase::raw_input_hook`.
//!
//! Only compiled for Android; desktop and web builds are untouched.

use std::collections::VecDeque;
use std::ffi::c_void;
use std::ptr;
use std::sync::{Mutex, OnceLock};

use jni::objects::JObject;
use jni::strings::JNIStr;
use jni::sys::{JNIEnv, jclass, jint, jsize, jstring};
use jni::vm::JavaVM;
use jni::{NativeMethod, jni_str};

/// Upper bound for queued IME events. A stuck IME cannot grow memory without
/// bound; the oldest event is dropped first.
const MAX_QUEUED: usize = 4096;

/// Android `KeyEvent` codes forwarded by `ShowcaseActivity.dispatchKeyEvent`
/// and `ShowcaseInputConnection.sendKeyEvent`.
const KEYCODE_DEL: i32 = 67;
const KEYCODE_FORWARD_DEL: i32 = 112;
const KEYCODE_ENTER: i32 = 66;
const KEYCODE_NUMPAD_ENTER: i32 = 160;
const KEYCODE_DPAD_UP: i32 = 19;
const KEYCODE_DPAD_DOWN: i32 = 20;
const KEYCODE_DPAD_LEFT: i32 = 21;
const KEYCODE_DPAD_RIGHT: i32 = 22;
const KEYCODE_TAB: i32 = 61;
const KEYCODE_MOVE_HOME: i32 = 122;
const KEYCODE_MOVE_END: i32 = 123;

#[derive(Clone, Debug)]
enum ImeEvent {
    Preedit(String),
    Commit(String),
    Delete {
        before: usize,
        after: usize,
    },
    EditorAction,
    SoftKey {
        key_code: i32,
        action: i32,
        text: String,
    },
}

static QUEUE: Mutex<VecDeque<ImeEvent>> = Mutex::new(VecDeque::new());
/// The egui context to repaint when an IME event arrives from the UI thread.
static REPAINT: OnceLock<egui::Context> = OnceLock::new();

fn push(event: ImeEvent) {
    {
        let mut queue = QUEUE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if queue.len() >= MAX_QUEUED {
            queue.pop_front();
        }
        queue.push_back(event);
    }
    if let Some(ctx) = REPAINT.get() {
        // Thread-safe: wakes the winit event loop through eframe's repaint
        // callback, so the queued event is processed on the next frame.
        ctx.request_repaint();
    }
}

fn native_method(
    name: &'static JNIStr,
    signature: &'static JNIStr,
    function: *const c_void,
) -> NativeMethod<'static> {
    // SAFETY: each caller passes a JNI method descriptor whose signature
    // matches the corresponding `extern "system"` function below. The names
    // are MUTF-8 string literals with static lifetime.
    unsafe { NativeMethod::from_raw_parts(name, signature, function.cast_mut()) }
}

/// Registers the native methods declared by `ShowcaseActivity`.
///
/// The activity's library is loaded by the platform's NativeActivity glue, not
/// by `System.loadLibrary`, so ART will not discover exported `Java_*` symbols
/// on its own. Explicit registration from `android_main` is the reliable way
/// to bind the Java `native` declarations to these Rust functions.
pub(crate) fn install(app: &android_activity::AndroidApp) {
    // SAFETY: `vm_as_ptr` is the process's JavaVM for the lifetime of the app.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let result = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        // SAFETY: the activity reference is an unowned JNI global reference
        // supplied by android-activity; `JObject` does not delete it on drop
        // and `get_object_class` only reads it.
        let activity =
            unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        let class = env.get_object_class(&activity)?;
        let methods = [
            native_method(
                jni_str!("nativePreedit"),
                jni_str!("(Ljava/lang/String;)V"),
                Java_io_github_kappyra_temivu_showcase_ShowcaseActivity_nativePreedit
                    as *const c_void,
            ),
            native_method(
                jni_str!("nativeCommit"),
                jni_str!("(Ljava/lang/String;)V"),
                Java_io_github_kappyra_temivu_showcase_ShowcaseActivity_nativeCommit
                    as *const c_void,
            ),
            native_method(
                jni_str!("nativeDeleteSurrounding"),
                jni_str!("(II)V"),
                Java_io_github_kappyra_temivu_showcase_ShowcaseActivity_nativeDeleteSurrounding
                    as *const c_void,
            ),
            native_method(
                jni_str!("nativeEditorAction"),
                jni_str!("(I)V"),
                Java_io_github_kappyra_temivu_showcase_ShowcaseActivity_nativeEditorAction
                    as *const c_void,
            ),
            native_method(
                jni_str!("nativeSoftKey"),
                jni_str!("(IILjava/lang/String;)V"),
                Java_io_github_kappyra_temivu_showcase_ShowcaseActivity_nativeSoftKey
                    as *const c_void,
            ),
        ];
        // SAFETY: `methods` entries are freshly built descriptors pointing at
        // functions with matching JNI signatures; `class` is the activity class.
        unsafe { env.register_native_methods(class, &methods) }
    });
    if let Err(error) = result {
        eprintln!("Temivu Showcase: could not register IME bridge natives: {error:?}");
    }
}

/// Drains pending IME events into the current frame's egui events.
///
/// Called from `Showcase::raw_input_hook` before egui processes the frame.
pub(crate) fn drain(ctx: &egui::Context, out: &mut Vec<egui::Event>) {
    let _ = REPAINT.set(ctx.clone());
    let events: Vec<ImeEvent> = {
        let mut queue = QUEUE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        queue.drain(..).collect()
    };
    for event in events {
        match event {
            ImeEvent::Preedit(text) => {
                out.push(egui::Event::Ime(egui::ImeEvent::Preedit {
                    text,
                    active_range_chars: None,
                }));
            }
            ImeEvent::Commit(text) => {
                out.push(egui::Event::Ime(egui::ImeEvent::Commit(text)));
            }
            ImeEvent::Delete { before, after } => {
                out.push(egui::Event::Ime(egui::ImeEvent::DeleteSurrounding {
                    before_chars: before,
                    after_chars: after,
                }));
            }
            ImeEvent::EditorAction => out.push(key_event(egui::Key::Enter)),
            ImeEvent::SoftKey {
                key_code,
                action,
                text,
            } => {
                // Only presses produce edits; key releases would double-handle
                // keys in egui.
                if action != 0 {
                    continue;
                }
                match key_code {
                    KEYCODE_DEL => out.push(key_event(egui::Key::Backspace)),
                    KEYCODE_FORWARD_DEL => out.push(key_event(egui::Key::Delete)),
                    KEYCODE_ENTER | KEYCODE_NUMPAD_ENTER => out.push(key_event(egui::Key::Enter)),
                    KEYCODE_DPAD_UP => out.push(key_event(egui::Key::ArrowUp)),
                    KEYCODE_DPAD_DOWN => out.push(key_event(egui::Key::ArrowDown)),
                    KEYCODE_DPAD_LEFT => out.push(key_event(egui::Key::ArrowLeft)),
                    KEYCODE_DPAD_RIGHT => out.push(key_event(egui::Key::ArrowRight)),
                    KEYCODE_TAB => out.push(key_event(egui::Key::Tab)),
                    KEYCODE_MOVE_HOME => out.push(key_event(egui::Key::Home)),
                    KEYCODE_MOVE_END => out.push(key_event(egui::Key::End)),
                    _ if !text.is_empty() => out.push(egui::Event::Text(text)),
                    _ => {}
                }
            }
        }
    }
}

fn key_event(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

// ---------------------------------------------------------------------------
// Raw JNI entry points (called on the Android UI thread)
// ---------------------------------------------------------------------------

/// Converts a Java string to a Rust `String` through UTF-16, which handles the
/// full Unicode range (including surrogate pairs, unlike modified UTF-8).
///
/// # Safety
/// `env` must be a valid JNI environment for the current thread and `text` a
/// valid `jstring` or null.
unsafe fn jstring_to_string(env: *mut JNIEnv, text: jstring) -> Option<String> {
    if env.is_null() || text.is_null() {
        return None;
    }
    // SAFETY: JNI guarantees `env` points to a valid function table. The
    // string functions are part of JNI 1.1, so the `v1_1` union view is valid.
    let table = unsafe { *env };
    if table.is_null() {
        return None;
    }
    let get_length = unsafe { (*table).v1_1.GetStringLength };
    let get_chars = unsafe { (*table).v1_1.GetStringChars };
    let release_chars = unsafe { (*table).v1_1.ReleaseStringChars };
    let length: jsize = unsafe { get_length(env, text) };
    if length <= 0 {
        return Some(String::new());
    }
    let chars = unsafe { get_chars(env, text, ptr::null_mut()) };
    if chars.is_null() {
        return None;
    }
    let units: &[u16] = unsafe { std::slice::from_raw_parts(chars, length as usize) };
    let value = String::from_utf16_lossy(units);
    unsafe { release_chars(env, text, chars) };
    Some(value)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_kappyra_temivu_showcase_ShowcaseActivity_nativePreedit(
    env: *mut JNIEnv,
    _class: jclass,
    text: jstring,
) {
    if let Some(value) = unsafe { jstring_to_string(env, text) } {
        push(ImeEvent::Preedit(value));
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_kappyra_temivu_showcase_ShowcaseActivity_nativeCommit(
    env: *mut JNIEnv,
    _class: jclass,
    text: jstring,
) {
    if let Some(value) = unsafe { jstring_to_string(env, text) } {
        push(ImeEvent::Commit(value));
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_kappyra_temivu_showcase_ShowcaseActivity_nativeDeleteSurrounding(
    _env: *mut JNIEnv,
    _class: jclass,
    before: jint,
    after: jint,
) {
    push(ImeEvent::Delete {
        before: before.max(0) as usize,
        after: after.max(0) as usize,
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_kappyra_temivu_showcase_ShowcaseActivity_nativeEditorAction(
    _env: *mut JNIEnv,
    _class: jclass,
    _action: jint,
) {
    push(ImeEvent::EditorAction);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_kappyra_temivu_showcase_ShowcaseActivity_nativeSoftKey(
    env: *mut JNIEnv,
    _class: jclass,
    key_code: jint,
    action: jint,
    text: jstring,
) {
    let text = unsafe { jstring_to_string(env, text) }.unwrap_or_default();
    push(ImeEvent::SoftKey {
        key_code,
        action,
        text,
    });
}

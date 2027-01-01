//! Calls into the Android app's activity (`MainActivity`, mobile/android).

use bevy::prelude::*;
use jni::JNIEnv;
use jni::objects::{JObject, JValue};

/// Calls `method` of the activity with a number, if it takes one. Whether it
/// could be called.
pub fn call(method: &str, number: Option<i32>) -> bool {
    on_activity(method, |env, activity| match number {
        Some(number) => env.call_method(activity, method, "(I)V", &[JValue::Int(number)]).map(drop),
        None => env.call_method(activity, method, "()V", &[]).map(drop),
    })
}

/// Calls `method` of the activity with a text. Whether it could be called.
pub fn send(method: &str, text: &str) -> bool {
    on_activity(method, |env, activity| {
        let text = env.new_string(text)?;
        env.call_method(activity, method, "(Ljava/lang/String;)V", &[JValue::Object(&text)]).map(drop)
    })
}

/// Calls `method` of the activity, which gives a text or none. `None` too if it
/// could not be called.
pub fn take(method: &str) -> Option<String> {
    let mut text = None;
    on_activity(method, |env, activity| {
        let given = env.call_method(activity, method, "()Ljava/lang/String;", &[])?.l()?;
        if !given.is_null() {
            text = Some(env.get_string(&given.into())?.into());
        }
        Ok(())
    });
    text
}

/// A call that fails is logged, once, and otherwise ignored: nothing asked for
/// this way is worth stopping the game.
fn on_activity(method: &str, ask: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<()>) -> bool {
    let Some(app) = bevy::android::ANDROID_APP.get() else { return false };
    let run = || -> jni::errors::Result<()> {
        // SAFETY: the app's own Java VM, which lives as long as the process.
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }?;
        let mut env = vm.attach_current_thread()?;
        // SAFETY: a reference `app` keeps valid; `JObject` does not delete it.
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        let asked = ask(&mut env, &activity);
        if asked.is_err() {
            // An exception left pending would end the app at the next call.
            env.exception_clear()?;
        }
        asked
    };
    let result = run();
    if let Err(error) = &result {
        warn_once!("Could not call {method}: {error}");
    }
    result.is_ok()
}

//! Calls into the Android app's activity (`MainActivity`, mobile/android).

use bevy::prelude::*;
use jni::objects::{JObject, JValue};

/// Calls `method` of the activity. A call that fails is logged, once, and
/// otherwise ignored: nothing asked for this way is worth stopping the game.
pub(crate) fn call(method: &str, signature: &str, arguments: &[JValue]) {
    let Some(app) = bevy::android::ANDROID_APP.get() else { return };
    let run = || -> jni::errors::Result<()> {
        // SAFETY: the app's own Java VM, which lives as long as the process.
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }?;
        let mut env = vm.attach_current_thread()?;
        // SAFETY: a reference `app` keeps valid; `JObject` does not delete it.
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        let called = env.call_method(&activity, method, signature, arguments);
        if called.is_err() {
            // An exception left pending would end the app at the next call.
            env.exception_clear()?;
        }
        called.map(|_| ())
    };
    if let Err(error) = run() {
        warn_once!("Could not call {method}: {error}");
    }
}

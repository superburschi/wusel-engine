//! The Android app's native library (`libwusel_engine.so`, a NativeActivity).

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    #[cfg(feature = "warpzone")]
    wusel_engine::platform::install(Box::new(wusel_warpzone::Warpzone::new()));
    wusel_engine::android::main(app);
}

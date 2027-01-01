# Phone builds

## Android
Install Android Studio with the SDK and NDK, set ANDROID_HOME and ANDROID_NDK_ROOT, turn on USB debugging, then:

    rustup target add aarch64-linux-android x86_64-linux-android
    cargo install cargo-apk
    cargo apk run --lib

## iOS
Needs a Mac with Xcode: `sh build-ios.sh` (simulator). A real iPhone also needs code signing with an Apple ID.

## Not on phones
Website blocker and choosing your own photo.

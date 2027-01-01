#!/bin/sh
# Runs on a Mac with Xcode. Builds for the iPhone simulator; open a simulator first.
set -e
rustup target add aarch64-apple-ios-sim
cargo build --release --target aarch64-apple-ios-sim
APP=target/RiseUp.app
mkdir -p $APP
cp target/aarch64-apple-ios-sim/release/riseup $APP/
cat > $APP/Info.plist <<P
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>com.riseup.app</string>
<key>CFBundleExecutable</key><string>riseup</string>
<key>CFBundleName</key><string>RiseUp (Beta)</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>UILaunchScreen</key><dict/>
</dict></plist>
P
xcrun simctl install booted $APP
xcrun simctl launch booted com.riseup.app

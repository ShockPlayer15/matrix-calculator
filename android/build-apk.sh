#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ANDROID_DIR="$ROOT_DIR/android"
JNI_DIR="$ANDROID_DIR/rust-jni"
APP_DIR="$ANDROID_DIR/app"
BUILD_DIR="$ANDROID_DIR/build"
DIST_DIR="$ROOT_DIR/dist"
KEYSTORE_DIR="$ANDROID_DIR/keystore"
KEYSTORE_FILE="$KEYSTORE_DIR/release.jks"

SDK_HOME="${ANDROID_HOME:-/opt/android-sdk}"
BUILD_TOOLS="$SDK_HOME/build-tools/35.0.0"
PLATFORM_JAR="$SDK_HOME/platforms/android-35/android.jar"
NDK_LLVM_BIN="$SDK_HOME/ndk/28.2.13676358/toolchains/llvm/prebuilt/linux-x86_64/bin"
READELF="$NDK_LLVM_BIN/llvm-readelf"

echo "==> [1/6] Building Rust JNI libraries (arm64-v8a, armeabi-v7a, x86_64)..."
cargo build --manifest-path "$JNI_DIR/Cargo.toml" --release --target aarch64-linux-android
cargo build --manifest-path "$JNI_DIR/Cargo.toml" --release --target armv7-linux-androideabi
cargo build --manifest-path "$JNI_DIR/Cargo.toml" --release --target x86_64-linux-android

rm -rf "$BUILD_DIR"
mkdir -p \
  "$BUILD_DIR/res_compiled" \
  "$BUILD_DIR/gen" \
  "$BUILD_DIR/classes" \
  "$BUILD_DIR/dex" \
  "$BUILD_DIR/apk_stage/lib/arm64-v8a" \
  "$BUILD_DIR/apk_stage/lib/armeabi-v7a" \
  "$BUILD_DIR/apk_stage/lib/x86_64" \
  "$DIST_DIR" \
  "$KEYSTORE_DIR"

cp "$JNI_DIR/target/aarch64-linux-android/release/libmatrix_calculator_jni.so" \
   "$BUILD_DIR/apk_stage/lib/arm64-v8a/libmatrix_calculator_jni.so"
cp "$JNI_DIR/target/armv7-linux-androideabi/release/libmatrix_calculator_jni.so" \
   "$BUILD_DIR/apk_stage/lib/armeabi-v7a/libmatrix_calculator_jni.so"
cp "$JNI_DIR/target/x86_64-linux-android/release/libmatrix_calculator_jni.so" \
   "$BUILD_DIR/apk_stage/lib/x86_64/libmatrix_calculator_jni.so"

echo "==> [2/6] Verifying ELF dependencies & 16 KB page alignment..."
for abi in arm64-v8a armeabi-v7a x86_64; do
  so="$BUILD_DIR/apk_stage/lib/$abi/libmatrix_calculator_jni.so"
  echo "--- $abi NEEDED ---"
  "$READELF" -d "$so" | grep NEEDED
  if "$READELF" -d "$so" | grep -q "libc++_shared"; then
    echo "ERROR: $abi dynamically depends on libc++_shared.so" >&2
    exit 1
  fi
done
echo "--- arm64-v8a LOAD segments ---"
"$READELF" -l "$BUILD_DIR/apk_stage/lib/arm64-v8a/libmatrix_calculator_jni.so" | grep -E "LOAD|Align" | head -n 10

echo "==> [3/6] Compiling Android resources with aapt2..."
"$BUILD_TOOLS/aapt2" compile --dir "$APP_DIR/src/main/res" -o "$BUILD_DIR/res.zip"
"$BUILD_TOOLS/aapt2" link \
  --manifest "$APP_DIR/src/main/AndroidManifest.xml" \
  -I "$PLATFORM_JAR" \
  --java "$BUILD_DIR/gen" \
  -o "$BUILD_DIR/unaligned.apk" \
  "$BUILD_DIR/res.zip"

echo "==> [4/6] Compiling Java & packaging classes.dex with d8..."
find "$APP_DIR/src/main/java" "$BUILD_DIR/gen" -name "*.java" > "$BUILD_DIR/sources.txt"
javac -source 11 -target 11 -classpath "$PLATFORM_JAR" -d "$BUILD_DIR/classes" @"$BUILD_DIR/sources.txt"
"$BUILD_TOOLS/d8" --release --min-api 24 --lib "$PLATFORM_JAR" --output "$BUILD_DIR/dex" \
  $(find "$BUILD_DIR/classes" -name "*.class")

cp "$BUILD_DIR/dex/classes.dex" "$BUILD_DIR/apk_stage/classes.dex"

echo "==> [5/6] Packaging APK, aligning to 16 KB boundary, and signing..."
(
  cd "$BUILD_DIR/apk_stage"
  zip -q -0 -r "$BUILD_DIR/unaligned.apk" classes.dex lib
)

"$BUILD_TOOLS/zipalign" -P 16 -f 4 "$BUILD_DIR/unaligned.apk" "$BUILD_DIR/aligned.apk"

if [ ! -f "$KEYSTORE_FILE" ]; then
  keytool -genkeypair -v \
    -keystore "$KEYSTORE_FILE" \
    -storepass android123 \
    -keypass android123 \
    -alias matrixcalc \
    -keyalg RSA \
    -keysize 2048 \
    -validity 10000 \
    -dname "CN=ShockPlayer15, O=MatrixCalculator, C=US"
fi

"$BUILD_TOOLS/apksigner" sign \
  --ks "$KEYSTORE_FILE" \
  --ks-pass pass:android123 \
  --ks-key-alias matrixcalc \
  --key-pass pass:android123 \
  --out "$DIST_DIR/matrix_calculator.apk" \
  "$BUILD_DIR/aligned.apk"

echo "==> [6/6] Verifying signed APK..."
"$BUILD_TOOLS/zipalign" -c -P 16 4 "$DIST_DIR/matrix_calculator.apk"
"$BUILD_TOOLS/apksigner" verify --verbose --print-certs "$DIST_DIR/matrix_calculator.apk"
"$BUILD_TOOLS/aapt2" dump badging "$DIST_DIR/matrix_calculator.apk" | grep -E "package:|sdkVersion|targetSdkVersion|launchable-activity|native-code"
ls -lh "$DIST_DIR/matrix_calculator.apk"
sha256sum "$DIST_DIR/matrix_calculator.apk"

package com.shockplayer15.matrixcalculator;

public final class NativeEngine {
    static {
        System.loadLibrary("matrix_calculator_jni");
    }

    private NativeEngine() {}

    public static native String calculateJson(String requestJson);

    public static native String parseMatrixJson(String text);

    public static native String engineVersion();
}

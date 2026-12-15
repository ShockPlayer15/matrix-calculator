package com.shockplayer15.matrixcalculator;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.widget.LinearLayout;

public class MatrixBracketView extends LinearLayout {
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private float density = 1f;

    public MatrixBracketView(Context context) {
        super(context);
        density = context.getResources().getDisplayMetrics().density;
        setOrientation(VERTICAL);
        setWillNotDraw(false);
        int padH = Math.round(12f * density);
        int padV = Math.round(8f * density);
        setPadding(padH, padV, padH, padV);
        paint.setStyle(Paint.Style.STROKE);
        paint.setStrokeWidth(2.2f * density);
        paint.setStrokeCap(Paint.Cap.SQUARE);
        paint.setColor(0xFF3B3A35);
    }

    public void setBracketColor(int color) {
        paint.setColor(color);
        invalidate();
    }

    @Override
    protected void dispatchDraw(Canvas canvas) {
        super.dispatchDraw(canvas);
        float w = getWidth();
        float h = getHeight();
        if (w <= 0f || h <= 0f) {
            return;
        }
        float inset = 2f * density;
        float arm = 8f * density;
        float left = inset;
        float right = w - inset;
        float top = inset;
        float bottom = h - inset;

        // Left square bracket '['
        canvas.drawLine(left + arm, top, left, top, paint);
        canvas.drawLine(left, top, left, bottom, paint);
        canvas.drawLine(left, bottom, left + arm, bottom, paint);

        // Right square bracket ']'
        canvas.drawLine(right - arm, top, right, top, paint);
        canvas.drawLine(right, top, right, bottom, paint);
        canvas.drawLine(right, bottom, right - arm, bottom, paint);
    }
}

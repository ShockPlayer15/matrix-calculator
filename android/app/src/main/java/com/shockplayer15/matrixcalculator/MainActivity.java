package com.shockplayer15.matrixcalculator;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.res.Configuration;
import android.graphics.Color;
import android.graphics.Insets;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.text.Editable;
import android.text.InputType;
import android.text.TextWatcher;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.widget.Button;
import android.widget.EditText;
import android.widget.GridLayout;
import android.widget.HorizontalScrollView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Random;

public class MainActivity extends Activity {
    private static final int MIN_DIM = 1;
    private static final int MAX_DIM = 8;

    private enum Op {
        ADD("add", "+", "A + B"),
        SUB("sub", "−", "A − B"),
        MUL("mul", "×", "A × B"),
        SCALE("scale", "·", "k · A"),
        TRANSPOSE("transpose", "ᵀ", "Aᵀ");

        final String wire;
        final String symbol;
        final String label;

        Op(String wire, String symbol, String label) {
            this.wire = wire;
            this.symbol = symbol;
            this.label = label;
        }
    }

    private static final class HistoryItem {
        final String label;
        final Op op;
        final double[][] a;
        final double[][] b;
        final String scalarText;

        HistoryItem(String label, Op op, double[][] a, double[][] b, String scalarText) {
            this.label = label;
            this.op = op;
            this.a = a;
            this.b = b;
            this.scalarText = scalarText;
        }
    }

    private static final class Palette {
        final int bg;
        final int card;
        final int surfaceMuted;
        final int border;
        final int ink;
        final int muted;
        final int accent;
        final int accentInk;
        final int okBg;
        final int okFg;
        final int errBg;
        final int errFg;
        final int rowHl;
        final int colHl;
        final int bothHl;
        final int bracket;

        private Palette(boolean dark) {
            if (dark) {
                bg = 0xFF141514;
                card = 0xFF1C1D1B;
                surfaceMuted = 0xFF252724;
                border = 0xFF353833;
                ink = 0xFFECEBE6;
                muted = 0xFF9F9E96;
                accent = 0xFF6AA4D9;
                accentInk = 0xFF0F161D;
                okBg = 0x265BC2A2;
                okFg = 0xFF5BC2A2;
                errBg = 0x2AE57368;
                errFg = 0xFFE57368;
                rowHl = 0xFF273F56;
                colHl = 0xFF23483D;
                bothHl = 0xFF30506D;
                bracket = 0xFFC9C7BE;
            } else {
                bg = 0xFFF6F6F3;
                card = 0xFFFFFFFF;
                surfaceMuted = 0xFFF0EFE9;
                border = 0xFFDCD9CF;
                ink = 0xFF191917;
                muted = 0xFF626058;
                accent = 0xFF1F4E78;
                accentInk = 0xFFFFFFFF;
                okBg = 0xFFE2F1EC;
                okFg = 0xFF1D6B57;
                errBg = 0xFFFBE8E6;
                errFg = 0xFFB03A2E;
                rowHl = 0xFFD9E7F4;
                colHl = 0xFFD8EFE7;
                bothHl = 0xFFC7DEF3;
                bracket = 0xFF3B3A35;
            }
        }
    }

    private final Handler handler = new Handler(Looper.getMainLooper());
    private final Runnable debouncedCalc = () -> calculate(false);
    private final Random random = new Random();

    private boolean darkMode = false;
    private Op currentOp = Op.ADD;
    private String[][] cellsA = {{"1", "2"}, {"3", "4"}};
    private String[][] cellsB = {{"5", "6"}, {"7", "8"}};
    private String scalarText = "2";

    private double[][] lastResultData = null;
    private String lastFormattedResult = "";
    private int selectedResultRow = -1;
    private int selectedResultCol = -1;
    private final List<HistoryItem> history = new ArrayList<>();
    private boolean suppressWatchers = false;

    private float density = 1f;
    private LinearLayout rootLayout;
    private Button themeBtn;
    private TextView engineLabel;
    private final List<Button> opButtons = new ArrayList<>();
    private TextView compatBadge;
    private Button matchBtn;
    private Button calcBtn;

    private LinearLayout cardA;
    private TextView shapeAView;
    private TextView aRowsValView;
    private TextView aColsValView;
    private Button aRowsDecBtn;
    private Button aRowsIncBtn;
    private Button aColsDecBtn;
    private Button aColsIncBtn;
    private MatrixBracketView bracketA;
    private GridLayout gridA;
    private EditText[][] editsA;

    private LinearLayout midRow;
    private TextView opSymView;
    private Button swapBtn;

    private LinearLayout cardB;
    private TextView titleBView;
    private TextView shapeBView;
    private LinearLayout steppersB;
    private LinearLayout actionsB;
    private TextView bRowsValView;
    private TextView bColsValView;
    private Button bRowsDecBtn;
    private Button bRowsIncBtn;
    private Button bColsDecBtn;
    private Button bColsIncBtn;
    private HorizontalScrollView scrollB;
    private MatrixBracketView bracketB;
    private GridLayout gridB;
    private EditText[][] editsB;

    private LinearLayout scalarWrap;
    private EditText scalarInput;

    private LinearLayout resultCard;
    private TextView resultShapeView;
    private TextView elapsedView;
    private Button sendABtn;
    private Button sendBBtn;
    private Button copyBtn;
    private TextView errorBanner;
    private HorizontalScrollView resultScroll;
    private MatrixBracketView bracketResult;
    private GridLayout resultGrid;
    private final List<TextView> resultCellViews = new ArrayList<>();
    private TextView inspectorView;

    private LinearLayout historyCard;
    private TextView historyCountView;
    private Button clearHistoryBtn;
    private LinearLayout historyListLayout;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        density = getResources().getDisplayMetrics().density;
        int nightFlags = getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK;
        darkMode = (nightFlags == Configuration.UI_MODE_NIGHT_YES);

        buildUi();
        applyTheme();
        renderEditor(true);
        renderEditor(false);
        updateOpLayout();
        calculate(true);
    }

    @Override
    protected void onDestroy() {
        handler.removeCallbacks(debouncedCalc);
        super.onDestroy();
    }

    private int dp(int value) {
        return Math.round(value * density);
    }

    private GradientDrawable roundedBox(int fillColor, int strokeColor, int radiusDp) {
        GradientDrawable gd = new GradientDrawable();
        gd.setColor(fillColor);
        gd.setCornerRadius(dp(radiusDp));
        if (strokeColor != Color.TRANSPARENT) {
            gd.setStroke(Math.max(1, dp(1)), strokeColor);
        }
        return gd;
    }

    private void buildUi() {
        rootLayout = new LinearLayout(this);
        rootLayout.setOrientation(LinearLayout.VERTICAL);

        ScrollView mainScroll = new ScrollView(this);
        mainScroll.setFillViewport(true);
        LinearLayout content = new LinearLayout(this);
        content.setOrientation(LinearLayout.VERTICAL);
        int pad = dp(14);
        content.setPadding(pad, dp(10), pad, dp(24));
        mainScroll.addView(content, new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        rootLayout.setOnApplyWindowInsetsListener((v, insets) -> {
            if (Build.VERSION.SDK_INT >= 30) {
                Insets sys = insets.getInsets(
                        WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                v.setPadding(sys.left, sys.top, sys.right, sys.bottom);
            } else {
                v.setPadding(
                        insets.getSystemWindowInsetLeft(),
                        insets.getSystemWindowInsetTop(),
                        insets.getSystemWindowInsetRight(),
                        insets.getSystemWindowInsetBottom());
            }
            return insets;
        });

        // Header
        LinearLayout header = new LinearLayout(this);
        header.setOrientation(LinearLayout.HORIZONTAL);
        header.setGravity(Gravity.CENTER_VERTICAL);
        LinearLayout titleBox = new LinearLayout(this);
        titleBox.setOrientation(LinearLayout.VERTICAL);
        TextView titleView = new TextView(this);
        titleView.setText("Matrix Calculator");
        titleView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 20);
        titleView.setTypeface(Typeface.DEFAULT_BOLD);
        engineLabel = new TextView(this);
        engineLabel.setText(safeEngineVersion());
        engineLabel.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        engineLabel.setTypeface(Typeface.MONOSPACE);
        titleBox.addView(titleView);
        titleBox.addView(engineLabel);
        LinearLayout.LayoutParams titleLp = new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        header.addView(titleBox, titleLp);

        themeBtn = makeButton("Theme", v -> {
            darkMode = !darkMode;
            applyTheme();
        });
        header.addView(themeBtn);
        content.addView(header);
        addSpace(content, 10);

        // Operation bar
        LinearLayout opCard = makeCard();
        HorizontalScrollView opScroll = new HorizontalScrollView(this);
        opScroll.setHorizontalScrollBarEnabled(false);
        LinearLayout opRow = new LinearLayout(this);
        opRow.setOrientation(LinearLayout.HORIZONTAL);
        opButtons.clear();
        for (Op op : Op.values()) {
            Button btn = makeButton(op.label, v -> {
                currentOp = op;
                updateOpLayout();
                calculate(true);
            });
            btn.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
            lp.rightMargin = dp(6);
            opRow.addView(btn, lp);
            opButtons.add(btn);
        }
        opScroll.addView(opRow);
        opCard.addView(opScroll);
        addSpace(opCard, 8);

        LinearLayout compatRow = new LinearLayout(this);
        compatRow.setOrientation(LinearLayout.HORIZONTAL);
        compatRow.setGravity(Gravity.CENTER_VERTICAL);
        compatBadge = new TextView(this);
        compatBadge.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        compatBadge.setTypeface(Typeface.MONOSPACE);
        compatBadge.setPadding(dp(10), dp(6), dp(10), dp(6));
        LinearLayout.LayoutParams badgeLp = new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        badgeLp.rightMargin = dp(8);
        compatRow.addView(compatBadge, badgeLp);

        matchBtn = makeButton("Match", v -> matchDimensions());
        matchBtn.setVisibility(View.GONE);
        LinearLayout.LayoutParams matchLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        matchLp.rightMargin = dp(6);
        compatRow.addView(matchBtn, matchLp);

        calcBtn = makeButton("Calculate", v -> calculate(true));
        compatRow.addView(calcBtn);
        opCard.addView(compatRow);
        content.addView(opCard);
        addSpace(content, 10);

        // Matrix A card
        cardA = makeCard();
        buildMatrixCardUi(cardA, true);
        content.addView(cardA);
        addSpace(content, 8);

        // Mid operator + swap row
        midRow = new LinearLayout(this);
        midRow.setOrientation(LinearLayout.HORIZONTAL);
        midRow.setGravity(Gravity.CENTER_VERTICAL);
        opSymView = new TextView(this);
        opSymView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 22);
        opSymView.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        opSymView.setPadding(dp(6), 0, dp(12), 0);
        LinearLayout.LayoutParams symLp = new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        midRow.addView(opSymView, symLp);
        swapBtn = makeButton("Swap A ⇄ B", v -> swapMatrices());
        midRow.addView(swapBtn);
        content.addView(midRow);
        addSpace(content, 8);

        // Matrix B / Scalar k card
        cardB = makeCard();
        buildMatrixCardUi(cardB, false);
        content.addView(cardB);
        addSpace(content, 10);

        // Result card
        resultCard = makeCard();
        buildResultCardUi(resultCard);
        content.addView(resultCard);
        addSpace(content, 10);

        // History card
        historyCard = makeCard();
        buildHistoryCardUi(historyCard);
        content.addView(historyCard);

        rootLayout.addView(mainScroll, new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        setContentView(rootLayout);
    }

    private void buildMatrixCardUi(LinearLayout card, boolean isA) {
        LinearLayout head = new LinearLayout(this);
        head.setOrientation(LinearLayout.HORIZONTAL);
        head.setGravity(Gravity.CENTER_VERTICAL);

        TextView title = new TextView(this);
        title.setText(isA ? "Matrix A" : "Matrix B");
        title.setTextSize(TypedValue.COMPLEX_UNIT_SP, 16);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        TextView shape = new TextView(this);
        shape.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        shape.setTypeface(Typeface.MONOSPACE);
        shape.setPadding(dp(8), 0, 0, 0);

        LinearLayout titleGroup = new LinearLayout(this);
        titleGroup.setOrientation(LinearLayout.HORIZONTAL);
        titleGroup.setGravity(Gravity.CENTER_VERTICAL);
        titleGroup.addView(title);
        titleGroup.addView(shape);
        head.addView(titleGroup, new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        LinearLayout steppers = new LinearLayout(this);
        steppers.setOrientation(LinearLayout.HORIZONTAL);
        steppers.setGravity(Gravity.CENTER_VERTICAL);

        TextView rLab = makeSmallLabel("R");
        Button rDec = makeStepperBtn("−", v -> resizeMatrix(isA, getRows(isA) - 1, getCols(isA)));
        TextView rVal = makeDimVal();
        Button rInc = makeStepperBtn("+", v -> resizeMatrix(isA, getRows(isA) + 1, getCols(isA)));

        TextView cLab = makeSmallLabel("C");
        cLab.setPadding(dp(10), 0, dp(4), 0);
        Button cDec = makeStepperBtn("−", v -> resizeMatrix(isA, getRows(isA), getCols(isA) - 1));
        TextView cVal = makeDimVal();
        Button cInc = makeStepperBtn("+", v -> resizeMatrix(isA, getRows(isA), getCols(isA) + 1));

        steppers.addView(rLab);
        steppers.addView(rDec);
        steppers.addView(rVal);
        steppers.addView(rInc);
        steppers.addView(cLab);
        steppers.addView(cDec);
        steppers.addView(cVal);
        steppers.addView(cInc);
        head.addView(steppers);
        card.addView(head);
        addSpace(card, 8);

        HorizontalScrollView actionsScroll = new HorizontalScrollView(this);
        actionsScroll.setHorizontalScrollBarEnabled(false);
        LinearLayout actions = new LinearLayout(this);
        actions.setOrientation(LinearLayout.HORIZONTAL);
        actions.addView(makeActionChip("Identity", v -> fillMatrix(isA, 1)));
        actions.addView(makeActionChip("Random", v -> fillMatrix(isA, 2)));
        actions.addView(makeActionChip("Zero", v -> fillMatrix(isA, 0)));
        actions.addView(makeActionChip("Paste", v -> showPasteDialog(isA)));
        actionsScroll.addView(actions);
        card.addView(actionsScroll);
        addSpace(card, 10);

        HorizontalScrollView scroll = new HorizontalScrollView(this);
        MatrixBracketView bracket = new MatrixBracketView(this);
        GridLayout grid = new GridLayout(this);
        bracket.addView(grid);
        scroll.addView(bracket);
        card.addView(scroll);

        if (isA) {
            shapeAView = shape;
            aRowsValView = rVal;
            aColsValView = cVal;
            aRowsDecBtn = rDec;
            aRowsIncBtn = rInc;
            aColsDecBtn = cDec;
            aColsIncBtn = cInc;
            bracketA = bracket;
            gridA = grid;
        } else {
            titleBView = title;
            shapeBView = shape;
            steppersB = steppers;
            actionsB = actions;
            bRowsValView = rVal;
            bColsValView = cVal;
            bRowsDecBtn = rDec;
            bRowsIncBtn = rInc;
            bColsDecBtn = cDec;
            bColsIncBtn = cInc;
            scrollB = scroll;
            bracketB = bracket;
            gridB = grid;

            scalarWrap = new LinearLayout(this);
            scalarWrap.setOrientation(LinearLayout.VERTICAL);
            scalarWrap.setVisibility(View.GONE);
            TextView scalarPrompt = new TextView(this);
            scalarPrompt.setText("Scalar multiplier k");
            scalarPrompt.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
            scalarWrap.addView(scalarPrompt);
            addSpace(scalarWrap, 6);

            scalarInput = new EditText(this);
            scalarInput.setInputType(InputType.TYPE_CLASS_NUMBER
                    | InputType.TYPE_NUMBER_FLAG_DECIMAL
                    | InputType.TYPE_NUMBER_FLAG_SIGNED);
            scalarInput.setTypeface(Typeface.MONOSPACE);
            scalarInput.setTextSize(TypedValue.COMPLEX_UNIT_SP, 16);
            scalarInput.setSelectAllOnFocus(true);
            scalarInput.setText(scalarText);
            scalarInput.setPadding(dp(12), dp(8), dp(12), dp(8));
            scalarInput.addTextChangedListener(new TextWatcher() {
                @Override
                public void beforeTextChanged(CharSequence s, int start, int count, int after) {}

                @Override
                public void onTextChanged(CharSequence s, int start, int before, int count) {}

                @Override
                public void afterTextChanged(Editable s) {
                    if (suppressWatchers) return;
                    scalarText = s.toString();
                    scheduleCalculate();
                }
            });
            scalarWrap.addView(scalarInput, new LinearLayout.LayoutParams(
                    dp(160), ViewGroup.LayoutParams.WRAP_CONTENT));
            addSpace(scalarWrap, 8);

            LinearLayout presetRow = new LinearLayout(this);
            presetRow.setOrientation(LinearLayout.HORIZONTAL);
            for (String preset : new String[]{"-1", "0.5", "2", "10"}) {
                Button pBtn = makeActionChip(preset, v -> {
                    suppressWatchers = true;
                    scalarText = preset;
                    scalarInput.setText(preset);
                    suppressWatchers = false;
                    calculate(true);
                });
                presetRow.addView(pBtn);
            }
            scalarWrap.addView(presetRow);
            card.addView(scalarWrap);
        }
    }

    private void buildResultCardUi(LinearLayout card) {
        LinearLayout head = new LinearLayout(this);
        head.setOrientation(LinearLayout.HORIZONTAL);
        head.setGravity(Gravity.CENTER_VERTICAL);

        LinearLayout titleGroup = new LinearLayout(this);
        titleGroup.setOrientation(LinearLayout.HORIZONTAL);
        titleGroup.setGravity(Gravity.CENTER_VERTICAL);
        TextView title = new TextView(this);
        title.setText("Result");
        title.setTextSize(TypedValue.COMPLEX_UNIT_SP, 16);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        resultShapeView = new TextView(this);
        resultShapeView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        resultShapeView.setTypeface(Typeface.MONOSPACE);
        resultShapeView.setPadding(dp(8), 0, dp(8), 0);
        elapsedView = new TextView(this);
        elapsedView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        elapsedView.setTypeface(Typeface.MONOSPACE);
        titleGroup.addView(title);
        titleGroup.addView(resultShapeView);
        titleGroup.addView(elapsedView);
        head.addView(titleGroup, new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        card.addView(head);
        addSpace(card, 8);

        HorizontalScrollView resActionsScroll = new HorizontalScrollView(this);
        resActionsScroll.setHorizontalScrollBarEnabled(false);
        LinearLayout resActions = new LinearLayout(this);
        resActions.setOrientation(LinearLayout.HORIZONTAL);
        sendABtn = makeActionChip("Send → A", v -> sendResultTo(true));
        sendBBtn = makeActionChip("Send → B", v -> sendResultTo(false));
        copyBtn = makeActionChip("Copy", v -> copyResultToClipboard());
        resActions.addView(sendABtn);
        resActions.addView(sendBBtn);
        resActions.addView(copyBtn);
        resActionsScroll.addView(resActions);
        card.addView(resActionsScroll);
        addSpace(card, 10);

        errorBanner = new TextView(this);
        errorBanner.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        errorBanner.setTypeface(Typeface.MONOSPACE);
        errorBanner.setPadding(dp(12), dp(10), dp(12), dp(10));
        errorBanner.setVisibility(View.GONE);
        card.addView(errorBanner);

        resultScroll = new HorizontalScrollView(this);
        bracketResult = new MatrixBracketView(this);
        resultGrid = new GridLayout(this);
        bracketResult.addView(resultGrid);
        resultScroll.addView(bracketResult);
        card.addView(resultScroll);
        addSpace(card, 10);

        inspectorView = new TextView(this);
        inspectorView.setText("Tap any result cell to inspect contributing terms.");
        inspectorView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        inspectorView.setTypeface(Typeface.MONOSPACE);
        inspectorView.setPadding(dp(10), dp(8), dp(10), dp(8));
        card.addView(inspectorView);
    }

    private void buildHistoryCardUi(LinearLayout card) {
        LinearLayout head = new LinearLayout(this);
        head.setOrientation(LinearLayout.HORIZONTAL);
        head.setGravity(Gravity.CENTER_VERTICAL);
        TextView title = new TextView(this);
        title.setText("Recent Calculations");
        title.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        historyCountView = new TextView(this);
        historyCountView.setText("0");
        historyCountView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        historyCountView.setTypeface(Typeface.MONOSPACE);
        historyCountView.setPadding(dp(8), 0, 0, 0);

        LinearLayout left = new LinearLayout(this);
        left.setOrientation(LinearLayout.HORIZONTAL);
        left.setGravity(Gravity.CENTER_VERTICAL);
        left.addView(title);
        left.addView(historyCountView);
        head.addView(left, new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        clearHistoryBtn = makeButton("Clear", v -> {
            history.clear();
            renderHistory();
        });
        head.addView(clearHistoryBtn);
        card.addView(head);
        addSpace(card, 8);

        HorizontalScrollView scroll = new HorizontalScrollView(this);
        scroll.setHorizontalScrollBarEnabled(false);
        historyListLayout = new LinearLayout(this);
        historyListLayout.setOrientation(LinearLayout.HORIZONTAL);
        scroll.addView(historyListLayout);
        card.addView(scroll);
    }

    private LinearLayout makeCard() {
        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        int p = dp(12);
        card.setPadding(p, p, p, p);
        return card;
    }

    private Button makeButton(String text, View.OnClickListener listener) {
        Button b = new Button(this);
        b.setText(text);
        b.setAllCaps(false);
        b.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        b.setMinimumHeight(dp(36));
        b.setMinHeight(dp(36));
        b.setMinimumWidth(dp(40));
        b.setMinWidth(dp(40));
        b.setPadding(dp(12), dp(6), dp(12), dp(6));
        b.setStateListAnimator(null);
        b.setOnClickListener(listener);
        return b;
    }

    private Button makeStepperBtn(String text, View.OnClickListener listener) {
        Button b = makeButton(text, listener);
        b.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        b.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15);
        b.setPadding(dp(8), dp(2), dp(8), dp(2));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(dp(34), dp(34));
        b.setLayoutParams(lp);
        return b;
    }

    private Button makeActionChip(String text, View.OnClickListener listener) {
        Button b = makeButton(text, listener);
        b.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        b.setPadding(dp(10), dp(4), dp(10), dp(4));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, dp(34));
        lp.rightMargin = dp(6);
        b.setLayoutParams(lp);
        return b;
    }

    private TextView makeSmallLabel(String text) {
        TextView tv = new TextView(this);
        tv.setText(text);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        tv.setPadding(0, 0, dp(4), 0);
        return tv;
    }

    private TextView makeDimVal() {
        TextView tv = new TextView(this);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        tv.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        tv.setGravity(Gravity.CENTER);
        tv.setMinWidth(dp(22));
        return tv;
    }

    private void addSpace(LinearLayout parent, int heightDp) {
        View spacer = new View(this);
        parent.addView(spacer, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(heightDp)));
    }

    private int getRows(boolean isA) {
        return isA ? cellsA.length : cellsB.length;
    }

    private int getCols(boolean isA) {
        return isA ? cellsA[0].length : cellsB[0].length;
    }

    private void resizeMatrix(boolean isA, int newRows, int newCols) {
        int rows = Math.max(MIN_DIM, Math.min(MAX_DIM, newRows));
        int cols = Math.max(MIN_DIM, Math.min(MAX_DIM, newCols));
        String[][] src = isA ? cellsA : cellsB;
        String[][] next = new String[rows][cols];
        for (int r = 0; r < rows; r++) {
            for (int c = 0; c < cols; c++) {
                if (r < src.length && c < src[0].length) {
                    next[r][c] = src[r][c];
                } else {
                    next[r][c] = "0";
                }
            }
        }
        if (isA) {
            cellsA = next;
        } else {
            cellsB = next;
        }
        clearSelection();
        renderEditor(isA);
        updateCompatibility();
        calculate(false);
    }

    private void fillMatrix(boolean isA, int kind) {
        String[][] target = isA ? cellsA : cellsB;
        int rows = target.length;
        int cols = target[0].length;
        for (int r = 0; r < rows; r++) {
            for (int c = 0; c < cols; c++) {
                if (kind == 0) {
                    target[r][c] = "0";
                } else if (kind == 1) {
                    target[r][c] = (r == c) ? "1" : "0";
                } else {
                    target[r][c] = String.valueOf(random.nextInt(19) - 9);
                }
            }
        }
        clearSelection();
        renderEditor(isA);
        calculate(true);
    }

    private void swapMatrices() {
        String[][] tmp = cellsA;
        cellsA = cellsB;
        cellsB = tmp;
        clearSelection();
        renderEditor(true);
        renderEditor(false);
        updateCompatibility();
        calculate(true);
    }

    private void matchDimensions() {
        int ar = cellsA.length;
        int ac = cellsA[0].length;
        if (currentOp == Op.ADD || currentOp == Op.SUB) {
            resizeMatrix(false, ar, ac);
            calculate(true);
        } else if (currentOp == Op.MUL) {
            resizeMatrix(false, ac, cellsB[0].length);
            calculate(true);
        }
    }

    private void sendResultTo(boolean toA) {
        if (lastResultData == null) return;
        int rows = lastResultData.length;
        int cols = lastResultData[0].length;
        String[][] copy = new String[rows][cols];
        for (int r = 0; r < rows; r++) {
            for (int c = 0; c < cols; c++) {
                copy[r][c] = formatDisplayNumber(lastResultData[r][c]);
            }
        }
        if (toA) {
            cellsA = copy;
        } else {
            cellsB = copy;
        }
        clearSelection();
        renderEditor(toA);
        updateCompatibility();
        calculate(false);
    }

    private void showPasteDialog(boolean isA) {
        EditText input = new EditText(this);
        input.setTypeface(Typeface.MONOSPACE);
        input.setHint("e.g. 1 2; 3 4  or  1, 2\n3, 4");
        input.setMinLines(4);
        input.setGravity(Gravity.TOP | Gravity.START);
        input.setPadding(dp(14), dp(10), dp(14), dp(10));

        new AlertDialog.Builder(this)
                .setTitle(isA ? "Paste Matrix A" : "Paste Matrix B")
                .setMessage("Separate rows by ';' or newlines, and numbers by spaces or commas (max 8×8):")
                .setView(input)
                .setPositiveButton("Apply", (dialog, which) -> {
                    String raw = input.getText().toString();
                    try {
                        String respJson = NativeEngine.parseMatrixJson(raw);
                        JSONObject obj = new JSONObject(respJson);
                        if (!obj.optBoolean("ok", false)) {
                            Toast.makeText(
                                    this,
                                    obj.optString("error", "Invalid matrix input"),
                                    Toast.LENGTH_LONG).show();
                            return;
                        }
                        JSONArray arr = obj.getJSONArray("data");
                        int rows = arr.length();
                        int cols = arr.getJSONArray(0).length();
                        String[][] next = new String[rows][cols];
                        for (int r = 0; r < rows; r++) {
                            JSONArray row = arr.getJSONArray(r);
                            for (int c = 0; c < cols; c++) {
                                next[r][c] = formatDisplayNumber(row.getDouble(c));
                            }
                        }
                        if (isA) {
                            cellsA = next;
                        } else {
                            cellsB = next;
                        }
                        clearSelection();
                        renderEditor(isA);
                        updateCompatibility();
                        calculate(true);
                    } catch (Exception e) {
                        Toast.makeText(this, "Parse error: " + e.getMessage(), Toast.LENGTH_LONG).show();
                    }
                })
                .setNegativeButton("Cancel", null)
                .show();
    }

    private void renderEditor(boolean isA) {
        String[][] cells = isA ? cellsA : cellsB;
        int rows = cells.length;
        int cols = cells[0].length;
        GridLayout grid = isA ? gridA : gridB;
        TextView shapeView = isA ? shapeAView : shapeBView;
        TextView rValView = isA ? aRowsValView : bRowsValView;
        TextView cValView = isA ? aColsValView : bColsValView;
        Button rDec = isA ? aRowsDecBtn : bRowsDecBtn;
        Button rInc = isA ? aRowsIncBtn : bRowsIncBtn;
        Button cDec = isA ? aColsDecBtn : bColsDecBtn;
        Button cInc = isA ? aColsIncBtn : bColsIncBtn;

        shapeView.setText(rows + "×" + cols);
        rValView.setText(String.valueOf(rows));
        cValView.setText(String.valueOf(cols));
        rDec.setEnabled(rows > MIN_DIM);
        rInc.setEnabled(rows < MAX_DIM);
        cDec.setEnabled(cols > MIN_DIM);
        cInc.setEnabled(cols < MAX_DIM);

        grid.removeAllViews();
        grid.setRowCount(rows);
        grid.setColumnCount(cols);

        EditText[][] edits = new EditText[rows][cols];
        Palette pal = new Palette(darkMode);
        int cellW = dp(60);
        int margin = dp(3);

        suppressWatchers = true;
        for (int r = 0; r < rows; r++) {
            for (int c = 0; c < cols; c++) {
                final int rr = r;
                final int cc = c;
                EditText et = new EditText(this);
                et.setInputType(InputType.TYPE_CLASS_NUMBER
                        | InputType.TYPE_NUMBER_FLAG_DECIMAL
                        | InputType.TYPE_NUMBER_FLAG_SIGNED);
                et.setTypeface(Typeface.MONOSPACE);
                et.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14);
                et.setGravity(Gravity.END | Gravity.CENTER_VERTICAL);
                et.setSingleLine(true);
                et.setSelectAllOnFocus(true);
                et.setPadding(dp(6), dp(6), dp(6), dp(6));
                et.setTextColor(pal.ink);
                et.setBackground(roundedBox(pal.surfaceMuted, pal.border, 6));
                et.setText(cells[r][c]);
                et.addTextChangedListener(new TextWatcher() {
                    @Override
                    public void beforeTextChanged(CharSequence s, int start, int count, int after) {}

                    @Override
                    public void onTextChanged(CharSequence s, int start, int before, int count) {}

                    @Override
                    public void afterTextChanged(Editable s) {
                        if (suppressWatchers) return;
                        String[][] live = isA ? cellsA : cellsB;
                        if (rr < live.length && cc < live[0].length) {
                            live[rr][cc] = s.toString();
                        }
                        scheduleCalculate();
                    }
                });

                GridLayout.LayoutParams lp = new GridLayout.LayoutParams(
                        GridLayout.spec(r), GridLayout.spec(c));
                lp.width = cellW;
                lp.height = dp(38);
                lp.setMargins(margin, margin, margin, margin);
                grid.addView(et, lp);
                edits[r][c] = et;
            }
        }
        suppressWatchers = false;

        if (isA) {
            editsA = edits;
        } else {
            editsB = edits;
        }
        applyCellHighlights();
    }

    private void updateOpLayout() {
        opSymView.setText(currentOp.symbol);
        if (currentOp == Op.TRANSPOSE) {
            midRow.setVisibility(View.GONE);
            cardB.setVisibility(View.GONE);
        } else if (currentOp == Op.SCALE) {
            midRow.setVisibility(View.VISIBLE);
            swapBtn.setVisibility(View.GONE);
            cardB.setVisibility(View.VISIBLE);
            titleBView.setText("Scalar k");
            shapeBView.setVisibility(View.GONE);
            steppersB.setVisibility(View.GONE);
            actionsB.setVisibility(View.GONE);
            scrollB.setVisibility(View.GONE);
            scalarWrap.setVisibility(View.VISIBLE);
        } else {
            midRow.setVisibility(View.VISIBLE);
            swapBtn.setVisibility(View.VISIBLE);
            cardB.setVisibility(View.VISIBLE);
            titleBView.setText("Matrix B");
            shapeBView.setVisibility(View.VISIBLE);
            steppersB.setVisibility(View.VISIBLE);
            actionsB.setVisibility(View.VISIBLE);
            scrollB.setVisibility(View.VISIBLE);
            scalarWrap.setVisibility(View.GONE);
        }
        styleOpButtons(new Palette(darkMode));
        updateCompatibility();
    }

    private void updateCompatibility() {
        int ar = cellsA.length;
        int ac = cellsA[0].length;
        int br = cellsB.length;
        int bc = cellsB[0].length;
        Palette pal = new Palette(darkMode);
        boolean ok = true;
        String badge;
        String matchLabel = null;

        if (currentOp == Op.ADD || currentOp == Op.SUB) {
            if (ar == br && ac == bc) {
                badge = ar + "×" + ac + " " + currentOp.symbol + " " + br + "×" + bc + " → " + ar + "×" + ac;
            } else {
                ok = false;
                badge = "Mismatch: " + ar + "×" + ac + " vs " + br + "×" + bc;
                matchLabel = "Match B → " + ar + "×" + ac;
            }
        } else if (currentOp == Op.MUL) {
            if (ac == br) {
                badge = ar + "×" + ac + " × " + br + "×" + bc + " → " + ar + "×" + bc;
            } else {
                ok = false;
                badge = "Mismatch: A cols (" + ac + ") ≠ B rows (" + br + ")";
                matchLabel = "Set B rows → " + ac;
            }
        } else if (currentOp == Op.SCALE) {
            badge = "k · (" + ar + "×" + ac + ") → " + ar + "×" + ac;
        } else {
            badge = "(" + ar + "×" + ac + ")ᵀ → " + ac + "×" + ar;
        }

        compatBadge.setText(badge);
        compatBadge.setTextColor(ok ? pal.okFg : pal.errFg);
        compatBadge.setBackground(roundedBox(ok ? pal.okBg : pal.errBg, Color.TRANSPARENT, 6));
        if (matchLabel != null) {
            matchBtn.setText(matchLabel);
            matchBtn.setVisibility(View.VISIBLE);
        } else {
            matchBtn.setVisibility(View.GONE);
        }
    }

    private void scheduleCalculate() {
        handler.removeCallbacks(debouncedCalc);
        handler.postDelayed(debouncedCalc, 90);
    }

    private void calculate(boolean recordHistory) {
        handler.removeCallbacks(debouncedCalc);
        Palette pal = new Palette(darkMode);

        double[][] numA = parseEditorNumbers(cellsA, editsA, pal);
        if (numA == null) {
            showError("Fix invalid number cells in Matrix A.");
            return;
        }

        double[][] numB = null;
        if (currentOp == Op.ADD || currentOp == Op.SUB || currentOp == Op.MUL) {
            numB = parseEditorNumbers(cellsB, editsB, pal);
            if (numB == null) {
                showError("Fix invalid number cells in Matrix B.");
                return;
            }
        }

        double scalarVal = 2.0;
        if (currentOp == Op.SCALE) {
            String rawK = scalarText.trim();
            try {
                scalarVal = Double.parseDouble(rawK);
                if (!Double.isFinite(scalarVal)) throw new NumberFormatException();
                scalarInput.setBackground(roundedBox(pal.surfaceMuted, pal.border, 6));
            } catch (Exception e) {
                scalarInput.setBackground(roundedBox(pal.errBg, pal.errFg, 6));
                showError("Enter a valid finite scalar value k.");
                return;
            }
        }

        try {
            JSONObject req = new JSONObject();
            req.put("op", currentOp.wire);
            req.put("a", toJsonArray(numA));
            if (numB != null) {
                req.put("b", toJsonArray(numB));
            }
            if (currentOp == Op.SCALE) {
                req.put("scalar", scalarVal == 0.0 ? 0.0 : scalarVal);
            }

            String respStr = NativeEngine.calculateJson(req.toString());
            JSONObject resp = new JSONObject(respStr);
            if (!resp.optBoolean("ok", false)) {
                showError(resp.optString("error", "Calculation failed."));
                return;
            }

            int rRows = resp.getInt("rows");
            int rCols = resp.getInt("cols");
            JSONArray dataArr = resp.getJSONArray("data");
            double[][] resData = new double[rRows][rCols];
            for (int r = 0; r < rRows; r++) {
                JSONArray rowArr = dataArr.getJSONArray(r);
                for (int c = 0; c < rCols; c++) {
                    resData[r][c] = rowArr.getDouble(c);
                }
            }
            lastFormattedResult = resp.optString("formatted", "");
            long elapsedUs = resp.optLong("elapsed_us", 0L);

            showSuccess(resData, elapsedUs);
            if (recordHistory) {
                double[][] bSnap = numB != null ? numB : parseEditorNumbersQuiet(cellsB);
                pushHistory(currentOp, numA, bSnap, scalarText, rRows, rCols);
            }
        } catch (Exception e) {
            showError("Engine error: " + e.getMessage());
        }
    }

    private double[][] parseEditorNumbers(String[][] cells, EditText[][] edits, Palette pal) {
        int rows = cells.length;
        int cols = cells[0].length;
        double[][] out = new double[rows][cols];
        boolean allValid = true;

        for (int r = 0; r < rows; r++) {
            for (int c = 0; c < cols; c++) {
                String raw = cells[r][c].trim();
                boolean valid = false;
                try {
                    double v = Double.parseDouble(raw);
                    if (Double.isFinite(v)) {
                        out[r][c] = (v == 0.0) ? 0.0 : v;
                        valid = true;
                    }
                } catch (Exception ignored) {}

                if (!valid) {
                    allValid = false;
                }
                if (edits != null && r < edits.length && c < edits[0].length) {
                    edits[r][c].setBackground(roundedBox(
                            valid ? pal.surfaceMuted : pal.errBg,
                            valid ? pal.border : pal.errFg,
                            6));
                }
            }
        }
        return allValid ? out : null;
    }

    private double[][] parseEditorNumbersQuiet(String[][] cells) {
        int rows = cells.length;
        int cols = cells[0].length;
        double[][] out = new double[rows][cols];
        for (int r = 0; r < rows; r++) {
            for (int c = 0; c < cols; c++) {
                try {
                    double v = Double.parseDouble(cells[r][c].trim());
                    out[r][c] = Double.isFinite(v) ? (v == 0.0 ? 0.0 : v) : 0.0;
                } catch (Exception ignored) {
                    out[r][c] = 0.0;
                }
            }
        }
        return out;
    }

    private JSONArray toJsonArray(double[][] mat) throws JSONException {
        JSONArray outer = new JSONArray();
        for (double[] row : mat) {
            JSONArray inner = new JSONArray();
            for (double v : row) {
                inner.put(v == 0.0 ? 0.0 : v);
            }
            outer.put(inner);
        }
        return outer;
    }

    private void showError(String message) {
        lastResultData = null;
        lastFormattedResult = "";
        clearSelection();
        errorBanner.setText(message);
        errorBanner.setVisibility(View.VISIBLE);
        resultScroll.setVisibility(View.GONE);
        resultShapeView.setText("—");
        elapsedView.setText("");
        sendABtn.setEnabled(false);
        sendBBtn.setEnabled(false);
        copyBtn.setEnabled(false);
        inspectorView.setText("Fix dimensions or invalid cells to inspect result values.");
    }

    private void showSuccess(double[][] data, long elapsedUs) {
        lastResultData = data;
        int rows = data.length;
        int cols = data[0].length;
        if (selectedResultRow >= rows || selectedResultCol >= cols) {
            selectedResultRow = -1;
            selectedResultCol = -1;
        }

        errorBanner.setVisibility(View.GONE);
        resultScroll.setVisibility(View.VISIBLE);
        resultShapeView.setText(rows + "×" + cols);
        elapsedView.setText("Rust: " + elapsedUs + " µs");
        sendABtn.setEnabled(true);
        sendBBtn.setEnabled(true);
        copyBtn.setEnabled(true);

        resultGrid.removeAllViews();
        resultGrid.setRowCount(rows);
        resultGrid.setColumnCount(cols);
        resultCellViews.clear();

        Palette pal = new Palette(darkMode);
        int margin = dp(3);
        for (int r = 0; r < rows; r++) {
            for (int c = 0; c < cols; c++) {
                final int rr = r;
                final int cc = c;
                TextView cell = new TextView(this);
                cell.setText(formatDisplayNumber(data[r][c]));
                cell.setTypeface(Typeface.MONOSPACE);
                cell.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14);
                cell.setGravity(Gravity.END | Gravity.CENTER_VERTICAL);
                cell.setMinWidth(dp(58));
                cell.setPadding(dp(10), dp(8), dp(10), dp(8));
                cell.setTextColor(pal.ink);
                boolean selected = (selectedResultRow == r && selectedResultCol == c);
                cell.setBackground(roundedBox(
                        selected ? pal.bothHl : pal.surfaceMuted,
                        selected ? pal.accent : pal.border,
                        6));
                cell.setOnClickListener(v -> {
                    if (selectedResultRow == rr && selectedResultCol == cc) {
                        clearSelection();
                    } else {
                        selectedResultRow = rr;
                        selectedResultCol = cc;
                        applyCellHighlights();
                        updateInspector();
                    }
                });

                GridLayout.LayoutParams lp = new GridLayout.LayoutParams(
                        GridLayout.spec(r), GridLayout.spec(c));
                lp.setMargins(margin, margin, margin, margin);
                resultGrid.addView(cell, lp);
                resultCellViews.add(cell);
            }
        }
        applyCellHighlights();
        updateInspector();
    }

    private void clearSelection() {
        selectedResultRow = -1;
        selectedResultCol = -1;
        applyCellHighlights();
        updateInspector();
    }

    private void applyCellHighlights() {
        Palette pal = new Palette(darkMode);
        if (editsA != null) {
            for (int r = 0; r < editsA.length; r++) {
                for (int c = 0; c < editsA[0].length; c++) {
                    int fill = pal.surfaceMuted;
                    int stroke = pal.border;
                    if (selectedResultRow >= 0 && selectedResultCol >= 0) {
                        if ((currentOp == Op.ADD || currentOp == Op.SUB || currentOp == Op.SCALE)
                                && r == selectedResultRow && c == selectedResultCol) {
                            fill = pal.bothHl;
                            stroke = pal.accent;
                        } else if (currentOp == Op.MUL && r == selectedResultRow) {
                            fill = pal.rowHl;
                            stroke = pal.accent;
                        } else if (currentOp == Op.TRANSPOSE
                                && r == selectedResultCol && c == selectedResultRow) {
                            fill = pal.bothHl;
                            stroke = pal.accent;
                        }
                    }
                    editsA[r][c].setBackground(roundedBox(fill, stroke, 6));
                }
            }
        }

        if (editsB != null) {
            for (int r = 0; r < editsB.length; r++) {
                for (int c = 0; c < editsB[0].length; c++) {
                    int fill = pal.surfaceMuted;
                    int stroke = pal.border;
                    if (selectedResultRow >= 0 && selectedResultCol >= 0) {
                        if ((currentOp == Op.ADD || currentOp == Op.SUB)
                                && r == selectedResultRow && c == selectedResultCol) {
                            fill = pal.bothHl;
                            stroke = pal.accent;
                        } else if (currentOp == Op.MUL && c == selectedResultCol) {
                            fill = pal.colHl;
                            stroke = pal.okFg;
                        }
                    }
                    editsB[r][c].setBackground(roundedBox(fill, stroke, 6));
                }
            }
        }

        if (lastResultData != null) {
            int cols = lastResultData[0].length;
            for (int i = 0; i < resultCellViews.size(); i++) {
                int r = i / cols;
                int c = i % cols;
                boolean sel = (r == selectedResultRow && c == selectedResultCol);
                resultCellViews.get(i).setBackground(roundedBox(
                        sel ? pal.bothHl : pal.surfaceMuted,
                        sel ? pal.accent : pal.border,
                        6));
            }
        }
    }

    private void updateInspector() {
        Palette pal = new Palette(darkMode);
        if (lastResultData == null) {
            inspectorView.setTextColor(pal.muted);
            return;
        }
        if (selectedResultRow < 0 || selectedResultCol < 0) {
            inspectorView.setText("Tap any result cell to inspect contributing terms.");
            inspectorView.setTextColor(pal.muted);
            return;
        }

        int r = selectedResultRow;
        int c = selectedResultCol;
        String valStr = formatDisplayNumber(lastResultData[r][c]);
        String expr;
        if (currentOp == Op.ADD || currentOp == Op.SUB) {
            expr = String.format(Locale.US, "C[%d,%d] = %s %s %s = %s",
                    r + 1, c + 1, cellsA[r][c].trim(), currentOp.symbol, cellsB[r][c].trim(), valStr);
        } else if (currentOp == Op.MUL) {
            StringBuilder sb = new StringBuilder();
            sb.append(String.format(Locale.US, "C[%d,%d] = ", r + 1, c + 1));
            for (int k = 0; k < cellsA[0].length; k++) {
                if (k > 0) sb.append(" + ");
                sb.append("(").append(cellsA[r][k].trim()).append(" × ").append(cellsB[k][c].trim()).append(")");
            }
            sb.append(" = ").append(valStr);
            expr = sb.toString();
        } else if (currentOp == Op.SCALE) {
            expr = String.format(Locale.US, "C[%d,%d] = %s × %s = %s",
                    r + 1, c + 1, scalarText.trim(), cellsA[r][c].trim(), valStr);
        } else {
            expr = String.format(Locale.US, "C[%d,%d] = A[%d,%d] = %s",
                    r + 1, c + 1, c + 1, r + 1, valStr);
        }
        inspectorView.setText(expr);
        inspectorView.setTextColor(pal.ink);
    }

    private void pushHistory(Op op, double[][] a, double[][] b, String kText, int resR, int resC) {
        String label;
        if (op == Op.ADD || op == Op.SUB || op == Op.MUL) {
            label = String.format(Locale.US, "A(%d×%d) %s B(%d×%d) → %d×%d",
                    a.length, a[0].length, op.symbol, b.length, b[0].length, resR, resC);
        } else if (op == Op.SCALE) {
            label = String.format(Locale.US, "%s · A(%d×%d)", kText.trim(), a.length, a[0].length);
        } else {
            label = String.format(Locale.US, "A(%d×%d)ᵀ → %d×%d", a.length, a[0].length, resR, resC);
        }

        history.add(0, new HistoryItem(label, op, copyDoubles(a), copyDoubles(b), kText));
        if (history.size() > 10) {
            history.remove(history.size() - 1);
        }
        renderHistory();
    }

    private double[][] copyDoubles(double[][] src) {
        double[][] out = new double[src.length][src[0].length];
        for (int r = 0; r < src.length; r++) {
            System.arraycopy(src[r], 0, out[r], 0, src[0].length);
        }
        return out;
    }

    private void renderHistory() {
        historyCountView.setText(String.valueOf(history.size()));
        historyListLayout.removeAllViews();
        Palette pal = new Palette(darkMode);
        if (history.isEmpty()) {
            TextView empty = new TextView(this);
            empty.setText("No calculations recorded yet.");
            empty.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
            empty.setTextColor(pal.muted);
            historyListLayout.addView(empty);
            return;
        }
        for (HistoryItem item : history) {
            Button chip = makeActionChip(item.label, v -> {
                currentOp = item.op;
                cellsA = toDisplayGrid(item.a);
                cellsB = toDisplayGrid(item.b);
                suppressWatchers = true;
                scalarText = item.scalarText;
                scalarInput.setText(scalarText);
                suppressWatchers = false;
                clearSelection();
                renderEditor(true);
                renderEditor(false);
                updateOpLayout();
                calculate(false);
            });
            chip.setTypeface(Typeface.MONOSPACE);
            chip.setTextColor(pal.ink);
            chip.setBackground(roundedBox(pal.surfaceMuted, pal.border, 6));
            historyListLayout.addView(chip);
        }
    }

    private String[][] toDisplayGrid(double[][] data) {
        String[][] out = new String[data.length][data[0].length];
        for (int r = 0; r < data.length; r++) {
            for (int c = 0; c < data[0].length; c++) {
                out[r][c] = formatDisplayNumber(data[r][c]);
            }
        }
        return out;
    }

    private void copyResultToClipboard() {
        if (lastFormattedResult == null || lastFormattedResult.isEmpty()) return;
        ClipboardManager cm = (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE);
        if (cm != null) {
            cm.setPrimaryClip(ClipData.newPlainText("Matrix Result", lastFormattedResult));
            Toast.makeText(this, "Copied matrix to clipboard", Toast.LENGTH_SHORT).show();
        }
    }

    private String safeEngineVersion() {
        try {
            return NativeEngine.engineVersion();
        } catch (Throwable t) {
            return "Rust Matrix Engine";
        }
    }

    private String formatDisplayNumber(double val) {
        if (val == 0.0) return "0";
        double abs = Math.abs(val);
        if (Math.rint(val) == val && abs < 1e15) {
            return String.format(Locale.US, "%.0f", val);
        }
        if (abs >= 1e-4 && abs < 1e12) {
            String s = String.format(Locale.US, "%.6f", val);
            int end = s.length();
            while (end > 0 && s.charAt(end - 1) == '0') end--;
            if (end > 0 && s.charAt(end - 1) == '.') end--;
            s = s.substring(0, end);
            return "-0".equals(s) ? "0" : s;
        }
        return String.format(Locale.US, "%.4e", val);
    }

    private void styleOpButtons(Palette pal) {
        Op[] ops = Op.values();
        for (int i = 0; i < opButtons.size(); i++) {
            Button btn = opButtons.get(i);
            boolean active = ops[i] == currentOp;
            btn.setTextColor(active ? pal.accentInk : pal.ink);
            btn.setBackground(roundedBox(
                    active ? pal.accent : pal.surfaceMuted,
                    active ? pal.accent : pal.border,
                    6));
        }
    }

    private void applyTheme() {
        Palette pal = new Palette(darkMode);
        rootLayout.setBackgroundColor(pal.bg);
        themeBtn.setText(darkMode ? "Light" : "Dark");
        applySystemBarsTheme(pal);

        styleDefaultButton(themeBtn, pal);
        styleDefaultButton(matchBtn, pal);
        styleDefaultButton(swapBtn, pal);
        styleDefaultButton(clearHistoryBtn, pal);
        stylePrimaryButton(calcBtn, pal);
        styleOpButtons(pal);

        for (LinearLayout c : new LinearLayout[]{cardA, cardB, resultCard, historyCard}) {
            c.setBackground(roundedBox(pal.card, pal.border, 10));
            applyTextColorsRecursive(c, pal);
        }
        engineLabel.setTextColor(pal.muted);
        shapeAView.setTextColor(pal.muted);
        shapeBView.setTextColor(pal.muted);
        resultShapeView.setTextColor(pal.muted);
        elapsedView.setTextColor(pal.muted);
        historyCountView.setTextColor(pal.muted);
        opSymView.setTextColor(pal.muted);

        bracketA.setBracketColor(pal.bracket);
        bracketB.setBracketColor(pal.bracket);
        bracketResult.setBracketColor(pal.bracket);

        errorBanner.setTextColor(pal.errFg);
        errorBanner.setBackground(roundedBox(pal.errBg, Color.TRANSPARENT, 6));
        inspectorView.setBackground(roundedBox(pal.surfaceMuted, pal.border, 6));
        scalarInput.setTextColor(pal.ink);
        scalarInput.setBackground(roundedBox(pal.surfaceMuted, pal.border, 6));

        if (editsA != null) {
            for (EditText[] row : editsA) {
                for (EditText et : row) et.setTextColor(pal.ink);
            }
        }
        if (editsB != null) {
            for (EditText[] row : editsB) {
                for (EditText et : row) et.setTextColor(pal.ink);
            }
        }
        for (TextView tv : resultCellViews) {
            tv.setTextColor(pal.ink);
        }

        updateCompatibility();
        applyCellHighlights();
        updateInspector();
        renderHistory();
    }

    private void applyTextColorsRecursive(ViewGroup group, Palette pal) {
        for (int i = 0; i < group.getChildCount(); i++) {
            View child = group.getChildAt(i);
            if (child instanceof Button) {
                styleDefaultButton((Button) child, pal);
            } else if (child instanceof EditText) {
                ((EditText) child).setTextColor(pal.ink);
            } else if (child instanceof TextView) {
                ((TextView) child).setTextColor(pal.ink);
            } else if (child instanceof ViewGroup) {
                applyTextColorsRecursive((ViewGroup) child, pal);
            }
        }
    }

    private void styleDefaultButton(Button b, Palette pal) {
        b.setTextColor(pal.ink);
        b.setBackground(roundedBox(pal.surfaceMuted, pal.border, 6));
    }

    private void stylePrimaryButton(Button b, Palette pal) {
        b.setTextColor(pal.accentInk);
        b.setBackground(roundedBox(pal.accent, pal.accent, 6));
    }

    @SuppressWarnings("deprecation")
    private void applySystemBarsTheme(Palette pal) {
        getWindow().setStatusBarColor(pal.bg);
        getWindow().setNavigationBarColor(pal.bg);
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController controller = getWindow().getInsetsController();
            if (controller != null) {
                int mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                        | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                controller.setSystemBarsAppearance(darkMode ? 0 : mask, mask);
            }
        } else {
            View decor = getWindow().getDecorView();
            int flags = decor.getSystemUiVisibility();
            if (darkMode) {
                flags &= ~View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
            } else {
                flags |= View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
            }
            decor.setSystemUiVisibility(flags);
        }
    }
}

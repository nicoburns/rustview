package org.linebender.android.blitzbrowser;

import android.app.Activity;
import android.os.Bundle;
import android.view.View;
import android.widget.FrameLayout;

import org.linebender.android.rustview.WinitView;

public final class BrowserActivity extends Activity {
    static {
         System.loadLibrary("blitz_browser");
    }

    @Override
    public void onCreate(Bundle state) {
        super.onCreate(state);
        View view = new WinitView(this);
        view.setLayoutParams(
                new FrameLayout.LayoutParams(
                        FrameLayout.LayoutParams.MATCH_PARENT,
                        FrameLayout.LayoutParams.MATCH_PARENT));
        view.setFocusable(true);
        view.setFocusableInTouchMode(true);
        FrameLayout layout = new FrameLayout(this);
        layout.addView(view);
        setContentView(layout);
        view.requestFocus();
    }
}

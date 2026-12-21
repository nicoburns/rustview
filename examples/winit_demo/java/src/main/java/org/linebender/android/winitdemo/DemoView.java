package org.linebender.android.winitdemo;

import android.content.Context;

import org.linebender.android.rustview.RustView;

public final class DemoView extends RustView {
    @Override
    protected native long newViewPeer(Context context);

    public DemoView(Context context) {
        super(context);
    }
}

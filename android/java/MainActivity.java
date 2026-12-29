package app.myexpenses;

import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.res.Configuration;
import android.net.Uri;
import android.os.Bundle;
import android.util.Base64;
import android.webkit.*;
import android.widget.FrameLayout;
import android.widget.Toast;
import java.io.*;
import java.nio.charset.StandardCharsets;

public final class MainActivity extends Activity {
    static { System.loadLibrary("expenses"); }
    static native String readData(String directory);
    static native boolean writeData(String directory, String data);
    static native boolean validBackup(String json);
    private DriveSync drive;
    private boolean replacing;

    private static final int IMPORT = 1, EXPORT = 2;
    private WebView page;
    private SharedPreferences appearance;
    private FrameLayout root;
    private boolean systemDark() {
        return (getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK)
            == Configuration.UI_MODE_NIGHT_YES;
    }
    private void applyAppearance() {
        String mode = appearance.getString("theme","system");
        boolean night = "system".equals(mode) ? systemDark() : "dark".equals(mode);
        int color = night ? 0xff131421 : 0xfff5f6fb;
        root.setBackgroundColor(color);
        page.setBackgroundColor(color);
        getWindow().setStatusBarColor(color);
        getWindow().setNavigationBarColor(color);
        android.view.View decor = getWindow().getDecorView();
        int mask = android.view.View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
        if (android.os.Build.VERSION.SDK_INT >= 26) mask |= android.view.View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
        else getWindow().setNavigationBarColor(0xff131421);
        int flags = decor.getSystemUiVisibility();
        decor.setSystemUiVisibility(night ? flags & ~mask : flags | mask);
    }
    @Override public void onConfigurationChanged(Configuration config) {
        super.onConfigurationChanged(config);
        applyAppearance();
        page.evaluateJavascript("if(window.refreshAppearance)window.refreshAppearance()",null);
    }
    private String directory;
    private byte[] exportBytes;
    private boolean readFailed;

    private static byte[] read(InputStream input, int limit) throws IOException {
        if (input == null) throw new IOException();
        try (InputStream in = input; ByteArrayOutputStream bytes = new ByteArrayOutputStream()) {
            byte[] buf = new byte[8192];
            int n;
            while ((n = in.read(buf)) != -1) {
                if (bytes.size() + n > limit) throw new IOException();
                bytes.write(buf, 0, n);
            }
            return bytes.toByteArray();
        }
    }

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        drive = new DriveSync(this);
        directory = drive.directory;
        appearance = getSharedPreferences("appearance", MODE_PRIVATE);
        if (!getSharedPreferences("drive", MODE_PRIVATE).getString("active","").isEmpty()) {
            appearance.edit().putBoolean("welcomed",true).apply();
        }
        root = new FrameLayout(this);
        root.setFitsSystemWindows(true);
        page = new WebView(this);
        root.addView(page);
        setContentView(root);
        applyAppearance();
        WebSettings settings = page.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setBlockNetworkLoads(true);
        settings.setSupportMultipleWindows(false);
        page.setWebChromeClient(new WebChromeClient());
        page.setWebViewClient(new WebViewClient() {
            @Override public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                return true;
            }
        });
        page.addJavascriptInterface(new Bridge(), "ExpensesAndroid");
        try {
            String html = new String(read(getAssets().open("index.html"), 4*1024*1024), StandardCharsets.UTF_8);
            page.loadDataWithBaseURL("https://appassets.androidplatform.net/", html, "text/html", "UTF-8", null);
        } catch (IOException e) {
            message("Unable to open My Expenses.");
            finish();
        }
    }

    @Override protected void onResume() { super.onResume(); drive.resume(); }
    @Override protected void onPause() { drive.pause(); super.onPause(); }

    void driveStatus(String args) {
        page.evaluateJavascript("if(window.driveStatus)window.driveStatus("+args+")",null);
    }

    synchronized boolean replaceRecords(String path, String expected, String next) {
        if (!path.equals(directory) || !expected.equals(readData(directory))) return false;
        replacing=writeData(path,next);
        return replacing;
    }

    void message(String text) {
        Toast.makeText(this, text, Toast.LENGTH_LONG).show();
    }

    public final class Bridge {
        @JavascriptInterface public String readTheme() { return appearance.getString("theme","system"); }
        @JavascriptInterface public boolean prefersDark() { return systemDark(); }
        @JavascriptInterface public void setTheme(String mode) {
            if (!"system".equals(mode) && !"light".equals(mode) && !"dark".equals(mode)) return;
            appearance.edit().putString("theme",mode).apply();
            runOnUiThread(MainActivity.this::applyAppearance);
        }
        @JavascriptInterface public boolean showWelcome() { return !appearance.getBoolean("welcomed",false); }
        @JavascriptInterface public void finishWelcome() { appearance.edit().putBoolean("welcomed",true).apply(); }
        @JavascriptInterface public String load() {
            String data = readData(directory);
            readFailed = data == null;
            return data;
        }
        @JavascriptInterface public boolean save(String data) {
            synchronized(MainActivity.this) {
                if (readFailed || replacing || data==null || !writeData(directory,data)) return false;
                runOnUiThread(drive::saved);
                return true;
            }
        }
        @JavascriptInterface public void driveAction(String action) {
            runOnUiThread(()->drive.action(action));
        }
        @JavascriptInterface public void openPrivacyPolicy() {
            runOnUiThread(() -> {
                Uri policy = Uri.parse("https://my-expenses-android.pages.dev/privacy");
                try { startActivity(new Intent(Intent.ACTION_VIEW, policy)); }
                catch (android.content.ActivityNotFoundException e) {
                    message("Open my-expenses-android.pages.dev/privacy in a browser.");
                }
            });
        }
        @JavascriptInterface public void chooseBackup() {
            runOnUiThread(new Runnable() {
                @Override public void run() {
                    Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT)
                        .addCategory(Intent.CATEGORY_OPENABLE).setType("*/*");
                    try { startActivityForResult(intent, IMPORT); }
                    catch (RuntimeException ex) { message("No file picker is available."); }
                }
            });
        }
        @JavascriptInterface public void exportFile(final String name, final String content) {
            if (name == null || !name.matches("expenses-([0-9]{4}-[0-9]{2}\\.(pdf|xlsx)|backup\\.json)")
                || content == null) return;
            final byte[] data;
            try { data = Base64.decode(content, Base64.DEFAULT); }
            catch (IllegalArgumentException e) { return; }
            runOnUiThread(new Runnable() {
                @Override public void run() {
                    if (exportBytes != null) return;
                    String type = name.endsWith(".json") ? "application/json" :
                        name.endsWith(".pdf") ? "application/pdf" :
                        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
                    Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT)
                        .addCategory(Intent.CATEGORY_OPENABLE).setType(type)
                        .putExtra(Intent.EXTRA_TITLE, name);
                    exportBytes = data;
                    try { startActivityForResult(intent, EXPORT); }
                    catch (RuntimeException ex) { exportBytes = null; message("No file picker is available."); }
                }
            });
        }
    }

    @Override protected void onActivityResult(int request, int result, Intent intent) {
        super.onActivityResult(request, result, intent);
        if(drive.result(request,result,intent))return;
        final byte[] bytes = exportBytes;
        exportBytes = null;
        if (result != RESULT_OK || intent == null || intent.getData() == null) return;
        final Uri uri = intent.getData();
        if (!"content".equals(uri.getScheme())) { message("Invalid file location."); return; }
        new Thread(new Runnable() {
            @Override public void run() {
                try {
                    if (request == IMPORT) {
                        byte[] raw = read(getContentResolver().openInputStream(uri), 16*1024*1024);
                        if (!validBackup(new String(raw, StandardCharsets.UTF_8))) throw new IOException();
                        final String encoded = Base64.encodeToString(raw, Base64.NO_WRAP);
                        runOnUiThread(new Runnable() {
                            @Override public void run() {
                                if (!isDestroyed()) page.evaluateJavascript("window.restoreBackup('" + encoded + "')", null);
                            }
                        });
                    } else if (request == EXPORT) {
                        if (bytes == null) throw new IOException();
                        try (OutputStream out = getContentResolver().openOutputStream(uri, "wt")) {
                            if (out == null) throw new IOException();
                            out.write(bytes);
                        }
                        runOnUiThread(new Runnable() { public void run() { message("File saved."); } });
                    }
                } catch (Exception ex) {
                    runOnUiThread(new Runnable() {
                        public void run() {
                            message(request == IMPORT ? "Cannot open this backup. Choose a valid JSON file up to 16 MB." : "Unable to save this file. Please try again.");
                        }
                    });
                }
            }
        }).start();
    }

    @Override public void onBackPressed() {
        page.evaluateJavascript("(function(){var d=document.querySelector('dialog[open]');if(d){if(d.id==='welcome')document.getElementById('skipLogin').click();else d.close();return true;}var b=document.querySelector('nav button');if(!b.classList.contains('on')){b.click();return true;}return false;})()",
            new ValueCallback<String>() {
                @Override public void onReceiveValue(String handled) {
                    if (!"true".equals(handled)) finish();
                }
            });
    }

    @Override protected void onDestroy() {
        drive.close();
        page.removeJavascriptInterface("ExpensesAndroid");
        page.destroy();
        super.onDestroy();
    }
}

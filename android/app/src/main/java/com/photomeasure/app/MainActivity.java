package com.photomeasure.app;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.ContentResolver;
import android.content.ContentValues;
import android.content.Intent;
import android.content.pm.ApplicationInfo;
import android.graphics.Insets;
import android.graphics.Rect;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.provider.MediaStore;
import android.util.Base64;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.webkit.JavascriptInterface;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import android.widget.Toast;

import androidx.core.content.FileProvider;
import androidx.webkit.WebViewAssetLoader;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.ArrayList;
import java.util.List;

import org.json.JSONArray;
import org.json.JSONObject;

/**
 * Runs the Photo Measure web app (assets/index.html) full screen, and gives it the native pieces a
 * plain web page can't do well on Android: the photo picker, the camera, saving into the gallery,
 * reading an image from the clipboard and the back button.
 */
public class MainActivity extends Activity {
    private static final String HOST = "appassets.androidplatform.net";
    private static final String START_URL = "https://" + HOST + "/assets/index.html";
    private static final int REQ_PICK = 1;
    private static final int REQ_CAMERA = 2;

    private WebView web;
    private ValueCallback<Uri[]> pendingFiles;
    private Uri cameraUri;
    private final List<Uri> shareFiles = new ArrayList<>();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        FrameLayout root = new FrameLayout(this);
        root.setBackgroundColor(0xFF1F1F22);
        web = new WebView(this);
        web.setBackgroundColor(0xFF111113);
        root.addView(web, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        setContentView(root);

        // Draw edge to edge, but keep the app clear of the status bar, navigation bar and keyboard.
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            root.setOnApplyWindowInsetsListener((v, insets) -> {
                Insets bars = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                Insets ime = insets.getInsets(WindowInsets.Type.ime());
                v.setPadding(bars.left, bars.top, bars.right, Math.max(bars.bottom, ime.bottom));
                return WindowInsets.CONSUMED;
            });
        }

        if ((getApplicationInfo().flags & ApplicationInfo.FLAG_DEBUGGABLE) != 0) {
            WebView.setWebContentsDebuggingEnabled(true);
        }

        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);          // localStorage + IndexedDB keep the saved photos
        s.setAllowFileAccess(false);

        // Serve the bundled files over https so the page gets a normal, secure origin.
        final WebViewAssetLoader loader = new WebViewAssetLoader.Builder()
                .addPathHandler("/assets/", new WebViewAssetLoader.AssetsPathHandler(this))
                .build();
        web.setWebViewClient(new WebViewClient() {
            @Override
            public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
                return loader.shouldInterceptRequest(request.getUrl());
            }

            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                Uri url = request.getUrl();
                if (HOST.equals(url.getHost())) return false;
                openExternal(url);                                  // the app never leaves its own page
                return true;
            }
        });
        web.setWebChromeClient(new WebChromeClient() {
            @Override
            public boolean onShowFileChooser(WebView view, ValueCallback<Uri[]> callback, FileChooserParams params) {
                if (pendingFiles != null) pendingFiles.onReceiveValue(null);
                pendingFiles = callback;
                try {
                    if (params.isCaptureEnabled()) openCamera();
                    else startActivityForResult(pickIntent(), REQ_PICK);
                    return true;
                } catch (ActivityNotFoundException e) {
                    pendingFiles = null;
                    Toast.makeText(MainActivity.this,
                            params.isCaptureEnabled() ? "No camera app found." : "No photo picker found.",
                            Toast.LENGTH_LONG).show();
                    return false;
                }
            }
        });
        web.addJavascriptInterface(new Bridge(), "AndroidBridge");

        clearCache("camera");
        web.loadUrl(START_URL);
    }

    /** Opens a web or mailto: link in the browser or mail app (the About page's links). */
    private boolean openExternal(Uri uri) {
        String scheme = uri.getScheme() == null ? "" : uri.getScheme().toLowerCase(java.util.Locale.ROOT);
        if (!scheme.equals("https") && !scheme.equals("http") && !scheme.equals("mailto")) return false;
        try {
            startActivity(new Intent(Intent.ACTION_VIEW, uri));
            return true;
        } catch (ActivityNotFoundException e) {
            Toast.makeText(this, "No app found to open this link.", Toast.LENGTH_LONG).show();
            return false;
        }
    }

    private Intent pickIntent() {
        if (Build.VERSION.SDK_INT >= 33) {
            Intent i = new Intent(MediaStore.ACTION_PICK_IMAGES);   // the system photo picker
            i.setType("image/*");
            return i;
        }
        Intent i = new Intent(Intent.ACTION_GET_CONTENT);
        i.setType("image/*");
        i.addCategory(Intent.CATEGORY_OPENABLE);
        return Intent.createChooser(i, "Choose photo");
    }

    private void openCamera() {
        File dir = new File(getCacheDir(), "camera");
        //noinspection ResultOfMethodCallIgnored
        dir.mkdirs();
        File photo = new File(dir, "photo-" + System.currentTimeMillis() + ".jpg");
        cameraUri = FileProvider.getUriForFile(this, getPackageName() + ".files", photo);
        Intent i = new Intent(MediaStore.ACTION_IMAGE_CAPTURE);
        i.putExtra(MediaStore.EXTRA_OUTPUT, cameraUri);
        i.addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION | Intent.FLAG_GRANT_READ_URI_PERMISSION);
        startActivityForResult(i, REQ_CAMERA);
    }

    private void clearCache(String name) {
        File[] old = new File(getCacheDir(), name).listFiles();
        if (old != null) for (File f : old) //noinspection ResultOfMethodCallIgnored
            f.delete();
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (pendingFiles == null) return;
        Uri[] result = null;
        if (resultCode == RESULT_OK) {
            if (requestCode == REQ_CAMERA) {
                result = new Uri[]{cameraUri};
            } else if (data != null) {
                ClipData clip = data.getClipData();
                if (clip != null && clip.getItemCount() > 0) result = new Uri[]{clip.getItemAt(0).getUri()};
                else if (data.getData() != null) result = new Uri[]{data.getData()};
            }
        }
        pendingFiles.onReceiveValue(result);
        pendingFiles = null;
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        // Let the page close the photo list, cancel a crop or deselect first.
        web.evaluateJavascript("window.__androidBack ? window.__androidBack() : false", r -> {
            if (!"true".equals(r)) finish();
        });
    }

    @Override
    protected void onPause() {
        super.onPause();
        web.onPause();
    }

    @Override
    protected void onResume() {
        super.onResume();
        web.onResume();
    }

    @Override
    protected void onDestroy() {
        web.destroy();
        super.onDestroy();
    }

    /** Methods the page can call as window.AndroidBridge.* */
    private class Bridge {
        /** Opens a link from the About page outside the app; returns "" or an error message. */
        @JavascriptInterface
        public String openUrl(String url) {
            Uri uri = Uri.parse(url);
            runOnUiThread(() -> openExternal(uri));
            String scheme = uri.getScheme() == null ? "" : uri.getScheme().toLowerCase(java.util.Locale.ROOT);
            return scheme.matches("https?|mailto") ? "" : "Only web and e-mail links can be opened.";
        }

        /** The app's version (versionName), shown on the About page. */
        @JavascriptInterface
        public String appVersion() {
            try {
                return getPackageManager().getPackageInfo(getPackageName(), 0).versionName;
            } catch (Exception e) {
                return "";
            }
        }

        /**
         * Areas (page pixels, as [x, y, w, h] lists) where a swipe in from the screen edge should go
         * to the page, e.g. a crop handle, instead of triggering the system Back gesture.
         */
        @JavascriptInterface
        public void setGestureExclusion(String json) {
            runOnUiThread(() -> {
                try {
                    float d = getResources().getDisplayMetrics().density;
                    JSONArray a = new JSONArray(json);
                    List<Rect> rects = new ArrayList<>();
                    for (int i = 0; i < a.length(); i++) {
                        JSONArray r = a.getJSONArray(i);
                        int x = Math.round((float) r.getDouble(0) * d), y = Math.round((float) r.getDouble(1) * d);
                        rects.add(new Rect(x, y, x + Math.round((float) r.getDouble(2) * d), y + Math.round((float) r.getDouble(3) * d)));
                    }
                    web.setSystemGestureExclusionRects(rects);
                } catch (Exception ignored) {
                    // a bad list just leaves the previous areas in place
                }
            });
        }

        /**
         * Saves an image into Pictures/Photo Measure. When replaceUri is this app's earlier save of the
         * same photo, that file is overwritten instead of adding another copy. Returns JSON
         * {ok, msg, uri}.
         */
        @JavascriptInterface
        public String saveImage(String base64, String fileName, String mime, String replaceUri) {
            JSONObject res = new JSONObject();
            try {
                byte[] bytes = Base64.decode(base64, Base64.DEFAULT);
                ContentResolver cr = getContentResolver();
                Uri uri = null;
                if (replaceUri != null && !replaceUri.isEmpty()) {
                    uri = overwrite(cr, Uri.parse(replaceUri), bytes, fileName, mime);
                }
                boolean replaced = uri != null;
                if (uri == null) uri = insert(cr, bytes, fileName, mime);
                if (uri == null) return res.put("ok", false).put("msg", "Could not save the image.").toString();
                return res.put("ok", true).put("uri", uri.toString())
                        .put("msg", replaced ? "Saved: updated in your gallery (Pictures › Photo Measure)."
                                             : "Saved to your gallery (Pictures › Photo Measure).").toString();
            } catch (Exception e) {
                try {
                    return res.put("ok", false).put("msg", "Could not save the image: " + e.getMessage()).toString();
                } catch (Exception ignored) {
                    return "{\"ok\":false,\"msg\":\"Could not save the image.\"}";
                }
            }
        }

        private Uri insert(ContentResolver cr, byte[] bytes, String fileName, String mime) throws Exception {
            ContentValues v = new ContentValues();
            v.put(MediaStore.Images.Media.DISPLAY_NAME, fileName);
            v.put(MediaStore.Images.Media.MIME_TYPE, mime);
            v.put(MediaStore.Images.Media.RELATIVE_PATH, Environment.DIRECTORY_PICTURES + "/Photo Measure");
            v.put(MediaStore.Images.Media.IS_PENDING, 1);
            Uri uri = cr.insert(MediaStore.Images.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY), v);
            if (uri == null) return null;
            try (OutputStream out = cr.openOutputStream(uri)) {
                if (out == null) { cr.delete(uri, null, null); return null; }
                out.write(bytes);
            }
            v.clear();
            v.put(MediaStore.Images.Media.IS_PENDING, 0);
            cr.update(uri, v, null, null);
            return uri;
        }

        /** Overwrites an earlier save; null if it is gone, not ours any more, or a different type. */
        private Uri overwrite(ContentResolver cr, Uri uri, byte[] bytes, String fileName, String mime) {
            try {
                if (!"content".equals(uri.getScheme()) || !MediaStore.AUTHORITY.equals(uri.getAuthority())) return null;
                if (!mime.equals(cr.getType(uri))) {
                    try { cr.delete(uri, null, null); } catch (Exception ignored) { /* keep both then */ }
                    return null;
                }
                ContentValues v = new ContentValues();
                v.put(MediaStore.Images.Media.IS_PENDING, 1);
                cr.update(uri, v, null, null);
                try (OutputStream out = cr.openOutputStream(uri, "wt")) {
                    if (out == null) return null;
                    out.write(bytes);
                }
                v.clear();
                v.put(MediaStore.Images.Media.IS_PENDING, 0);
                v.put(MediaStore.Images.Media.DISPLAY_NAME, fileName);
                v.put(MediaStore.Images.Media.DATE_MODIFIED, System.currentTimeMillis() / 1000);
                cr.update(uri, v, null, null);
                return uri;
            } catch (Exception e) {
                return null;   // e.g. deleted from the gallery: save a new file instead
            }
        }

        /** Starts a new batch of images to share. */
        @JavascriptInterface
        public void shareBegin() {
            clearCache("share");
            shareFiles.clear();
        }

        /** Adds one image to the batch; returns "" or an error message. */
        @JavascriptInterface
        public String shareAdd(String base64, String fileName) {
            try {
                shareFiles.add(cacheFileUri("share", base64, fileName));
                return "";
            } catch (Exception e) {
                return "Could not prepare the image: " + e.getMessage();
            }
        }

        /** Puts an image on the clipboard, to paste into any app; returns "" or an error message. */
        @JavascriptInterface
        public String copyImage(String base64, String fileName) {
            try {
                clearCache("copy");                    // only the latest copy is kept
                Uri uri = cacheFileUri("copy", base64, fileName);
                ClipData clip = ClipData.newUri(getContentResolver(), fileName, uri);
                ClipboardManager cm = getSystemService(ClipboardManager.class);
                if (cm == null) return "Could not copy the image.";
                runOnUiThread(() -> cm.setPrimaryClip(clip));
                return "";
            } catch (Exception e) {
                return "Could not copy the image: " + e.getMessage();
            }
        }

        /** Writes an image into cache/<dirName>/ and returns a content:// address other apps can read. */
        private Uri cacheFileUri(String dirName, String base64, String fileName) throws Exception {
            File dir = new File(getCacheDir(), dirName);
            //noinspection ResultOfMethodCallIgnored
            dir.mkdirs();
            String safe = fileName.replaceAll("[\\\\/:*?\"<>|]+", " ").trim();
            if (safe.isEmpty()) safe = "photo.jpg";
            File f = new File(dir, safe);
            for (int i = 2; f.exists(); i++) f = new File(dir, i + " " + safe);
            try (OutputStream out = new java.io.FileOutputStream(f)) {
                out.write(Base64.decode(base64, Base64.DEFAULT));
            }
            return FileProvider.getUriForFile(MainActivity.this, getPackageName() + ".files", f);
        }

        /** Opens WhatsApp (or WhatsApp Business) with the batch; returns "" or an error message. */
        @JavascriptInterface
        public String shareToWhatsApp() {
            if (shareFiles.isEmpty()) return "Nothing to share.";
            ArrayList<Uri> uris = new ArrayList<>(shareFiles);
            final Intent i;
            if (uris.size() == 1) {
                i = new Intent(Intent.ACTION_SEND);
                i.putExtra(Intent.EXTRA_STREAM, uris.get(0));
            } else {
                i = new Intent(Intent.ACTION_SEND_MULTIPLE);
                i.putParcelableArrayListExtra(Intent.EXTRA_STREAM, uris);
            }
            i.setType("image/*");
            ClipData clip = ClipData.newRawUri("", uris.get(0));
            for (int k = 1; k < uris.size(); k++) clip.addItem(new ClipData.Item(uris.get(k)));
            i.setClipData(clip);
            i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            for (String pkg : new String[]{"com.whatsapp", "com.whatsapp.w4b"}) {
                i.setPackage(pkg);
                if (i.resolveActivity(getPackageManager()) == null) continue;
                runOnUiThread(() -> {
                    try {
                        startActivity(i);
                    } catch (ActivityNotFoundException e) {
                        Toast.makeText(MainActivity.this, "Could not open WhatsApp.", Toast.LENGTH_LONG).show();
                    }
                });
                return "";
            }
            return "WhatsApp is not installed on this phone.";
        }

        /** Returns the clipboard image as a data: URL, or "" when there is none. */
        @JavascriptInterface
        public String readClipboardImage() {
            try {
                ClipboardManager cm = getSystemService(ClipboardManager.class);
                ClipData clip = cm == null ? null : cm.getPrimaryClip();
                if (clip == null) return "";
                ContentResolver cr = getContentResolver();
                for (int i = 0; i < clip.getItemCount(); i++) {
                    Uri uri = clip.getItemAt(i).getUri();
                    if (uri == null) continue;
                    String type = cr.getType(uri);
                    if (type == null || !type.startsWith("image/")) continue;
                    try (InputStream in = cr.openInputStream(uri)) {
                        if (in == null) continue;
                        ByteArrayOutputStream buf = new ByteArrayOutputStream();
                        byte[] chunk = new byte[64 * 1024];
                        for (int n; (n = in.read(chunk)) > 0; ) buf.write(chunk, 0, n);
                        return "data:" + type + ";base64," + Base64.encodeToString(buf.toByteArray(), Base64.NO_WRAP);
                    }
                }
            } catch (Exception ignored) {
                // fall through: treat as "no image"
            }
            return "";
        }
    }
}

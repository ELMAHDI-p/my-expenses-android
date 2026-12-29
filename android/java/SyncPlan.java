package app.myexpenses;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;

enum SyncPlan {
    CURRENT, DOWNLOAD, UPLOAD, CONFLICT;

    static String digest(String data) {
        if (data.isEmpty()) return "";
        try {
            byte[] sum = MessageDigest.getInstance("SHA-256").digest(data.getBytes(StandardCharsets.UTF_8));
            StringBuilder hex = new StringBuilder();
            for (byte b : sum) hex.append(Integer.toHexString(256 + (b & 255)).substring(1));
            return hex.toString();
        } catch (Exception impossible) { throw new IllegalStateException(impossible); }
    }

    // Only overwrite a side that still matches the last successful sync.
    static SyncPlan decide(String local, String remote, String last) {
        if (local.equals(remote)) return CURRENT;
        if (local.isEmpty()) return DOWNLOAD;
        if (remote.isEmpty()) return last.isEmpty() ? UPLOAD : CONFLICT;
        if (digest(local).equals(last)) return DOWNLOAD;
        if (digest(remote).equals(last)) return UPLOAD;
        return CONFLICT;
    }
}

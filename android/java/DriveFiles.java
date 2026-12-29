package app.myexpenses;

import org.json.JSONObject;
import org.json.JSONArray;
import java.io.*;
import java.net.URL;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.util.UUID;
import javax.net.ssl.HttpsURLConnection;

/** Each installation only updates its own snapshot. A second phone reads the
 * latest across installations, without replacing the first phone's file. */
final class DriveFiles {
    static final String SCOPE = "https://www.googleapis.com/auth/drive.appdata";
    private static final String NAME = "my-expenses-v1.json";
    private static final String FILES = "/drive/v3/files";
    private static final String UPLOAD = "/upload" + FILES;
    static final class Failure extends IOException {
        final int code;
        Failure(int code) { this.code = code; }
    }
    interface Transport { String request(String method, String path, String type, String body) throws Exception; }
    private final Transport http;
    DriveFiles(Transport http) { this.http = http; }

    static DriveFiles withToken(String token) {
        return new DriveFiles((method, path, type, body) -> {
            HttpsURLConnection conn = (HttpsURLConnection)new URL("https://www.googleapis.com"+path).openConnection();
            try {
                conn.setConnectTimeout(12000);
                conn.setReadTimeout(25000);
                conn.setInstanceFollowRedirects(false);
                conn.setUseCaches(false);
                conn.setRequestMethod(method);
                conn.setRequestProperty("Authorization", "Bearer "+token);
                if (body != null) {
                    byte[] bytes = body.getBytes(StandardCharsets.UTF_8);
                    conn.setDoOutput(true);
                    conn.setRequestProperty("Content-Type",type);
                    conn.setFixedLengthStreamingMode(bytes.length);
                    try (OutputStream out = conn.getOutputStream()) { out.write(bytes); }
                }
                int code = conn.getResponseCode();
                if (code < 200 || code >= 300) throw new Failure(code);
                try (InputStream in=conn.getInputStream(); ByteArrayOutputStream out=new ByteArrayOutputStream()) {
                    byte[] buf = new byte[8192];
                    for(int n; (n=in.read(buf))!=-1;) {
                        if(out.size()+n>16*1024*1024) throw new IOException();
                        out.write(buf,0,n);
                    }
                    return out.toString("UTF-8");
                }
            } finally { conn.disconnect(); }
        });
    }

    private static String safeId(String id) throws IOException {
        if (!id.matches("[A-Za-z0-9_-]{1,200}")) throw new IOException();
        return id;
    }
    String accountId() throws Exception {
        String info = http.request("GET","/drive/v3/about?fields=user(permissionId)",null,null);
        return safeId(new JSONObject(info).getJSONObject("user").getString("permissionId"));
    }

    String latest() throws Exception {
        String q = URLEncoder.encode("name = '"+NAME+"' and trashed = false","UTF-8");
        String path = FILES+"?spaces=appDataFolder&q="+q+"&orderBy=modifiedTime%20desc&pageSize=10&fields=nextPageToken,incompleteSearch,files(id)";
        String next="";
        do {
            String raw=http.request("GET",path+next,null,null);
            JSONObject res=new JSONObject(raw);
            if(res.optBoolean("incompleteSearch")) throw new IOException();
            JSONArray files=res.getJSONArray("files");
            if(files.length()>0) {
                String id=safeId(files.getJSONObject(0).getString("id"));
                String text=http.request("GET",FILES+"/"+id+"?alt=media",null,null);
                if(text.trim().isEmpty()) throw new IOException();
                return text;
            }
            String page=res.optString("nextPageToken","");
            next=page.isEmpty()?"":"&pageToken="+URLEncoder.encode(page,"UTF-8");
        } while(!next.isEmpty());
        return "";
    }

    String upload(String ownId, String text) throws Exception {
        if (text.isEmpty()) throw new IOException();
        String response;
        if(!ownId.isEmpty()) {
            try {
                response=http.request("PATCH",UPLOAD+"/"+safeId(ownId)+"?uploadType=media&fields=id","application/json; charset=UTF-8",text);
                return safeId(new JSONObject(response).getString("id"));
            } catch(Failure e) {
                if(e.code!=404) throw e;
            }
        }
        String boundary="expenses_"+UUID.randomUUID().toString();
        String metadata="{\"name\":\""+NAME+"\",\"parents\":[\"appDataFolder\"],\"mimeType\":\"application/json\"}";
        String body="--"+boundary+"\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n"+metadata+
            "\r\n--"+boundary+"\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n"+text+"\r\n--"+boundary+"--\r\n";
        response=http.request("POST",UPLOAD+"?uploadType=multipart&fields=id","multipart/related; boundary="+boundary,body);
        return safeId(new JSONObject(response).getString("id"));
    }
}

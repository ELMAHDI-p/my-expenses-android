package app.myexpenses;
import java.io.IOException;
import static app.myexpenses.SyncPlan.*;

public class DriveTest {
    public static void main(String[] args) throws Exception {
        String copy="{\"budget\":2000,\"cats\":[],\"entries\":[]}";
        String updated=copy.replace("2000","500");
        assert decide("",copy,"")==DOWNLOAD;
        assert decide(copy,"","")==UPLOAD;
        assert decide(copy,copy,"")==CURRENT;
        assert decide(copy,updated,digest(copy))==DOWNLOAD;
        assert decide(updated,copy,digest(copy))==UPLOAD;
        assert decide(updated,"another",digest(copy))==CONFLICT;
        assert decide(copy,updated,"")==CONFLICT;
        assert decide(updated,"",digest(copy))==CONFLICT;
        assert decide("","","")==CURRENT;
        DriveFiles drive=new DriveFiles((method,path,type,body)->{
            if(path.contains("/about?")) return "{\"user\":{\"permissionId\":\"acct1\"}}";
            if(method.equals("POST")){
                assert body.contains("\"parents\":[\"appDataFolder\"]");
                assert body.contains(copy);
                assert type.startsWith("multipart/related");
                return "{\"id\":\"new-id\"}";
            }
            if(method.equals("PATCH")){
                if(path.contains("missing")) throw new DriveFiles.Failure(404);
                assert path.contains("new-id") && body.equals(updated);
                return "{\"id\":\"new-id\"}";
            }
            if(path.contains("alt=media")){assert path.contains("new-id");return copy;}
            assert path.contains("spaces=appDataFolder") && path.contains("modifiedTime%20desc");
            if(path.contains("pageToken"))return "{\"files\":[{\"id\":\"new-id\"},{\"id\":\"older\"}]}";
            return "{\"files\":[],\"nextPageToken\":\"page2\"}";
        });
        assert drive.accountId().equals("acct1");
        assert drive.upload("",copy).equals("new-id");
        assert drive.latest().equals(copy);
        assert drive.upload("new-id",updated).equals("new-id");
        assert drive.upload("missing",copy).equals("new-id");
        DriveFiles invalid=new DriveFiles((m,p,t,b)->"{\"incompleteSearch\":true,\"files\":[]}");
        try{invalid.latest();throw new AssertionError("Incomplete response not rejected");}catch(IOException ok){}
        System.out.println("Sync decisions, Drive requests, account ID, pagination, missing file and incomplete search checks passed.");
    }
}

package app.myexpenses;

import android.accounts.Account;
import android.accounts.AccountManager;
import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.content.SharedPreferences;
import android.os.Handler;
import android.os.Looper;
import com.google.android.gms.auth.api.identity.AuthorizationRequest;
import com.google.android.gms.auth.api.identity.AuthorizationResult;
import com.google.android.gms.auth.api.identity.Identity;
import com.google.android.gms.common.api.ApiException;
import com.google.android.gms.common.api.Scope;
import org.json.JSONObject;
import java.io.File;
import java.io.IOException;
import java.text.DateFormat;
import java.util.Collections;
import java.util.Date;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** All UI and state changes run on the activity thread. Only Drive I/O runs on worker. */
final class DriveSync {
    private static final int ACCOUNT=41, CONSENT=42;
    private static final ExecutorService worker=Executors.newSingleThreadExecutor();
    private final Handler ui=new Handler(Looper.getMainLooper());
    private final MainActivity app;
    private final SharedPreferences prefs;
    private final String id, email;
    final String directory;
    private boolean busy, changed, closed, foreground, manual;
    private String selected;
    private String label="Backup", detail="";
    private final Runnable retry=()->start(false);

    DriveSync(MainActivity app) {
        this.app=app;
        prefs=app.getSharedPreferences("drive",0);
        id=prefs.getString("active","");
        email=prefs.getString("account","");
        directory=folder(id).getAbsolutePath();
        if(!id.isEmpty()) { label="Drive"; detail="Saved on this phone"; }
    }

    private File folder(String user) {
        return user.isEmpty()?app.getFilesDir():new File(app.getFilesDir(),"profile-"+user);
    }
    private boolean alive(){return !closed && !app.isFinishing() && !app.isDestroyed();}
    void resume() {
        foreground=true;
        if(!busy && !id.isEmpty()) schedule(700);
    }
    void pause(){foreground=false;}
    void close(){closed=true;ui.removeCallbacksAndMessages(null);}
    private void schedule(long delay) {
        ui.removeCallbacks(retry);
        ui.postDelayed(retry,delay);
    }
    void saved(){
        if(id.isEmpty()||!alive())return;
        if(busy) changed=true;
        else { status("Pending","Saved on this phone. Waiting for Drive."); schedule(700); }
    }
    private void status(String shortText,String text){
        label=shortText; detail=text; publish();
    }
    void publish(){
        if(!alive())return;
        String message=detail;
        long stamp=prefs.getLong(id+".time",0L);
        if(!id.isEmpty() && stamp>0)
            message+="\nLast sync "+DateFormat.getDateTimeInstance(DateFormat.MEDIUM,DateFormat.SHORT).format(new Date(stamp));
        app.driveStatus(JSONObject.quote(email)+","+JSONObject.quote(label)+","+JSONObject.quote(message)+","+busy);
    }
    void action(String action){
        if(!alive())return;
        if("status".equals(action)){publish();return;}
        if(busy)return;
        if("connect".equals(action) && id.isEmpty()){
            busy=true;
            status("Connecting","Select your Google account.");
            try{
                Intent choose=AccountManager.newChooseAccountIntent(null,null,new String[]{"com.google"},
                    "Choose the Google account for My Expenses",null,null,null);
                app.startActivityForResult(choose,ACCOUNT);
            }catch(Exception e){fail("Google account selection is unavailable. Check Google Play services.");}
        }else if("sync".equals(action)&&!id.isEmpty())start(true);
        else if("out".equals(action)&&!id.isEmpty()){
            busy=true;
            ui.removeCallbacks(retry);
            String local=MainActivity.readData(directory);
            String warning=local==null || !SyncPlan.digest(local).equals(prefs.getString(id+".base",""))
                ?"Some changes may still be on this phone only. ":"";
            new AlertDialog.Builder(app).setTitle("Sign out of My Expenses?")
                .setMessage(warning+"This stops sync and returns to your offline records. This account’s local copy stays separate on this device.")
                .setPositiveButton("Sign out",(d,w)->{
                    if(!prefs.edit().remove("active").remove("account").commit()){fail("Unable to sign out.");return;}
                    close();app.recreate();
                }).setNegativeButton("Cancel",(d,w)->finish()).setOnCancelListener(d->finish()).show();
        }
    }
    boolean result(int request,int result,Intent data) {
        if(request!=ACCOUNT && request!=CONSENT)return false;
        if(result!=Activity.RESULT_OK||data==null){fail("Google connection cancelled. Your records are unchanged.");return true;}
        if(request==ACCOUNT){
            selected=data.getStringExtra(AccountManager.KEY_ACCOUNT_NAME);
            if(selected==null||selected.isEmpty()){fail("No account selected.");return true;}
            manual=true;
            authorize();
        }else{
            if(selected==null){fail("Select your Google account again.");return true;}
            try{authorized(Identity.getAuthorizationClient(app).getAuthorizationResultFromIntent(data));}
            catch(Exception e){error(e);}
        }
        return true;
    }
    private void start(boolean explicit) {
        if(!alive() || busy || id.isEmpty())return;
        ui.removeCallbacks(retry);
        selected=email;
        manual=explicit;
        busy=true;
        changed=false;
        authorize();
    }
    private void authorize(){
        status("Syncing…","Checking Google Drive…");
        try{
            AuthorizationRequest req=AuthorizationRequest.builder()
                .setAccount(new Account(selected,"com.google"))
                .setRequestedScopes(Collections.singletonList(new Scope(DriveFiles.SCOPE))).build();
            Identity.getAuthorizationClient(app).authorize(req)
                .addOnSuccessListener(this::authorized).addOnFailureListener(this::error);
        }catch(Exception e){error(e);}
    }
    private void authorized(AuthorizationResult res){
        if(!alive())return;
        try{
            if(res.hasResolution()){
                if(!manual || !foreground){fail("Tap Sync now to reconnect to Google Drive.");return;}
                app.startIntentSenderForResult(res.getPendingIntent().getIntentSender(),CONSENT,null,0,0,0);
                return;
            }
            if(res.getAccessToken()==null||!res.getGrantedScopes().contains(DriveFiles.SCOPE)){
                fail("Drive access was not granted.");return;
            }
            DriveFiles drive=DriveFiles.withToken(res.getAccessToken());
            worker.execute(()->{
                try{
                    String owner=drive.accountId();
                    if(!id.isEmpty()&&!id.equals(owner))throw new SecurityException();
                    String cloud=drive.latest();
                    if(!cloud.isEmpty()&&!MainActivity.validBackup(cloud))throw new IllegalArgumentException();
                    ui.post(()->{if(alive())compare(drive,owner,cloud);});
                }catch(Exception e){ui.post(()->error(e));}
            });
        }catch(Exception e){error(e);}
    }
    private void compare(DriveFiles drive,String owner,String cloud){
        File dir=folder(owner);
        if(!dir.isDirectory()&&!dir.mkdirs()){fail("Cannot open this account’s storage.");return;}
        String local=MainActivity.readData(dir.getAbsolutePath());
        if(local==null){fail("Unable to read local records. Drive was left untouched.");return;}
        if(id.isEmpty()){
            String guest=MainActivity.readData(directory);
            if(local.isEmpty()&&cloud.isEmpty()&&guest!=null&&!guest.isEmpty()){
                if(!foreground){fail("Connect again to choose your backup.");return;}
                new AlertDialog.Builder(app).setTitle("Back up your offline records?")
                    .setMessage("No backup was found for "+selected+". Copy this phone’s offline expenses, categories and budget to this Google account? The offline copy will stay separate.")
                    .setPositiveButton("Copy and sync",(d,w)->{
                        if(!MainActivity.writeData(dir.getAbsolutePath(),guest)){fail("Could not copy local data.");return;}
                        activate(owner);
                    }).setNegativeButton("Start empty",(d,w)->activate(owner))
                    .setOnCancelListener(d->fail("Connection cancelled.")).show();
                return;
            }
            if(local.isEmpty()&&!cloud.isEmpty()&&!MainActivity.writeData(dir.getAbsolutePath(),cloud)){
                fail("Could not restore the backup.");return;
            }
            if(local.isEmpty()&&!cloud.isEmpty())mark(owner,cloud,null);
            activate(owner);
            return;
        }
        String last=prefs.getString(id+".base","");
        switch(SyncPlan.decide(local,cloud,last)){
            case CURRENT: success(local,null);break;
            case UPLOAD: upload(drive,local,cloud,false);break;
            case DOWNLOAD: restore(local,cloud);break;
            case CONFLICT: conflict(drive,local,cloud);break;
        }
    }
    private void activate(String owner){
        if(!prefs.edit().putString("active",owner).putString("account",selected).commit()){
            fail("Unable to open this account.");return;
        }
        close();
        app.recreate();
    }
    private static String description(String data) {
        try{
            JSONObject o=new JSONObject(data);
            int count=o.getJSONArray("entries").length();
            long date=o.optLong("ts",0);
            return count+" expense"+(count==1?"":"s")+(date>0?" · "+DateFormat.getDateTimeInstance(
                DateFormat.MEDIUM,DateFormat.SHORT).format(new Date(date)):"");
        }catch(Exception e){return "No backup";}
    }
    private void conflict(DriveFiles drive,String local,String cloud){
        if(!manual||!foreground){fail("Review different copies. Tap Sync now to choose which to keep.");return;}
        AlertDialog.Builder dialog=new AlertDialog.Builder(app).setTitle("Choose the copy to keep")
            .setMessage("These records differ. Your choice replaces the other copy for future syncs. Cancel to export a backup first.\n\nThis phone • "+
                description(local)+"\nGoogle Drive • "+description(cloud))
            .setPositiveButton("Use phone",(d,w)->upload(drive,local,cloud,true))
            .setNeutralButton("Cancel",(d,w)->fail("Sync paused. Your copies are unchanged."))
            .setOnCancelListener(d->fail("Sync paused. Your copies are unchanged."));
        if(!cloud.isEmpty())dialog.setNegativeButton("Use Drive",(d,w)->restore(local,cloud));
        dialog.show();
    }
    private void restore(String expected,String cloud){
        if(!app.replaceRecords(directory,expected,cloud)){
            fail("Local records changed. Tap Sync now to check again.");return;
        }
        mark(id,cloud,null);
        close();
        app.recreate();
    }
    private void upload(DriveFiles drive,String local,String cloud,boolean recheck){
        String own=prefs.getString(id+".file","");
        worker.execute(()->{
            try{
                if(recheck&&!cloud.equals(drive.latest())){
                    ui.post(()->fail("Drive changed again. Check both copies before syncing."));return;
                }
                String file=drive.upload(own,local);
                ui.post(()->{if(alive())success(local,file);});
            }catch(Exception e){ui.post(()->error(e));}
        });
    }
    private void mark(String owner,String data,String file){
        SharedPreferences.Editor edit=prefs.edit().putString(owner+".base",SyncPlan.digest(data))
            .putLong(owner+".time",System.currentTimeMillis());
        if(file!=null)edit.putString(owner+".file",file);
        edit.apply();
    }
    private void success(String data,String file){
        mark(id,data,file);
        finish();
        if(!changed)status("Synced",data.isEmpty()?"Ready. Your first change will create a backup.":"Up to date with Google Drive.");
    }
    private void finish(){
        busy=false;
        if(changed){status("Pending","Saving newer changes…");schedule(700);}
        else publish();
    }
    private void fail(String message){
        if(!alive())return;
        busy=false;
        status(id.isEmpty()?"Backup":"Check sync",message);
        if(manual)app.message(message);
    }
    private void error(Exception e){
        if(!alive())return;
        if(e instanceof ApiException){
            int code=((ApiException)e).getStatusCode();
            fail(code==10?"Google sign-in needs the registered app certificate.":"Google authorization failed ("+code+"). Check your account and try again.");
        }else if(e instanceof SecurityException)fail("Wrong Google account. No records were transferred.");
        else if(e instanceof IllegalArgumentException)fail("Invalid Drive backup. Neither copy was replaced.");
        else if(e instanceof DriveFiles.Failure){
            int code=((DriveFiles.Failure)e).code;
            fail("Drive access failed ("+code+"). Check the Drive API and account permissions.");
        }else{
            fail("Drive unavailable. Your data is safe on this phone. Retry when online.");
            if(foreground&&!id.isEmpty())schedule(60000);
        }
    }
}

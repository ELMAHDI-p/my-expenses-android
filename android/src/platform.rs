//! Narrow wrappers for Android platform calls. Local references never leave
//! their JNI frame. Background jobs attach independently and own global refs.
use crate::{model::LIMIT, Result};
use jni::{
    objects::{GlobalRef, JObject, JString, JValue, JValueOwned},
    JNIEnv, JavaVM,
};
use std::cell::RefCell;
pub type Obj<'a> = JObject<'a>;
pub type Val<'a, 'b> = JValue<'a, 'b>;
pub struct Env<'a>(RefCell<JNIEnv<'a>>);
impl<'a> Env<'a> {
    pub fn new(env: JNIEnv<'a>) -> Self {
        Self(RefCell::new(env))
    }
    pub fn vm(&self) -> Result<JavaVM> {
        Ok(self.0.borrow().get_java_vm()?)
    }
    pub fn global(&self, o: &Obj) -> Result<GlobalRef> {
        Ok(self.0.borrow().new_global_ref(o)?)
    }
    pub fn frame<T: 'static>(&self, f: impl FnOnce() -> Result<T>) -> Result<T> {
        self.0.borrow().push_local_frame(64)?;
        let r = f();
        // SAFETY: callers return only owned data, never references to this frame.
        unsafe {
            self.0.borrow().pop_local_frame(&Obj::null())?;
        };
        r
    }
    pub fn clear(&self) {
        let e = self.0.borrow();
        if e.exception_check().unwrap_or(false) {
            #[cfg(debug_assertions)]
            let _ = e.exception_describe();
            let _ = e.exception_clear();
        }
    }
    pub fn make(&self, c: &str, sig: &str, args: &[Val]) -> Result<Obj<'a>> {
        Ok(self.0.borrow_mut().new_object(c, sig, args)?)
    }
    pub fn animators_enabled(&self) -> Result<bool> {
        if self
            .constant("android/os/Build$VERSION", "SDK_INT", "I")?
            .i()?
            < 26
        {
            return Ok(true);
        }
        Ok(self
            .0
            .borrow_mut()
            .call_static_method(
                "android/animation/ValueAnimator",
                "areAnimatorsEnabled",
                "()Z",
                &[],
            )?
            .z()?)
    }
    pub fn floats(&self, data: &[f32]) -> Result<Obj<'a>> {
        let e = self.0.borrow();
        let buf = e.new_float_array(data.len() as i32)?;
        e.set_float_array_region(&buf, 0, data)?;
        Ok(buf.into())
    }
    pub fn ints(&self, data: &[i32]) -> Result<Obj<'a>> {
        let e = self.0.borrow();
        let buf = e.new_int_array(data.len() as i32)?;
        e.set_int_array_region(&buf, 0, data)?;
        Ok(buf.into())
    }
    pub fn edit_pixels(
        &self,
        bitmap: &Obj,
        width: i32,
        height: i32,
        edit: impl FnOnce(&mut [i32]),
    ) -> Result {
        let mut pixels = vec![0; (width * height) as usize];
        let buf = self.0.borrow().new_int_array(width * height)?;
        let args = [
            Val::Object(&buf),
            0.into(),
            width.into(),
            0.into(),
            0.into(),
            width.into(),
            height.into(),
        ];
        self.v(bitmap, "getPixels", "([IIIIIII)V", &args)?;
        self.0.borrow().get_int_array_region(&buf, 0, &mut pixels)?;
        edit(&mut pixels);
        self.0.borrow().set_int_array_region(&buf, 0, &pixels)?;
        self.v(bitmap, "setPixels", "([IIIIIII)V", &args)
    }
    pub fn js(&self, text: &str) -> Result<Obj<'a>> {
        Ok(self.0.borrow().new_string(text)?.into())
    }
    pub fn string(&self, o: Obj<'a>) -> Result<String> {
        if o.is_null() {
            return Err("Missing text".into());
        }
        let s = JString::from(o);
        let mut e = self.0.borrow_mut();
        let out: String = e.get_string(&s)?.into();
        Ok(out)
    }
    pub fn call(&self, o: &Obj, n: &str, s: &str, args: &[Val]) -> Result<JValueOwned<'a>> {
        Ok(self.0.borrow_mut().call_method(o, n, s, args)?)
    }
    pub fn v(&self, o: &Obj, n: &str, s: &str, args: &[Val]) -> Result {
        self.call(o, n, s, args)?;
        Ok(())
    }
    pub fn obj(&self, o: &Obj, n: &str, s: &str, args: &[Val]) -> Result<Obj<'a>> {
        Ok(self.call(o, n, s, args)?.l()?)
    }
    pub(crate) fn begin_transition(&self, host: &Obj, transition: &Obj) -> Result {
        self.0.borrow_mut().call_static_method(
            "android/transition/TransitionManager",
            "beginDelayedTransition",
            "(Landroid/view/ViewGroup;Landroid/transition/Transition;)V",
            &[host.into(), transition.into()],
        )?;
        Ok(())
    }
    pub fn has_ids(&self, ids: Obj) -> Result<bool> {
        Ok(!ids.is_null()
            && self
                .0
                .borrow()
                .get_array_length(&jni::objects::JIntArray::from(ids))?
                > 0)
    }
    pub fn app_static(
        &self,
        loader: &Obj,
        class: &str,
        name: &str,
        sig: &str,
        args: &[Val],
    ) -> Result<Obj<'a>> {
        let c = self.obj(
            loader,
            "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            &[(&self.js(class)?).into()],
        )?;
        Ok(self
            .0
            .borrow_mut()
            .call_static_method(jni::objects::JClass::from(c), name, sig, args)?
            .l()?)
    }
    pub fn static_obj(&self, c: &str, n: &str, s: &str, args: &[Val]) -> Result<Obj<'a>> {
        Ok(self.0.borrow_mut().call_static_method(c, n, s, args)?.l()?)
    }
    pub fn field(&self, o: &Obj, n: &str, s: &str) -> Result<JValueOwned<'a>> {
        Ok(self.0.borrow_mut().get_field(o, n, s)?)
    }
    pub fn constant(&self, c: &str, n: &str, s: &str) -> Result<JValueOwned<'a>> {
        Ok(self.0.borrow_mut().get_static_field(c, n, s)?)
    }
    pub fn same(&self, a: &Obj, b: &Obj) -> bool {
        self.0.borrow().is_same_object(a, b).unwrap_or(false)
    }
    pub fn text(&self, o: &Obj) -> Result<String> {
        self.string(self.obj(o, "toString", "()Ljava/lang/String;", &[])?)
    }
    pub fn toast(&self, a: &Obj, msg: &str) -> Result {
        let msg = crate::i18n::tr(msg);
        let t = self.static_obj(
            "android/widget/Toast",
            "makeText",
            "(Landroid/content/Context;Ljava/lang/CharSequence;I)Landroid/widget/Toast;",
            &[a.into(), (&self.js(msg)?).into(), 0.into()],
        )?;
        self.v(&t, "show", "()V", &[])
    }
    pub fn pref(&self, a: &Obj, group: &str) -> Result<Obj<'a>> {
        self.obj(
            a,
            "getSharedPreferences",
            "(Ljava/lang/String;I)Landroid/content/SharedPreferences;",
            &[(&self.js(group)?).into(), 0.into()],
        )
    }
    pub fn get(&self, p: &Obj, key: &str, def: &str) -> Result<String> {
        self.string(self.obj(
            p,
            "getString",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
            &[(&self.js(key)?).into(), (&self.js(def)?).into()],
        )?)
    }
    pub fn set(&self, p: &Obj, values: &[(&str, &str)], welcome: bool) -> Result {
        let editor = self.obj(
            p,
            "edit",
            "()Landroid/content/SharedPreferences$Editor;",
            &[],
        )?;
        for (k, v) in values {
            self.v(
                &editor,
                "putString",
                "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;",
                &[(&self.js(k)?).into(), (&self.js(v)?).into()],
            )?
        }
        if welcome {
            self.v(
                &editor,
                "putBoolean",
                "(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
                &[(&self.js("welcomed")?).into(), true.into()],
            )?
        }
        if !self.call(&editor, "commit", "()Z", &[])?.z()? {
            return Err("Unable to save settings.".into());
        }
        Ok(())
    }
    pub fn date(&self, ms: u64, fmt: &str) -> Result<String> {
        let locale = self
            .constant("java/util/Locale", "US", "Ljava/util/Locale;")?
            .l()?;
        let sdf = self.make(
            "java/text/SimpleDateFormat",
            "(Ljava/lang/String;Ljava/util/Locale;)V",
            &[(&self.js(fmt)?).into(), (&locale).into()],
        )?;
        let date = self.make("java/util/Date", "(J)V", &[(ms as i64).into()])?;
        self.string(self.obj(
            &sdf,
            "format",
            "(Ljava/util/Date;)Ljava/lang/String;",
            &[(&date).into()],
        )?)
    }
    pub fn signers_match(&self, first: &Obj, second: &Obj) -> Result<bool> {
        use jni::objects::JObjectArray;
        let signer = |obj: &Obj| -> Result<Obj<'a>> {
            let array = JObjectArray::from(
                self.field(obj, "signatures", "[Landroid/content/pm/Signature;")?
                    .l()?,
            );
            if array.is_null() || self.0.borrow().get_array_length(&array)? != 1 {
                return Err("Expected one signing certificate.".into());
            }
            Ok(self.0.borrow_mut().get_object_array_element(&array, 0)?)
        };
        let a = signer(first)?;
        let b = signer(second)?;
        Ok(!a.is_null()
            && !b.is_null()
            && self
                .call(&a, "equals", "(Ljava/lang/Object;)Z", &[(&b).into()])?
                .z()?)
    }
    pub fn stream_chunks(&self, input: &Obj, mut chunk: impl FnMut(&[u8]) -> Result) -> Result {
        let buf = self.0.borrow().new_byte_array(65536)?;
        let mut bytes = vec![0i8; 65536];
        loop {
            let n = self.call(input, "read", "([B)I", &[(&buf).into()])?.i()?;
            if n < 0 {
                return Ok(());
            }
            if n == 0 {
                return Err("No download data.".into());
            }
            self.0
                .borrow()
                .get_byte_array_region(&buf, 0, &mut bytes[..n as usize])?;
            // Java bytes are signed but have the same representation.
            let block =
                unsafe { std::slice::from_raw_parts(bytes.as_ptr().cast::<u8>(), n as usize) };
            chunk(block)?;
        }
    }
    pub fn stream_read(&self, input: &Obj) -> Result<Vec<u8>> {
        if input.is_null() {
            return Err("Cannot open file.".into());
        }
        let bytes = self.0.borrow().new_byte_array(16384)?;
        let mut out = Vec::new();
        let mut block = [0i8; 16384];
        loop {
            let n = self.call(input, "read", "([B)I", &[(&bytes).into()])?.i()?;
            if n < 0 {
                break;
            }
            if out.len() + n as usize > LIMIT {
                self.v(input, "close", "()V", &[])?;
                return Err("File exceeds 16 MB.".into());
            }
            let dest = &mut block[..n as usize];
            self.0.borrow().get_byte_array_region(&bytes, 0, dest)?;
            out.extend(dest.iter().map(|x| *x as u8));
        }
        self.v(input, "close", "()V", &[])?;
        Ok(out)
    }
    pub fn stream_write(&self, out: &Obj, bytes: &[u8]) -> Result {
        if out.is_null() {
            return Err("Cannot open destination.".into());
        }
        for chunk in bytes.chunks(65536) {
            self.frame(|| {
                let buf = self.0.borrow().byte_array_from_slice(chunk)?;
                self.v(out, "write", "([B)V", &[(&buf).into()])
            })?
        }
        self.v(out, "close", "()V", &[])
    }
    pub fn google_picker(&self, a: &Obj) -> Result {
        let google = self.js("com.google")?;
        let types = self
            .0
            .borrow_mut()
            .new_object_array(1, "java/lang/String", google)?;
        let nil = Obj::null();
        let select=self.static_obj("android/accounts/AccountManager","newChooseAccountIntent","(Landroid/accounts/Account;Ljava/util/List;[Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;Landroid/os/Bundle;)Landroid/content/Intent;",
            &[(&nil).into(),(&nil).into(),(&types).into(),(&self.js(crate::i18n::tr("Choose your account for My Expenses"))?).into(),(&nil).into(),(&nil).into(),(&nil).into()])?;
        self.launch(a, &select, 41)
    }
    pub fn google(&self, a: &Obj) -> Result<Obj<'a>> {
        self.static_obj("com/google/android/gms/auth/api/identity/Identity","getAuthorizationClient","(Landroid/app/Activity;)Lcom/google/android/gms/auth/api/identity/AuthorizationClient;",&[a.into()])
    }
    pub fn authorize(&self, a: &Obj, email: &str) -> Result {
        let acct = self.make(
            "android/accounts/Account",
            "(Ljava/lang/String;Ljava/lang/String;)V",
            &[(&self.js(email)?).into(), (&self.js("com.google")?).into()],
        )?;
        let scope = self.make(
            "com/google/android/gms/common/api/Scope",
            "(Ljava/lang/String;)V",
            &[(&self.js(crate::drive::SCOPE)?).into()],
        )?;
        let scopes = self.static_obj(
            "java/util/Collections",
            "singletonList",
            "(Ljava/lang/Object;)Ljava/util/List;",
            &[(&scope).into()],
        )?;
        let b = self.static_obj(
            "com/google/android/gms/auth/api/identity/AuthorizationRequest",
            "builder",
            "()Lcom/google/android/gms/auth/api/identity/AuthorizationRequest$Builder;",
            &[],
        )?;
        self.v(&b,"setAccount","(Landroid/accounts/Account;)Lcom/google/android/gms/auth/api/identity/AuthorizationRequest$Builder;",&[(&acct).into()])?;
        self.v(&b,"setRequestedScopes","(Ljava/util/List;)Lcom/google/android/gms/auth/api/identity/AuthorizationRequest$Builder;",&[(&scopes).into()])?;
        let req = self.obj(
            &b,
            "build",
            "()Lcom/google/android/gms/auth/api/identity/AuthorizationRequest;",
            &[],
        )?;
        let task=self.obj(&self.google(a)?,"authorize","(Lcom/google/android/gms/auth/api/identity/AuthorizationRequest;)Lcom/google/android/gms/tasks/Task;",&[(&req).into()])?;
        self.v(&task,"addOnCompleteListener","(Lcom/google/android/gms/tasks/OnCompleteListener;)Lcom/google/android/gms/tasks/Task;",&[a.into()])
    }
    pub fn launch(&self, a: &Obj, i: &Obj, n: i32) -> Result {
        self.v(
            a,
            "startActivityForResult",
            "(Landroid/content/Intent;I)V",
            &[i.into(), n.into()],
        )
    }
    pub fn request_notifications(&self, a: &Obj) -> Result {
        let permission = self.js("android.permission.POST_NOTIFICATIONS")?;
        let list = self
            .0
            .borrow_mut()
            .new_object_array(1, "java/lang/String", &permission)?;
        self.v(
            a,
            "requestPermissions",
            "([Ljava/lang/String;I)V",
            &[(&list).into(), 73.into()],
        )
    }
    pub fn privacy(&self, a: &Obj) -> Result {
        self.open_link(a, "https://my-expenses-android.pages.dev/privacy")
    }
    pub fn link_intent(&self, url: &str) -> Result<Obj<'a>> {
        let uri = self.static_obj(
            "android/net/Uri",
            "parse",
            "(Ljava/lang/String;)Landroid/net/Uri;",
            &[(&self.js(url)?).into()],
        )?;
        self.make(
            "android/content/Intent",
            "(Ljava/lang/String;Landroid/net/Uri;)V",
            &[
                (&self.js("android.intent.action.VIEW")?).into(),
                (&uri).into(),
            ],
        )
    }
    pub fn open_link(&self, a: &Obj, url: &str) -> Result {
        let i = self.link_intent(url)?;
        self.v(
            a,
            "startActivity",
            "(Landroid/content/Intent;)V",
            &[(&i).into()],
        )
    }
    pub fn document(&self, a: &Obj, export: Option<(&str, &str)>) -> Result {
        let action = if export.is_some() {
            "CREATE_DOCUMENT"
        } else {
            "OPEN_DOCUMENT"
        };
        let i = self.make(
            "android/content/Intent",
            "(Ljava/lang/String;)V",
            &[(&self.js(&format!("android.intent.action.{action}"))?).into()],
        )?;
        self.v(
            &i,
            "addCategory",
            "(Ljava/lang/String;)Landroid/content/Intent;",
            &[(&self.js("android.intent.category.OPENABLE")?).into()],
        )?;
        let (name, mime) = export.unwrap_or(("", "*/*"));
        self.v(
            &i,
            "setType",
            "(Ljava/lang/String;)Landroid/content/Intent;",
            &[(&self.js(mime)?).into()],
        )?;
        if export.is_some() {
            self.v(
                &i,
                "putExtra",
                "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
                &[
                    (&self.js("android.intent.extra.TITLE")?).into(),
                    (&self.js(name)?).into(),
                ],
            )?
        }
        self.launch(a, &i, if export.is_some() { 2 } else { 1 })
    }
}

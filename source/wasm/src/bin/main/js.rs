pub mod style_export {
    use {
        rooting::{
            El,
            el_from_raw,
        },
        wasm_bindgen::{
            JsCast,
            JsValue,
        },
        web_sys::{
            Element,
            console,
        },
    };

    include!(concat!(env!("OUT_DIR"), "/style_export.rs"));

    pub trait JsExport {
        fn from_js(v: &JsValue) -> Self;
        fn to_js(&self) -> JsValue;
    }

    impl JsExport for bool {
        fn from_js(v: &JsValue) -> Self {
            return v.as_bool().unwrap();
        }

        fn to_js(&self) -> JsValue {
            return JsValue::from_bool(*self);
        }
    }

    impl JsExport for El {
        fn from_js(v: &JsValue) -> Self {
            return el_from_raw(v.dyn_ref::<Element>().unwrap().clone());
        }

        fn to_js(&self) -> JsValue {
            return JsValue::from(self.raw());
        }
    }

    impl JsExport for JsValue {
        fn from_js(v: &JsValue) -> Self {
            return v.clone();
        }

        fn to_js(&self) -> JsValue {
            return self.clone();
        }
    }

    impl<T: JsExport> JsExport for Option<T> {
        fn from_js(v: &JsValue) -> Self {
            if v.is_undefined() || v.is_null() {
                return None;
            }
            return Some(T::from_js(v));
        }

        fn to_js(&self) -> JsValue {
            match self {
                Some(v) => {
                    return v.to_js();
                },
                None => {
                    return JsValue::undefined();
                },
            }
        }
    }

    impl JsExport for String {
        fn from_js(v: &JsValue) -> Self {
            return v.as_string().unwrap();
        }

        fn to_js(&self) -> JsValue {
            return JsValue::from(self);
        }
    }

    impl<T: JsExport> JsExport for Vec<T> {
        fn from_js(v: &JsValue) -> Self {
            let v = v.dyn_ref::<js_sys::Array>().unwrap();
            let mut out = vec![];
            for v in v.iter() {
                out.push(T::from_js(&v));
            }
            return out;
        }

        fn to_js(&self) -> JsValue {
            let v = js_sys::Array::new_with_length(self.len() as u32);
            for (i, e) in self.iter().enumerate() {
                v.set(i as u32, e.to_js());
            }
            return v.into();
        }
    }

    fn js_call(o: &JsValue, args: &js_sys::Object) -> JsValue {
        return o.dyn_ref::<js_sys::Function>().unwrap().call1(o, args).unwrap();
    }

    pub fn js_get<T: JsExport>(o: &JsValue, p: &str) -> T {
        let v = match js_sys::Reflect::get(o, &JsValue::from(p)) {
            Ok(v) => v,
            Err(e) => {
                console::log_2(&JsValue::from(format!("js_get [{}] fail", p)), &e);
                panic!("");
            },
        };
        return T::from_js(&v);
    }

    fn js_set<T: JsExport>(o: &JsValue, p: &str, v: &T) {
        js_sys::Reflect::set(o, &JsValue::from(p), &v.to_js()).unwrap();
    }
}

use {
    gloo::timers::future::TimeoutFuture,
    rooting::{
        El,
        spawn_rooted,
    },
    std::{
        cell::RefCell,
        future::Future,
        rc::Rc,
    },
};

pub fn button_async<
    F: 'static + Future<Output = Result<(), String>>,
>(button: &El, err_slot: &El, cb: impl 'static + Fn() -> F) {
    button.ref_on("click", {
        let button = button.weak();
        let err_slot = err_slot.weak();
        let bg = Rc::new(RefCell::new(None));
        let running = Rc::new(RefCell::new(false));
        move |_| {
            if *running.borrow() {
                return;
            }
            let Some(button) = button.upgrade() else {
                return;
            };
            let Some(err_slot) = err_slot.upgrade() else {
                return;
            };
            *running.borrow_mut() = true;
            err_slot.ref_clear();
            button.ref_modify_classes(&[(&style_export::class_state_thinking().value, true)]);
            let fut = cb();
            *bg.borrow_mut() = Some(spawn_rooted({
                let button = button.weak();
                let err_slot = err_slot.weak();
                let running = running.clone();
                async move {
                    let res = fut.await;
                    *running.borrow_mut() = false;
                    if let Some(button) = button.upgrade() {
                        button.ref_modify_classes(&[(&style_export::class_state_thinking().value, false)]);
                    }
                    if let Err(e) = res {
                        if let Some(err_slot) = err_slot.upgrade() {
                            err_slot.ref_push(
                                style_export::leaf_err_block(style_export::LeafErrBlockArgs { data: e }).root,
                            );
                        }
                    }
                }
            }));
        }
    });
}

pub fn el_async<E: ToString, F: 'static + Future<Output = Result<Vec<El>, E>>>(f: F) -> El {
    let out = style_export::leaf_async_block().root;
    out.ref_own(|_| spawn_rooted({
        let out = out.weak();
        async move {
            TimeoutFuture::new(0).await;
            let res = f.await;
            let Some(out) = out.upgrade() else {
                return;
            };
            let new_el;
            match res {
                Ok(v) => {
                    new_el = v;
                },
                Err(e) => {
                    new_el =
                        vec![
                            style_export::leaf_err_block(style_export::LeafErrBlockArgs { data: e.to_string() }).root,
                        ];
                },
            }
            out.ref_replace(new_el);
        }
    }));
    return out;
}

pub fn el_slot() -> El {
    return rooting::el("div");
}

pub fn notice(text: &str) -> El {
    return style_export::leaf_notice(style_export::LeafNoticeArgs { text: text.to_string() }).root;
}

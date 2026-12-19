use {
    convert_case::{
        Case,
        Casing,
    },
    genemichaels_lib::FormatConfig,
    proc_macro2::TokenStream,
    quote::{
        format_ident,
        quote,
    },
    std::{
        collections::BTreeMap,
        env,
        fs::write,
        path::PathBuf,
    },
};

fn main() {
    const ICONS: &[(&str, u32)] = &[("close", 0xE5CD), ("personAdd", 0xE7FE)];

    struct Type {
        mod_: TypeMod,
        rust_type: TokenStream,
        ts_type: String,
    }

    impl Eq for Type { }

    impl PartialEq<Type> for Type {
        fn eq(&self, other: &Type) -> bool {
            return self.mod_ == other.mod_ && self.ts_type == other.ts_type;
        }
    }

    #[derive(PartialEq, Eq)]
    enum TypeMod {
        Arr,
        None,
        Opt,
    }

    struct Func<'a> {
        args: Vec<(&'a str, &'a Type)>,
        name: &'a str,
        returns: Vec<(&'a str, &'a Type)>,
    }

    fn write_generated(name: &str, contents: &str) {
        let dir = PathBuf::from(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../generated");
        if !dir.exists() {
            return;
        }
        let path = dir.join(name);
        if std::fs::read_to_string(&path).ok().as_ref() != Some(&contents.to_string()) {
            if let Err(e) = write(&path, contents) {
                println!("cargo:warning=Couldn't update {}: {}", path.display(), e);
            }
        }
    }

    println!("cargo:rerun-if-changed=build.rs");
    let bool_ = Type {
        mod_: TypeMod::None,
        rust_type: quote!(bool),
        ts_type: "boolean".to_string(),
    };
    let string_ = Type {
        mod_: TypeMod::None,
        rust_type: quote!(String),
        ts_type: "string".to_string(),
    };
    let optstring_ = Type {
        mod_: TypeMod::Opt,
        rust_type: string_.rust_type.clone(),
        ts_type: string_.ts_type.clone(),
    };
    let el_ = Type {
        mod_: TypeMod::None,
        rust_type: quote!(rooting::El),
        ts_type: "HTMLElement".to_string(),
    };
    let arrel_ = Type {
        mod_: TypeMod::Arr,
        rust_type: el_.rust_type.clone(),
        ts_type: el_.ts_type.clone(),
    };
    let mut ts = vec![];
    let mut rust = vec![];
    for method in [Func {
        name: "classStateHidden",
        args: vec![],
        returns: vec![("value", &string_)],
    }, Func {
        name: "classStateThinking",
        args: vec![],
        returns: vec![("value", &string_)],
    }, Func {
        name: "contRoot",
        args: vec![("popup", &bool_), ("children", &arrel_)],
        returns: vec![("root", &el_)],
    }, Func {
        name: "contViewBody",
        args: vec![("children", &arrel_)],
        returns: vec![("root", &el_)],
    }, Func {
        name: "contSection",
        args: vec![("title", &string_), ("children", &arrel_)],
        returns: vec![("root", &el_)],
    }, Func {
        name: "contList",
        args: vec![("children", &arrel_)],
        returns: vec![("root", &el_)],
    }, Func {
        name: "contButtonRow",
        args: vec![("children", &arrel_)],
        returns: vec![("root", &el_)],
    }, Func {
        name: "leafAsyncBlock",
        args: vec![],
        returns: vec![("root", &el_)],
    }, Func {
        name: "leafErrBlock",
        args: vec![("data", &string_)],
        returns: vec![("root", &el_)],
    }, Func {
        name: "leafNotice",
        args: vec![("text", &string_)],
        returns: vec![("root", &el_)],
    }, Func {
        name: "leafButton",
        args: vec![("text", &string_), ("primary", &bool_)],
        returns: vec![("root", &el_)],
    }, Func {
        name: "leafCheckbox",
        args: vec![("text", &string_), ("checked", &bool_)],
        returns: vec![("root", &el_), ("input", &el_)],
    }, Func {
        name: "leafAccountDisplay",
        args: vec![("icon", &optstring_), ("name", &string_), ("detail", &string_)],
        returns: vec![("root", &el_)],
    }, Func {
        name: "leafAccountButton",
        args: vec![("icon", &optstring_), ("name", &string_), ("detail", &string_), ("faded", &bool_)],
        returns: vec![("root", &el_)],
    }, Func {
        name: "leafSuggestionButton",
        args: vec![("name", &string_), ("detail", &string_)],
        returns: vec![("root", &el_)],
    }, Func {
        name: "contAccountRow",
        args: vec![("icon", &optstring_), ("name", &string_), ("detail", &string_)],
        returns: vec![("root", &el_), ("delete", &el_)],
    }] {
        fn rust_type(type_: &Type) -> TokenStream {
            let rust_type1 = &type_.rust_type;
            match type_.mod_ {
                TypeMod::None => {
                    return rust_type1.clone();
                },
                TypeMod::Opt => {
                    return quote!(Option <#rust_type1 >);
                },
                TypeMod::Arr => {
                    return quote!(Vec <#rust_type1 >);
                },
            }
        }

        fn ts_fields(fields: &[(&str, &Type)]) -> String {
            let mut spec = vec![];
            for (ts_name, type_) in fields {
                match type_.mod_ {
                    TypeMod::None => {
                        spec.push(format!("{}: {}", ts_name, type_.ts_type))
                    },
                    TypeMod::Opt => {
                        spec.push(format!("{}?: {}", ts_name, type_.ts_type))
                    },
                    TypeMod::Arr => {
                        spec.push(format!("{}: {}[]", ts_name, type_.ts_type))
                    },
                }
            }
            return spec.join(", ");
        }

        let method_ts_name = method.name;
        ts.push(
            format!(
                "    {}: (args: {{ {} }}) => {};",
                method_ts_name,
                ts_fields(&method.args),
                if method.returns.is_empty() {
                    "void".to_string()
                } else {
                    format!("{{ {} }}", ts_fields(&method.returns))
                }
            ),
        );
        let mut postbuild_root_own1 = vec![];
        let rust_name = format_ident!("{}", method.name.to_case(Case::Snake));
        let rust_args_struct_declare;
        let rust_args_declare;
        let rust_args_build;
        if method.args.is_empty() {
            rust_args_struct_declare = quote!();
            rust_args_declare = quote!();
            rust_args_build = quote!();
        } else {
            let args_ident = format_ident!("{}Args", method.name.to_case(Case::UpperCamel));
            let mut spec = vec![];
            let mut build = vec![];
            for (ts_name, type_) in &method.args {
                let rust_name = format_ident!("{}", ts_name.to_case(Case::Snake));
                if **type_ == el_ || **type_ == arrel_ {
                    postbuild_root_own1.push(quote!(args.#rust_name));
                }
                let rust_type = rust_type(type_);
                spec.push(quote!(pub #rust_name: #rust_type));
                build.push(quote!{
                    js_set(&a, #ts_name, & args.#rust_name);
                });
            }
            rust_args_struct_declare = quote!{
                pub struct #args_ident {
                    #(#spec,) *
                }
            };
            rust_args_declare = quote!(args:#args_ident);
            rust_args_build = quote!{
                #(#build) *
            };
        }
        let call =
            quote!(
                js_call(& js_get(&js_get(&gloo::utils::window().into(), "hoomPresentation"), #method_ts_name), &a);
            );
        let rust_ret;
        let rust_ret_struct_declare;
        let call1;
        if method.returns.is_empty() {
            rust_ret_struct_declare = quote!();
            rust_ret = quote!(());
            call1 = quote!{
                #call
            };
        } else {
            let ident = format_ident!("{}Ret", method.name.to_case(Case::UpperCamel));
            let mut spec = vec![];
            let mut build = vec![];
            let mut has_root = false;
            for (ts_name, type_) in &method.returns {
                let rust_name = format_ident!("{}", ts_name.to_case(Case::Snake));
                if *ts_name == "root" {
                    has_root = true;
                }
                if *ts_name != "root" && **type_ == el_ {
                    postbuild_root_own1.push(quote!(_ret2.#rust_name.clone()));
                }
                let rust_type = rust_type(type_);
                spec.push(quote!(pub #rust_name: #rust_type));
                build.push(quote!{
                    #rust_name: js_get(&_ret, #ts_name)
                });
            }
            let postbuild_root_own;
            if !postbuild_root_own1.is_empty() && has_root {
                postbuild_root_own = quote!(_ret2.root.ref_own(| _ |(#(#postbuild_root_own1,) *)););
            } else {
                postbuild_root_own = quote!();
            }
            call1 = quote!{
                let _ret = #call let _ret2 = #ident {
                    #(#build,) *
                };
                #postbuild_root_own return _ret2;
            };
            rust_ret = quote!(#ident);
            rust_ret_struct_declare = quote!{
                pub struct #ident {
                    #(#spec,) *
                }
            };
        }
        rust.push(quote!{
            #rust_args_struct_declare #rust_ret_struct_declare pub fn #rust_name(#rust_args_declare) -> #rust_ret {
                let a = js_sys::Object::new();
                #rust_args_build #call1
            }
        });
    }
    write(PathBuf::from(&env::var("OUT_DIR").unwrap()).join("style_export.rs"), genemichaels_lib::format_str(&quote!{
        #(#rust) *
    }.to_string(), &FormatConfig::default()).unwrap().rendered).unwrap();
    let icon_fields = ICONS.iter().map(|(n, _)| format!("    {}: string;", n)).collect::<Vec<_>>().join("\n");
    write_generated(
        "style_export.d.ts",
        &format!(
            "declare type Presentation = {{\n{}\n}};\ndeclare const hoomIcons: {{\n{}\n}};\n",
            ts.join("\n"),
            icon_fields
        ),
    );
    let icon_entries =
        ICONS.iter().map(|(n, c)| format!("  {}: \"\\u{{{:X}}}\",", n, c)).collect::<Vec<_>>().join("\n");
    write_generated("icons.js", &format!("const hoomIcons = {{\n{}\n}};\n", icon_entries));
    write_generated(
        "icons_unicodes.txt",
        &format!("{}\n", ICONS.iter().map(|(_, c)| format!("U+{:X}", c)).collect::<Vec<_>>().join("\n")),
    );
    let manifest_dir = PathBuf::from(&env::var("CARGO_MANIFEST_DIR").unwrap());
    let locales_dir = manifest_dir.join("prestatic/_locales");
    println!("cargo:rerun-if-changed={}", locales_dir.display());
    let mut locales = BTreeMap::new();
    for entry in std::fs::read_dir(&locales_dir).unwrap() {
        #[derive(serde::Deserialize)]
        struct Message {
            message: String,
            #[serde(default)]
            placeholders: BTreeMap<String, Placeholder>,
        }

        let entry = entry.unwrap();
        let locale = entry.file_name().to_string_lossy().to_string();
        let path = entry.path().join("messages.json");
        let messages: BTreeMap<String, Message> =
            serde_json::from_str(
                &std::fs::read_to_string(
                    &path,
                ).unwrap_or_else(|e| panic!("Error reading {}: {}", path.display(), e)),
            ).unwrap_or_else(|e| panic!("Error parsing {}: {}", path.display(), e));
        let mut groups = BTreeMap::new();
        for (key, message) in messages {
            struct MessageGroup {
                categories: Vec<String>,
                placeholders: Vec<String>,
                plural: bool,
            }

            if key == "locale" {
                panic!("{}: [locale] is added by the build from the directory name", locale);
            }
            if !key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
                panic!("{}: message key [{}] must be lowercase ascii, digits and _", locale, key);
            }
            let mut placeholders = message.placeholders.iter().map(|(name, p)| {
                let index =
                    p
                        .content
                        .strip_prefix("$")
                        .and_then(|i| i.parse::<usize>().ok())
                        .unwrap_or_else(
                            || panic!("{}: [{}] placeholder [{}] content must be $<n>", locale, key, name),
                        );
                if !message.message.to_lowercase().contains(&format!("${}$", name.to_lowercase())) {
                    panic!("{}: [{}] doesn't use placeholder [{}]", locale, key, name);
                }
                return (index, name.to_lowercase());
            }).collect::<Vec<_>>();
            placeholders.sort();
            for (i, (index, name)) in placeholders.iter().enumerate() {
                if *index != i + 1 {
                    panic!("{}: [{}] placeholder [{}] should be ${}", locale, key, name, i + 1);
                }
            }
            let placeholders = placeholders.into_iter().map(|(_, name)| name).collect::<Vec<_>>();
            let (base, category) = match key.split_once("__") {
                Some((base, category)) => {
                    if !["zero", "one", "two", "few", "many", "other"].contains(&category) {
                        panic!("{}: [{}] has unknown plural category [{}]", locale, key, category);
                    }
                    if !placeholders.contains(&"count".to_string()) {
                        panic!("{}: plural message [{}] needs a [count] placeholder", locale, key);
                    }
                    (base.to_string(), Some(category.to_string()))
                },
                None => (key.clone(), None),
            };
            let group = groups.entry(base.clone()).or_insert_with(|| MessageGroup {
                categories: vec![],
                placeholders: placeholders.clone(),
                plural: category.is_some(),
            });
            if group.plural != category.is_some() {
                panic!("{}: [{}] is both a plural and a plain message", locale, base);
            }
            if group.placeholders != placeholders {
                panic!("{}: all plural forms of [{}] need the same placeholders", locale, base);
            }
            group.categories.extend(category);
        }
        for (base, group) in &groups {
            if group.plural && !group.categories.contains(&"other".to_string()) {
                panic!("{}: plural message [{}] needs an [{}__other] form", locale, base, base);
            }
        }
        locales.insert(locale, groups);
    }
    let en = locales.get("en").expect("prestatic/_locales/en/messages.json is missing");
    for (locale, groups) in &locales {
        for (base, group) in groups {
            match en.get(base) {
                Some(en_group) => {
                    if en_group.plural != group.plural || en_group.placeholders != group.placeholders {
                        panic!(
                            "{}: [{}] has different placeholders or plurality than en ({:?} vs {:?})",
                            locale,
                            base,
                            group.placeholders,
                            en_group.placeholders
                        );
                    }
                },
                None => panic!("{}: [{}] isn't in en", locale, base),
            }
        }
        for base in en.keys() {
            if !groups.contains_key(base) {
                panic!("{}: missing [{}]", locale, base);
            }
        }
    }
    let mut msg_rust = vec![quote!{
        pub fn locale() -> String {
            return crate::i18n::i18n_message("locale", &[]);
        }
    }];
    let mut msg_ts = vec![];
    for (base, group) in en {
        if base.starts_with("manifest_") {
            continue;
        }
        if base.starts_with("js_") {
            if group.plural || !group.placeholders.is_empty() {
                panic!("en: [{}] is used from JS, which only supports plain messages", base);
            }
            msg_ts.push(format!("\"{}\"", base));
            continue;
        }
        let ident = format_ident!("{}", base);
        let args = group.placeholders.iter().map(|p| {
            let p = format_ident!("{}", p);
            if group.plural && p == "count" {
                return quote!(#p: usize);
            } else {
                return quote!(#p:& str);
            }
        }).collect::<Vec<_>>();
        let subs = group.placeholders.iter().map(|p| {
            let p = format_ident!("{}", p);
            if group.plural && p == "count" {
                return quote!(& #p.to_string());
            } else {
                return quote!(#p);
            }
        }).collect::<Vec<_>>();
        if group.plural {
            msg_rust.push(quote!{
                pub fn #ident(#(#args), *) -> String {
                    return crate:: i18n:: i18n_plural(#base, count, &[#(#subs), *]);
                }
            });
        } else {
            msg_rust.push(quote!{
                pub fn #ident(#(#args), *) -> String {
                    return crate:: i18n:: i18n_message(#base, &[#(#subs), *]);
                }
            });
        }
    }
    write(PathBuf::from(&env::var("OUT_DIR").unwrap()).join("msg.rs"), genemichaels_lib::format_str(&quote!{
        #(#msg_rust) *
    }.to_string(), &FormatConfig::default()).unwrap().rendered).unwrap();
    write_generated("messages.d.ts", &format!("declare type MessageKey =\n  | {};\n", msg_ts.join("\n  | ")));
}

#[derive(serde::Deserialize)]
struct Placeholder {
    content: String,
}

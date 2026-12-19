use {
    hoom_protocol::{
        LoginMeta,
        OpenidConfiguration,
        ProviderAccountMeta,
        StartError,
        StartRequest,
        StartResponse,
    },
    schemars::schema_for,
    std::{
        fs::{
            create_dir_all,
            write,
        },
        path::PathBuf,
    },
};

fn main() {
    let generated_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../generated");
    let schema_dir = generated_dir.join("schema");
    create_dir_all(&schema_dir).unwrap();
    for (
        name,
        schema,
    ) in [
        ("provider_account_meta", schema_for!(ProviderAccountMeta)),
        ("login_meta", schema_for!(LoginMeta)),
        ("start_request", schema_for!(StartRequest)),
        ("start_response", schema_for!(StartResponse)),
        ("start_error", schema_for!(StartError)),
        ("openid_configuration", schema_for!(OpenidConfiguration)),
    ] {
        let path = schema_dir.join(format!("{}.json", name));
        write(&path, serde_json::to_string_pretty(&schema).unwrap()).unwrap();
        println!("Wrote {}", path.display());
    }
}

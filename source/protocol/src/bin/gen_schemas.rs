use {
    hoom_protocol::{
        IdentityMeta,
        LoginMeta,
        OpenidConfiguration,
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
    let out_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../generated/schema");
    create_dir_all(&out_dir).unwrap();
    for (
        name,
        schema,
    ) in [
        ("identity_meta", schema_for!(IdentityMeta)),
        ("login_meta", schema_for!(LoginMeta)),
        ("start_request", schema_for!(StartRequest)),
        ("start_response", schema_for!(StartResponse)),
        ("start_error", schema_for!(StartError)),
        ("openid_configuration", schema_for!(OpenidConfiguration)),
    ] {
        let path = out_dir.join(format!("{}.json", name));
        write(&path, serde_json::to_string_pretty(&schema).unwrap()).unwrap();
        println!("Wrote {}", path.display());
    }
}

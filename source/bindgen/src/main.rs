use {
    aargvark::{
        Aargvark,
        vark,
    },
    std::path::PathBuf,
    wasm_bindgen_cli_support::Bindgen,
};

#[derive(Aargvark)]
struct Args {
    #[vark(flag = "--in-wasm")]
    in_wasm: PathBuf,
    #[vark(flag = "--out-dir")]
    out_dir: PathBuf,
    #[vark(flag = "--out-name")]
    out_name: String,
}

fn main() {
    let args = vark::<Args>();
    let mut b = Bindgen::new();
    b.input_path(args.in_wasm);
    b.web(true).unwrap();
    b.out_name(&args.out_name);
    b.generate(&args.out_dir).unwrap();
}

use {
    aargvark::{
        Aargvark,
        vark,
    },
    std::path::PathBuf,
    wasm_bindgen_cli_support::Bindgen,
};

fn main() {
    #[derive(Aargvark)]
    struct Args {
        #[vark(flag = "--in-wasm")]
        in_wasm: PathBuf,
        #[vark(flag = "--no-modules-global")]
        no_modules_global: Option<String>,
        #[vark(flag = "--out-dir")]
        out_dir: PathBuf,
        #[vark(flag = "--out-name")]
        out_name: String,
    }

    let args = vark::<Args>();
    let mut b = Bindgen::new();
    b.input_path(args.in_wasm);
    match args.no_modules_global {
        Some(g) => {
            b.no_modules(true).unwrap();
            b.no_modules_global(&g).unwrap();
        },
        None => {
            b.web(true).unwrap();
        },
    }
    b.out_name(&args.out_name);
    b.generate(&args.out_dir).unwrap();
}

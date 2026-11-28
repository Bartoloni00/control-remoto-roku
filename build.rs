use std::{env, fs, path::PathBuf, process::Command};

// Versión de Vosk a descargar. Si cambia, actualizá este valor.
const VOSK_VERSION: &str = "0.3.45";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    let target = env::var("TARGET").unwrap();
    if !target.contains("x86_64-unknown-linux") {
        panic!("Vosk se descarga automáticamente solo para Linux x86_64 (target actual: {target})");
    }

    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let vosk_dir = manifest.join("libs").join("vosk");
    let lib_path = vosk_dir.join("libvosk.so");

    // Solo descarga si todavía no está
    if !lib_path.exists() {
        fs::create_dir_all(&vosk_dir).expect("no se pudo crear libs/vosk");

        let zip_name = format!("vosk-linux-x86_64-{VOSK_VERSION}.zip");
        let url = format!(
            "https://github.com/alphacep/vosk-api/releases/download/v{VOSK_VERSION}/{zip_name}"
        );
        let zip_path = vosk_dir.join(&zip_name);

        run("curl", &["-L", "--fail", "-o", zip_path.to_str().unwrap(), &url]);
        run(
            "unzip",
            &["-o", "-j", zip_path.to_str().unwrap(), "*libvosk.so", "-d", vosk_dir.to_str().unwrap()],
        );

        let _ = fs::remove_file(&zip_path);
        assert!(lib_path.exists(), "no se encontró libvosk.so dentro del zip");
    }

    // Enlazar contra la librería descargada
    println!("cargo:rustc-link-search=native={}", vosk_dir.display());
    println!("cargo:rustc-link-lib=dylib=vosk");
    // rpath: el binario encuentra libvosk.so al ejecutarse, sin LD_LIBRARY_PATH
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", vosk_dir.display());
}

fn run(cmd: &str, args: &[&str]) {
    let status = Command::new(cmd)
        .args(args)
        .status()
        .unwrap_or_else(|_| panic!("no se pudo ejecutar `{cmd}`; instalalo (sudo apt install curl unzip)"));
    assert!(status.success(), "`{cmd}` falló");
}

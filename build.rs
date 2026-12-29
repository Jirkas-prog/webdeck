use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=build/app.ico");
    println!("cargo:rerun-if-changed=build/app.rc");
    println!("cargo:rerun-if-env-changed=RC_EXE");
    resource("WebDeck");
}

fn resource(bin: &str) {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let res = out.join(format!("{bin}.res"));
    let compiler = env::var_os("RC_EXE").unwrap_or_else(|| "rc.exe".into());
    let Ok(result) = Command::new(compiler)
        .current_dir("build")
        .args(["/nologo", &format!("/d{bin}"), "/fo"])
        .arg(&res)
        .arg("app.rc")
        .status()
    else {
        println!("cargo:warning=Windows SDK rc.exe missing. Building without the Explorer icon.");
        return;
    };
    assert!(result.success());
    if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        println!("cargo:rustc-link-arg-bin={bin}={}", res.display());
        return;
    }
    let cvt = PathBuf::from(env::var_os("WINDIR").unwrap())
        .join(r"Microsoft.NET\Framework64\v4.0.30319\cvtres.exe");
    let obj = out.join(format!("{bin}.obj"));
    assert!(Command::new(cvt)
        .args(["/nologo", "/machine:x64"])
        .arg(format!("/out:{}", obj.display()))
        .arg(res)
        .status()
        .unwrap()
        .success());
    println!("cargo:rustc-link-arg-bin={bin}={}", obj.display());
}

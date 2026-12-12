//! 把岛仔图标作为 RT_GROUP_ICON #1 编进 exe，供 LoadImageW(hInst, 1, ...) 取用。
//! 不引入额外依赖：直接调用 Windows SDK 的 rc.exe，把 .res 交给链接器。

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn find_rc() -> Option<PathBuf> {
    let roots = [
        r"C:\Program Files (x86)\Windows Kits\10\bin",
        r"C:\Program Files\Windows Kits\10\bin",
    ];
    let mut found: Vec<PathBuf> = Vec::new();
    for root in roots {
        let Ok(entries) = fs::read_dir(root) else { continue };
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() {
                continue;
            }
            let rc = dir.join("x64").join("rc.exe");
            if rc.exists() {
                found.push(rc);
            }
        }
    }
    found.sort();
    found.pop()
}

fn main() {
    println!("cargo:rerun-if-changed=VERSION");
    println!("cargo:rustc-env=WINDOWS_ISLAND_VERSION={}", include_str!("VERSION").trim());
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/daozai.ico");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=DAOZAI_BUNDLED_HALO");
    println!("cargo:rustc-check-cfg=cfg(daozai_bundled_halo)");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    if env::var_os("CARGO_FEATURE_SDK_JS").is_some() {
        println!("cargo:rerun-if-changed=vendor/xiaotang-xmas");
        let status = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File", "vendor/xiaotang-xmas/build.ps1", "-OutputPath"])
            .arg(out_dir.join("daozai-christmas-desktop.exe"))
            .status()
            .expect("无法启动圣诞桌面组件构建");
        assert!(status.success(), "圣诞桌面组件构建失败");
    }
    if let Some(path) = env::var_os("DAOZAI_BUNDLED_HALO") {
        let path = PathBuf::from(path);
        println!("cargo:rerun-if-changed={}", path.display());
        fs::copy(path, out_dir.join("daozai-halo.exe")).expect("无法内置电量组件");
        println!("cargo:rustc-cfg=daozai_bundled_halo");
    }
    if env::var("CARGO_CFG_TARGET_ENV").as_deref()==Ok("gnu") {
        let out=PathBuf::from(env::var("OUT_DIR").unwrap()).join("daozai-icon.o");
        if Command::new("windres.exe").args(["app.rc","-O","coff","-o"]).arg(&out).status().map(|s|s.success()).unwrap_or(false){println!("cargo:rustc-link-arg={}",out.display());}
        // MinGW distributions do not always ship the Windows SQLite import library.
        // Import the system entry points used by the notification and music modules.
        let dir=PathBuf::from(env::var("OUT_DIR").unwrap());
        let def=dir.join("winsqlite3.def");
        fs::write(&def,"LIBRARY winsqlite3.dll\nEXPORTS\nsqlite3_open_v2\nsqlite3_exec\nsqlite3_close\nsqlite3_busy_timeout\nsqlite3_prepare_v2\nsqlite3_step\nsqlite3_column_text\nsqlite3_column_bytes\nsqlite3_finalize\n").unwrap();
        let status=Command::new("dlltool.exe").arg("-d").arg(&def).arg("-l").arg(dir.join("libwinsqlite3.a")).status();
        if status.map(|s|s.success()).unwrap_or(false){println!("cargo:rustc-link-search=native={}",dir.display());}
        return;
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("daozai.res");
    let Some(rc) = find_rc() else {
        println!("cargo:warning=rc.exe 未找到，跳过图标资源");
        return;
    };
    let status = Command::new(&rc)
        .arg("/nologo")
        .arg("/fo")
        .arg(&out)
        .arg("app.rc")
        .status();
    if !status.map(|s| s.success()).unwrap_or(false) {
        println!("cargo:warning=rc.exe 编译 app.rc 失败");
        return;
    }
    println!("cargo:rustc-link-arg={}", out.display());
}

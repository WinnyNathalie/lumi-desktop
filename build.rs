use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=assets/lumi");
    let path = PathBuf::from(env::var("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=lumi.ico");
    println!("cargo:rerun-if-changed=lumi.rc");
    let target = env::var("TARGET").unwrap();
    if target.contains("windows") {
        let res = path.join(if target.ends_with("gnu") {
            "icon.o"
        } else {
            "icon.res"
        });
        let status = if target.ends_with("gnu") {
            let mut cmd = std::process::Command::new(if cfg!(windows) {
                "windres"
            } else {
                "x86_64-w64-mingw32-windres"
            });
            if !cfg!(windows) {
                cmd.arg("--preprocessor=cpp");
            }
            cmd.args(["-i", "lumi.rc", "-O", "coff", "-o"])
                .arg(&res)
                .status()
        } else {
            std::process::Command::new("rc.exe")
                .args(["/nologo", "/fo"])
                .arg(&res)
                .arg("lumi.rc")
                .status()
        };
        if status.is_ok_and(|s| s.success()) {
            println!("cargo:rustc-link-arg={}", res.display());
        } else {
            println!("cargo:warning=Compiler resource tidak tersedia. Ikon tray memakai cadangan.");
        }
    }
    let m: serde_json::Value =
        serde_json::from_slice(&fs::read("assets/lumi/manifest.json").unwrap()).unwrap();
    let mut data = Vec::new();
    let mut code = String::from("const CLIPS:[&[(usize,u64)];12]=[");
    let mut ids = Vec::new();
    for key in
        "idle walking running sleeping music typing eating drinking grumpy excited dragged waving"
            .split_whitespace()
    {
        code.push_str("&[");
        for f in m["clips"][key]["frames"].as_array().unwrap() {
            let id = f[0].as_str().unwrap()[1..].parse::<usize>().unwrap();
            let d = f[1].as_u64().unwrap();
            assert!(d > 0);
            code.push_str(&format!("({id},{d}),"));
            ids.push(id);
        }
        code.push_str("],");
    }
    code.push_str("];");
    for i in 0..=*ids.iter().max().unwrap() {
        let mut r = png::Decoder::new(fs::File::open(format!("assets/lumi/f{i}.png")).unwrap())
            .read_info()
            .unwrap();
        let mut b = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut b).unwrap();
        assert_eq!(
            (info.width, info.height, info.color_type),
            (320, 320, png::ColorType::Rgba)
        );
        assert!(b.chunks_exact(4).any(|p| p[3] == 255) && b[3] == 0);
        // Area downsampling in premultiplied space. Emit BGRA for ULW_ALPHA.
        for y in 0..160 {
            for x in 0..160 {
                let mut c = [0u32; 4];
                for j in [0, 1, 320, 321] {
                    let p = &b[(2 * y * 320 + 2 * x + j) * 4..];
                    let a = p[3] as u32;
                    for k in 0..3 {
                        c[k] += p[2 - k] as u32 * a;
                    }
                    c[3] += a * 255;
                }
                data.extend(c.map(|v| ((v + 510) / 1020) as u8));
            }
        }
    }
    fs::write(path.join("pixels"), data).unwrap();
    fs::write(path.join("clips.rs"), code).unwrap();
}

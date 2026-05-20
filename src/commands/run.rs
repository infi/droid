use std::path::Path;
use std::process::Command;

pub fn run() {
    let gradle = if Path::new("gradlew").is_file() {
        "./gradlew"
    } else {
        "gradle"
    };

    let status = match Command::new(gradle).arg("assembleDebug").status() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: failed to run {}: {}", gradle, e);
            std::process::exit(1);
        }
    };

    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }

    let apk = match find_apk(Path::new(".")) {
        Some(p) => p,
        None => {
            eprintln!("error: build succeeded but no APK found");
            std::process::exit(1);
        }
    };

    println!("{}", apk.display());

    let info = match crate::manifest::parse_apk(&apk) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("error: could not parse manifest: {e}");
            std::process::exit(1);
        }
    };

    adb(&["install", "-r", apk.to_str().unwrap()]);
    adb(&[
        "shell",
        "am",
        "start",
        "-n",
        &format!("{}/{}", info.package, info.launcher_activity),
    ]);
}

fn adb(args: &[&str]) {
    let status = match Command::new("adb").args(args).status() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: failed to run adb: {e}");
            std::process::exit(1);
        }
    };
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
}

fn find_apk(root: &Path) -> Option<std::path::PathBuf> {
    let walker = walkdir::WalkDir::new(root)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| {
            let p = e.path();
            p.extension().and_then(|s| s.to_str()) == Some("apk")
                && !p.components().any(|c| c.as_os_str() == "intermediates") // gets picked up before outputs! should we just filter for outputs?
        });

    walker.map(|e| e.into_path()).next()
}

use std::path::PathBuf;
use std::process::Command;

pub fn run() {
    check_adb();
    check_android_sdk();
    check_java();
}

fn check_adb() {
    match find_in_path("adb") {
        Some(path) => println!("[✓] adb ({})", path.display()),
        None => println!("[✗] adb not found in PATH"),
    }
}

fn check_android_sdk() {
    match find_android_sdk() {
        Some(path) => println!("[✓] Android SDK ({})", path.display()),
        None => println!("[✗] Android SDK not found — set ANDROID_HOME or ANDROID_SDK_ROOT"),
    }
}

fn check_java() {
    match Command::new("java").arg("-version").output() {
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let (version, vendor) = parse_java_info(&stderr);
            println!("[✓] Java {} — {}", version, vendor);
        }
        Err(_) => println!("[✗] Java not found in PATH"),
    }
}

fn find_in_path(cmd: &str) -> Option<PathBuf> {
    std::env::var_os("PATH").and_then(|path| {
        std::env::split_paths(&path).find_map(|dir| {
            let full = dir.join(cmd);
            if full.is_file() { Some(full) } else { None }
        })
    })
}

fn find_android_sdk() -> Option<PathBuf> {
    for var in &["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Ok(val) = std::env::var(var) {
            let path = PathBuf::from(val);
            if path.is_dir() {
                return Some(path);
            }
        }
    }

    let home = std::env::var("HOME").ok()?;
    let candidates = [
        format!("{}/Android/Sdk", home),
        format!("{}/Library/Android/sdk", home),
    ];

    candidates.into_iter().find_map(|p| {
        let path = PathBuf::from(p);
        if path.is_dir() { Some(path) } else { None }
    })
}

fn parse_java_info(output: &str) -> (String, String) {
    let mut lines = output.lines().peekable();

    let version_line = loop {
        match lines.next() {
            Some(line) if line.contains('"') => break Some(line),
            Some(_) => continue,
            None => break None,
        }
    };

    let version = version_line
        .and_then(|line| {
            let start = line.find('"')? + 1;
            let end = line[start..].find('"')? + start;
            Some(line[start..end].to_string())
        })
        .unwrap_or_else(|| "unknown".to_string());

    let vendor = lines
        .next()
        .map(|line| {
            // I don't think the build is that important and it's super cluttery so just trim it. Run java -version if you really want to see it
            match line.find(" (build") {
                Some(i) => line[..i].trim().to_string(),
                None => line.trim().to_string(),
            }
        })
        .unwrap_or_else(|| "unknown".to_string());

    (version, vendor)
}

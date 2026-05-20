use std::fs::File;
use std::io::Read;
use std::path::Path;

use axmldecoder::Node;

pub struct ManifestInfo {
    pub package: String,
    pub launcher_activity: String,
}

pub fn parse_apk(apk_path: &Path) -> Result<ManifestInfo, Box<dyn std::error::Error>> {
    let file = File::open(apk_path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    let mut entry = archive.by_name("AndroidManifest.xml")?;
    let mut bytes = Vec::new();
    entry.read_to_end(&mut bytes)?;
    drop(entry);

    let doc = axmldecoder::parse(&bytes)?;

    let manifest = match doc.get_root() {
        Some(Node::Element(e)) => e,
        _ => return Err("AndroidManifest.xml has no root element".into()),
    };

    let attrs = manifest.get_attributes();
    let package = attrs
        .get("package")
        .ok_or("manifest missing package attribute")?
        .clone();

    let launcher_activity =
        find_launcher(manifest, &package).ok_or("no launcher activity found in manifest")?;

    Ok(ManifestInfo {
        package,
        launcher_activity,
    })
}

fn attr<'a>(elem: &'a axmldecoder::Element, key: &str) -> Option<&'a str> {
    let attrs = elem.get_attributes();
    attrs
        .get(&format!("android:{key}"))
        .or_else(|| attrs.get(key))
        .map(|s| s.as_str())
}

fn find_launcher(manifest: &axmldecoder::Element, package: &str) -> Option<String> {
    for node in manifest.get_children() {
        let Node::Element(app) = node else { continue };
        if app.get_tag() != "application" {
            continue;
        }

        for node in app.get_children() {
            let Node::Element(activity) = node else {
                continue;
            };
            if activity.get_tag() != "activity" {
                continue;
            }

            if is_launcher(activity) {
                let name = attr(activity, "name")?;
                return Some(resolve(name, package));
            }
        }
    }
    None
}

fn is_launcher(activity: &axmldecoder::Element) -> bool {
    for node in activity.get_children() {
        let Node::Element(filter) = node else {
            continue;
        };
        if filter.get_tag() != "intent-filter" {
            continue;
        }

        let mut has_main = false;
        let mut has_launcher = false;

        for node in filter.get_children() {
            let Node::Element(e) = node else { continue };
            let Some(name) = attr(e, "name") else {
                continue;
            };
            match e.get_tag() {
                "action" if name == "android.intent.action.MAIN" => has_main = true,
                "category" if name == "android.intent.category.LAUNCHER" => has_launcher = true,
                _ => {}
            }
        }

        if has_main && has_launcher {
            return true;
        }
    }
    false
}

fn resolve(name: &str, package: &str) -> String {
    if name.starts_with('.') {
        format!("{package}{name}")
    } else {
        name.to_string()
    }
}

//! SimpleCAD JSON, not OpenSCAD source. The Windows installer offers Open With without claiming .scad as the default.
use super::{Scene, palette::text};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
pub const EXT: &str = "scad";
pub const OPEN_EXTENSIONS: [&str; 2] = [EXT, "scadje"];
fn is_scad(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(EXT))
}
pub fn decode(path: &Path, bytes: &[u8]) -> Result<Scene, String> {
    serde_json::from_slice(bytes).map_err(|e| {
        if is_scad(path) {
            format!("{} ({e})", text("invalid_scad"))
        } else {
            e.to_string()
        }
    })
}
pub fn suggested(current: Option<&Path>) -> String {
    current
        .and_then(Path::file_stem)
        .map(|s| format!("{}.{EXT}", s.to_string_lossy()))
        .unwrap_or_else(|| format!("{}.{EXT}", text("project_default")))
}
pub fn new_path(chosen: PathBuf) -> Result<PathBuf, String> {
    if is_scad(&chosen) {
        return Ok(chosen);
    }
    if chosen.extension().is_some() {
        return Err(text("project_extension").into());
    }
    let path = chosen.with_extension(EXT);
    if path.try_exists().map_err(|e| e.to_string())? {
        return Err(text("project_collision").into());
    }
    Ok(path)
}
pub fn write(path: &Path, data: &[u8]) -> Result<(), String> {
    if is_scad(path) {
        match fs::read(path) {
            Ok(old) => {
                if serde_json::from_slice::<Scene>(&old).is_err() {
                    return Err(text("project_protected").into());
                }
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    super::shortcuts::write_file(path, data).map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extensions_and_script_protection() {
        let dir = std::env::temp_dir().join(format!("simplecad-ext-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let legacy = dir.join("plaat.scadje");
        fs::write(&legacy, b"[]").unwrap();
        let mut editor = super::super::Editor::default();
        editor.open_project(&legacy).unwrap();
        assert_eq!(suggested(editor.project_path.as_deref()), "plaat.scad");
        let path = new_path(dir.join("plaat")).unwrap();
        assert_eq!(path, dir.join("plaat.scad"));
        write(&path, b"[]").unwrap();
        editor.open_project(&path).unwrap();
        assert!(new_path(dir.join("plaat")).is_err());
        let script = dir.join("ander.SCAD");
        fs::write(&script, b"cube(10);").unwrap();
        assert!(editor.open_project(&script).is_err());
        assert_eq!(editor.project_path.as_deref(), Some(path.as_path()));
        assert!(write(&script, b"[]").is_err());
        assert_eq!(fs::read(script).unwrap(), b"cube(10);");
        assert_eq!(fs::read(legacy).unwrap(), b"[]");
        fs::remove_dir_all(dir).unwrap();
    }
}

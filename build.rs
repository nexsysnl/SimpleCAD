// Embed the supplied multi-resolution ICO in the Windows MSVC executable.
// Emit a standard Win32 .res directly so native and cross builds use identical
// resources without looking for rc.exe in the user's SDK installation.
use std::{env, fs, path::PathBuf};
fn record(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    for v in [0xffff, kind, 0xffff, id] {
        out.extend(v.to_le_bytes());
    }
    out.extend(0u32.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out.extend([0; 8]);
    out.extend(data);
    while out.len() % 4 != 0 {
        out.push(0)
    }
}
fn main() {
    println!("cargo:rerun-if-changed=assets/branding/favicon.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc")
    {
        return;
    }
    let ico = fs::read("assets/branding/favicon.ico").unwrap();
    assert_eq!(&ico[..4], &[0, 0, 1, 0]);
    let count = u16::from_le_bytes([ico[4], ico[5]]);
    assert!(count > 0);
    let mut group = ico[..6].to_vec();
    let mut res = Vec::new();
    record(&mut res, 0, 0, &[]);
    for i in 0..count {
        let j = 6 + usize::from(i) * 16;
        let e = &ico[j..j + 16];
        let size = u32::from_le_bytes(e[8..12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(e[12..16].try_into().unwrap()) as usize;
        record(&mut res, 3, i + 1, &ico[offset..offset + size]);
        group.extend(&e[..12]);
        group.extend((i + 1).to_le_bytes());
    }
    record(&mut res, 14, 1, &group);
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("simplecad-icon.res");
    fs::write(&path, res).unwrap();
    println!("cargo:rustc-link-arg-bin=simplecad={}", path.display());
}

use std::collections::HashSet;
use std::ffi::{CStr, CString, OsStr, c_void};
use std::os::raw::c_char;
use std::path::Path;
use std::ptr;
use std::sync::OnceLock;

pub fn supports(path: &Path) -> bool {
    path.extension()
        .and_then(OsStr::to_str)
        .is_some_and(|ext| supported_suffixes().contains(&ext.to_ascii_lowercase()))
}

fn supported_suffixes() -> &'static HashSet<String> {
    static SUFFIXES: OnceLock<HashSet<String>> = OnceLock::new();
    SUFFIXES.get_or_init(calculate_supported_suffixes)
}

fn calculate_supported_suffixes() -> HashSet<String> {
    let mut out = HashSet::new();
    out.extend(foreign_map_suffixes("VipsForeignLoad"));
    out.extend(foreign_map_suffixes("VipsForeignSave"));
    out
}

#[allow(unsafe_code)]
fn foreign_map_suffixes(base_name: &str) -> HashSet<String> {
    let mut raw: HashSet<String> = HashSet::new();
    let base = CString::new(base_name).unwrap();

    unsafe {
        vips_sys::vips_foreign_map(
            base.as_ptr(),
            Some(collect_suffs),
            &mut raw as *mut _ as *mut c_void,
            ptr::null_mut(),
        );
    }

    raw.into_iter()
        .filter_map(|ext| {
            ext.strip_prefix('.')
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        })
        .collect()
}

#[allow(unsafe_code)]
unsafe extern "C" fn collect_suffs(
    item: *mut c_void,
    a: *mut c_void,
    _b: *mut c_void,
) -> *mut c_void {
    unsafe {
        let class = item as *const vips_sys::VipsForeignClass;
        let set = &mut *(a as *mut HashSet<String>);
        let mut p = (*class).suffs;
        if p.is_null() {
            return ptr::null_mut();
        }
        while !(*p).is_null() {
            if let Ok(s) = CStr::from_ptr(*p as *const c_char).to_str() {
                set.insert(s.to_ascii_lowercase());
            }
            p = p.add(1);
        }
        ptr::null_mut()
    }
}

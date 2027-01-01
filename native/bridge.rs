//! Small C ABI shared by the desktop ports. The speech worker calls through
//! ctypes.PyDLL with the GIL held. Owned strings must be freed by boli_free.
#![allow(dead_code)]
mod format;
mod history;
mod infer;
mod library;
mod meetings;
use std::{
    cell::RefCell,
    ffi::{c_char, CStr, CString},
    io,
    path::PathBuf,
};
thread_local! {static MODEL:RefCell<Option<infer::Models>>=const{RefCell::new(None)};}
fn result(s: Option<String>) -> *mut c_char {
    s.and_then(|s| CString::new(s).ok())
        .map_or(std::ptr::null_mut(), CString::into_raw)
}
#[no_mangle]
pub unsafe extern "C" fn boli_free(p: *mut c_char) {
    if !p.is_null() {
        drop(CString::from_raw(p))
    }
}
#[no_mangle]
pub unsafe extern "C" fn boli_speech(k: u8, buf: *const u8, n: usize) -> *mut c_char {
    if buf.is_null() || n > 32 * 64000 || n % 4 != 0 {
        return std::ptr::null_mut();
    }
    let data = std::slice::from_raw_parts(buf, n);
    result(MODEL.with(|m| {
        let mut slot = m.borrow_mut();
        if slot.is_none() {
            *slot = infer::Models::new().ok();
        }
        slot.as_mut()?.handle(k, data).ok()
    }))
}
fn command(op: u8, id: u64, data: &str) -> io::Result<String> {
    let root = PathBuf::from(std::env::var_os("BOLI_HOME").ok_or(io::ErrorKind::NotFound)?);
    if op == b'F' || op == b'V' {
        let s = library::apply(data, &library::rules(&root));
        return Ok(if op == b'F' { format::structure(&s) } else { s });
    }
    if op == b'C' {
        return Ok(meetings::events(data).join("\u{1e}"));
    }
    if op == b'N' {
        return Ok(library::create(&root, data)?.to_string());
    }
    let mut h = history::History::load(root.join("history"))?;
    if op == b'R' {
        return Ok(String::new());
    }
    if op == b'I' {
        h.import(&root.join("capture.pending"))?;
        return Ok(h.rows[0].id.to_string());
    }
    let i = h
        .rows
        .iter()
        .position(|e| e.id == id)
        .ok_or(io::ErrorKind::NotFound)?;
    match op {
        b'D' => h.remove(i)?,
        b'S' => {
            let (engine, text) = data.split_once('\t').ok_or(io::ErrorKind::InvalidData)?;
            h.rows[i].save(text, engine)?;
        }
        b'U' => {
            let t = std::fs::read_to_string(h.rows[i].dir.join("previous.txt"))?;
            h.rows[i].save(&t, "Restored")?;
        }
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    }
    Ok(String::new())
}
#[no_mangle]
pub unsafe extern "C" fn boli_command(op: u8, id: u64, p: *const c_char) -> *mut c_char {
    if p.is_null() {
        return std::ptr::null_mut();
    }
    result(
        CStr::from_ptr(p)
            .to_str()
            .ok()
            .and_then(|s| command(op, id, s).ok()),
    )
}

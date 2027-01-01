//! Narrow reference-counted bindings for the installed faster-whisper and NumPy APIs.
//! Objects never cross a thread boundary. The isolated model process owns the GIL.
use std::ffi::{c_char, c_void, CStr, CString};
type Ptr = *mut c_void;
extern "C" {
    fn Py_Initialize();
    fn Py_IncRef(p: Ptr);
    fn Py_DecRef(p: Ptr);
    fn PyErr_Clear();
    fn PyImport_ImportModule(n: *const c_char) -> Ptr;
    fn PyObject_GetAttrString(p: Ptr, n: *const c_char) -> Ptr;
    fn PyObject_Call(p: Ptr, a: Ptr, k: Ptr) -> Ptr;
    fn PyObject_GetIter(p: Ptr) -> Ptr;
    fn PyIter_Next(p: Ptr) -> Ptr;
    fn PyErr_Occurred() -> Ptr;
    fn PyTuple_New(n: isize) -> Ptr;
    fn PyTuple_SetItem(p: Ptr, i: isize, v: Ptr) -> i32;
    fn PySequence_GetItem(p: Ptr, i: isize) -> Ptr;
    fn PyDict_New() -> Ptr;
    fn PyDict_SetItemString(p: Ptr, n: *const c_char, v: Ptr) -> i32;
    fn PyUnicode_FromString(s: *const c_char) -> Ptr;
    fn PyUnicode_AsUTF8(p: Ptr) -> *const c_char;
    fn PyLong_FromLong(v: std::ffi::c_long) -> Ptr;
    fn PyFloat_FromDouble(v: f64) -> Ptr;
    fn PyFloat_AsDouble(p: Ptr) -> f64;
    fn PyBool_FromLong(v: std::ffi::c_long) -> Ptr;
    fn PyBytes_FromStringAndSize(s: *const u8, n: isize) -> Ptr;
}
pub type Res<T> = Result<T, ()>;
pub fn init() {
    unsafe { Py_Initialize() }
}
fn c(s: &str) -> CString {
    CString::new(s).unwrap()
}
pub struct Py(Ptr);
impl Drop for Py {
    fn drop(&mut self) {
        unsafe { Py_DecRef(self.0) }
    }
}
impl Clone for Py {
    fn clone(&self) -> Self {
        unsafe { Py_IncRef(self.0) }
        Self(self.0)
    }
}
impl Py {
    fn take(p: Ptr) -> Res<Self> {
        if p.is_null() {
            unsafe { PyErr_Clear() };
            Err(())
        } else {
            Ok(Self(p))
        }
    }
    pub fn module(n: &str) -> Res<Self> {
        Self::take(unsafe { PyImport_ImportModule(c(n).as_ptr()) })
    }
    pub fn attr(&self, n: &str) -> Res<Self> {
        Self::take(unsafe { PyObject_GetAttrString(self.0, c(n).as_ptr()) })
    }
    pub fn at(&self, i: isize) -> Res<Self> {
        Self::take(unsafe { PySequence_GetItem(self.0, i) })
    }
    pub fn text(&self) -> Res<String> {
        unsafe {
            let p = PyUnicode_AsUTF8(self.0);
            if p.is_null() {
                PyErr_Clear();
                Err(())
            } else {
                Ok(CStr::from_ptr(p).to_string_lossy().into_owned())
            }
        }
    }
    pub fn number(&self) -> f64 {
        unsafe { PyFloat_AsDouble(self.0) }
    }
    pub fn items(&self) -> Res<Vec<Self>> {
        unsafe {
            let it = Self::take(PyObject_GetIter(self.0))?;
            let mut a = vec![];
            loop {
                let v = PyIter_Next(it.0);
                if v.is_null() {
                    if !PyErr_Occurred().is_null() {
                        PyErr_Clear();
                        return Err(());
                    }
                    break;
                }
                a.push(Self(v))
            }
            Ok(a)
        }
    }
    pub fn tuple(values: &[Self]) -> Res<Self> {
        unsafe {
            let t = Self::take(PyTuple_New(values.len() as isize))?;
            for (i, v) in values.iter().enumerate() {
                Py_IncRef(v.0);
                PyTuple_SetItem(t.0, i as isize, v.0);
            }
            Ok(t)
        }
    }
    pub fn dict(k: &[(&str, Self)]) -> Res<Self> {
        unsafe {
            let d = Self::take(PyDict_New())?;
            for (n, v) in k {
                if PyDict_SetItemString(d.0, c(n).as_ptr(), v.0) != 0 {
                    PyErr_Clear();
                    return Err(());
                }
            }
            Ok(d)
        }
    }
    pub fn call(&self, args: &[Self], kw: &[(&str, Self)]) -> Res<Self> {
        unsafe {
            let t = Self::take(PyTuple_New(args.len() as isize))?;
            for (i, v) in args.iter().enumerate() {
                Py_IncRef(v.0);
                PyTuple_SetItem(t.0, i as isize, v.0);
            }
            let d = Self::dict(kw)?;
            Self::take(PyObject_Call(self.0, t.0, d.0))
        }
    }
}
pub fn st(s: &str) -> Py {
    Py(unsafe { PyUnicode_FromString(c(s).as_ptr()) })
}
pub fn int(i: i64) -> Py {
    Py(unsafe { PyLong_FromLong(i as _) })
}
pub fn flag(v: bool) -> Py {
    Py(unsafe { PyBool_FromLong(v as _) })
}
pub fn float(v: f64) -> Py {
    Py(unsafe { PyFloat_FromDouble(v) })
}
pub fn bytes(a: &[u8]) -> Py {
    Py(unsafe { PyBytes_FromStringAndSize(a.as_ptr(), a.len() as isize) })
}
extern "C" {
    fn PyDict_GetItemString(p: Ptr, key: *const c_char) -> Ptr;
    fn PyLong_AsLong(p: Ptr) -> std::ffi::c_long;
}
impl Py {
    pub fn field(&self, k: &str) -> Res<usize> {
        unsafe {
            let p = PyDict_GetItemString(self.0, c(k).as_ptr());
            if p.is_null() {
                Err(())
            } else {
                Ok(PyLong_AsLong(p) as usize)
            }
        }
    }
}
extern "C" {
    fn PyObject_SetAttrString(obj: Ptr, name: *const c_char, value: Ptr) -> i32;
}
impl Py {
    pub fn set(&self, name: &str, v: Self) -> Res<()> {
        unsafe {
            if PyObject_SetAttrString(self.0, c(name).as_ptr(), v.0) != 0 {
                PyErr_Clear();
                Err(())
            } else {
                Ok(())
            }
        }
    }
    pub fn get(&self, name: &str) -> Res<Self> {
        unsafe {
            let p = PyDict_GetItemString(self.0, c(name).as_ptr());
            if p.is_null() {
                return Err(());
            }
            Py_IncRef(p);
            Ok(Self(p))
        }
    }
}

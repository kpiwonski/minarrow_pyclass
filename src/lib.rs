use std::ffi::{c_char, c_int, c_void, CStr};

use minarrow::ffi::arrow_c_ffi::{ArrowArray, ArrowSchema};
use pyo3::{exceptions::PyValueError, intern, types::PyCapsule, Bound, PyResult};

#[repr(C)]
#[derive(Debug)]
#[allow(non_camel_case_types)]
pub struct FFI_ArrowArrayStream {
    /// C function to get schema from the stream
    pub get_schema: Option<unsafe extern "C" fn(arg1: *mut Self, out: *mut ArrowSchema) -> c_int>,
    /// C function to get next array from the stream
    pub get_next: Option<unsafe extern "C" fn(arg1: *mut Self, out: *mut ArrowArray) -> c_int>,
    /// C function to get the error from last operation on the stream
    pub get_last_error: Option<unsafe extern "C" fn(arg1: *mut Self) -> *const c_char>,
    /// C function to release the stream
    pub release: Option<unsafe extern "C" fn(arg1: *mut Self)>,
    /// Private data used by the stream
    pub private_data: *mut c_void,
}

impl FFI_ArrowArrayStream {
    /// Takes ownership of the pointed to [`FFI_ArrowArrayStream`]
    ///
    /// This acts to [move] the data out of `raw_stream`, setting the release callback to NULL
    ///
    /// # Safety
    ///
    /// * `raw_stream` must be [valid] for reads and writes
    /// * `raw_stream` must be properly aligned
    /// * `raw_stream` must point to a properly initialized value of [`FFI_ArrowArrayStream`]
    ///
    /// [move]: https://arrow.apache.org/docs/format/CDataInterface.html#moving-an-array
    /// [valid]: https://doc.rust-lang.org/std/ptr/index.html#safety
    pub unsafe fn from_raw(raw_stream: *mut FFI_ArrowArrayStream) -> Self {
        unsafe { std::ptr::replace(raw_stream, Self::empty()) }
    }

    /// Creates a new empty [FFI_ArrowArrayStream]. Used to import from the C Stream Interface.
    pub fn empty() -> Self {
        Self {
            get_schema: None,
            get_next: None,
            get_last_error: None,
            release: None,
            private_data: std::ptr::null_mut(),
        }
    }
}

use pyo3::types::PyCapsuleMethods;
const ARROW_ARRAY_STREAM_CAPSULE_NAME: &CStr = c"arrow_array_stream";
pub fn import_stream_pycapsule(capsule: &Bound<PyCapsule>) -> PyResult<FFI_ArrowArrayStream> {
    let stream_ptr = capsule
        .pointer_checked(Some(ARROW_ARRAY_STREAM_CAPSULE_NAME))?
        .cast::<FFI_ArrowArrayStream>();
    Ok(unsafe { FFI_ArrowArrayStream::from_raw(stream_ptr.as_ptr()) })
}

/// Import `__arrow_c_stream__` across Python boundary.
pub(crate) fn call_arrow_c_stream<'py>(ob: &'py Bound<PyAny>) -> PyResult<Bound<'py, PyCapsule>> {
    let py_str = intern!(ob.py(), "__arrow_c_stream__");
    if !ob.hasattr(py_str)? {
        return Err(PyValueError::new_err(
            "Expected an object with dunder __arrow_c_stream__",
        ));
    }

    let capsule = ob.getattr(py_str)?.call0()?.cast_into()?;
    Ok(capsule)
}

use pyo3::prelude::*;
#[pymodule]
mod rust_numpy_example {
    use crate::*;
    use minarrow::{ffi::arrow_c_ffi::import_from_c, Array};
    use pyo3::{prelude::*, types::PyType};

    #[pyclass]
    struct StreamReader();

    impl StreamReader {
        pub fn from_arrow_pycapsule(capsule: &Bound<PyCapsule>) -> PyResult<StreamReader> {
            let mut stream = import_stream_pycapsule(capsule)?;
            let mut schema = ArrowSchema::empty();

            let ret_code = unsafe { stream.get_schema.unwrap()(&mut stream, &mut schema) }; //TODO handle ret_code

            let mut array = ArrowArray::empty();
            let _ret_code = unsafe { stream.get_next.unwrap()(&mut stream, &mut array) };

            for i in 0..(array.n_children as usize) {
                let child_schema =
                    unsafe { schema.children.add(i).as_ref().unwrap().as_ref().unwrap() };
                let array_ = unsafe { array.children.add(i).as_ref().unwrap().as_ref().unwrap() };
                let name = unsafe { std::ffi::CStr::from_ptr(child_schema.name).to_str()? };
                println!("{:?}", name);
                let arr = unsafe { import_from_c(array_, child_schema) };
                match arr.as_ref() {
                    Array::BooleanArray(x) => println!("{:?}, {:?}", x, child_schema.name),
                    Array::NumericArray(x) => println!("{:?}", x),
                    Array::TextArray(x) => println!("{:?}", x),
                    _ => panic!("###"),
                };
            }

            Ok(StreamReader())
        }
    }

    impl<'py> FromPyObject<'_, 'py> for StreamReader {
        type Error = PyErr;

        fn extract(obj: Borrowed<'_, 'py, PyAny>) -> Result<Self, Self::Error> {
            let capsule = call_arrow_c_stream(&obj)?;
            Self::from_arrow_pycapsule(&capsule)
        }
    }

    #[pyfunction]
    fn process(df: StreamReader) {
        println!("test");
    }
}

// SPDX-License-Identifier: MPL-2.0
// Copyright ijl (2026)

use crate::ffi::{BorrowedPyRef, PyDictRef, PyObject};

pub(crate) struct PyDictIterator {
    ob: PyDictRef,
    idx: usize,
    len: usize,
    pos: isize,
    next_key: *mut PyObject,
    next_value: *mut PyObject,
}

impl PyDictIterator {
    #[inline]
    pub fn from_dict(ob: PyDictRef) -> Self {
        let len = ob.len();
        Self {
            ob: ob,
            idx: 0,
            len: len,
            pos: 0,
            next_key: core::ptr::null_mut(),
            next_value: core::ptr::null_mut(),
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

impl Iterator for PyDictIterator {
    type Item = (BorrowedPyRef, BorrowedPyRef);

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        if self.idx == self.len() {
            return None;
        }

        unsafe {
            // PyDict_Next does not lock internally. Release before any callbacks.
            // As on GIL builds, callers must keep the traversed graph stable.
            #[cfg(Py_GIL_DISABLED)]
            let mut section = core::mem::MaybeUninit::uninit();
            #[cfg(Py_GIL_DISABLED)]
            pyo3_ffi::PyCriticalSection_Begin(section.as_mut_ptr(), self.ob.as_ptr());
            let found = crate::ffi::PyDict_Next(
                self.ob.as_ptr(),
                &raw mut self.pos,
                &raw mut self.next_key,
                &raw mut self.next_value,
            );
            #[cfg(Py_GIL_DISABLED)]
            pyo3_ffi::PyCriticalSection_End(section.as_mut_ptr());
            if found == 0 {
                self.idx = self.len;
                return None;
            }
        }

        self.idx += 1;
        Some((
            BorrowedPyRef::from_ptr(self.next_key),
            BorrowedPyRef::from_ptr(self.next_value),
        ))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.len();
        (len, Some(len))
    }
}

impl ExactSizeIterator for PyDictIterator {
    fn len(&self) -> usize {
        self.len()
    }
}

impl core::iter::FusedIterator for PyDictIterator {}

#[cfg(feature = "trusted_len")]
unsafe impl core::iter::TrustedLen for PyDictIterator {}

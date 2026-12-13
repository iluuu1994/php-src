use core::mem;
use core::ptr::{self, NonNull};
use core::slice;

#[cfg(zend_long64)]
type ZendULong = u64;
#[cfg(zend_long32)]
type ZendULong = u32;

const IS_STR_INTERNED: u32 = 1 << 6;

#[repr(C)]
pub struct RawZendString {
    refcount: u32,
    type_info: u32,
    h: ZendULong,
    len: usize,
    val: [u8; 1],
}

unsafe extern "C" {
    fn zend_string_alloc_ffi(length: usize) -> NonNull<RawZendString>;
    fn zend_string_free_ffi(string: *mut RawZendString);
    #[cfg(zend_rc_debug)]
    fn zend_string_check_refcount_ffi(string: *mut RawZendString);
}

pub struct ZendString(NonNull<RawZendString>);

impl ZendString {
    pub fn new(length: usize) -> Self {
        assert!(length <= isize::MAX as usize - mem::size_of::<RawZendString>());
        let string = Self(unsafe { zend_string_alloc_ffi(length) });
        // zend_string_alloc initializes only the header.
        unsafe { string.value_ptr().write_bytes(0, length + 1) };
        string
    }

    /// Takes ownership of one reference to a live string on this thread.
    pub unsafe fn from_raw(string: *mut RawZendString) -> Option<Self> {
        NonNull::new(string).map(Self)
    }

    /// Acquires a reference to a live string on this thread.
    #[inline]
    pub unsafe fn from_borrowed(string: *mut RawZendString) -> Option<Self> {
        let borrowed = mem::ManuallyDrop::new(Self(NonNull::new(string)?));
        Some(Self::clone(&borrowed))
    }

    pub fn as_ptr(&self) -> *mut RawZendString {
        self.0.as_ptr()
    }

    #[inline]
    fn refcount_ptr(&self) -> Option<*mut u32> {
        let string = self.as_ptr();
        unsafe {
            if (*string).type_info & IS_STR_INTERNED != 0 {
                return None;
            }
            #[cfg(zend_rc_debug)]
            zend_string_check_refcount_ffi(string);
            Some(ptr::addr_of_mut!((*string).refcount))
        }
    }

    #[inline]
    fn value_ptr(&self) -> *mut u8 {
        unsafe { ptr::addr_of_mut!((*self.as_ptr()).val).cast() }
    }

    #[inline]
    pub fn len(&self) -> usize {
        unsafe { (*self.as_ptr()).len }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        unsafe { slice::from_raw_parts(self.value_ptr(), self.len()) }
    }

    /// Requires exclusive access to a non-interned string with no cached hash or UTF-8 flag.
    #[inline]
    pub unsafe fn as_bytes_mut(&mut self) -> &mut [u8] {
        unsafe { slice::from_raw_parts_mut(self.value_ptr(), self.len()) }
    }

    /// Shrinks a string under the same exclusivity requirements as `as_bytes_mut`.
    #[inline]
    pub unsafe fn set_len(&mut self, length: usize) {
        assert!(length <= self.len());
        unsafe {
            self.value_ptr().add(length).write(0);
            (*self.as_ptr()).len = length;
        }
    }

    pub fn into_raw(self) -> *mut RawZendString {
        let string = self.as_ptr();
        mem::forget(self);
        string
    }
}

impl Clone for ZendString {
    #[inline]
    fn clone(&self) -> Self {
        if let Some(count) = self.refcount_ptr() {
            unsafe {
                *count = (*count)
                    .checked_add(1)
                    .expect("zend_string refcount overflow");
            }
        }
        Self(self.0)
    }
}

impl Drop for ZendString {
    #[inline]
    fn drop(&mut self) {
        if let Some(count) = self.refcount_ptr() {
            unsafe {
                debug_assert!(*count > 0);
                *count -= 1;
                if *count == 0 {
                    zend_string_free_ffi(self.as_ptr());
                }
            }
        }
    }
}

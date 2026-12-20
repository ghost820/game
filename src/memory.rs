use core::alloc::Layout;
use core::cell::Cell;
use core::marker::PhantomData;
use core::mem::MaybeUninit;
use core::ops::Range;
use core::ptr::NonNull;
use core::slice;

pub struct MemoryArena<'a> {
    base: NonNull<u8>,
    capacity: usize,
    used: Cell<usize>,
    _memory: PhantomData<&'a mut [MaybeUninit<u8>]>,
}

impl<'a> MemoryArena<'a> {
    pub fn new(memory: &'a mut [MaybeUninit<u8>]) -> Self {
        let capacity = memory.len();

        Self {
            base: NonNull::from(memory).cast(),
            capacity,
            used: Cell::new(0),
            _memory: PhantomData,
        }
    }

    pub fn remaining(&self) -> usize {
        self.capacity - self.used.get()
    }

    pub fn can_push_array<T: Copy>(&self, count: usize) -> bool {
        Layout::array::<T>(count)
            .ok()
            .is_some_and(|layout| layout.size() == 0 || self.allocation_range(layout).is_some())
    }

    #[allow(clippy::mut_from_ref)]
    pub fn push_array<T: Copy>(&self, count: usize, value: T) -> &mut [T] {
        let layout = Layout::array::<T>(count).expect("array layout overflow");

        if layout.size() == 0 {
            return unsafe { slice::from_raw_parts_mut(NonNull::<T>::dangling().as_ptr(), count) };
        }

        let ptr = self.push_size(layout).cast::<T>().as_ptr();

        for index in 0..count {
            unsafe {
                ptr.add(index).write(value);
            }
        }

        unsafe { slice::from_raw_parts_mut(ptr, count) }
    }

    pub fn push_struct<T: Copy>(&self, value: T) -> &mut T {
        &mut self.push_array(1, value)[0]
    }

    fn push_size(&self, layout: Layout) -> NonNull<u8> {
        let range = self
            .allocation_range(layout)
            .expect("memory arena exhausted");

        let result = unsafe { NonNull::new_unchecked(self.base.as_ptr().add(range.start)) };

        self.used.set(range.end);

        result
    }

    fn allocation_range(&self, layout: Layout) -> Option<Range<usize>> {
        let used = self.used.get();
        let current = unsafe { self.base.as_ptr().add(used) };
        let padding = current.align_offset(layout.align());

        let offset = used.checked_add(padding)?;
        let end = offset.checked_add(layout.size())?;

        (end <= self.capacity).then_some(offset..end)
    }
}

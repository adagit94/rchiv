use std::ptr::NonNull;

/// Get block size of the newly allocated block. It determines capacity of underlaying [`Vec`]. First argument repesents capacity of current block, so a next block doesn't have to be allocated in linear way considering capacity
pub type GetBlockSize = fn(usize) -> usize;
/// Constructor function for a newly allocated item of custom data structure in case there isn't any available one at moment of request via [`MemPool::take`].
pub type InitItem<T> = fn() -> T;

/// MemPoll is intended for a repeated usage of custom data structures without necessity to allocate over and over again in all circumstances. It uses [`Vec`] backed blocks prolonged in form of linked list in case capacity of current block determined by [`GetBlockSize`] isn't sufficient.
pub struct MemPool<T> {
    init_item: InitItem<T>,
    get_block_size: GetBlockSize,
    current_block: NonNull<VecBlock<T>>,
}

impl<T> MemPool<T> {
    /// Create a MemPoll for a repeated usage of custom data structures - initialized via [`InitItem<T>`] constructor function - without necessity to allocate over and over again in all circumstances. It uses [`Vec`] backed blocks prolonged in form of linked list in case capacity of current block determined by [`GetBlockSize`] isn't sufficient. [`GetBlockSize`] accepts capacity of the last block as it's first argument, so next block doesn't have to be allocated in linear way considering capacity.
    pub fn new(init_item: InitItem<T>, get_block_size: GetBlockSize) -> Self {
        Self {
            init_item,
            get_block_size,
            current_block: VecBlock::new(None, get_block_size(0)),
        }
    }

    /// Take a custom data structure from the poll if available, or create a new one otherwise. To return it back to the pool for a further, repeated usage, use [`MemPool::insert`].
    pub fn take(&mut self) -> T {
        unsafe {
            let current_block = self.current_block.as_mut();
            let item = current_block.items.pop();

            match item {
                Some(item) => item,
                None => match current_block.prev {
                    Some(prev) => {
                        self.current_block = prev;
                        self.take()
                    }

                    None => (self.init_item)(),
                },
            }
        }
    }

    /// Insert custom data structure to the pool for a repeated usage. It can be both - type compliant new data structure (potentially created seperately from the pools [`MemPool::take`]), or previously created and used one being returned back to the pool. In case capacity of current block won't suffice, new one will be allocated (fundamentally, as wrapper around [`Vec`] of the linked list of blocks) with capacity based on the returned value from [`GetBlockSize`].
    pub fn insert(&mut self, item: T) {
        unsafe {
            let current_block = self.current_block.as_mut();

            if current_block.items.len() == current_block.items.capacity() {
                return match current_block.next {
                    Some(next) => {
                        self.current_block = next;
                        self.insert(item);
                    }

                    None => {
                        let next_cap = (self.get_block_size)(current_block.items.capacity());

                        if next_cap == 0 {
                            return;
                        }

                        let new_block = VecBlock::new(Some(self.current_block), next_cap);

                        current_block.next = Some(new_block);
                        self.current_block = new_block;
                        self.insert(item);
                    }
                };
            }

            current_block.items.push(item);
        }
    }
}

impl<T> Drop for MemPool<T> {
    fn drop(&mut self) {
        unsafe {
            let current = Box::from_non_null(self.current_block);
            let mut prev = current.prev;
            let mut next = current.next;

            while let Some(block) = prev {
                prev = Box::from_non_null(block).prev;
            }

            while let Some(block) = next {
                next = Box::from_non_null(block).next;
            }
        }
    }
}

struct VecBlock<T> {
    prev: Option<NonNull<VecBlock<T>>>,
    next: Option<NonNull<VecBlock<T>>>,
    pub(self) items: Vec<T>,
}

impl<T> VecBlock<T> {
    fn new(prev: Option<NonNull<VecBlock<T>>>, cap: usize) -> NonNull<Self> {
        Box::into_non_null(Box::new(Self {
            prev,
            next: None,
            items: Vec::with_capacity(cap),
        }))
    }
}

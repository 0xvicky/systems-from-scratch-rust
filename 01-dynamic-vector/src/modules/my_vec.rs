/**
Only 5 operations
1. push
2. pop
3. get element at index i
4. delete element from index i
5. get the length of array
*/

pub struct MyVec<T> {
    inner: Vec<T>,
}

impl<T> MyVec<T> {
    pub fn new() -> Self {
        // MyVec { inner: Vec::new() }
        Self { inner: Vec::new() }
    }
    //Push method
    pub fn push(&mut self, value: T) {
        self.inner.push(value)
    }

    //pop
    pub fn pop(&mut self) -> T {
        let pop_val = self.inner.pop().expect("Empty array");
        pop_val
    }

    //get element at index i
    pub fn get_elem(&self, index: usize) -> Option<&T> {
        self.inner.get(index)
    }

    //length of array
    pub fn get_length(&self) -> usize {
        self.inner.len()
    }
}

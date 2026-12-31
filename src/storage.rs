//The data structure we represent X \in R^n*db dynamically growing with fixed width matrix
//We don't store n since it can be inferred in constant time
// We encapsulate it keeping the type publicly accessible but the fields remain private
pub struct VectorStorage {
    data: Vec<f32>,
    dim: usize,
}

impl VectorStorage {
    pub fn new(dim: usize) -> Self {
        // no divisions by zero or negative dimensions allowed
        assert!(dim > 0, "dims must be greater than 0");
        Self {
            data: Vec::new(),
            dim,
        }
    }
    pub fn len(&self) -> usize {
        // O(1)
        self.data.len() / self.dim
    }
    pub fn is_empty(&self) -> bool {
        // O(1)
        self.data.is_empty()
    }
    pub fn insert(&mut self, vector: &[f32]) {
        // O(d) - if a buffer is full Rust may have to allocate a larger memory region
        //so we must copy all $nd$ existing coordinates as well as the new d coordinates
        //release the old allocation thus we get worse case O(nd)
        //We note that the capacity doubles whenever the buffer is full so we can amortize the cost of copying over all the existing coordinates to O(d)
        assert_eq!(vector.len(), self.dim, "vector dimension mismatch");
        self.data.extend_from_slice(vector);

    }

    pub fn get(&self, index: usize) -> &[f32] {
        //O(1)
        assert!(index < self.len(), "index out of bounds");
        let start = index * self.dim;
        let end = start + self.dim;
        &self.data[start..end]
    }
}
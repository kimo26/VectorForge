pub struct VectorStorage {
    data: Vec<f32>,
    dim: usize,
}

impl VectorStorage {
    pub fn new(dim: usize) -> Self {
        assert!(dim > 0, "dims must be greater than 0");
        Self {
            data: Vec::new(),
            dim,
        }
    }
    pub fn len(&self) -> usize {
        self.data.len() / self.dim
    }
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    pub fn insert(&mut self, vector: &[f32]) {
        assert_eq!(vector.len(), self.dim, "vector dimension mismatch");
        self.data.extend_from_slice(vector);
        
    }
}
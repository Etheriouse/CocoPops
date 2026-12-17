use std::sync::Arc;

pub struct Game {
    count: i32
}

impl Game {
    pub fn create() -> Arc<Self> {
        Arc::new(Self { count: 0 })
    }
}
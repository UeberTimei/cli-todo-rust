pub struct Task {
    pub name: String,
    pub done: bool,
}

impl Task {
    pub fn new(name: String) -> Self {
        Self { name, done: false }
    }

    pub fn toggle_status(&mut self) {
        self.done = !self.done;
    }
}

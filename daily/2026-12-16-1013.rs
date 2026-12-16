// Use `Arc::clone` to create a cheap pointer reference before moving shared state into another thread.
let state = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
let worker_state = std::sync::Arc::clone(&state);
std::thread::spawn(move || worker_state.lock().unwrap().push(1));
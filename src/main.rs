// Aether prototype entry point (the event-sourced store).
mod words;

fn greet(name: &str) -> String {
    format!("hello, {name}")
}

fn main() {
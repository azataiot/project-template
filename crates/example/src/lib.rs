//! Placeholder crate. Replace it with the first crate of the project.

/// Returns the greeting for `name`.
pub fn greet(name: &str) -> String {
    format!("Hello, {name}")
}

#[cfg(test)]
mod tests {
    use super::greet;

    #[test]
    fn greets_by_name() {
        assert_eq!(greet("world"), "Hello, world");
    }
}

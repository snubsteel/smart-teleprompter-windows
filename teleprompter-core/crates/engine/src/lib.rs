#[derive(Debug, Default)]
pub struct Engine;

impl Engine {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

#[must_use]
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_constructs() {
        let _engine = Engine::new();
    }

    #[test]
    fn version_is_not_empty() {
        assert!(!version().is_empty());
    }
}

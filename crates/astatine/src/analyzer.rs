use crate::syntax::Node;

#[derive(Debug)]
struct Analyzer {
    ast: Vec<Node>,
}

struct SyntaxTree {}

impl Analyzer {
    pub fn new(ast: Vec<Node>) -> Self {
        Self { ast }
    }

    pub fn analyze(self) {
        for node in self.ast {}
    }
}

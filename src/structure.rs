//! Extracts functions, classes and methods from Python source code.

use anyhow::{Context, Result};
use tree_sitter::{Node, Parser};

/// A definition found in a Python file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Definition {
    Function { name: String },
    Class { name: String, methods: Vec<String> },
}

/// The definitions in one Python file, in source order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileStructure {
    pub definitions: Vec<Definition>,
    /// True if the file has a syntax error, so `definitions` may be incomplete.
    pub has_syntax_error: bool,
}

/// Parses `source` and returns its top-level functions and classes, with the
/// methods written directly in each class body.
///
/// Definitions inside functions, nested classes and blocks such as `if` are
/// left out.
pub fn parse(source: &str) -> Result<FileStructure> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_python::LANGUAGE.into())
        .context("failed to load the Python grammar")?;
    let tree = parser
        .parse(source, None)
        .context("the parser returned no syntax tree")?;
    let root = tree.root_node();

    let definitions = definition_nodes(root)
        .into_iter()
        .filter_map(|node| {
            let name = name_of(node, source)?;
            Some(match node.kind() {
                "class_definition" => Definition::Class {
                    name,
                    methods: methods_of(node, source),
                },
                _ => Definition::Function { name },
            })
        })
        .collect();

    Ok(FileStructure {
        definitions,
        has_syntax_error: root.has_error(),
    })
}

fn methods_of(class: Node, source: &str) -> Vec<String> {
    let Some(body) = class.child_by_field_name("body") else {
        return Vec::new();
    };
    definition_nodes(body)
        .into_iter()
        .filter(|node| node.kind() == "function_definition")
        .filter_map(|node| name_of(node, source))
        .collect()
}

/// Returns the functions and classes directly inside `parent`.
///
/// `async def` is also a `function_definition` in this grammar. A decorated
/// definition sits one level down, inside a `decorated_definition` node.
fn definition_nodes<'tree>(parent: Node<'tree>) -> Vec<Node<'tree>> {
    parent
        .named_children(&mut parent.walk())
        .filter_map(|node| match node.kind() {
            "decorated_definition" => node.child_by_field_name("definition"),
            _ => Some(node),
        })
        .filter(|node| matches!(node.kind(), "function_definition" | "class_definition"))
        .collect()
}

fn name_of(definition: Node, source: &str) -> Option<String> {
    let name = definition.child_by_field_name("name")?;
    Some(source[name.byte_range()].to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn function(name: &str) -> Definition {
        Definition::Function { name: name.into() }
    }

    fn class(name: &str, methods: &[&str]) -> Definition {
        Definition::Class {
            name: name.into(),
            methods: methods.iter().map(|m| m.to_string()).collect(),
        }
    }

    #[test]
    fn finds_functions_classes_and_methods_in_order() {
        let file = parse(
            "def first(): pass\n\
             class Dog:\n    def bark(self): pass\n    def sit(self): pass\n\
             def last(): pass\n",
        )
        .unwrap();
        assert_eq!(
            file.definitions,
            [
                function("first"),
                class("Dog", &["bark", "sit"]),
                function("last")
            ]
        );
        assert!(!file.has_syntax_error);
    }

    #[test]
    fn includes_async_and_decorated_definitions() {
        let file = parse(
            "async def fetch(): pass\n\
             @cache\ndef load(): pass\n\
             @dataclass\nclass Point:\n    @property\n    def x(self): pass\n    async def move(self): pass\n",
        )
        .unwrap();
        assert_eq!(
            file.definitions,
            [
                function("fetch"),
                function("load"),
                class("Point", &["x", "move"])
            ]
        );
    }

    #[test]
    fn leaves_out_nested_definitions() {
        let file = parse(
            "def outer():\n    def inner(): pass\n\
             class A:\n    class B:\n        def hidden(self): pass\n\
             if True:\n    def conditional(): pass\n",
        )
        .unwrap();
        assert_eq!(file.definitions, [function("outer"), class("A", &[])]);
    }

    #[test]
    fn keeps_what_it_can_read_around_a_syntax_error() {
        let file = parse("def good(): pass\n\nx = = 1\n\ndef also_good(): pass\n").unwrap();
        assert_eq!(file.definitions, [function("good"), function("also_good")]);
        assert!(file.has_syntax_error);
    }

    #[test]
    fn reads_non_ascii_names() {
        let file = parse("# 주석\ndef 인사(): pass\n").unwrap();
        assert_eq!(file.definitions, [function("인사")]);
    }
}

use std::collections::BTreeMap;
use std::path::Path;

// Render a tree-like listing (using Unicode tree lines) for a list of relative paths.
// Example lines:
// ├── dir
// │   └── file
// └── other
pub fn render_tree(paths: &[&Path]) -> Vec<String> {
    #[derive(Default)]
    struct Node {
        children: BTreeMap<String, Node>,
        is_leaf: bool,
    }

    fn insert(root: &mut Node, path: &Path) {
        let mut cur = root;
        let mut had_comp = false;
        for c in path.components() {
            had_comp = true;
            let name = c.as_os_str().to_string_lossy().into_owned();
            cur = cur.children.entry(name).or_default();
        }
        if had_comp {
            cur.is_leaf = true;
        }
    }

    fn walk(out: &mut Vec<String>, node: &Node, prefix: String) {
        let len = node.children.len();
        for (idx, (name, child)) in node.children.iter().enumerate() {
            let is_last = idx + 1 == len;
            let branch = if is_last { "└── " } else { "├── " };
            out.push(format!("{}{}{}", prefix, branch, name));
            let next_prefix = if is_last {
                format!("{}    ", prefix)
            } else {
                format!("{}│   ", prefix)
            };
            if !child.children.is_empty() {
                walk(out, child, next_prefix);
            }
        }
    }

    let mut root = Node::default();
    for p in paths {
        insert(&mut root, p);
    }

    let mut out = Vec::new();
    walk(&mut out, &root, String::new());
    out
}

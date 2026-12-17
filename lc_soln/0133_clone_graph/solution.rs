struct Solution;

use std::cell::RefCell;
use std::rc::Rc;

/*
// Definition for a Node.
#[derive(Debug, PartialEq, Eq)]
pub struct Node {
    pub val: i32,
    pub neighbors: Vec<Rc<RefCell<Node>>>,
}

impl Node {
    #[inline]
    pub fn new(val: i32) -> Self {
        Node {
            val,
            neighbors: Vec::new(),
        }
    }
}
*/

impl Solution {
    pub fn clone_graph(node: Option<Rc<RefCell<Node>>>) -> Option<Rc<RefCell<Node>>> {
        node.map(Self::dfs)
    }

    fn dfs(node: Rc<RefCell<Node>>) -> Rc<RefCell<Node>> {
        let mut val_to_node: HashMap<i32, Rc<RefCell<Node>>> = HashMap::new();

        let root_val = node.borrow().val;
        let root = Rc::new(RefCell::new(Node::new(root_val)));
        val_to_node.insert(root_val, root.clone());

        let mut stack: Vec<(Rc<RefCell<Node>>, Rc<RefCell<Node>>)> = vec![(root.clone(), node)];
        while let Some((copy, orig)) = stack.pop() {
            for new_orig in &orig.borrow().neighbors {
                let new_val = new_orig.borrow().val;
                let new_copy = if let Some(existing) = val_to_node.get(&new_val) {
                    existing.clone()
                } else {
                    let new_copy = Rc::new(RefCell::new(Node::new(new_val)));
                    val_to_node.insert(new_val, new_copy.clone());
                    stack.push((new_copy.clone(), new_orig.clone()));
                    new_copy
                };
                copy.borrow_mut().neighbors.push(new_copy);
            }
        }
        root
    }
}

fn main() {}

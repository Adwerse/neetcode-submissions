use std::cell::RefCell;
use std::rc::Rc;

type Node = Option<Rc<RefCell<TreeNode>>>;

impl Solution {
    pub fn is_subtree(root: Node, sub_root: Node) -> bool {
        Self::contains(&root, &sub_root)
    }

    fn contains(s: &Node, t: &Node) -> bool {
        if t.is_none() {
            return true;
        }

        match s {
            None => false,
            Some(node) => {
                if Self::is_same(s, t) {
                    return true;
                }
                let node = node.borrow();
                Self::contains(&node.left, t) || Self::contains(&node.right, t)
            }
        }
    }

    fn is_same(s: &Node, t: &Node) -> bool {
        match (s, t) {
            (None, None) => true,
            (Some(a), Some(b)) => {
                let (a, b) = (a.borrow(), b.borrow());
                a.val == b.val
                    && Self::is_same(&a.left, &b.left)
                    && Self::is_same(&a.right, &b.right)
            }
            _ => false,
        }
    }
}
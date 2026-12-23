// Definition for a binary tree node.
// #[derive(Debug, PartialEq, Eq)]
// pub struct TreeNode {
//     pub val: i32,
//     pub left: Option<Rc<RefCell<TreeNode>>>,
//     pub right: Option<Rc<RefCell<TreeNode>>>,
// }
//
// impl TreeNode {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         TreeNode {
//             val,
//             left: None,
//             right: None,
//         }
//     }
// }

impl Solution {
    pub fn level_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        let mut res = Vec::new();
        let mut q = VecDeque::new();
        if let Some(node) = root {
            q.push_back(node);
        }

        while !q.is_empty() {
            let q_len = q.len();
            let mut level = Vec::with_capacity(q_len); // размер этажа известен заранее

            for _ in 0..q_len {
                if let Some(node) = q.pop_front() {
                    let n = node.borrow();
                    level.push(n.val);
                    if let Some(left) = &n.left {
                        q.push_back(Rc::clone(left));
                    }
                    if let Some(right) = &n.right {
                        q.push_back(Rc::clone(right));
                    }
                }
            }
            res.push(level);
        }
        res
    }
}

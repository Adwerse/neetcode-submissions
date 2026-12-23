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

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

impl Solution {
    pub fn level_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        let mut res = Vec::new();

        let mut q = VecDeque::new();
        q.push_back(root); // root переехал в очередь, дальше им владеет она

        while !q.is_empty() {
            let q_len = q.len();
            let mut level = Vec::new();

            for _ in 0..q_len {
                // внешний Some: очередь не пуста, внутренний Some: узел настоящий
                if let Some(Some(node)) = q.pop_front() {
                    let n = node.borrow();
                    level.push(n.val);
                    // копируем указатель Rc, а не поддерево
                    q.push_back(n.left.clone());
                    q.push_back(n.right.clone());
                }
            }

            if !level.is_empty() {
                res.push(level); // level переехал в res без копирования
            }
        }

        res
    }
}

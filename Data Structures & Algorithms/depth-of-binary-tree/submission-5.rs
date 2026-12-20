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
use std::cmp::max;
use std::rc::Rc;

impl Solution {
    pub fn max_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        match root {
            // Пустое поддерево: глубина 0
            None => 0,
            Some(node) => {
                // borrow() даёт только чтение, borrow_mut() здесь не нужен
                let n = node.borrow();
                // clone() копирует только указатель Rc, не узел
                1 + max(Self::max_depth(n.left.clone()), Self::max_depth(n.right.clone()))
            }
        }
    }
}
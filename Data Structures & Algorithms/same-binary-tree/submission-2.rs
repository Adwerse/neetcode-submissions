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
use std::rc::Rc;

impl Solution {
    pub fn is_same_tree(
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> bool {
        // Матчим сразу пару, это заменяет три проверки из Python
        match (p, q) {
            // Оба пусты: поддеревья совпадают
            (None, None) => true,

            // Оба узла есть: сравниваем значения, затем рекурсивно детей
            (Some(p_node), Some(q_node)) => {
                // borrow() даёт доступ на чтение к содержимому RefCell
                let p = p_node.borrow();
                let q = q_node.borrow();

                // && вычисляется лениво, как `and` в Python:
                // если val не совпали, рекурсия не запускается
                p.val == q.val
                    && Self::is_same_tree(p.left.clone(), q.left.clone())
                    && Self::is_same_tree(p.right.clone(), q.right.clone())
            }

            // Один пуст, другой нет: деревья разные
            // (аналог ветки else: return False)
            _ => false,
        }
    }
}

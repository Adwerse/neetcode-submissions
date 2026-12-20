use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        // Если root это None (пустое дерево или лист), блок пропускается,
        // и в конце вернётся None. Это аналог `if not root: return None`.
        // `&root` берём по ссылке, чтобы не потерять root: он нужен для return.
        if let Some(node) = &root {
            // borrow_mut() даёт изменяемый доступ к содержимому RefCell.
            // Проверка заимствований происходит в runtime, не при компиляции.
            let mut n = node.borrow_mut();

            // take() забирает значение из Option и оставляет на его месте None.
            // Так мы владеем обоими поддеревьями и не копируем их.
            let left = n.left.take();
            let right = n.right.take();

            // Инвертируем каждое поддерево рекурсивно и кладём на противоположную
            // сторону. Это одновременно swap и рекурсия.
            // Паники от двойного borrow_mut нет: дети это другие узлы,
            // а текущий узел мы заимствуем только здесь.
            n.left = Self::invert_tree(right);
            n.right = Self::invert_tree(left);
        } // здесь `n` (RefMut) освобождается, и borrow заканчивается

        // Возвращаем тот же корень, изменённый на месте, как и в Python.
        root
    }
}


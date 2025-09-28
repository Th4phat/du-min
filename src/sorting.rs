use crate::models::{Node, SortOrder};

pub fn sort_tree(nodes: &mut [Node], order: SortOrder) {
    match order {
        SortOrder::Asc => nodes.sort_by(|a,b| a.size.cmp(&b.size).then(a.name.cmp(&b.name))),
        SortOrder::Desc => nodes.sort_by(|a,b| b.size.cmp(&a.size).then(a.name.cmp(&b.name))),
    }
    for n in nodes.iter_mut() {
        sort_tree(&mut n.children, order);
    }
}